-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Lean
import WinLoad.Tests

/-! The build fails if a theorem here rests on more than Lean's own three axioms, so not on `sorry`
or `native_decide`. -/

open Lean Elab Command in
elab "#only_core_axioms " names:ident+ : command => do
  for name in names do
    let name ← liftCoreM (realizeGlobalConstNoOverloadWithInfo name)
    for used in ← liftCoreM (collectAxioms name) do
      unless [``propext, ``Classical.choice, ``Quot.sound].contains used do
        throwError "{name} uses the axiom {used}"

#only_core_axioms WinLoad.parse_checked WinLoad.example_documented WinLoad.example_assumed
  WinLoad.example_headers WinLoad.example_below WinLoad.byte_at_start
  WinLoad.Tests.sample_is_accepted WinLoad.Tests.sample_documented
  WinLoad.Tests.sample_assumed WinLoad.Tests.headers_are_not_claimed
  WinLoad.Tests.no_use_is_not_claimed WinLoad.Tests.use_is_not_claimed
  WinLoad.Tests.faults_are_refused
