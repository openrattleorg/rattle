-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedMatmul
public import PTXModel.Elementwise

@[expose] public section

namespace PTXModel.Emitted.Matmul

/-- The parameters and the extent of the one-dimensional launch. -/
structure Launch where
  a : BitVec 64
  b : BitVec 64
  out : BitVec 64
  rows : BitVec 32
  columns : BitVec 32
  blocks : Nat
  threads : Nat

def Launch.InGrid (l : Launch) (g t : Nat) : Prop :=
  g < l.blocks ∧ t < l.threads

instance (l : Launch) (g t : Nat) : Decidable (l.InGrid g t) :=
  inferInstanceAs (Decidable (_ ∧ _))

def Launch.env (l : Launch) (g t : Nat) : Env :=
  { param64 := fun k => if k = 0 then l.a else if k = 1 then l.b else l.out,
    param32 := fun k => if k = 3 then l.rows else l.columns,
    ctaid := BitVec.ofNat 32 g, ntid := BitVec.ofNat 32 l.threads, tid := BitVec.ofNat 32 t }

def active (l : Launch) (g t : Nat) : Prop :=
  g < l.rows.toNat ∧ t < l.columns.toNat

def cell (base : BitVec 64) (i : Nat) : BitVec 64 :=
  base + BitVec.ofNat 64 (4 * i)

def leftCell (l : Launch) (g j : Nat) : BitVec 64 :=
  cell l.a (3 * g + j)

def rightCell (l : Launch) (t j : Nat) : BitVec 64 :=
  cell l.b (j * l.columns.toNat + t)

def outCell (l : Launch) (g t : Nat) : BitVec 64 :=
  cell l.out (g * l.columns.toNat + t)

def result (l : Launch) (m : Global) (g t : Nat) : Float32 :=
  (m (leftCell l g 0) * m (rightCell l t 0) + m (leftCell l g 1) * m (rightCell l t 1)) +
    m (leftCell l g 2) * m (rightCell l t 2)

/-- The six cells this thread may load. -/
def Reads (l : Launch) (g t : Nat) (x : BitVec 64) : Prop :=
  x = leftCell l g 0 ∨ x = rightCell l t 0 ∨ x = leftCell l g 1 ∨
    x = rightCell l t 1 ∨ x = leftCell l g 2 ∨ x = rightCell l t 2

def action (l : Launch) (g t : Nat) (s : Thread) : Option Act :=
  code[s.pc]? >>= exec 0 (l.env g t) s

