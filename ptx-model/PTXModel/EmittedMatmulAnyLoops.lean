-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedMatmulProof

@[expose] public section

namespace PTXModel.Emitted.MatmulAny

/-- The column at visit `q` of lane `lane`. -/
def column (width lane q : Nat) : Nat :=
  lane + q * width

/-- The number of in-bounds visits by a lane, including lanes with no work. -/
def visits (columns width lane : Nat) : Nat :=
  if lane < columns then (columns - 1 - lane) / width + 1 else 0

theorem visit_lt_iff (columns width lane q : Nat) (hw : 0 < width) :
    q < visits columns width lane ↔ column width lane q < columns := by
  by_cases h : lane < columns
  · rw [visits, if_pos h, Nat.lt_succ_iff, Nat.le_div_iff_mul_le hw]
    unfold column
    omega
  · simp only [visits, if_neg h, column]
    omega

theorem column_next (width lane q : Nat) :
    column width lane (q + 1) = column width lane q + width := by
  simp [column, Nat.add_mul, Nat.add_assoc]

theorem column_div {width lane q : Nat} (hl : lane < width) :
    column width lane q / width = q := by
  have hp : 0 < width := Nat.lt_of_le_of_lt (Nat.zero_le lane) hl
  rw [column, Nat.add_comm lane, Nat.mul_comm q, Nat.mul_add_div hp, Nat.div_eq_of_lt hl, Nat.add_zero]

theorem column_mod {width lane q : Nat} (hl : lane < width) :
    column width lane q % width = lane := by
  rw [column, Nat.add_comm lane, Nat.mul_comm q, Nat.mul_add_mod, Nat.mod_eq_of_lt hl]

theorem column_cover (width c : Nat) :
    column width (c % width) (c / width) = c := by
  simpa only [column, Nat.mul_comm (c / width) width] using Nat.mod_add_div c width

theorem column_owner {width lane lane' q q' : Nat} (hl : lane < width) (hl' : lane' < width)
    (h : column width lane q = column width lane' q') : lane = lane' ∧ q = q' := by
  exact ⟨by rw [← column_mod (q := q) hl, ← column_mod (q := q') hl', h],
    by rw [← column_div (q := q) hl, ← column_div (q := q') hl', h]⟩

theorem outer_progress {columns width lane q : Nat} (hw : 0 < width)
    (guard : column width lane q < columns) :
    visits columns width lane - (q + 1) < visits columns width lane - q := by
  have h := (visit_lt_iff columns width lane q hw).mpr guard
  omega

/-- From the initial visit, advancing only under the guard reaches this exact exit count. -/
theorem outer_exit {columns width lane q : Nat} (hw : 0 < width)
    (reachable : q ≤ visits columns width lane) (guard : ¬ column width lane q < columns) :
    q = visits columns width lane := by
  have h : ¬ q < visits columns width lane := fun h =>
    guard ((visit_lt_iff columns width lane q hw).mp h)
  omega

theorem column_increment_fits {columns width lane q : Nat}
    (guard : column width lane q < columns) (fits : columns - 1 + width < 2 ^ 32) :
    column width lane (q + 1) < 2 ^ 32 := by
  rw [column_next]
  omega

theorem packed_index_lt {rows columns row col : Nat} (hr : row < rows) (hc : col < columns) :
    row * columns + col < rows * columns := by
  have bound := Nat.mul_le_mul_right columns (Nat.succ_le_of_lt hr)
  rw [Nat.succ_mul] at bound
  exact Nat.lt_of_lt_of_le (Nat.add_lt_add_left hc _) bound

/-- The products from the first to number `k`, added left to right. -/
def foldFromFirst (product : Nat → Float32) : Nat → Float32
  | 0 => product 0
  | k + 1 => foldFromFirst product k + product (k + 1)

/-- The empty result is positive zero. Each nonempty fold starts with the first rounded product. -/
def foldProducts (product : Nat → Float32) : Nat → Float32
  | 0 => Float32.ofBits 0
  | k + 1 => foldFromFirst product k

theorem fold_empty (product : Nat → Float32) :
    foldProducts product 0 = Float32.ofBits 0 := rfl

theorem fold_first (product : Nat → Float32) :
    foldProducts product 1 = product 0 := rfl

theorem fold_next (product : Nat → Float32) {k : Nat} (hk : 0 < k) :
    foldProducts product (k + 1) = foldProducts product k + product k := by
  cases k with
  | zero => omega
  | succ k => rfl

/-- At the inner guard the accumulator contains exactly the products before `k`. -/
def InnerHead (product : Nat → Float32) (inner k : Nat) (sum : Float32) : Prop :=
  0 < k ∧ k ≤ inner ∧ sum = foldProducts product k

theorem inner_seed (product : Nat → Float32) {inner : Nat} (h : 0 < inner) :
    InnerHead product inner 1 (product 0) :=
  ⟨Nat.zero_lt_succ _, h, (fold_first product).symm⟩

theorem inner_advance {product : Nat → Float32} {inner k : Nat} {sum : Float32}
    (h : InnerHead product inner k sum) (guard : k < inner) :
    InnerHead product inner (k + 1) (sum + product k) ∧ inner - (k + 1) < inner - k := by
  refine ⟨⟨by omega, by omega, ?_⟩, by omega⟩
  rw [h.2.2, fold_next product h.1]

theorem inner_exit {product : Nat → Float32} {inner k : Nat} {sum : Float32}
    (h : InnerHead product inner k sum) (guard : ¬ k < inner) :
    k = inner ∧ sum = foldProducts product inner := by
  have hk := h.2.1
  have eq : k = inner := by omega
  exact ⟨eq, by rw [← eq]; exact h.2.2⟩

end PTXModel.Emitted.MatmulAny
