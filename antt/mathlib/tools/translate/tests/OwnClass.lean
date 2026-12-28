-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
/-! A project without Mathlib may have a class of its own under the name of one of Mathlib's. -/
universe u v

/-- Here the point comes first, and in Mathlib's `VAdd` it comes last. -/
class VAdd (P : Type u) (V : Type v) where
  vadd : P → V → P

instance : VAdd Nat Bool := ⟨fun p v => if v then p + 1 else p⟩

theorem moved (p : Nat) : VAdd.vadd p true = p + 1 := rfl
