-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedMatmulRaceProof
meta import PTXModel.EmittedMatmulRaceProof

@[expose] public section

namespace PTXModel.Emitted.Scheduler

/-- Repeat one round of a test schedule. -/
def rounds (round : List Point) : Nat → List Point
  | 0 => []
  | n + 1 => round ++ rounds round n

/-- A point visited once per round gets one turn for each repetition. -/
theorem rounds_count (round : List Point) (p : Point) (one : round.count p = 1) (n : Nat) :
    (rounds round n).count p = n := by
  induction n with
  | zero => rfl
  | succ n ih => simp [rounds, List.count_append, one, ih, Nat.add_comm]

end PTXModel.Emitted.Scheduler

namespace PTXModel.Emitted.Matmul

/-- The listing with the declarations of its two input matrices in the other order. -/
private def swapped : String :=
  ((((include_str "../emitted/matmul.ptx").replace ".param .u64 matmul_param_0," ".param .u64 first,").replace
    ".param .u64 matmul_param_1," ".param .u64 matmul_param_0,").replace ".param .u64 first," ".param .u64 matmul_param_1,")

-- The instructions stay the same, so only the declared names tell the two apart.
#guard read swapped "matmul" = some code
#guard parameterTypes swapped "matmul" =
  [".param .u64 matmul_param_1,", ".param .u64 matmul_param_0,", "u64", "u32", "u32"]

open Elementwise (Config)

/-- Both shapes have a padded grid, so every run takes both early exits as well as the store path. -/
def small (rows columns : BitVec 32) : Launch :=
  { a := 0, b := 0x100, out := 0x200, rows, columns, blocks := 5, threads := 5 }

def smallValid (l : Launch) (x : BitVec 64) : Bool :=
  decide (x.toNat < 4 * (3 * l.rows.toNat) ∨
    (0x100 ≤ x.toNat ∧ x.toNat < 0x100 + 4 * (3 * l.columns.toNat)) ∨
    (0x200 ≤ x.toNat ∧ x.toNat < 0x200 + 4 * (l.rows.toNat * l.columns.toNat)))

def smallMemory : Global := fun x =>
  if x.toNat < 0x100 then
    (([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] : List Float32)[x.toNat / 4]?).getD (-1)
  else if x.toNat < 0x200 then
    (([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] : List Float32)[(x.toNat - 0x100) / 4]?).getD (-1)
  else -1

def round : List Point :=
  [(0, 0), (0, 1), (0, 2), (0, 3), (0, 4),
   (1, 0), (1, 1), (1, 2), (1, 3), (1, 4),
   (2, 0), (2, 1), (2, 2), (2, 3), (2, 4),
   (3, 0), (3, 1), (3, 2), (3, 3), (3, 4),
   (4, 0), (4, 1), (4, 2), (4, 3), (4, 4)]

abbrev rounds : Nat → List Point :=
  Scheduler.rounds round

private theorem round_count (g t : Nat) (hg : g < 5) (ht : t < 5) : round.count (g, t) = 1 := by
  obtain rfl | rfl | rfl | rfl | rfl : g = 0 ∨ g = 1 ∨ g = 2 ∨ g = 3 ∨ g = 4 := by omega
  all_goals
    obtain rfl | rfl | rfl | rfl | rfl : t = 0 ∨ t = 1 ∨ t = 2 ∨ t = 3 ∨ t = 4 := by omega
  all_goals decide

