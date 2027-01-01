-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedMatmulAnyThread
public import PTXModel.EmittedMatmulTests
meta import PTXModel.EmittedMatmulAnyThread
meta import PTXModel.EmittedMatmulTests

@[expose] public section

namespace PTXModel.Emitted.MatmulAny

open Elementwise (Config)
open Matmul (cell cell_toNat smallMemory)

/-- Three blocks of two threads. A thread takes every second column, and a block without a row leaves early. -/
def small (rows inner columns : BitVec 32) : Launch :=
  { a := 0, b := 0x100, out := 0x200, rows, columns, blocks := 3, threads := 2, inner }

def smallValid (x : BitVec 64) : Bool :=
  decide (x.toNat < 0x240)

def round : List Point :=
  [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0), (2, 1)]

abbrev rounds : Nat → List Point :=
  Scheduler.rounds round

private theorem round_count (g t : Nat) (hg : g < 3) (ht : t < 2) : round.count (g, t) = 1 := by
  obtain rfl | rfl | rfl : g = 0 ∨ g = 1 ∨ g = 2 := by omega
  all_goals
    obtain rfl | rfl : t = 0 ∨ t = 1 := by omega
  all_goals decide

private theorem small_fits (r n c : BitVec 32) (hr : r.toNat ≤ 3) (hn : n.toNat ≤ 4) (hc : c.toNat ≤ 4) :
    Fits (small r n c) smallValid := by
  have rn : r.toNat * n.toNat ≤ 12 := Nat.mul_le_mul hr hn
  have nc : n.toNat * c.toNat ≤ 16 := Nat.mul_le_mul hn hc
  have rc : r.toNat * c.toNat ≤ 12 := Nat.mul_le_mul hr hc
  have left {i : Nat} (hi : i < r.toNat * n.toNat) : (cell (0 : BitVec 64) i).toNat = 4 * i := by
    simpa using cell_toNat (0 : BitVec 64) i _ (by simp; omega) hi
  have right {i : Nat} (hi : i < n.toNat * c.toNat) : (cell (0x100 : BitVec 64) i).toNat = 0x100 + 4 * i := by
    simpa using cell_toNat (0x100 : BitVec 64) i _ (by simp; omega) hi
  have out {i : Nat} (hi : i < r.toNat * c.toNat) : (cell (0x200 : BitVec 64) i).toNat = 0x200 + 4 * i := by
    simpa using cell_toNat (0x200 : BitVec 64) i _ (by simp; omega) hi
  have input {x : BitVec 64} (hx : Input (small r n c) x) : x.toNat < 0x140 := by
    rcases hx with ⟨i, hi, rfl⟩ | ⟨i, hi, rfl⟩
    · have := left hi
      change i < r.toNat * n.toNat at hi
      change (cell (0 : BitVec 64) i).toNat < 0x140
      omega
    · have := right hi
      change i < n.toNat * c.toNat at hi
      change (cell (0x100 : BitVec 64) i).toNat < 0x140
      omega
  have output {row col : Nat} (h : Output (small r n c) row col) :
      0x200 ≤ (outCell (small r n c) row col).toNat ∧ (outCell (small r n c) row col).toNat < 0x240 := by
    have hi : row * c.toNat + col < r.toNat * c.toNat := packed_index_lt h.1 h.2
    have := out hi
    change 0x200 ≤ (cell (0x200 : BitVec 64) (row * c.toNat + col)).toNat ∧
      (cell (0x200 : BitVec 64) (row * c.toNat + col)).toNat < 0x240
    omega
  constructor
  case coverRows => exact hr
  case blocks32 => change (3 : Nat) ≤ 2 ^ 32; decide
  case positiveWidth => change (0 : Nat) < 2; decide
  case width32 => change (2 : Nat) < 2 ^ 32; decide
  case leftCount => change r.toNat * n.toNat < 2 ^ 32; omega
  case rightCount => change n.toNat * c.toNat < 2 ^ 32; omega
  case outCount => change r.toNat * c.toNat < 2 ^ 32; omega
  case columnIncrement => change 0 < c.toNat → c.toNat - 1 + 2 < 2 ^ 32; omega
  case leftFit => change 0 + 4 * (r.toNat * n.toNat) ≤ 2 ^ 64; omega
  case rightFit => change 0x100 + 4 * (n.toNat * c.toNat) ≤ 2 ^ 64; omega
  case outFit => change 0x200 + 4 * (r.toNat * c.toNat) ≤ 2 ^ 64; omega
  case leftAligned => exact fun _ => rfl
  case rightAligned => intro _; change (0x100 : BitVec 64).toNat % 4 = 0; decide
  case outAligned => intro _; change (0x200 : BitVec 64).toNat % 4 = 0; decide
  case inputValid =>
    intro x hx
    have := input hx
    simp only [smallValid, decide_eq_true_eq]
    omega
  case outValid =>
    intro row col h
    simpa only [smallValid, decide_eq_true_eq] using (output h).2
  case apart =>
    intro row col x h hx same
    have := input hx
    have := (output h).1
    rw [same] at this
    omega

/-- The theorem's conditions hold for these launches, so it gives their results. -/
private theorem small_runs (r n c : BitVec 32) (hr : r.toNat ≤ 3) (hn : n.toNat ≤ 4) (hc : c.toNat ≤ 4)
    (enough : ∀ g, g < 3 → ∀ t, t < 2 → turns (small r n c) (g, t) ≤ 150) :
    ∃ final events, runWithAccess (step (small r n c) code smallValid) (observe (small r n c) code) (rounds 150)
        (Config.start smallMemory) = some (final, events) ∧ NoConflicts events ∧
      ∀ row col, row < r.toNat → col < c.toNat →
        final.mem (outCell (small r n c) row col) = result (small r n c) smallMemory row col := by
  obtain ⟨final, events, run, free, _, _, finish⟩ :=
    matmul_any (small r n c) smallMemory smallValid (small_fits r n c hr hn hc) (rounds 150)
  refine ⟨final, events, run, free, fun row col h h' => (finish ?_).2 row col ⟨h, h'⟩⟩
  intro p grid
  have one : round.count p = 1 := round_count p.1 p.2 grid.1 grid.2
  simpa only [rounds, Scheduler.rounds_count round p one] using enough p.1 grid.1 p.2 grid.2

example := small_runs 2 3 4 (by decide) (by decide) (by decide) (by decide)
example := small_runs 3 2 3 (by decide) (by decide) (by decide) (by decide)
example := small_runs 2 0 3 (by decide) (by decide) (by decide) (by decide)

private def observeSmall (l : Launch) : Option (List UInt32 × Bool) :=
  (runWithAccess (step l code smallValid) (observe l code) (rounds 150) (Config.start smallMemory)).map
    fun (final, _) => ((List.range 10).map fun i => (final.mem (cell l.out i)).toBits,
      round.all fun p => (final.threads p.1 p.2).done)

private def bits (values : List Float32) : List UInt32 := values.map Float32.toBits

#guard observeSmall (small 2 3 4) = some (bits [38, 44, 50, 56, 83, 98, 113, 128, -1, -1], true)
#guard observeSmall (small 3 2 3) = some (bits [9, 12, 15, 19, 26, 33, 29, 40, 51, -1], true)
#guard observeSmall (small 2 0 3) = some (bits [0, 0, 0, 0, 0, 0, -1, -1, -1, -1], true)

#print axioms matmul_any

end PTXModel.Emitted.MatmulAny
