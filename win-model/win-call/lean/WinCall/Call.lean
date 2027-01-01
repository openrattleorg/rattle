-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinCall.After
import WinCall.During
import WinUser.Step

/-! The second event of a call, its return, and how the two fit the events of WinUser. -/

namespace WinCall
open WinUser (Api Arg Effect Event Outcome Reply State argNumber find row run step)
open X86 (Profile UserRegs)

/-- The thread sees these bytes from `start` on, if each address of them is `Alone`. -/
def Shows (Alone : Nat → Prop) (see : Nat → Nat) (start : Nat) (b : List Nat) : Prop :=
  (∀ a, start ≤ a → a < start + b.length → Alone a) → bytesAt see start b.length = b

def HoldsOutput (Alone : Nat → Prop) (see : Nat → Nat) (start : Nat) : Option (List Nat) → Prop
  | none => True
  | some b => Shows Alone see start b

/-- What the reply says was written for each argument from `k` on is in its buffer. `old` and `u` are
those of the start, which say where the buffers are. -/
def OutputsAt (Alone : Nat → Prop) (old see : Nat → Nat) (u : UserRegs) :
    (k : Nat) → List Arg → List (Nat × List Nat) → Prop
  | _, [], _ => True
  | k, _ :: args, outputs =>
    HoldsOutput Alone see (argumentWord old u k) (find k outputs) ∧
      OutputsAt Alone old see u (k + 1) args outputs

/-- How many bytes of zeros the call gives: those of `VirtualAlloc`, if it succeeds. -/
def zerosGiven : Effect → List Arg → Reply → Nat
  | .allocates, args, reply => if reply.result == 0 then 0 else (argNumber args 1).getD 0
  | _, _, _ => 0

/-- `WinUser.Event.finish t reply`, for the call that started at `x`. `made` is the thread that the
call made, if one began with this call as its parent (`WinUser.Event.begin`). -/
structure Returns (P : Program) (A : Assumed) (p : Profile) (rely : Rely) (t : Nat)
    (made : Option Nat) (api : Api) (args : List Arg) (reply : Reply) (x y : Moment) : Prop where
  /-- Only a function that starts a thread has one. -/
  created : ∀ j, made = some j → (row api).effect = .startsThread
  registers : After (returnAddress P t x) x.user y.user
  result : gpr y.user .rax % 2 ^ resultBits (row api).returns = reply.result
  /-- All steps of memory from the start to the return, with one moment between them. The named
  assumption: at that moment, the thread's earlier stores have reached memory. The thread that the
  call made comes after it. -/
  memory : ∃ middle, During P p (NotMade made rely) t x args x.memory middle ∧
    During P p rely t x args middle y.memory ∧
    (A.orders api = true → middle.drained (.processor t) = true)
  /-- What another thread may write during the call is not promised. For a buffer the caller can rule
  it out, since it owns the buffer for the whole call. New memory has no other owner before the
  return. A block that Windows gives at every call, such as the command line, may have others. -/
  outputs : OutputsAt (LeftAlone P rely t x.memory) (seen P t x.memory) (seen P t y.memory) x.user 0
    args reply.outputs
  behind : Shows (LeftAlone P rely t x.memory) (seen P t y.memory) reply.result reply.behind
  zeros : ∀ i, i < zerosGiven (row api).effect args reply →
    LeftAlone P rely t x.memory (reply.result + i) → seen P t y.memory (reply.result + i) = 0

/-- The thread whose step an event is. For `begin` it is the new thread, not its parent. -/
def actor : Event → Nat
  | .start t _ _ | .finish t _ | .begin t _ | .leave t => t

/-- None of these events is a step of thread `t`. -/
def OfOthers (t : Nat) : List Event → Prop
  | [] => True
  | e :: rest => actor e ≠ t ∧ OfOthers t rest

/-- The two events in a run of WinUser, with those of other threads between them. Without `OfOthers`
the call could end in `between`, and `finish` be that of a later call of the thread. -/
def InProcess (t : Nat) (api : Api) (args : List Arg) (reply : Reply) (s u : State) : Prop :=
  ∃ entered between reached, OfOthers t between ∧ step s (.start t api args) = .next entered ∧
    run entered between = .next reached ∧ step reached (.finish t reply) = .next u

end WinCall
