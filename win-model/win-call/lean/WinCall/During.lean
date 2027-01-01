-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinCall.Before

/-! What happens to memory while a thread is in a call, and what starts one. The other threads run on, so this is a
sequence of steps of the x86 model's memory with its store buffers. The call is no step of a
processor: only what it does to memory shows. -/

namespace WinCall
open WinUser (Api Arg)
open X86 (Agent BufferEntry Loc MemEvent Memory PAddr Profile)

/-- The bytes that an event writes. -/
def written : MemEvent → Loc
  | .store _ bytes => bytes.loc
  | .rmw _ changes | .walkUpdate changes => changes.map (·.addr)
  | _ => []

def inWritten (spans : List Span) (address : Nat) : Bool :=
  spans.any fun s => s.written && inSpan s address

/-- What the call may write of the program's memory. -/
def mayWrite (P : Program) (thread : Nat) (x : Moment) (args : List Arg) (address : Nat) : Bool :=
  isScratch P thread x args address || inWritten (spans P thread x args) address

/-- Each byte of the program among these is one that the call may write. The rest of memory is
Windows' own, and nothing is said of it. -/
def Allowed (P : Program) (thread : Nat) (x : Moment) (args : List Arg) (loc : Loc) : Prop :=
  ∀ a, P.own a = true → P.place a ∈ loc → mayWrite P thread x args a = true

/-- An entry of the buffer writes the byte at `a`. -/
def hits (a : PAddr) (q : List BufferEntry) : Bool := q.any fun e => e.bytes.loc.contains a

/-- No other thread or device has a store to the byte in its buffer. -/
def Quiet (a : PAddr) (thread : Nat) (m : Memory Nat) : Prop :=
  ∀ j, j ≠ Agent.processor thread → hits a (m.buffer.get j) = false

/-- What the program knows of its other threads, and of what Windows does for their calls. -/
abbrev Rely := Agent Nat → MemEvent → Prop

/-- From memory `m` on, nobody but the call and its own thread writes the byte at this address. The
owner of the byte can say so: nobody else has a store to it under way, and nobody else makes one. -/
def LeftAlone (P : Program) (rely : Rely) (thread : Nat) (m : Memory Nat) (address : Nat) : Prop :=
  Quiet (P.place address) thread m ∧ ∀ j e, rely j e → P.place address ∉ written e

def inRead (spans : List Span) (address : Nat) : Bool :=
  spans.any fun s => s.read && inSpan s address

/-- What the call works with: its part of the stack, and the buffers that it reads. -/
def mustRest (P : Program) (thread : Nat) (x : Moment) (args : List Arg) (address : Nat) : Bool :=
  isScratch P thread x args address || inRead (spans P thread x args) address

/-- The thread that a call makes, if it makes one, takes no step yet. -/
def NotMade (made : Option Nat) (rely : Rely) : Rely := fun j e =>
  match made with
  | none => rely j e
  | some c => j ≠ .processor c ∧ rely j e

inductive During (P : Program) (p : Profile) (rely : Rely) (t : Nat) (x : Moment)
    (args : List Arg) : Memory Nat → Memory Nat → Prop
  | done {m} : During P p rely t x args m m
  /-- Windows works on the call, on this processor or another, or by a device. -/
  | call (j : Agent Nat) (e : MemEvent) {m n o} (allowed : Allowed P t x args (written e))
      (step : m.Serve p j e n) (rest : During P p rely t x args n o) : During P p rely t x args m o
  /-- Something else goes on. -/
  | other (j : Agent Nat) (e : MemEvent) {m n o} (isOther : j ≠ .processor t) (relied : rely j e)
      (step : m.Serve p j e n) (rest : During P p rely t x args n o) : During P p rely t x args m o
  /-- A store leaves some buffer. -/
  | lands (j : Agent Nat) {m n o} (step : m.Internal p j n)
      (rest : During P p rely t x args n o) : During P p rely t x args m o

/-- The first of the two events of a call: `WinUser.Event.start t api args`. -/
structure Starts (P : Program) (A : Assumed) (rely : Rely) (t : Nat) (api : Api) (args : List Arg)
    (x : Moment) : Prop where
  slot : ∃ n, AtImport P t n x ∧ P.imports n = some api
  before : Before P A t api args x
  /-- The function keeps what it needs on the stack, so nobody else may write there, nor to what it
  reads. Buffers that it only writes are not asked for here: see `Returns`. -/
  alone : ∀ a, mustRest P t x args a = true → LeftAlone P rely t x.memory a

end WinCall