private theorem small_fits (r c : BitVec 32) (hr : r.toNat ≤ 4) (hc : c.toNat ≤ 4) :
    Fits (small r c) (smallValid (small r c)) := by
  let l := small r c
  have n : r.toNat * c.toNat ≤ 16 := Nat.mul_le_mul hr hc
  have leftFit : l.a.toNat + 4 * (3 * l.rows.toNat) ≤ 2 ^ 64 := by
    change 0 + 4 * (3 * r.toNat) ≤ 2 ^ 64
    omega
  have rightFit : l.b.toNat + 4 * (3 * l.columns.toNat) ≤ 2 ^ 64 := by
    change 0x100 + 4 * (3 * c.toNat) ≤ 2 ^ 64
    omega
  have outFit : l.out.toNat + 4 * (l.rows.toNat * l.columns.toNat) ≤ 2 ^ 64 := by
    change 0x200 + 4 * (r.toNat * c.toNat) ≤ 2 ^ 64
    omega
  have grid32 : (5 : Nat) ≤ 2 ^ 32 := by decide
  have leftAligned : l.a.toNat % 4 = 0 := by change (0 : BitVec 64).toNat % 4 = 0; decide
  have rightAligned : l.b.toNat % 4 = 0 := by change (0x100 : BitVec 64).toNat % 4 = 0; decide
  have outAligned : l.out.toNat % 4 = 0 := by change (0x200 : BitVec 64).toNat % 4 = 0; decide
  refine ⟨grid32, grid32, ?_, ?_, leftFit, rightFit, outFit, ?_, leftAligned, rightAligned, outAligned, ?_, ?_⟩
  · change 0 < r.toNat → 3 * c.toNat ≤ 2 ^ 32
    intro _
    omega
  · change r.toNat * c.toNat ≤ 2 ^ 32
    omega
  · intro g t x on hx
    have index := outIndex_lt l on
    change g * c.toNat + t < r.toNat * c.toNat at index
    have outAddr : (outCell l g t).toNat = 0x200 + 4 * (g * c.toNat + t) :=
      cell_toNat _ _ _ outFit (outIndex_lt l on)
    rcases hx with ⟨i, hi, rfl⟩ | ⟨i, hi, rfl⟩
    · intro eq
      have he := congrArg BitVec.toNat eq
      rw [outAddr, cell_toNat _ _ _ leftFit hi] at he
      change 0x200 + 4 * (g * c.toNat + t) = 0 + 4 * i at he
      change i < 3 * r.toNat at hi
      omega
    · intro eq
      have he := congrArg BitVec.toNat eq
      rw [outAddr, cell_toNat _ _ _ rightFit hi] at he
      change 0x200 + 4 * (g * c.toNat + t) = 0x100 + 4 * i at he
      change i < 3 * c.toNat at hi
      omega
  · intro x hx
    rcases hx with ⟨i, hi, rfl⟩ | ⟨i, hi, rfl⟩
    · have addr : (cell (small r c).a i).toNat = 0 + 4 * i := cell_toNat _ _ _ leftFit hi
      simp only [smallValid, decide_eq_true_eq]
      exact Or.inl (by rw [addr]; change 0 + 4 * i < 4 * (3 * r.toNat); change i < 3 * r.toNat at hi; omega)
    · have addr : (cell (small r c).b i).toNat = 0x100 + 4 * i := cell_toNat _ _ _ rightFit hi
      simp only [smallValid, decide_eq_true_eq]
      refine Or.inr (Or.inl ?_)
      rw [addr]
      change 0x100 ≤ 0x100 + 4 * i ∧ 0x100 + 4 * i < 0x100 + 4 * (3 * c.toNat)
      change i < 3 * c.toNat at hi
      omega
  · intro g t on
    have hi := outIndex_lt l on
    have addr : (outCell (small r c) g t).toNat = 0x200 + 4 * (g * c.toNat + t) := cell_toNat _ _ _ outFit hi
    simp only [smallValid, decide_eq_true_eq]
    refine Or.inr (Or.inr ?_)
    change _ ≤ (outCell (small r c) g t).toNat ∧ (outCell (small r c) g t).toNat < _
    rw [addr]
    change 0x200 ≤ 0x200 + 4 * (g * c.toNat + t) ∧
      0x200 + 4 * (g * c.toNat + t) < 0x200 + 4 * (r.toNat * c.toNat)
    change g * c.toNat + t < r.toNat * c.toNat at hi
    omega

private theorem small_runs (r c : BitVec 32) (hr : r.toNat ≤ 4) (hc : c.toNat ≤ 4) :
    ∃ final, run (small r c) (smallValid (small r c)) (rounds 50) (Config.start smallMemory) = some final ∧
      (∀ g t, g < 5 → t < 5 → (final.threads g t).done = true) ∧
      (∀ g t, g < r.toNat → t < c.toNat → final.mem (outCell (small r c) g t) = result (small r c) smallMemory g t) := by
  let l := small r c
  let fits := small_fits r c hr hc
  have coverRows : l.rows.toNat ≤ l.blocks := by change r.toNat ≤ 5; omega
  have coverColumns : l.columns.toNat ≤ l.threads := by change c.toNat ≤ 5; omega
  obtain ⟨final, runEq, done, computed, _, _⟩ := matmul l smallMemory (smallValid l)
    fits.blocks32 fits.threads32 coverRows coverColumns fits.rightIndex fits.outIndex fits.leftFit fits.rightFit
    fits.outFit fits.apart fits.leftAligned fits.rightAligned fits.outAligned fits.inputValid fits.outValid
    (rounds 50) (fun g t hg ht => by
      simpa only [rounds, Scheduler.rounds_count round (g, t) (round_count g t hg ht)] using length_le l g t)
  exact ⟨final, runEq, done, fun g t hg ht => computed g t ⟨hg, ht⟩⟩

-- Instantiate the full theorem for both rectangular shapes.
example : ∃ final, run (small 2 4) (smallValid (small 2 4)) (rounds 50) (Config.start smallMemory) = some final ∧
    (∀ g t, g < 5 → t < 5 → (final.threads g t).done = true) ∧
    (∀ g t, g < 2 → t < 4 → final.mem (outCell (small 2 4) g t) = result (small 2 4) smallMemory g t) :=
  small_runs 2 4 (by decide) (by decide)

example : ∃ final, run (small 4 2) (smallValid (small 4 2)) (rounds 50) (Config.start smallMemory) = some final ∧
    (∀ g t, g < 5 → t < 5 → (final.threads g t).done = true) ∧
    (∀ g t, g < 4 → t < 2 → final.mem (outCell (small 4 2) g t) = result (small 4 2) smallMemory g t) :=
  small_runs 4 2 (by decide) (by decide)

private def observeSmall (l : Launch) : Option (List UInt32 × Bool) :=
  (run l (smallValid l) (rounds 50) (Config.start smallMemory)).map fun final =>
    ((List.range 9).map fun i => (final.mem (cell l.out i)).toBits,
      round.all fun p => (final.threads p.1 p.2).done)

#guard observeSmall (small 2 4) = some (([38, 44, 50, 56, 83, 98, 113, 128, -1] : List Float32).map Float32.toBits, true)
#guard observeSmall (small 4 2) = some (([22, 28, 49, 64, 76, 100, 103, 136, -1] : List Float32).map Float32.toBits, true)

end PTXModel.Emitted.Matmul
