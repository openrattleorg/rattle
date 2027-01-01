-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinCall.Machine
import WinCall.Widths
import WinUser.Rows

/-! What must hold when a thread calls an imported function. The moment is the one after the call
instruction: the return address is on the stack, so `rsp` is 8 less than at the call. -/

namespace WinCall
open WinUser (Api Arg Param row)
open X86 (UserRegs)

/-- The word that carries argument `k`: four in registers, the others above the shadow space.
Argument `k` lies at `rsp + 8 * k` at the call. -/
def argumentWord (see : Nat → Nat) (u : UserRegs) : (k : Nat) → Nat
  | 0 => gpr u .rcx
  | 1 => gpr u .rdx
  | 2 => gpr u .r8
  | 3 => gpr u .r9
  | k + 4 => wordAt see (gpr u .rsp + 40 + 8 * k)

/-- The word carries this argument. The bits above the width may be anything. -/
def Carries (see : Nat → Nat) (bits word : Nat) : Arg → Prop
  | .num v => word % 2 ^ bits = v
  | .null => word = 0
  | .bytes b => bytesAt see word b.length = b
  | .room _ => True
  | .cell b => bytesAt see word b.length = b

/-- From argument `k` on, the machine passes these arguments for these parameters. -/
def ArgumentsAt (api : Api) (see : Nat → Nat) (u : UserRegs) :
    (k : Nat) → List Param → List Arg → Prop
  | _, [], [] => True
  | k, p :: params, a :: args =>
    Carries see (paramBits api k p) (argumentWord see u k) a ∧
      ArgumentsAt api see u (k + 1) params args
  | _, _, _ => False

/-- A buffer of the program that the call may use. -/
structure Span where
  start : Nat
  size : Nat
  read : Bool
  written : Bool

def inSpan (s : Span) (address : Nat) : Bool := s.start ≤ address && address < s.start + s.size

def spanOf (word : Nat) : Arg → List Span
  | .num _ | .null => []
  | .bytes b => [⟨word, b.length, true, false⟩]
  | .room n => [⟨word, n, false, true⟩]
  | .cell b => [⟨word, b.length, true, true⟩]

def spansFrom (see : Nat → Nat) (u : UserRegs) : (k : Nat) → List Arg → List Span
  | _, [] => []
  | k, a :: args => spanOf (argumentWord see u k) a ++ spansFrom see u (k + 1) args

def spans (P : Program) (thread : Nat) (x : Moment) (args : List Arg) : List Span :=
  spansFrom (seen P thread x.memory) x.user 0 args

/-- They share no byte, or the call writes neither. An empty one shares no byte with any. -/
def compatible (s r : Span) : Bool :=
  !(s.written || r.written) || ((s.size == 0 || r.size == 0) ||
    (s.start + s.size ≤ r.start || r.start + r.size ≤ s.start))

def areApart : List Span → Bool
  | [] => true
  | s :: rest => rest.all (compatible s) && areApart rest

/-- The end of the shadow space, or of the arguments on the stack if there are more than four. -/
def argumentsEnd (x : Moment) (args : List Arg) : Nat :=
  gpr x.user .rsp + 8 + 8 * max 4 args.length

/-- The part of the thread's stack that the call may use for itself: its arguments, the shadow space,
the return address and everything below. -/
def isScratch (P : Program) (thread : Nat) (x : Moment) (args : List Arg) (address : Nat) : Bool :=
  P.stackLow thread ≤ address && address < argumentsEnd x args

structure IsLent (P : Program) (t : Nat) (x : Moment) (args : List Arg) (s : Span) : Prop where
  notNull : 0 < s.size → 0 < s.start
  fits : s.start + s.size ≤ 2 ^ 64
  owned : ∀ a, inSpan s a = true → P.own a = true
  usable : s.written = true → ∀ a, inSpan s a = true → P.usable a = true
  readable : s.read = true → ∀ a, inSpan s a = true → P.readable a = true
  clear : ∀ a, inSpan s a = true → isScratch P t x args a = false

def AllLent (P : Program) (t : Nat) (x : Moment) (args : List Arg) : List Span → Prop
  | [] => True
  | s :: rest => IsLent P t x args s ∧ AllLent P t x args rest

/-- Bits 6 to 15 of MXCSR: denormals are zero, the masks, the rounding and flush to zero. -/
def mxcsrControl (u : UserRegs) : Nat := (u.mxcsr.toBits &&& 0xFFC0#32).toNat

def x87Control (u : UserRegs) : Nat := u.x87.control.toBits.toNat

structure Before (P : Program) (A : Assumed) (t : Nat) (api : Api) (args : List Arg) (x : Moment) :
    Prop where
  /-- `rsp` was a multiple of 16 at the call. -/
  aligned : gpr x.user .rsp % 16 = 8
  direction : x.user.flags.df = false
  /-- All exceptions masked, round to nearest, denormals kept. -/
  mxcsr : mxcsrControl x.user = 0x1F80
  /-- The same, with a significand of 53 bits. -/
  x87 : x87Control x.user = 0x27F
  low : P.stackLow t + A.stackBytes api ≤ gpr x.user .rsp
  /-- The stack that the function may need, the return address, the shadow space and the
  arguments. -/
  stack : ∀ a, gpr x.user .rsp ≤ a + A.stackBytes api → a < argumentsEnd x args →
    P.own a = true ∧ P.usable a = true
  arguments : ArgumentsAt api (seen P t x.memory) x.user 0 (row api).params args
  lent : AllLent P t x args (spans P t x args)
  apart : areApart (spans P t x args) = true

end WinCall
