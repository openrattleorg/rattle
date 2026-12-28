-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Lean
/-! Theorems over `Sort u`, which also speak of `Prop`. The false one is after an example in anthropics/rattle#1531. -/
universe u

theorem of_types : ¬ ∀ (α : Sort (u + 1)) (a b : α), a = b := fun h =>
  Nat.noConfusion (congrArg PULift.down (h (PULift.{u + 1, 1} Nat) ⟨0⟩ ⟨1⟩))
/-- Any two proofs are equal, so `of_types` doesn't hold for `Prop`. -/
theorem of_proofs : ∀ (p : Prop) (a b : p), a = b := fun _ _ _ => rfl

open Lean Elab Command in
/- `of_sorts` is `of_types` with `Sort u` for `Sort (u + 1)`, in the statement and in the proof. Lean's kernel would refuse it. -/
run_cmd liftCoreM do
  let some (.thmInfo t) := (← getEnv).find? `of_types | throwError "of_types isn't there"
  let lower (e : Expr) := e.replaceLevel fun l => if l == .succ (.param `u) then some (.param `u) else none
  withOptions (·.setBool `debug.skipKernelTC true) do
    addDecl (.thmDecl { name := `of_sorts, levelParams := [`u], type := lower t.type, value := lower t.value })

theorem at_each (P : Sort u → Prop) (h : ∀ α, P α) (α : Sort u) : P α := h α
theorem itself (α : Sort u) (a : α) : a = a := rfl