def soloStep (l : Launch) (m : Global) (g t : Nat) (s : Thread) : Option Thread :=
  if s.done then some s else
  match action l g t s with
  | some (.next s') => some s'
  | some (.load x k) => some (k (m x))
  | some (.store _ _ s') => some s'
  | none => none

def solo (l : Launch) (m : Global) (g t : Nat) : Nat → Option Thread
  | 0 => some Thread.start
  | k + 1 => solo l m g t k >>= soloStep l m g t

/-- A rejected row returns after ten instructions, a rejected column after twelve. -/
def length (l : Launch) (g t : Nat) : Nat :=
  if g < l.rows.toNat then
    if t < l.columns.toNat then 50 else 12
  else 10

theorem length_le (l : Launch) (g t : Nat) : length l g t ≤ 50 := by
  unfold length
  split <;> (first | decide | split <;> decide)

def Fine (l : Launch) (m : Global) (g t k : Nat) (s : Thread) : Prop :=
  s.done = true ∨
  match action l g t s with
  | some (.next _) => ¬ (active l g t ∧ k = 48)
  | some (.load x _) => active l g t ∧ k < 48 ∧ Reads l g t x
  | some (.store x v _) => active l g t ∧ k = 48 ∧ x = outCell l g t ∧ v = result l m g t
  | none => False

def Trace (l : Launch) (m : Global) (g t k : Nat) : Prop :=
  ∃ s, solo l m g t k = some s ∧ Fine l m g t k s ∧ (s.done = true ↔ length l g t ≤ k)

theorem outIndex_lt (l : Launch) {g t : Nat} (h : active l g t) :
    g * l.columns.toNat + t < l.rows.toNat * l.columns.toNat := by
  have bound := Nat.mul_le_mul_right l.columns.toNat (Nat.succ_le_of_lt h.1)
  rw [Nat.succ_mul] at bound
  exact Nat.lt_of_lt_of_le (Nat.add_lt_add_left h.2 _) bound

private theorem widen (i : Nat) (h : i < 2 ^ 32) :
    (BitVec.ofNat 32 i).setWidth 64 = BitVec.ofNat 64 i := by
  apply BitVec.eq_of_toNat_eq
  simp [BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.mod_eq_of_lt h]

private theorem left_address (l : Launch) (g j : Nat) (hg : g < 2 ^ 32) :
    (l.a + (BitVec.ofNat 32 g).setWidth 64 * 12#64) + BitVec.ofNat 64 (4 * j) = leftCell l g j := by
  have offset : g * 12 + 4 * j = 4 * (3 * g + j) := by omega
  rw [widen g hg, BitVec.add_assoc, ← BitVec.ofNat_mul, ← BitVec.ofNat_add, offset] <;> rfl

private theorem index_left (l : Launch) (g : Nat) (hg : g < 2 ^ 32) :
    l.a + (BitVec.ofNat 32 g).setWidth 64 * 12#64 = leftCell l g 0 := by
  simpa using left_address l g 0 hg

private theorem right_address (l : Launch) (t j : Nat) (h : j * l.columns.toNat + t < 2 ^ 32) :
    l.b + (BitVec.ofNat 32 (j * l.columns.toNat + t)).setWidth 64 * 4#64 = rightCell l t j := by
  rw [widen _ h, ← BitVec.ofNat_mul, Nat.mul_comm (j * l.columns.toNat + t) 4] <;> rfl

private theorem out_address (l : Launch) (g t : Nat) (h : g * l.columns.toNat + t < 2 ^ 32) :
    l.out + (BitVec.ofNat 32 g * l.columns + BitVec.ofNat 32 t).setWidth 64 * 4#64 = outCell l g t := by
  have hc : BitVec.ofNat 32 l.columns.toNat = l.columns := by simp
  rw [← hc, ← BitVec.ofNat_mul, ← BitVec.ofNat_add, widen _ h, ← BitVec.ofNat_mul,
    Nat.mul_comm (g * l.columns.toNat + t) 4] <;> rfl

private theorem trace_no_row (l : Launch) (m : Global) (g t k : Nat)
    (hg : g < 2 ^ 32) (row : ¬ g < l.rows.toNat) (hk : k ≤ 10) : Trace l m g t k := by
  have p : (BitVec.ofNat 32 g).ult l.rows = false := by
    simp [BitVec.ult, BitVec.toNat_ofNat, Nat.mod_eq_of_lt hg, row]
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl :
      k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 ∨ k = 7 ∨ k = 8 ∨ k = 9 ∨ k = 10 := by omega
  all_goals
    simp [Trace, length, row, solo, soloStep, action, Fine, code, exec, set, Launch.env, Env.special, Thread.start, p]

private theorem trace_no_column (l : Launch) (m : Global) (g t k : Nat)
    (hg : g < 2 ^ 32) (ht : t < 2 ^ 32) (row : g < l.rows.toNat) (column : ¬ t < l.columns.toNat)
    (hk : k ≤ 12) : Trace l m g t k := by
  have p : (BitVec.ofNat 32 g).ult l.rows = true := by
    simp [BitVec.ult, BitVec.toNat_ofNat, Nat.mod_eq_of_lt hg, row]
  have q : (BitVec.ofNat 32 t).ult l.columns = false := by
    simp [BitVec.ult, BitVec.toNat_ofNat, Nat.mod_eq_of_lt ht, column]
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl :
      k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 ∨ k = 7 ∨ k = 8 ∨ k = 9 ∨ k = 10 ∨ k = 11 ∨
        k = 12 := by omega
  all_goals
    simp [Trace, length, row, column, solo, soloStep, action, Fine, code, exec, set, Launch.env, Env.special,
      Thread.start, p, q]

set_option maxHeartbeats 40000000 in
private theorem trace_active (l : Launch) (m : Global) (g t k : Nat) (inside : active l g t)
    (rightIndex : 3 * l.columns.toNat ≤ 2 ^ 32) (outIndex : l.rows.toNat * l.columns.toNat ≤ 2 ^ 32)
    (hk : k ≤ 50) : Trace l m g t k := by
  obtain ⟨row, column⟩ := inside
  have hg := Nat.lt_trans row l.rows.isLt
  have ht := Nat.lt_trans column l.columns.isLt
  have p : (BitVec.ofNat 32 g).ult l.rows = true := by
    simp [BitVec.ult, BitVec.toNat_ofNat, Nat.mod_eq_of_lt hg, row]
  have q : (BitVec.ofNat 32 t).ult l.columns = true := by
    simp [BitVec.ult, BitVec.toNat_ofNat, Nat.mod_eq_of_lt ht, column]
  have a0 := index_left l g hg
  have a1 : leftCell l g 0 + 4#64 = leftCell l g 1 := by
    rw [← a0]
    exact left_address l g 1 hg
  have a2 : leftCell l g 0 + 8#64 = leftCell l g 2 := by
    rw [← a0]
    exact left_address l g 2 hg
  have b0 : l.b + (BitVec.ofNat 32 t).setWidth 64 * 4#64 = rightCell l t 0 := by
    simpa using right_address l t 0 (by simpa using ht)
  have b1 : l.b + (BitVec.ofNat 32 t + l.columns).setWidth 64 * 4#64 = rightCell l t 1 := by
    have hc : BitVec.ofNat 32 l.columns.toNat = l.columns := by simp
    rw [← hc, ← BitVec.ofNat_add, Nat.add_comm t]
    simpa only [Nat.one_mul] using right_address l t 1 (by omega)
  have b2 : l.b + ((BitVec.ofNat 32 t + l.columns) + l.columns).setWidth 64 * 4#64 = rightCell l t 2 := by
    have hc : BitVec.ofNat 32 l.columns.toNat = l.columns := by simp
    rw [← hc, ← BitVec.ofNat_add, ← BitVec.ofNat_add]
    have he : t + l.columns.toNat + l.columns.toNat = 2 * l.columns.toNat + t := by omega
    rw [he]
    exact right_address l t 2 (by omega)
  have dst := out_address l g t (Nat.lt_of_lt_of_le (outIndex_lt l ⟨row, column⟩) outIndex)
  -- Simplify each concrete prefix with symbolic registers, pointers, and loaded Float32 values.
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl :
      k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 ∨ k = 7 ∨ k = 8 ∨ k = 9 ∨ k = 10 ∨ k = 11 ∨
        k = 12 ∨ k = 13 ∨ k = 14 ∨ k = 15 ∨ k = 16 ∨ k = 17 ∨ k = 18 ∨ k = 19 ∨ k = 20 ∨ k = 21 ∨ k = 22 ∨
        k = 23 ∨ k = 24 ∨ k = 25 ∨ k = 26 ∨ k = 27 ∨ k = 28 ∨ k = 29 ∨ k = 30 ∨ k = 31 ∨ k = 32 ∨ k = 33 ∨
        k = 34 ∨ k = 35 ∨ k = 36 ∨ k = 37 ∨ k = 38 ∨ k = 39 ∨ k = 40 ∨ k = 41 ∨ k = 42 ∨ k = 43 ∨ k = 44 ∨
        k = 45 ∨ k = 46 ∨ k = 47 ∨ k = 48 ∨ k = 49 ∨ k = 50 := by omega
  all_goals
    simp [Trace, length, row, column, solo, soloStep, action, Fine, code, exec, set, plus, number, Launch.env,
      Env.special, Thread.start, p, q, a0, a1, a2, b0, b1, b2, dst, active, Reads, result]

theorem trace (l : Launch) (m : Global) (g t k : Nat)
    (hg : g < 2 ^ 32) (ht : t < 2 ^ 32)
    (rightIndex : 0 < l.rows.toNat → 3 * l.columns.toNat ≤ 2 ^ 32)
    (outIndex : l.rows.toNat * l.columns.toNat ≤ 2 ^ 32) (hk : k ≤ length l g t) : Trace l m g t k := by
  by_cases row : g < l.rows.toNat
  · by_cases column : t < l.columns.toNat
    · exact trace_active l m g t k ⟨row, column⟩ (rightIndex (Nat.lt_of_le_of_lt (Nat.zero_le g) row)) outIndex
        (by simpa [length, row, column] using hk)
    · exact trace_no_column l m g t k hg ht row column (by simpa [length, row, column] using hk)
  · exact trace_no_row l m g t k hg row (by simpa [length, row] using hk)

end PTXModel.Emitted.Matmul
