-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedBlockSums
public import PTXModel.EmittedGroupSteps

/-!
What `block_sums` of `emitted/group.ptx` does, for every launch whose blocks have a power of two of threads and for
every order of its threads' instructions that its barriers allow.
-/

@[expose] public section

namespace PTXModel.EmittedGroup.BlockSums

/-- What a host passes, and the shape of the grid. -/
structure Launch where
  inp : BitVec 64
  out : BitVec 64
  blocks : Nat
  threads : Nat

def Launch.grid (l : Launch) : Grid :=
  { code, blocks := l.blocks, shared := 4 * l.threads,
    env := { args := #[.u64 l.inp, .u64 l.out], threads := l.threads },
    holds := fun a => (∃ x, x < l.blocks * l.threads ∧ a = l.inp.toNat + x * 4) ∨
      ∃ b, b < l.blocks ∧ a = l.out.toNat + b * 4 }

/-- Both arrays start at multiples of 4, end below 4 GiB and are apart. -/
structure Launch.Fits (l : Launch) : Prop where
  inpAligned : l.inp.toNat % 4 = 0
  outAligned : l.out.toNat % 4 = 0
  inpLow : l.inp.toNat + 4 * (l.blocks * l.threads) ≤ 2 ^ 32
  outLow : l.out.toNat + 4 * l.blocks ≤ 2 ^ 32
  apart : l.inp.toNat + 4 * (l.blocks * l.threads) ≤ l.out.toNat ∨ l.out.toNat + 4 * l.blocks ≤ l.inp.toNat

/-- `f 0 + … + f (n - 1)`, wrapping. -/
def sum : Nat → (Nat → UInt32) → UInt32
  | 0, _ => 0
  | n + 1, f => sum n f + f n

/-! ## The numbers in shared memory -/

section
variable (l : Launch) (m : Nat → UInt32)

def half (j : Nat) : Nat := l.threads / 2 ^ (j + 1)

/-- What the shared cells of block `b` hold once every thread is through `j` rounds of the loop. -/
def level (b : Nat) : Nat → Nat → UInt32
  | 0, i => m (l.inp.toNat + (b * l.threads + i) * 4)
  | j + 1, i => if i < half l j then level b j i + level b j (i + half l j) else level b j i

end

theorem half_succ (l : Launch) (j : Nat) : half l j / 2 = half l (j + 1) := by
  simp only [half, Nat.div_div_eq_div_mul, Nat.pow_succ]

theorem half_add_lt (l : Launch) (j i : Nat) (h : i < half l j) : i + half l j < l.threads := by
  have : half l j * 2 ≤ l.threads := by
    have h1 : half l j ≤ l.threads / 2 := by
      simp only [half]
      apply Nat.div_le_div_left _ (by omega)
      have := Nat.pow_le_pow_right (n := 2) (by omega) (show 1 ≤ j + 1 by omega)
      omega
    omega
  omega

theorem half_le (l : Launch) (j : Nat) : half l j ≤ l.threads := Nat.div_le_self _ _

theorem sum_congr (n : Nat) (f g : Nat → UInt32) (h : ∀ i, i < n → f i = g i) : sum n f = sum n g := by
  induction n with
  | zero => rfl
  | succ n ih => rw [sum, sum, ih fun i hi => h i (by omega), h n (by omega)]

theorem sum_append (n k : Nat) (f : Nat → UInt32) : sum (n + k) f = sum n f + sum k (fun i => f (i + n)) := by
  induction k with
  | zero => simp [sum]
  | succ k ih => rw [← Nat.add_assoc, sum, sum, ih, UInt32.add_assoc, Nat.add_comm n k]

theorem sum_add (n : Nat) (f g : Nat → UInt32) : sum n (fun i => f i + g i) = sum n f + sum n g := by
  induction n with
  | zero => simp [sum]
  | succ n ih =>
    simp only [sum, ih]
    ac_rfl

/-- A round halves the cells that count and keeps their sum. -/
theorem level_sum (l : Launch) (m : Nat → UInt32) (b k : Nat) (hk : l.threads = 2 ^ k) (j : Nat) (hj : j ≤ k) :
    sum (2 ^ (k - j)) (level l m b j) = sum (2 ^ k) (level l m b 0) := by
  induction j with
  | zero => rfl
  | succ j ih =>
    have hhalf : half l j = 2 ^ (k - (j + 1)) := by
      rw [half, hk, Nat.pow_div hj (by omega)]
    have htwo : 2 ^ (k - j) = 2 ^ (k - (j + 1)) + 2 ^ (k - (j + 1)) := by
      rw [show k - j = k - (j + 1) + 1 by omega, Nat.pow_succ]; omega
    rw [← ih (by omega), htwo, sum_append, ← sum_add]
    refine sum_congr _ _ _ fun i hi => ?_
    simp only [level, hhalf, hi, if_true]

/-- Once no half is left, the cell 0 has the sum of the block's numbers. -/
theorem level_zero (l : Launch) (m : Nat → UInt32) (b k j : Nat) (hk : l.threads = 2 ^ k) (h : half l j = 0) :
    level l m b j 0 = sum l.threads fun i => m (l.inp.toNat + (b * l.threads + i) * 4) := by
  have hkj : k ≤ j := by
    apply Nat.le_of_not_lt
    intro hlt
    rw [half, hk, Nat.pow_div (by omega) (by omega)] at h
    have := Nat.two_pow_pos (k - (j + 1))
    omega
  have hstay : ∀ d, level l m b (k + d) 0 = level l m b k 0 := by
    intro d
    induction d with
    | zero => rfl
    | succ d ih =>
      have hz : half l (k + d) = 0 := by
        rw [half, hk]
        exact Nat.div_eq_of_lt (Nat.pow_lt_pow_right (by omega) (by omega))
      rw [← Nat.add_assoc, level, hz, if_neg (by omega), ih]
  have hs := level_sum l m b k hk k (Nat.le_refl k)
  have he := hstay (j - k)
  rw [show k + (j - k) = j by omega] at he
  rw [he, hk]
  simpa [sum, hk, level] using hs

/-! ## One thread -/

section
variable (l : Launch) (m : Nat → UInt32) (b i : Nat)

/-- What the registers hold that the instruction at `t.pc` and those after it use, for thread `i` of block `b` after
`phase` barriers. -/
def Here (phase : Nat) (t : Thread) : Prop :=
  let small (r n : Nat) := t.r r = UInt32.ofNat n
  let wide (r n : Nat) := t.rd r = .num (BitVec.ofNat 64 n)
  let cell (r n : Nat) := t.rd r = .shared (BitVec.ofNat 64 (n * 4))
  let own := level l m b 0 i
  let x := b * l.threads + i
  let head := small 8 (half l phase)
  let body (rest : Nat → Prop) := ∃ q, phase = q + 1 ∧ 0 < half l q ∧ small 8 (half l q) ∧ rest q
  let first (rest : Nat → Prop) := body fun q => i < half l q ∧ rest q
  let last (rest : Prop) := half l phase = 0 ∧ i = 0 ∧ rest
  match t.pc with
  | 0 | 1 | 2 | 3 | 5 => phase = 0
  | 4 => phase = 0 ∧ t.rd 2 = .offset 0
  | 6 => phase = 0 ∧ small 1 b
  | 7 => phase = 0 ∧ small 1 b ∧ small 2 l.threads
  | 8 => phase = 0 ∧ small 3 (b * l.threads)
  | 9 => phase = 0 ∧ small 3 (b * l.threads) ∧ small 4 i
  | 10 => phase = 0 ∧ small 5 x
  | 11 => phase = 0 ∧ wide 3 x
  | 12 => phase = 0 ∧ wide 4 (x * 4)
  | 13 => phase = 0 ∧ t.rd 5 = .num (l.inp + BitVec.ofNat 64 (x * 4))
  | 14 => phase = 0 ∧ t.r 6 = own
  | 15 => phase = 0 ∧ t.r 6 = own ∧ wide 6 i
  | 16 => phase = 0 ∧ t.r 6 = own ∧ wide 7 (i * 4)
  | 17 => phase = 0 ∧ t.r 6 = own ∧ cell 8 i
  | 18 => phase = 0
  | 19 => phase = 0 ∧ small 7 l.threads
  | 20 | 42 => head
  | 21 => head ∧ t.p 0 = decide (0 < half l phase)
  | 22 | 24 => head ∧ 0 < half l phase
  | 23 => half l phase = 0
  | 25 => if t.waits.isSome then head ∧ 0 < half l phase else body fun _ => True
  | 26 => body fun q => t.p 1 = decide (i < half l q)
  | 27 => first fun _ => True
  | 28 => first fun _ => wide 9 i
  | 29 => first fun _ => wide 9 i ∧ wide 11 (i * 4)
  | 30 => first fun _ => wide 9 i ∧ cell 12 i
  | 31 => first fun _ => wide 9 i ∧ cell 10 i
  | 32 => first fun _ => cell 10 i ∧ wide 13 (i * 4)
  | 33 => first fun _ => cell 10 i ∧ cell 14 i
  | 34 => first fun q => cell 10 i ∧ t.r 9 = level l m b q i
  | 35 => first fun q => cell 10 i ∧ t.r 9 = level l m b q i ∧ small 10 (i + half l q)
  | 36 => first fun q => cell 10 i ∧ t.r 9 = level l m b q i ∧ wide 15 (i + half l q)
  | 37 => first fun q => cell 10 i ∧ t.r 9 = level l m b q i ∧ wide 16 ((i + half l q) * 4)
  | 38 => first fun q => cell 10 i ∧ t.r 9 = level l m b q i ∧ cell 17 (i + half l q)
  | 39 => first fun q => cell 10 i ∧ t.r 9 = level l m b q i ∧ t.r 11 = level l m b q (i + half l q)
  | 40 => first fun _ => cell 10 i ∧ t.r 12 = level l m b phase i
  | 41 => body fun _ => True
  | 43 => half l phase = 0
  | 44 => half l phase = 0 ∧ t.p 2 = decide (i = 0)
  | 45 => last True
  | 46 => last (t.r 13 = level l m b phase 0)
  | 47 => last (t.r 13 = level l m b phase 0 ∧ small 14 b)
  | 48 => last (t.r 13 = level l m b phase 0 ∧ wide 18 b)
  | 49 => last (t.r 13 = level l m b phase 0 ∧ wide 19 (b * 4))
  | 50 => last (t.r 13 = level l m b phase 0 ∧ t.rd 20 = .num (l.out + BitVec.ofNat 64 (b * 4)))
  | 51 => half l phase = 0
  | _ => False

structure Local (phase : Nat) (t : Thread) : Prop where
  block : t.block = b
  index : t.index = i
  inp : 1 ≤ t.pc → t.rd 0 = .num l.inp
  out : 2 ≤ t.pc → t.rd 1 = .num l.out
  tid : 3 ≤ t.pc → t.r 0 = UInt32.ofNat i
  base : 5 ≤ t.pc → t.rd 2 = .shared 0
  waits : t.waits = none ∨ t.waits = some 0 ∧ t.pc = 25
  done : t.done = true → t.pc = 51
  here : Here l m b i phase t

/-- Whether the thread's own shared cell already has the number of this phase. -/
def wrote (phase : Nat) (t : Thread) : Bool :=
  if phase = 0 then 18 ≤ t.pc else t.pc ≤ 24 || 41 ≤ t.pc || t.waits.isSome

/-- It falls with each step, so every run ends. -/
def rank (phase : Nat) (t : Thread) : Nat :=
  if t.done then 0
  else if t.pc ≤ 24 then 64 * half l phase + 50 - t.pc
  else if t.pc = 25 ∧ t.waits.isSome then 64 * half l phase + 25
  else if t.pc ≤ 41 then 64 * half l (phase - 1) + 49 - t.pc
  else if t.pc = 42 then 64 * half l phase + 31
  else 69 - t.pc

/-- What an act does to the thread that does it. -/
structure Moves (phase : Nat) (t t' : Thread) : Prop where
  good : Local l m b i phase t'
  less : rank l phase t' < rank l phase t

/-- What the next instruction may ask for. -/
def Fine (phase : Nat) (t : Thread) : Act → Prop
  | .next t' => Moves l m b i phase t t' ∧ (i = 0 → (t'.pc = 51 ↔ t.pc = 51)) ∧
    -- A thread past the half has nothing to write.
    (wrote phase t' = wrote phase t ∨ wrote phase t' = true ∧ ∃ q, phase = q + 1 ∧ half l q ≤ i)
  | .load width addr k => width = 4 ∧
    ((addr = .num (l.inp + BitVec.ofNat 64 ((b * l.threads + i) * 4)) ∧
        Moves l m b i phase t (k (level l m b 0 i).toUInt64) ∧
        ∀ v, wrote phase (k v) = wrote phase t ∧ (k v).pc ≠ 51 ∧ t.pc ≠ 51) ∨
      ∃ j v, addr = .shared (BitVec.ofNat 64 (j * 4)) ∧ j < l.threads ∧
        ((j = i ∧ wrote phase t = true ∧ v = level l m b phase i) ∨
          ∃ q, phase = q + 1 ∧ v = level l m b q j ∧ (j = i ∧ wrote phase t = false ∨ half l q ≤ j)) ∧
        Moves l m b i phase t (k v.toUInt64) ∧
        wrote phase (k v.toUInt64) = wrote phase t ∧ (k v.toUInt64).pc ≠ 51 ∧ t.pc ≠ 51)
  | .store width addr v t' => width = 4 ∧ Moves l m b i phase t t' ∧ t.pc ≠ 51 ∧ wrote phase t' = true ∧
    ((addr = .shared (BitVec.ofNat 64 (i * 4)) ∧ v.toUInt32 = level l m b phase i ∧ t'.pc ≠ 51 ∧
        ∀ q, phase = q + 1 → i < half l q) ∨
      (addr = .num (l.out + BitVec.ofNat 64 (b * 4)) ∧ i = 0 ∧ t'.pc = 51 ∧ half l phase = 0 ∧
        v.toUInt32 = level l m b phase 0 ∧ wrote phase t = true))
  | .atom .. => False

end

theorem small_toNat (n : Nat) (h : n < 2 ^ 32) : (UInt32.ofNat n).toNat = n := by
  simp only [UInt32.toNat_ofNat']; omega

theorem small_div (n : Nat) (h : n < 2 ^ 32) : UInt32.ofNat n / UInt32.ofNat 2 = UInt32.ofNat (n / 2) := by
  apply UInt32.toNat_inj.mp
  rw [UInt32.toNat_div, small_toNat _ h, small_toNat _ (by omega), small_toNat _ (by omega)]

theorem small_lt (n k : Nat) (hn : n < 2 ^ 32) (hk : k < 2 ^ 32) :
    decide (UInt32.ofNat n < UInt32.ofNat k) = decide (n < k) := by
  simp only [UInt32.lt_iff_toNat_lt, small_toNat _ hn, small_toNat _ hk]

theorem small_eq (n k : Nat) (hn : n < 2 ^ 32) (hk : k < 2 ^ 32) :
    (UInt32.ofNat n == UInt32.ofNat k) = decide (n = k) := by
  rw [Bool.eq_iff_iff]
  simp only [beq_iff_eq, decide_eq_true_eq]
  constructor
  · intro h; have := congrArg UInt32.toNat h
    rwa [small_toNat _ hn, small_toNat _ hk] at this
  · intro h; rw [h]

theorem index_lt (l : Launch) (b i : Nat) (hb : b < l.blocks) (hi : i < l.threads) :
    b * l.threads + i < l.blocks * l.threads := by
  have h := Nat.mul_le_mul_right l.threads (show b + 1 ≤ l.blocks from hb)
  rw [Nat.add_mul] at h
  omega

theorem moves_iff (l : Launch) (m : Nat → UInt32) (b i phase : Nat) (t t' : Thread) :
    Moves l m b i phase t t' ↔ Local l m b i phase t' ∧ rank l phase t' < rank l phase t :=
  ⟨fun h => ⟨h.good, h.less⟩, fun h => ⟨h.1, h.2⟩⟩

theorem local_iff (l : Launch) (m : Nat → UInt32) (b i phase : Nat) (t : Thread) :
    Local l m b i phase t ↔ t.block = b ∧ t.index = i ∧ (1 ≤ t.pc → t.rd 0 = .num l.inp) ∧
      (2 ≤ t.pc → t.rd 1 = .num l.out) ∧ (3 ≤ t.pc → t.r 0 = UInt32.ofNat i) ∧ (5 ≤ t.pc → t.rd 2 = .shared 0) ∧
      (t.waits = none ∨ t.waits = some 0 ∧ t.pc = 25) ∧ (t.done = true → t.pc = 51) ∧ Here l m b i phase t :=
  ⟨fun h => ⟨h.block, h.index, h.inp, h.out, h.tid, h.base, h.waits, h.done, h.here⟩,
    fun ⟨h1, h2, h3, h4, h5, h6, h7, h8, h9⟩ => ⟨h1, h2, h3, h4, h5, h6, h7, h8, h9⟩⟩

theorem wide_small (n : Nat) (h : n < 2 ^ 32) :
    BitVec.ofNat 64 (UInt32.ofNat n).toNat = BitVec.ofNat 64 n := by rw [small_toNat n h]

/-- The next instruction of a thread is there, is no fault and asks only for what `Fine` allows. -/
def Goes (l : Launch) (m : Nat → UInt32) (b i phase : Nat) (t : Thread) : Prop :=
  match code[t.pc]? with
  | some instr => match step l.grid.env t instr with
    | some act => Fine l m b i phase t act
    | none => False
  | none => False

set_option maxHeartbeats 16000000 in
theorem goes (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (b i phase : Nat) (hb : b < l.blocks) (hi : i < l.threads)
    (t : Thread) (h : Local l m b i phase t) (can : t.CanGo) : Goes l m b i phase t := by
  obtain ⟨hblock, hindex, hinp, hout, htid, hbase, -, -, hhere⟩ := h
  obtain ⟨hdone, hwaits⟩ := can
  obtain ⟨block, index, pc, done, waits, p, r, rd⟩ := t
  simp only at hblock hindex hinp hout htid hbase hdone hwaits
  subst hblock hindex hdone hwaits
  have hx := index_lt l block index hb hi
  have hlow := fits.inpLow
  have hN : l.threads < 2 ^ 32 := by
    have := Nat.le_mul_of_pos_left l.threads (show 0 < l.blocks by omega)
    omega
  have hB : l.blocks < 2 ^ 32 := by have := fits.outLow; omega
  have hhalf := fun j => half_le l j
  have hmx : (block * l.threads + index) % 4294967296 = block * l.threads + index := Nat.mod_eq_of_lt (by omega)
  have hmi : index % 4294967296 = index := Nat.mod_eq_of_lt (by omega)
  have hmb : block % 4294967296 = block := Nat.mod_eq_of_lt (by omega)
  have hmN : l.threads % 4294967296 = l.threads := Nat.mod_eq_of_lt (by omega)
  have small_div' : ∀ j, UInt32.ofNat (half l j) / 2 = UInt32.ofNat (half l (j + 1)) := fun j => by
    rw [← half_succ]; exact small_div _ (by have := hhalf j; omega)
  have half_zero : UInt32.ofNat l.threads / 2 = UInt32.ofNat (half l 0) := small_div _ hN
  have half_succ' := half_succ l
  have lt_half : ∀ j, UInt32.ofNat index < UInt32.ofNat (half l j) ↔ index < half l j := fun j => by
    have := small_lt index (half l j) (by omega) (by have := hhalf j; omega)
    simpa using this
  have half_pos : ∀ j, 0 < UInt32.ofNat (half l j) ↔ 0 < half l j := fun j => by
    have := small_lt 0 (half l j) (by omega) (by have := hhalf j; omega)
    simpa using this
  have index_zero : (UInt32.ofNat index == 0) = decide (index = 0) := small_eq index 0 (by omega) (by omega)
  have hpc : pc < 52 := by
    apply Nat.lt_of_not_le
    intro hge
    obtain ⟨n, rfl⟩ := Nat.exists_eq_add_of_le hge
    simp [Here, Nat.add_comm 52 n] at hhere
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
      | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl :
      pc = 0 ∨ pc = 1 ∨ pc = 2 ∨ pc = 3 ∨ pc = 4 ∨ pc = 5 ∨ pc = 6 ∨ pc = 7 ∨ pc = 8 ∨ pc = 9 ∨ pc = 10 ∨ pc = 11 ∨ pc
      = 12 ∨ pc = 13 ∨ pc = 14 ∨ pc = 15 ∨ pc = 16 ∨ pc = 17 ∨ pc = 18 ∨ pc = 19 ∨ pc = 20 ∨ pc = 21 ∨ pc = 22 ∨ pc =
      23 ∨ pc = 24 ∨ pc = 25 ∨ pc = 26 ∨ pc = 27 ∨ pc = 28 ∨ pc = 29 ∨ pc = 30 ∨ pc = 31 ∨ pc = 32 ∨ pc = 33 ∨ pc = 34
      ∨ pc = 35 ∨ pc = 36 ∨ pc = 37 ∨ pc = 38 ∨ pc = 39 ∨ pc = 40 ∨ pc = 41 ∨ pc = 42 ∨ pc = 43 ∨ pc = 44 ∨ pc = 45 ∨
      pc = 46 ∨ pc = 47 ∨ pc = 48 ∨ pc = 49 ∨ pc = 50 ∨ pc = 51 := by omega
  all_goals simp [Here] at hhere hinp hout htid hbase
  all_goals try obtain ⟨q, rfl, hq, hr, hhere⟩ := hhere
  all_goals try obtain ⟨q, rfl, hq, hr⟩ := hhere
  -- The three branches: 21, 26 and 44.
  rotate_left 21
  by_cases hc : 0 < half l phase
  rotate_left 6
  by_cases hc : index < half l q
  rotate_left 19
  by_cases hc : index = 0
  all_goals simp [Goes, code, step, plus, Thread.value, Thread.gets32, Launch.grid, Fine, wrote, *]
  all_goals try simp [moves_iff, local_iff, Here, rank, set, BitVec.ofNat_mul, BitVec.ofNat_add, *]
  -- What is left, from the load of the sum on, then from the start of the loop.
  · exact ⟨0, by simp, by omega, Or.inl rfl⟩
  · omega
  · omega
  · exact ⟨index, rfl, hi, rfl, Or.inl rfl⟩
  · have := half_add_lt l q index hhere.1
    rw [Nat.mod_eq_of_lt (by omega), BitVec.ofNat_add]
  · exact ⟨index + half l q, by rw [BitVec.ofNat_add], half_add_lt l q index hhere.1, rfl, Or.inr (by omega)⟩
  · simp [level, hhere.1]
  · have := half_succ l q
    omega

/-! ## The launch -/

def total (l : Launch) (m : Nat → UInt32) (b : Nat) : UInt32 :=
  sum l.threads fun i => m (l.inp.toNat + (b * l.threads + i) * 4)

/-- The accesses that the kernel makes. -/
def Allowed (l : Launch) (e : CtaAccessEvent) : Prop :=
  e.width = 4 ∧ e.device = 0 ∧ ∃ b i, b < l.blocks ∧ i < l.threads ∧ e.cta = UInt32.ofNat b ∧
    e.threadIdx = UInt32.ofNat i ∧
    ((e.space = .global ∧ e.kind = .read ∧ e.address.toNat = l.inp.toNat + (b * l.threads + i) * 4) ∨
      (e.space = .global ∧ e.kind = .write ∧ i = 0 ∧ e.address.toNat = l.out.toNat + b * 4) ∨
      (e.space = .shared ∧ e.kind = .write ∧ e.address.toNat = i * 4 ∧
        ∀ q, e.phase = q + 1 → i < half l q) ∨
      (e.space = .shared ∧ e.kind = .read ∧ ∃ j, j < l.threads ∧ e.address.toNat = j * 4 ∧
        (j = i ∨ ∃ q, e.phase = q + 1 ∧ half l q ≤ j)))

/-- What holds in every state of a launch. -/
structure Inv (l : Launch) (m : Nat → UInt32) (c : World) : Prop where
  thread : ∀ b i, b < l.blocks → i < l.threads → Local l m b i (c.phases b) (c.threads b i)
  written : ∀ b i, b < l.blocks → i < l.threads → wrote (c.phases b) (c.threads b i) = true →
    c.shared b (i * 4) = some (level l m b (c.phases b) i)
  before : ∀ b i q, b < l.blocks → i < l.threads → c.phases b = q + 1 → wrote (c.phases b) (c.threads b i) = false →
    c.shared b (i * 4) = some (level l m b q i)
  stored : ∀ b, b < l.blocks → (c.threads b 0).pc = 51 → c.memory (l.out.toNat + b * 4) = total l m b
  others : ∀ a, (∀ b, b < l.blocks → (c.threads b 0).pc = 51 → a ≠ l.out.toNat + b * 4) → c.memory a = m a
  trace : ∀ e ∈ c.trace, Allowed l e

theorem inv_start (l : Launch) (m : Nat → UInt32) : Inv l m (World.start m) := by
  constructor <;> simp [World.start, wrote, local_iff, Here]

/-- The cells past the half stay what they are in a round. -/
theorem Inv.past {l : Launch} {m : Nat → UInt32} {c : World} (inv : Inv l m c) (b j q : Nat) (hb : b < l.blocks)
    (hj : j < l.threads) (hq : c.phases b = q + 1) (h : half l q ≤ j) :
    c.shared b (j * 4) = some (level l m b q j) := by
  cases hw : wrote (c.phases b) (c.threads b j)
  · exact inv.before b j q hb hj hq hw
  · rw [inv.written b j hb hj hw, hq, level, if_neg (by omega)]

/-- A turn that changes no memory. -/
theorem Inv.moves {l : Launch} {m : Nat → UInt32} {c : World} (inv : Inv l m c) (b i : Nat) (hb : b < l.blocks)
    (hi : i < l.threads) (t : Thread) (trace : List CtaAccessEvent) (good : Local l m b i (c.phases b) t)
    (same : wrote (c.phases b) t = wrote (c.phases b) (c.threads b i) ∨
      wrote (c.phases b) t = true ∧ ∃ q, c.phases b = q + 1 ∧ half l q ≤ i)
    (last : i = 0 → (t.pc = 51 ↔ (c.threads b i).pc = 51)) (allowed : ∀ e ∈ trace, Allowed l e) :
    Inv l m { c with threads := put c.threads b i t, trace } := by
  have hlast : ∀ b', (put c.threads b i t b' 0).pc = 51 ↔ (c.threads b' 0).pc = 51 := by
    intro b'
    by_cases h : b' = b ∧ 0 = i
    · obtain ⟨rfl, rfl⟩ := h; simpa [put] using last rfl
    · simp [put, h]
  refine ⟨?_, ?_, ?_, ?_, ?_, allowed⟩
  · intro b' i' hb' hi'
    by_cases h : b' = b ∧ i' = i
    · obtain ⟨rfl, rfl⟩ := h; simpa [put] using good
    · simpa [put, h] using inv.thread b' i' hb' hi'
  · intro b' i' hb' hi' hw
    by_cases h : b' = b ∧ i' = i
    · obtain ⟨rfl, rfl⟩ := h
      simp only [put, and_self, if_true] at hw
      rcases same with same | ⟨-, q, hq, hle⟩
      · exact inv.written b' i' hb hi (same ▸ hw)
      · show c.shared b' (i' * 4) = some (level l m b' (c.phases b') i')
        rw [inv.past b' i' q hb hi hq hle, hq, level, if_neg (by omega)]
    · simp only [put, h, if_false] at hw
      exact inv.written b' i' hb' hi' hw
  · intro b' i' q hb' hi' hq hw
    by_cases h : b' = b ∧ i' = i
    · obtain ⟨rfl, rfl⟩ := h
      simp only [put, and_self, if_true] at hw
      rcases same with same | ⟨yes, -⟩
      · exact inv.before b' i' q hb hi hq (same ▸ hw)
      · rw [yes] at hw; cases hw
    · simp only [put, h, if_false] at hw
      exact inv.before b' i' q hb' hi' hq hw
  · intro b' hb' h
    exact inv.stored b' hb' ((hlast b').mp h)
  · intro a h
    exact inv.others a fun b' hb' h' => h b' hb' ((hlast b').mpr h')

theorem toNat_add_mul (p : BitVec 64) (n x : Nat) (h : p.toNat + 4 * n ≤ 2 ^ 32) (hx : x < n) :
    (p + BitVec.ofNat 64 (x * 4)).toNat = p.toNat + x * 4 := by
  rw [BitVec.toNat_add, BitVec.toNat_ofNat]
  omega

theorem toNat_mul (n x : Nat) (h : n ≤ 2 ^ 32) (hx : x < n) : (BitVec.ofNat 64 (x * 4)).toNat = x * 4 := by
  rw [BitVec.toNat_ofNat]
  omega

theorem Launch.Fits.threads_le {l : Launch} (fits : l.Fits) {b : Nat} (hb : b < l.blocks) :
    4 * l.threads ≤ 2 ^ 32 := by
  have := Nat.le_mul_of_pos_left l.threads (show 0 < l.blocks by omega)
  have := fits.inpLow
  omega

theorem Goes.fine {l : Launch} {m : Nat → UInt32} {b i phase : Nat} {t : Thread} (h : Goes l m b i phase t)
    {instr : Instr} {act : Act} (at_ : l.grid.code[t.pc]? = some instr) (does : step l.grid.env t instr = some act) :
    Fine l m b i phase t act := by
  have at' : code[t.pc]? = some instr := at_
  simpa [Goes, at', does] using h

theorem turn_inv (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (k : Nat) (hk : l.threads = 2 ^ k) (c c' : World)
    (inv : Inv l m c) (b i : Nat) (hb : b < l.blocks) (hi : i < l.threads) (can : (c.threads b i).CanGo)
    (turn : l.grid.Turn c b i c') :
    Inv l m c' ∧ c'.phases = c.phases ∧ ∃ t, c'.threads = put c.threads b i t ∧
      rank l (c.phases b) t < rank l (c.phases b) (c.threads b i) := by
  have hgoes := goes l m fits b i (c.phases b) hb hi _ (inv.thread b i hb hi) can
  have hN := fits.threads_le hb
  have hx := index_lt l b i hb hi
  have hinpLow := fits.inpLow
  have houtLow := fits.outLow
  have hapart := fits.apart
  have allow : ∀ e, Allowed l e → ∀ e' ∈ e :: c.trace, Allowed l e' := fun e he e' h => by
    rcases List.mem_cons.mp h with rfl | h
    · exact he
    · exact inv.trace e' h
  cases turn with
  | @next instr t at_ does =>
    obtain ⟨moves, last, same⟩ := hgoes.fine at_ does
    exact ⟨inv.moves b i hb hi t c.trace moves.good same last inv.trace, rfl, t, rfl, moves.less⟩
  | @loadGlobal instr addr f a at_ does leads =>
    obtain ⟨-, ⟨haddr, moves, keeps⟩ | ⟨j, v, haddr, -⟩⟩ := hgoes.fine at_ does
    · subst haddr
      cases leads
      have ha := toNat_add_mul l.inp _ _ hinpLow hx
      have hvalue : c.memory (l.inp + BitVec.ofNat 64 ((b * l.threads + i) * 4)).toNat = level l m b 0 i := by
        rw [ha, inv.others]
        · rfl
        · intro b' hb' _
          omega
      rw [hvalue]
      refine ⟨inv.moves b i hb hi _ _ moves.good (Or.inl (keeps _).1)
        (fun _ => ⟨fun h => absurd h (keeps _).2.1, fun h => absurd h (keeps 0).2.2⟩) (allow _ ?_),
        rfl, _, rfl, moves.less⟩
      refine ⟨rfl, rfl, b, i, hb, hi, rfl, rfl, Or.inl ⟨rfl, rfl, ?_⟩⟩
      simp only [World.event, ha]
      exact small_toNat _ (by omega)
    · subst haddr; cases leads
  | @loadShared instr addr f a w at_ does leads written =>
    obtain ⟨-, ⟨haddr, -⟩ | ⟨j, v, haddr, hj, hwhich, moves, keeps, hpc', hpc⟩⟩ := hgoes.fine at_ does
    · subst haddr; cases leads
    · subst haddr
      cases leads
      have ha := toNat_mul _ j (by omega) hj
      rw [ha] at written ⊢
      have hvalue : c.shared b (j * 4) = some v := by
        rcases hwhich with ⟨rfl, hw, rfl⟩ | ⟨q, hq, rfl, ⟨rfl, hw⟩ | hle⟩
        · exact inv.written b j hb hj hw
        · exact inv.before b j q hb hj hq hw
        · exact inv.past b j q hb hj hq hle
      have hv : w = v := Option.some.inj (written.symm.trans hvalue)
      subst hv
      refine ⟨inv.moves b i hb hi _ _ moves.good (Or.inl keeps)
        (fun _ => ⟨fun h => absurd h hpc', fun h => absurd h hpc⟩) (allow _ ?_), rfl, _, rfl, moves.less⟩
      refine ⟨rfl, rfl, b, i, hb, hi, rfl, rfl,
        Or.inr (Or.inr (Or.inr ⟨rfl, rfl, j, hj, small_toNat _ (by omega), ?_⟩))⟩
      rcases hwhich with ⟨h, -⟩ | ⟨q, hq, -, ⟨h, -⟩ | hle⟩
      · exact Or.inl h
      · exact Or.inl h
      · exact Or.inr ⟨q, hq, hle⟩
  | @storeGlobal instr addr v t a at_ does leads =>
    obtain ⟨-, moves, hpc, hw', ⟨haddr, -⟩ | ⟨haddr, rfl, hpc', hzero, hv, hw⟩⟩ := hgoes.fine at_ does
    · subst haddr; cases leads
    subst haddr
    cases leads
    have ha := toNat_add_mul l.out _ _ houtLow hb
    rw [ha]
    have hpast : ∀ b', b' ≠ b → put c.threads b 0 t b' 0 = c.threads b' 0 := fun b' h => by simp [put, h]
    have hnow : put c.threads b 0 t b 0 = t := by simp [put]
    refine ⟨⟨?_, ?_, ?_, ?_, ?_, allow _ ?_⟩, rfl, t, rfl, moves.less⟩
    · intro b' i' hb' hi'
      by_cases h : b' = b ∧ i' = 0
      · obtain ⟨rfl, rfl⟩ := h; simpa [put] using moves.good
      · simpa [put, h] using inv.thread b' i' hb' hi'
    · intro b' i' hb' hi' h1
      by_cases h : b' = b ∧ i' = 0
      · obtain ⟨rfl, rfl⟩ := h; exact inv.written b' 0 hb hi hw
      · simp only [put, h, if_false] at h1
        exact inv.written b' i' hb' hi' h1
    · intro b' i' q hb' hi' hq h1
      by_cases h : b' = b ∧ i' = 0
      · obtain ⟨rfl, rfl⟩ := h
        simp only [put, and_self, if_true, hw'] at h1
        cases h1
      · simp only [put, h, if_false] at h1
        exact inv.before b' i' q hb' hi' hq h1
    · intro b' hb' h1
      by_cases h : b' = b
      · subst h
        simp only [if_true, hv]
        exact level_zero l m b' k _ hk hzero
      · simp only [hpast b' h] at h1
        have hne : ¬ l.out.toNat + b' * 4 = l.out.toNat + b * 4 := by omega
        simp only [hne, if_false]
        exact inv.stored b' hb' h1
    · intro a h
      have hne : ¬ a = l.out.toNat + b * 4 := h b hb (by simp only [hnow, hpc'])
      simp only [hne, if_false]
      refine inv.others a fun b' hb' h1 => ?_
      by_cases h2 : b' = b
      · subst h2; exact absurd h1 hpc
      · exact h b' hb' (by simp only [hpast b' h2, h1])
    · exact ⟨rfl, rfl, b, 0, hb, hi, rfl, rfl, Or.inr (Or.inl ⟨rfl, rfl, rfl, small_toNat _ (by omega)⟩)⟩
  | @storeShared instr addr v t a at_ does leads =>
    obtain ⟨-, moves, hpc, hw', ⟨haddr, hv, hpc', hhalf⟩ | ⟨haddr, -⟩⟩ := hgoes.fine at_ does
    rotate_left
    · subst haddr; cases leads
    subst haddr
    cases leads
    have ha := toNat_mul _ i (by omega) hi
    rw [ha]
    have hcell : ∀ b' i', ¬ (b' = b ∧ i' = i) →
        put c.shared b (i * 4) (some v.toUInt32) b' (i' * 4) = c.shared b' (i' * 4) := fun b' i' h => by
      have : ¬ (b' = b ∧ i' * 4 = i * 4) := fun ⟨h1, h2⟩ => h ⟨h1, by omega⟩
      simp only [put, this, if_false]
    have hlast : ∀ b', (put c.threads b i t b' 0).pc = 51 ↔ (c.threads b' 0).pc = 51 := by
      intro b'
      by_cases h : b' = b ∧ 0 = i
      · obtain ⟨rfl, rfl⟩ := h; simp [put, hpc, hpc']
      · simp [put, h]
    refine ⟨⟨?_, ?_, ?_, ?_, ?_, allow _ ?_⟩, rfl, t, rfl, moves.less⟩
    · intro b' i' hb' hi'
      by_cases h : b' = b ∧ i' = i
      · obtain ⟨rfl, rfl⟩ := h; simpa [put] using moves.good
      · simpa [put, h] using inv.thread b' i' hb' hi'
    · intro b' i' hb' hi' h1
      by_cases h : b' = b ∧ i' = i
      · obtain ⟨rfl, rfl⟩ := h; simp [put, hv]
      · simp only [hcell b' i' h]
        simp only [put, h, if_false] at h1
        exact inv.written b' i' hb' hi' h1
    · intro b' i' q hb' hi' hq h1
      by_cases h : b' = b ∧ i' = i
      · obtain ⟨rfl, rfl⟩ := h
        simp only [put, and_self, if_true, hw'] at h1
        cases h1
      · simp only [hcell b' i' h]
        simp only [put, h, if_false] at h1
        exact inv.before b' i' q hb' hi' hq h1
    · intro b' hb' h1
      exact inv.stored b' hb' ((hlast b').mp h1)
    · intro a h
      exact inv.others a fun b' hb' h1 => h b' hb' ((hlast b').mpr h1)
    · exact ⟨rfl, rfl, b, i, hb, hi, rfl, rfl, Or.inr (Or.inr (Or.inl ⟨rfl, rfl, small_toNat _ (by omega), hhalf⟩))⟩

/-- What a thread that waits knows. -/
theorem Local.waiting {l : Launch} {m : Nat → UInt32} {b i phase n : Nat} {t : Thread} (h : Local l m b i phase t)
    (w : t.waits = some n) : t.pc = 25 ∧ t.waits = some 0 ∧ t.r 8 = UInt32.ofNat (half l phase) ∧ 0 < half l phase := by
  rcases h.waits with h1 | ⟨h1, h2⟩
  · rw [h1] at w; cases w
  · have := h.here
    simp only [Here, h2, h1, Option.isSome_some, if_true] at this
    exact ⟨h2, h1, this⟩

theorem release_inv (l : Launch) (m : Nat → UInt32) (c : World) (inv : Inv l m c) (b n : Nat) (hb : b < l.blocks)
    (all : ∀ i, i < l.threads → (c.threads b i).done = false ∧ (c.threads b i).waits = some n) :
    Inv l m { c with
      threads := fun b' i => if b' = b then { c.threads b i with waits := none } else c.threads b' i,
      phases := fun b' => if b' = b then c.phases b + 1 else c.phases b' } ∧
    ∀ i, i < l.threads →
      rank l (c.phases b + 1) { c.threads b i with waits := none } < rank l (c.phases b) (c.threads b i) := by
  have hwait := fun i hi => (inv.thread b i hb hi).waiting (all i hi).2
  have hold : ∀ i, i < l.threads → wrote (c.phases b) (c.threads b i) = true := fun i hi => by
    obtain ⟨h1, h2, -⟩ := hwait i hi
    simp [wrote, h1, h2]
  have hlast : ∀ b', (if b' = b then { c.threads b 0 with waits := none } else c.threads b' 0).pc = 51 ↔
      (c.threads b' 0).pc = 51 := by
    intro b'
    by_cases h : b' = b
    · subst h; simp
    · simp [h]
  refine ⟨⟨?_, ?_, ?_, ?_, ?_, inv.trace⟩, ?_⟩
  · intro b' i hb' hi
    by_cases h : b' = b
    · subst h
      obtain ⟨h1, h2, h3, h4⟩ := hwait i hi
      have old := inv.thread b' i hb hi
      simp only [if_true]
      refine ⟨old.block, old.index, old.inp, old.out, old.tid, old.base, Or.inl rfl, old.done, ?_⟩
      simp [Here, h1, h3, h4]
    · simpa [h] using inv.thread b' i hb' hi
  · intro b' i hb' hi hw
    by_cases h : b' = b
    · subst h
      simp [wrote, (hwait i hi).1] at hw
    · simp only [h, if_false] at hw ⊢
      exact inv.written b' i hb' hi hw
  · intro b' i q hb' hi hq hw
    by_cases h : b' = b
    · subst h
      simp only [if_true, Nat.add_right_cancel_iff] at hq
      subst hq
      exact inv.written b' i hb hi (hold i hi)
    · simp only [h, if_false] at hw hq
      exact inv.before b' i q hb' hi hq hw
  · intro b' hb' h
    exact inv.stored b' hb' ((hlast b').mp h)
  · intro a h
    exact inv.others a fun b' hb' h1 => h b' hb' ((hlast b').mpr h1)
  · intro i hi
    obtain ⟨h1, h2, -⟩ := hwait i hi
    simp [rank, h1, h2, (all i hi).1]

/-! ## The number of steps -/

def count : Nat → (Nat → Nat) → Nat
  | 0, _ => 0
  | n + 1, f => count n f + f n

theorem count_le (n : Nat) (f g : Nat → Nat) (h : ∀ i, i < n → f i ≤ g i) : count n f ≤ count n g := by
  induction n with
  | zero => exact Nat.le_refl 0
  | succ n ih => exact Nat.add_le_add (ih fun i hi => h i (by omega)) (h n (by omega))

theorem count_lt (n : Nat) (f g : Nat → Nat) (h : ∀ i, i < n → f i ≤ g i) (j : Nat) (hj : j < n) (less : f j < g j) :
    count n f < count n g := by
  induction n with
  | zero => omega
  | succ n ih =>
    by_cases hn : j = n
    · subst hn
      exact Nat.add_lt_add_of_le_of_lt (count_le _ f g fun i hi => h i (by omega)) less
    · exact Nat.add_lt_add_of_lt_of_le (ih (fun i hi => h i (by omega)) (by omega)) (h n (by omega))

theorem count_const (n v : Nat) : count n (fun _ => v) = n * v := by
  induction n with
  | zero => simp [count]
  | succ n ih => rw [count, ih, Nat.succ_mul]

/-- An upper bound for the steps that are left. -/
def left (l : Launch) (c : World) : Nat :=
  count l.blocks fun b => count l.threads fun i => rank l (c.phases b) (c.threads b i)

theorem step_inv (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (k : Nat) (hk : l.threads = 2 ^ k) (c c' : World)
    (inv : Inv l m c) (step : l.grid.Step c c') : Inv l m c' ∧ left l c' < left l c := by
  cases step with
  | @turn b i _ hb hi can does =>
    obtain ⟨inv', hphases, t, hthreads, less⟩ := turn_inv l m fits k hk c c' inv b i hb hi can does
    refine ⟨inv', ?_⟩
    have hle : ∀ b' i', rank l (c'.phases b') (c'.threads b' i') ≤ rank l (c.phases b') (c.threads b' i') := by
      intro b' i'
      rw [hphases, hthreads]
      by_cases h : b' = b ∧ i' = i
      · obtain ⟨rfl, rfl⟩ := h; simpa [put] using Nat.le_of_lt less
      · simp [put, h]
    refine count_lt _ _ _ (fun b' _ => count_le _ _ _ fun i' _ => hle b' i') b hb ?_
    refine count_lt _ _ _ (fun i' _ => hle b i') i hi ?_
    rw [hphases, hthreads]
    simpa [put] using less
  | @release b n hb all =>
    have hpos : 0 < l.threads := by rw [hk]; exact Nat.two_pow_pos k
    obtain ⟨inv', less⟩ := release_inv l m c inv b n hb all
    refine ⟨inv', ?_⟩
    refine count_lt _ _ _ (fun b' _ => count_le _ _ _ fun i hi => ?_) b hb ?_
    · by_cases h : b' = b
      · subst h; simpa using Nat.le_of_lt (less i hi)
      · simp [h]
    · refine count_lt _ _ _ (fun i hi => ?_) 0 hpos ?_
      · simpa using Nat.le_of_lt (less i hi)
      · simpa using less 0 hpos

/-! ## No thread is stuck, and no two race -/

theorem can_turn (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (c : World) (inv : Inv l m c) (b i : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (can : (c.threads b i).CanGo) : ∃ c', l.grid.Turn c b i c' := by
  have hgoes := goes l m fits b i (c.phases b) hb hi _ (inv.thread b i hb hi) can
  have hN := fits.threads_le hb
  have hx := index_lt l b i hb hi
  have hinpLow := fits.inpLow
  have houtLow := fits.outLow
  have hinp := fits.inpAligned
  have hout := fits.outAligned
  have sharedAt : ∀ j, j < l.threads → l.grid.Leads (.shared (BitVec.ofNat 64 (j * 4))) .shared (j * 4) := by
    intro j hj
    have ha := toNat_mul _ j (by omega) hj
    have := Grid.Leads.shared (G := l.grid) (BitVec.ofNat 64 (j * 4)) (by omega)
      (by rw [ha]; show j * 4 + 4 ≤ 4 * l.threads; omega)
    rwa [ha] at this
  unfold Goes at hgoes
  split at hgoes
  case h_2 => exact hgoes.elim
  rename_i instr at_
  split at hgoes
  case h_2 => exact hgoes.elim
  rename_i act does
  cases act with
  | next t => exact ⟨_, .next at_ does⟩
  | load width addr f =>
    obtain ⟨rfl, ⟨rfl, -⟩ | ⟨j, v, rfl, hj, hwhich, -⟩⟩ := hgoes
    · have ha := toNat_add_mul l.inp _ _ hinpLow hx
      exact ⟨_, .loadGlobal at_ does (.global _ (by omega) (by omega) (Or.inl ⟨_, hx, ha⟩))⟩
    · have hvalue : c.shared b (j * 4) = some v := by
        rcases hwhich with ⟨rfl, hw, rfl⟩ | ⟨q, hq, rfl, ⟨rfl, hw⟩ | hle⟩
        · exact inv.written b j hb hj hw
        · exact inv.before b j q hb hj hq hw
        · exact inv.past b j q hb hj hq hle
      exact ⟨_, .loadShared at_ does (sharedAt j hj) hvalue⟩
  | store width addr v t =>
    obtain ⟨rfl, -, -, -, ⟨rfl, -⟩ | ⟨rfl, -⟩⟩ := hgoes
    · exact ⟨_, .storeShared at_ does (sharedAt i hi)⟩
    · have ha := toNat_add_mul l.out _ _ houtLow hb
      exact ⟨_, .storeGlobal at_ does (.global _ (by omega) (by omega) (Or.inr ⟨_, hb, ha⟩))⟩
  | atom => exact hgoes.elim

theorem can_step (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (c : World) (inv : Inv l m c) (b i : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (busy : (c.threads b i).done = false) : ∃ c', l.grid.Step c c' := by
  by_cases h : ∃ i', i' < l.threads ∧ (c.threads b i').CanGo
  · obtain ⟨i', hi', can⟩ := h
    obtain ⟨c', turn⟩ := can_turn l m fits c inv b i' hb hi' can
    exact ⟨c', .turn hb hi' can turn⟩
  have hwaits : ∀ i', i' < l.threads → (c.threads b i').done = false → (c.threads b i').waits = some 0 := by
    intro i' hi' hdone
    rcases (inv.thread b i' hb hi').waits with h1 | ⟨h1, -⟩
    · exact absurd ⟨i', hi', hdone, h1⟩ h
    · exact h1
  have hhalf := ((inv.thread b i hb hi).waiting (hwaits i hi busy)).2.2.2
  refine ⟨_, .release (n := 0) hb fun i' hi' => ?_⟩
  cases hdone : (c.threads b i').done with
  | false => exact ⟨rfl, hwaits i' hi' hdone⟩
  | true =>
    -- A thread returns only when no half is left, and one that waits has a half before it.
    have good := inv.thread b i' hb hi'
    have := good.here
    simp only [Here, good.done hdone] at this
    omega

theorem no_race (l : Launch) (fits : l.Fits) (x y : CtaAccessEvent) (hx : Allowed l x) (hy : Allowed l y) :
    ctaConflicts x y = false := by
  obtain ⟨xw, xd, b, i, hb, hi, xc, xt, hx⟩ := hx
  obtain ⟨yw, yd, b', i', hb', hi', yc, yt, hy⟩ := hy
  have hN := fits.threads_le hb
  have h1 := index_lt l b i hb hi
  have h2 := index_lt l b' i' hb' hi'
  have hinpLow := fits.inpLow
  have houtLow := fits.outLow
  have hapart := fits.apart
  have sameBlock : x.cta = y.cta ↔ b = b' := by
    rw [xc, yc, ← UInt32.toNat_inj, small_toNat _ (by omega), small_toNat _ (by omega)]
  have sameThread : x.threadIdx = y.threadIdx ↔ i = i' := by
    rw [xt, yt, ← UInt32.toNat_inj, small_toNat _ (by omega), small_toNat _ (by omega)]
  rw [Bool.eq_false_iff]
  intro h
  simp only [ctaConflicts, Bool.and_eq_true] at h
  obtain ⟨⟨near, over⟩, kinds⟩ := h
  simp only [CtaAccessEvent.overlaps, Bool.and_eq_true, decide_eq_true_eq, xw, yw] at over
  have near : (b = b' ∧ x.phase = y.phase ∧ x.space = y.space ∧ i ≠ i') ∨
      (b ≠ b' ∧ x.space = .global ∧ y.space = .global) := by
    simp only [ctaConcurrent, CtaAccessEvent.sameCta, xd, yd, beq_self_eq_true, Bool.true_and] at near
    by_cases hbb : b = b'
    · have := sameBlock.mpr hbb
      simp [this] at near
      exact Or.inl ⟨hbb, near.1.1, near.1.2, fun e => near.2 (sameThread.mpr e)⟩
    · have : ¬ x.cta = y.cta := fun e => hbb (sameBlock.mp e)
      simp [this] at near
      exact Or.inr ⟨hbb, near⟩
  rcases hx with ⟨sx, kx, ax⟩ | ⟨sx, kx, ix, ax⟩ | ⟨sx, kx, ax, px⟩ | ⟨sx, kx, j, hj, ax, px⟩ <;>
    rcases hy with ⟨sy, ky, ay⟩ | ⟨sy, ky, iy, ay⟩ | ⟨sy, ky, ay, py⟩ | ⟨sy, ky, j', hj', ay, py⟩ <;>
    simp [sx, sy, kx, ky, CtaAccessKind.isRead] at near kinds <;> try omega
  · rcases py with rfl | ⟨q, hq, hle⟩
    · omega
    · have := px q (by omega)
      omega
  · rcases px with rfl | ⟨q, hq, hle⟩
    · omega
    · have := py q (by omega)
      omega

theorem steps_inv (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (k : Nat) (hk : l.threads = 2 ^ k) (n : Nat)
    (c c' : World) (inv : Inv l m c) (steps : l.grid.Steps n c c') : Inv l m c' ∧ n + left l c' ≤ left l c := by
  induction steps with
  | none => exact ⟨inv, by omega⟩
  | more before last ih =>
    obtain ⟨inv', hn⟩ := ih inv
    obtain ⟨inv'', hlast⟩ := step_inv l m fits k hk _ _ inv' last
    exact ⟨inv'', by omega⟩

/-- **What `block_sums` does.** For every memory, every launch whose blocks have a power of two of threads and whose two
arrays are aligned and apart, and every state `c` that it can reach, in any order that its barriers allow:

1. no thread faults: one that neither waits nor has returned can do its next instruction;
2. the launch isn't stuck: while a thread hasn't returned, there is a next step;
3. it ends: no run is longer than the number given;
4. no two accesses so far are a data race;
5. once every thread has returned, the result has each block's sum, and nothing outside it has changed. -/
theorem block_sums (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (k : Nat) (hk : l.threads = 2 ^ k) (n : Nat)
    (c : World) (steps : l.grid.Steps n (World.start m) c) :
    (∀ b i, b < l.blocks → i < l.threads → (c.threads b i).CanGo → ∃ c', l.grid.Turn c b i c') ∧
    ((∃ b i, b < l.blocks ∧ i < l.threads ∧ (c.threads b i).done = false) → ∃ c', l.grid.Step c c') ∧
    n ≤ l.blocks * (l.threads * (32 * l.threads + 50)) ∧
    (∀ x ∈ c.trace, ∀ y ∈ c.trace, ctaConflicts x y = false) ∧
    ((∀ b i, b < l.blocks → i < l.threads → (c.threads b i).done = true) →
      (∀ b, b < l.blocks →
        c.memory (l.out.toNat + b * 4) = sum l.threads fun i => m (l.inp.toNat + (b * l.threads + i) * 4)) ∧
      ∀ a, (∀ b, b < l.blocks → a ≠ l.out.toNat + b * 4) → c.memory a = m a) := by
  obtain ⟨inv, hn⟩ := steps_inv l m fits k hk n _ _ (inv_start l m) steps
  have hpos : 0 < l.threads := by rw [hk]; exact Nat.two_pow_pos k
  refine ⟨can_turn l m fits c inv, ?_, ?_, ?_, fun hdone => ⟨fun b hb => ?_, fun a ha => ?_⟩⟩
  · intro ⟨b, i, hb, hi, busy⟩
    exact can_step l m fits c inv b i hb hi busy
  · have hstart : left l (World.start m) ≤ l.blocks * (l.threads * (32 * l.threads + 50)) := by
      rw [← count_const, ← count_const]
      refine count_le _ _ _ fun b _ => count_le _ _ _ fun i _ => ?_
      have : half l 0 = l.threads / 2 := by simp [half]
      simp only [World.start, rank]
      simp
      omega
    omega
  · exact fun x hx y hy => no_race l fits x y (inv.trace x hx) (inv.trace y hy)
  · exact inv.stored b hb ((inv.thread b 0 hb hpos).done (hdone b 0 hb hpos))
  · exact inv.others a fun b hb _ => ha b hb

/-- The hypotheses can be met: up to 2¹⁸ blocks of up to 2¹⁰ threads, with the result below the input. -/
theorem one_below_the_other (blocks threads : Nat) (hb : blocks ≤ 2 ^ 18) (ht : threads ≤ 2 ^ 10) :
    Launch.Fits { inp := 0x80000000, out := 0, blocks, threads } := by
  have := Nat.mul_le_mul hb ht
  constructor <;> simp <;> omega

#print axioms block_sums

end PTXModel.EmittedGroup.BlockSums
