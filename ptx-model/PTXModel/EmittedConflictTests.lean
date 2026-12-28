-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

import PTXModel.EmittedAccessTrace

namespace PTXModel.Emitted

private def read0 : GlobalAccess := ⟨(0, 0), 0, false⟩
private def write0 : GlobalAccess := ⟨(0, 1), 0, true⟩

-- This declaration fails if the conflict rule is replaced by False.
example : read0.conflicts write0 := by
  refine ⟨by decide, ⟨0, ?_, ?_⟩, Or.inr rfl⟩ <;> unfold GlobalAccess.touches <;> decide

-- The predicate uses bytes. These hypothetical accesses overlap even at unequal addresses.
example : read0.conflicts { write0 with address := 3 } := by
  refine ⟨by decide, ⟨3, ?_, ?_⟩, Or.inr rfl⟩ <;> unfold GlobalAccess.touches <;> decide

example : ¬ read0.conflicts { write0 with address := 4 } := by
  intro ⟨_, ⟨byte, hread, hwrite⟩, _⟩
  simp [GlobalAccess.touches, read0] at hread hwrite
  omega

example : ¬ read0.conflicts { write0 with thread := (0, 0) } := by
  intro ⟨different, _, _⟩
  exact different rfl

example : ¬ read0.conflicts { write0 with write := false } := by
  intro ⟨_, _, writes⟩
  simp [read0] at writes

end PTXModel.Emitted
