-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinCall.Proofs

/-! Planted faults: wrong calls and wrong functions, each with a proof that the statement refuses it.
AnTT's file has five more, on a worked example. -/

namespace WinCall
open WinUser (Api Arg Event Reply State)
open X86 (Profile)

/-- A function that comes back with another `rdi`. -/
theorem refuses_changed_rdi {P : Program} {A : Assumed} {p : Profile} {rely : Rely} {t : Nat}
    {made : Option Nat} {api : Api} {args : List Arg} {reply : Reply} {x y : Moment}
    (changed : y.user.gpr.get .rdi ≠ x.user.gpr.get .rdi) :
    ¬Returns P A p rely t made api args reply x y :=
  fun returns => changed (returns.registers.kept .rdi rfl)

/-- A caller whose `rsp` was no multiple of 16 at the call. -/
theorem refuses_unaligned {P : Program} {A : Assumed} {rely : Rely} {t : Nat} {api : Api}
    {args : List Arg} {x : Moment} (off : gpr x.user .rsp % 16 ≠ 8) : ¬Starts P A rely t api args x :=
  fun starts => off starts.before.aligned

/-- A thread that `WriteFile` is said to have made. -/
theorem refuses_made_thread {P : Program} {A : Assumed} {p : Profile} {rely : Rely} {t j : Nat}
    {args : List Arg} {reply : Reply} {x y : Moment} :
    ¬Returns P A p rely t (some j) .WriteFile args reply x y :=
  fun returns => nomatch returns.created j rfl

/-- The call returns, the thread starts another one, and `finish` is that of the other one. -/
def anotherCall (t : Nat) : List Event :=
  [.finish t { result := 0xFFFFFFFFFFFFFFFF, outputs := [], behind := [] }, .start t .GetLastError []]

theorem refuses_another_call {t : Nat} : ¬OfOthers t (anotherCall t) := fun others => others.1 rfl

/-- A thread that begins with this call as its parent is another thread. -/
theorem allows_child : OfOthers 0 [.begin 1 (some 0)] := ⟨by decide, trivial⟩

end WinCall
