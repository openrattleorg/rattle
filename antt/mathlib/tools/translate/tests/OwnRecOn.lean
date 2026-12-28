-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Lean
/-! A theorem under the name of a function that Lean makes for each type, after an example in anthropics/rattle#1531. -/
open Lean Elab Command

/- Declared by hand, `Whole` gets no `recOn` from Lean. -/
run_cmd liftCoreM do
  let l := Level.succ (.param `u)
  let unit := mkConst ``PUnit.unit [l]
  let field := mkApp3 (mkConst ``Eq [l]) (mkConst ``PUnit [l]) unit unit
  addDecl (.inductDecl [`u] 0 [{
    name := `Whole, type := .sort 0
    ctors := [{ name := `Whole.mk, type := .forallE `h field (mkConst `Whole [.param `u]) .default }] }] false)

/-- Lean's own would have a level more than `Whole`. -/
theorem Whole.recOn {motive : Whole.{0} → Prop} (t : Whole.{0}) (h : ∀ x, motive (Whole.mk x)) : motive t := h rfl
theorem used (s : Whole.{0}) : True := Whole.recOn (motive := fun _ => True) s fun _ => trivial
