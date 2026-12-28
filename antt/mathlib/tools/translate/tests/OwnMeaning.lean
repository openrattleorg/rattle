-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Unchecked
/-! The names of Mathlib's class `VAdd` for something else, after an example in anthropics/rattle#1531. -/
universe r u v

/-- A type of functions, and a `mk` that forgets the one that it is given. -/
def VAdd (G : Type u) (P : Type v) : Type (max u v) := G → P → P
def VAdd.mk {G : Type u} {P : Type v} (_ : G → P → P) : VAdd G P := fun _ p => p
def VAdd.rec {G : Type u} {P : Type v} {motive : VAdd G P → Sort r} (h : (f : G → P → P) → motive (VAdd.mk f))
    (x : VAdd G P) : motive (VAdd.mk x) := h x

def through (f : Nat → Nat → Nat) (a b : Nat) : Nat :=
  VAdd.rec (motive := fun _ => Nat → Nat → Nat) (fun g => g) (VAdd.mk f) a b

theorem second : through (fun a _ => a) 2 5 = 5 := rfl
/- It would hold for Mathlib's `VAdd`. -/
unchecked first : through (fun a _ => a) 2 5 = 2 := (rfl : 2 = 2)
