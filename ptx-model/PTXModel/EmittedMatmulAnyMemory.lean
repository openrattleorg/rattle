-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedMatmulAnyLoops
public import PTXModel.EmittedAccessTrace

@[expose] public section

namespace PTXModel.Emitted.MatmulAny

open Matmul (cell cell_aligned)

structure Launch extends Matmul.Launch where
  inner : BitVec 32

def Launch.InGrid (l : Launch) (p : Point) : Prop :=
  l.toLaunch.InGrid p.1 p.2

instance (l : Launch) (p : Point) : Decidable (l.InGrid p) :=
  inferInstanceAs (Decidable (l.toLaunch.InGrid p.1 p.2))

def Launch.env (l : Launch) (p : Point) : Env :=
  { l.toLaunch.env p.1 p.2 with
    param32 := fun k => if k = 3 then l.rows else if k = 4 then l.inner else l.columns }

abbrev Output (l : Launch) (row col : Nat) : Prop :=
  Matmul.active l.toLaunch row col

abbrev outCell (l : Launch) (row col : Nat) : BitVec 64 :=
  Matmul.outCell l.toLaunch row col

def leftCell (l : Launch) (row k : Nat) : BitVec 64 :=
  cell l.a (row * l.inner.toNat + k)

def rightCell (l : Launch) (col k : Nat) : BitVec 64 :=
  cell l.b (k * l.columns.toNat + col)

def result (l : Launch) (m : Global) (row col : Nat) : Float32 :=
  foldProducts (fun k => m (leftCell l row k) * m (rightCell l col k)) l.inner.toNat

def Input (l : Launch) (x : BitVec 64) : Prop :=
  (∃ i, i < l.rows.toNat * l.inner.toNat ∧ x = cell l.a i) ∨
    (∃ i, i < l.inner.toNat * l.columns.toNat ∧ x = cell l.b i)

theorem left_input {l : Launch} {row k : Nat}
    (hr : row < l.rows.toNat) (hk : k < l.inner.toNat) : Input l (leftCell l row k) :=
  Or.inl ⟨_, packed_index_lt hr hk, rfl⟩

theorem right_input {l : Launch} {col k : Nat}
    (hc : col < l.columns.toNat) (hk : k < l.inner.toNat) : Input l (rightCell l col k) :=
  Or.inr ⟨_, packed_index_lt hk hc, rfl⟩

theorem no_empty_inputs {l : Launch} (h : l.inner.toNat = 0) (x : BitVec 64) : ¬ Input l x := by
  simp [Input, h]

def visitCount (l : Launch) (p : Point) : Nat :=
  if p.1 < l.rows.toNat then visits l.columns.toNat l.threads p.2 else 0

def visitColumn (l : Launch) (p : Point) (q : Nat) : Nat :=
  column l.threads p.2 q

theorem visit_output_iff {l : Launch} {p : Point} {q : Nat} (hp : 0 < l.threads) :
    q < visitCount l p ↔ Output l p.1 (visitColumn l p q) := by
  change q < (if p.1 < l.rows.toNat then visits l.columns.toNat l.threads p.2 else 0) ↔
    p.1 < l.rows.toNat ∧ visitColumn l p q < l.columns.toNat
  by_cases h : p.1 < l.rows.toNat
  · simp only [h, if_true, true_and, visitColumn]
    exact visit_lt_iff _ _ _ _ hp
  · simp [h]

/-- Memory and launch requirements from the source contract, expressed in the model's units. -/
structure Fits (l : Launch) (valid : BitVec 64 → Bool) : Prop where
  coverRows : l.rows.toNat ≤ l.blocks
  blocks32 : l.blocks ≤ 2 ^ 32
  positiveWidth : 0 < l.threads
  width32 : l.threads < 2 ^ 32
  leftCount : l.rows.toNat * l.inner.toNat < 2 ^ 32
  rightCount : l.inner.toNat * l.columns.toNat < 2 ^ 32
  outCount : l.rows.toNat * l.columns.toNat < 2 ^ 32
  columnIncrement : 0 < l.columns.toNat → l.columns.toNat - 1 + l.threads < 2 ^ 32
  leftFit : l.a.toNat + 4 * (l.rows.toNat * l.inner.toNat) ≤ 2 ^ 64
  rightFit : l.b.toNat + 4 * (l.inner.toNat * l.columns.toNat) ≤ 2 ^ 64
  outFit : l.out.toNat + 4 * (l.rows.toNat * l.columns.toNat) ≤ 2 ^ 64
  leftAligned : 0 < l.rows.toNat * l.inner.toNat → l.a.toNat % 4 = 0
  rightAligned : 0 < l.inner.toNat * l.columns.toNat → l.b.toNat % 4 = 0
  outAligned : 0 < l.rows.toNat * l.columns.toNat → l.out.toNat % 4 = 0
  inputValid : ∀ x, Input l x → valid x = true
  outValid : ∀ row col, Output l row col → valid (outCell l row col) = true
  apart : ∀ row col x, Output l row col → Input l x → outCell l row col ≠ x

