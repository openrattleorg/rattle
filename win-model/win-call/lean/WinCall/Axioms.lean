-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Lean
import WinCall.Faults

/-! The build fails if a theorem here rests on more than Lean's own three axioms, so not on `sorry`
or `native_decide`. -/

open Lean Elab Command in
elab "#only_core_axioms " names:ident+ : command => do
  for name in names do
    let name ← liftCoreM (realizeGlobalConstNoOverloadWithInfo name)
    for used in ← liftCoreM (collectAxioms name) do
      unless [``propext, ``Classical.choice, ``Quot.sound].contains used do
        throwError "{name} uses the axiom {used}"

#only_core_axioms WinCall.word_kept WinCall.rbx_kept WinCall.fifth_argument
  WinCall.refuses_changed_rdi WinCall.refuses_unaligned WinCall.refuses_made_thread
  WinCall.refuses_another_call WinCall.allows_child
