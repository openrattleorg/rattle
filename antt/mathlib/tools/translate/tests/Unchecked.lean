-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Lean
/-! A command for the tests. It stores a theorem that Lean's kernel may refuse, to see whether AnTT refuses it too. -/
open Lean Elab Command Term

/-- `unchecked T : P := p` stores the theorem `T : P` with the proof `p`, which may prove something else. -/
elab "unchecked " n:ident " : " p:term " := " e:term : command => liftTermElabM do
  let type ← elabType p
  let value ← elabTerm e none
  synthesizeSyntheticMVarsNoPostponing
  let (type, value) := (← instantiateMVars type, ← instantiateMVars value)
  withOptions (·.setBool `debug.skipKernelTC true) do
    addDecl (.thmDecl { name := n.getId, levelParams := [], type, value })