variable {l : Launch} {valid : BitVec 64 → Bool}

theorem Fits.input_aligned (fits : Fits l valid) {x : BitVec 64}
    (hx : Input l x) : isAligned x = true := by
  rcases hx with ⟨i, hi, rfl⟩ | ⟨i, hi, rfl⟩
  · exact cell_aligned _ _ _ fits.leftFit hi (fits.leftAligned (by omega))
  · exact cell_aligned _ _ _ fits.rightFit hi (fits.rightAligned (by omega))

theorem Fits.output_aligned (fits : Fits l valid) {row col : Nat}
    (h : Output l row col) : isAligned (outCell l row col) = true := by
  have hi := Matmul.outIndex_lt l.toLaunch h
  exact cell_aligned _ _ _ fits.outFit hi (fits.outAligned (Nat.lt_of_le_of_lt (Nat.zero_le _) hi))

def owner (l : Launch) (row col : Nat) : Point :=
  (row, col % l.threads)

theorem Fits.owner_in_grid (fits : Fits l valid) {row col : Nat} (h : Output l row col) :
    l.InGrid (owner l row col) :=
  ⟨Nat.lt_of_lt_of_le h.1 fits.coverRows, Nat.mod_lt _ fits.positiveWidth⟩

theorem Fits.owner_visit (fits : Fits l valid) {row col : Nat} (h : Output l row col) :
    col / l.threads < visitCount l (owner l row col) := by
  apply (visit_output_iff fits.positiveWidth).mpr
  change Output l row (column l.threads (col % l.threads) (col / l.threads))
  rw [column_cover]
  exact h

theorem owner_of_visit {p : Point} {q : Nat} (grid : l.InGrid p) :
    owner l p.1 (visitColumn l p q) = p := by
  exact Prod.ext (show p.1 = p.1 from rfl) (column_mod grid.2)

theorem quotient_of_visit {p : Point} {q : Nat} (grid : l.InGrid p) :
    visitColumn l p q / l.threads = q :=
  column_div grid.2

def AccessIn (l : Launch) (e : GlobalAccess) : Prop :=
  if e.write then
    l.InGrid e.thread ∧ ∃ q, Output l e.thread.1 (visitColumn l e.thread q) ∧
      e.address = outCell l e.thread.1 (visitColumn l e.thread q)
  else Input l e.address

private theorem access_aligned (fits : Fits l valid) {e : GlobalAccess}
    (inside : AccessIn l e) : isAligned e.address = true := by
  cases h : e.write
  · exact fits.input_aligned (by simpa [AccessIn, h] using inside)
  · obtain ⟨_, q, hq, eq⟩ := show l.InGrid e.thread ∧
        ∃ q, Output l e.thread.1 (visitColumn l e.thread q) ∧
          e.address = outCell l e.thread.1 (visitColumn l e.thread q) by
        simpa [AccessIn, h] using inside
    rw [eq]
    exact fits.output_aligned hq

private theorem write_address_ne (fits : Fits l valid) {x y : GlobalAccess}
    (hx : AccessIn l x) (hy : AccessIn l y) (different : x.thread ≠ y.thread)
    (writes : x.write = true) : x.address ≠ y.address := by
  unfold AccessIn at hx hy
  rw [if_pos writes] at hx
  obtain ⟨xgrid, q, qout, xaddr⟩ := hx
  rw [xaddr]
  cases h : y.write
  · exact fits.apart _ _ _ qout (by simpa [h] using hy)
  · simp only [h, if_true] at hy
    obtain ⟨ygrid, r, rout, yaddr⟩ := hy
    rw [yaddr]
    intro same
    obtain ⟨row, col⟩ := Matmul.outCell_inj l.toLaunch qout rout fits.outFit same
    apply different
    calc
      x.thread = owner l x.thread.1 (visitColumn l x.thread q) := (owner_of_visit xgrid).symm
      _ = owner l y.thread.1 (visitColumn l y.thread r) := by rw [row, col]
      _ = y.thread := owner_of_visit ygrid

/-- A trace whose stores belong to their lanes and whose loads come from the inputs is race-free. -/
theorem no_conflicts (fits : Fits l valid) (events : List GlobalAccess)
    (within : ∀ e ∈ events, AccessIn l e) : NoConflicts events := by
  intro x hx y hy ⟨different, overlap, writes⟩
  have xin := within x hx
  have yin := within y hy
  have eq := GlobalAccess.address_eq_of_overlap x y (access_aligned fits xin) (access_aligned fits yin) overlap
  rcases writes with wx | wy
  · exact write_address_ne fits xin yin different wx eq
  · exact write_address_ne fits yin xin (Ne.symm different) wy eq.symm

end PTXModel.Emitted.MatmulAny
