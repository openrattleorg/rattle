-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedBlockSums
public import PTXModel.EmittedGroupSteps

/-!
The emitted `block_sums` and the counted integer reductions share a halving loop and the same
shared-memory, global-memory and access-trace invariants.
-/

@[expose] public section

namespace PTXModel.EmittedGroup.ReductionAlgebra

def fold {α : Type} (op : ReductionAlgebra α) : Nat → (Nat → α) → α
  | 0, _ => op.identity
  | n + 1, f => op.combine (fold op n f) (f n)

theorem leftIdentity {α : Type} (op : ReductionAlgebra α) (a : α) : op.combine op.identity a = a :=
  (op.comm _ _).trans (op.rightIdentity _)

theorem fold_congr {α : Type} (op : ReductionAlgebra α) (n : Nat) (f g : Nat → α)
    (h : ∀ i, i < n → f i = g i) : op.fold n f = op.fold n g := by
  induction n with
  | zero => rfl
  | succ n ih => rw [fold, fold, ih fun i hi => h i (by omega), h n (by omega)]

theorem fold_append {α : Type} (op : ReductionAlgebra α) (n k : Nat) (f : Nat → α) :
    op.fold (n + k) f = op.combine (op.fold n f) (op.fold k (fun i => f (i + n))) := by
  induction k with
  | zero => simp [fold, op.rightIdentity]
  | succ k ih => rw [← Nat.add_assoc, fold, fold, ih, op.assoc, Nat.add_comm n k]

theorem fold_combine {α : Type} (op : ReductionAlgebra α) (n : Nat) (f g : Nat → α) :
    op.fold n (fun i => op.combine (f i) (g i)) = op.combine (op.fold n f) (op.fold n g) := by
  induction n with
  | zero => simp [fold, op.rightIdentity]
  | succ n ih =>
    simp only [fold, ih]
    rw [op.assoc, ← op.assoc (op.fold n g), op.comm (op.fold n g) (f n),
      op.assoc (f n), ← op.assoc]

theorem fold_onBits (op : ReductionAlgebra UInt32) (n : Nat) (f : Nat → UInt32) :
    op.onBits.fold n (fun i => (f i).toBitVec) = (op.fold n f).toBitVec := by
  induction n with
  | zero => rfl
  | succ n ih =>
    change (op.combine (UInt32.ofBitVec (op.onBits.fold n (fun i => (f i).toBitVec))) (f n)).toBitVec = _
    rw [ih] <;> rfl

end PTXModel.EmittedGroup.ReductionAlgebra

namespace PTXModel.EmittedGroup.BlockSums

/-- What a host passes, and the shape of the grid. -/
structure Launch where
  inp : BitVec 64
  out : BitVec 64
  blocks : Nat
  threads : Nat

  /-- The counted kernels take a length argument. `block_sums` has no such argument. -/
  length : Option Nat := none
  kernel : Reduction32 := .sum

def Launch.inputWords (l : Launch) : Nat := l.length.getD (l.blocks * l.threads)

def Launch.runGrid (l : Launch) : Grid :=
  { code := if l.length.isSome then l.kernel.code else code, blocks := l.blocks, shared := 4 * l.threads,
    env := { args := (match l.length with
      | none => #[.u64 l.inp, .u64 l.out]
      | some n => #[.u64 l.inp, .u64 l.out, .u32 (UInt32.ofNat n)]), threads := l.threads },
    holds := fun a => (∃ x, x < l.inputWords ∧ a = l.inp.toNat + x * 4) ∨
      ∃ b, b < l.blocks ∧ a = l.out.toNat + b * 4 }

def Launch.grid (l : Launch) : Grid := { l with length := none }.runGrid

def Launch.offset (l : Launch) : Nat := if l.length.isSome then 5 else 0

def Launch.extra (l : Launch) : Nat := if l.length.isSome then l.kernel.join.extra else 0

def Launch.algebra (l : Launch) : ReductionAlgebra UInt32 :=
  if l.length.isSome then l.kernel.algebra else Reduction32.sum.algebra

def Launch.waitPc (l : Launch) : Nat := 25 + l.offset

def Launch.exitPc (l : Launch) : Nat := 51 + l.offset + l.extra

/-- Both arrays start at multiples of 4, end below 4 GiB and are apart. -/
structure Launch.Fits (l : Launch) : Prop where
  inpAligned : l.inp.toNat % 4 = 0
  outAligned : l.out.toNat % 4 = 0
  inpLow : l.inp.toNat + 4 * (l.blocks * l.threads) ≤ 2 ^ 32
  outLow : l.out.toNat + 4 * l.blocks ≤ 2 ^ 32
  apart : l.inp.toNat + 4 * (l.blocks * l.threads) ≤ l.out.toNat ∨ l.out.toNat + 4 * l.blocks ≤ l.inp.toNat

structure Launch.Ready (l : Launch) : Prop where
  inpAligned : l.inp.toNat % 4 = 0
  outAligned : l.out.toNat % 4 = 0
  inpLow : l.inp.toNat + 4 * l.inputWords ≤ 2 ^ 32
  outLow : l.out.toNat + 4 * l.blocks ≤ 2 ^ 32
  apart : l.inp.toNat + 4 * l.inputWords ≤ l.out.toNat ∨ l.out.toNat + 4 * l.blocks ≤ l.inp.toNat
  numbered : l.blocks * l.threads ≤ 2 ^ 32
  sharedLow : 0 < l.blocks → 4 * l.threads ≤ 2 ^ 32

theorem Launch.Fits.ready {l : Launch} (fits : l.Fits) : ({ l with length := none } : Launch).Ready := by
  have h := fits.inpLow
  refine ⟨fits.inpAligned, fits.outAligned, fits.inpLow, fits.outLow, fits.apart, ?_, fun hb => ?_⟩
  · show l.blocks * l.threads ≤ 2 ^ 32
    omega
  · have := Nat.le_mul_of_pos_left l.threads (show 0 < l.blocks from hb)
    show 4 * l.threads ≤ 2 ^ 32
    omega

def Launch.seed (l : Launch) (m : Nat → UInt32) (x : Nat) : UInt32 :=
  if x < l.inputWords then m (l.inp.toNat + x * 4) else l.algebra.identity

/-- `f 0 + … + f (n - 1)`, wrapping. -/
def sum : Nat → (Nat → UInt32) → UInt32
  | 0, _ => 0
  | n + 1, f => sum n f + f n

theorem fold_sum (n : Nat) (f : Nat → UInt32) : Reduction32.sum.algebra.fold n f = sum n f := by
  induction n with
  | zero => rfl
  | succ n ih =>
    change Reduction32.sum.algebra.fold n f + f n = sum n f + f n
    rw [ih]

/-! ## The numbers in shared memory -/

section
variable (l : Launch) (m : Nat → UInt32)

def half (j : Nat) : Nat := l.threads / 2 ^ (j + 1)

/-- What the shared cells of block `b` hold once every thread is through `j` rounds of the loop. -/
def level (b : Nat) : Nat → Nat → UInt32
  | 0, i => l.seed m (b * l.threads + i)
  | j + 1, i => if i < half l j then l.algebra.combine (level b j i) (level b j (i + half l j)) else level b j i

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

/-- A round halves the cells that count and preserves their reduction. -/
theorem level_fold (l : Launch) (m : Nat → UInt32) (b k : Nat) (hk : l.threads = 2 ^ k) (j : Nat) (hj : j ≤ k) :
    l.algebra.fold (2 ^ (k - j)) (level l m b j) = l.algebra.fold (2 ^ k) (level l m b 0) := by
  induction j with
  | zero => rfl
  | succ j ih =>
    have hhalf : half l j = 2 ^ (k - (j + 1)) := by
      rw [half, hk, Nat.pow_div hj (by omega)]
    have htwo : 2 ^ (k - j) = 2 ^ (k - (j + 1)) + 2 ^ (k - (j + 1)) := by
      rw [show k - j = k - (j + 1) + 1 by omega, Nat.pow_succ]; omega
    rw [← ih (by omega), htwo, l.algebra.fold_append, ← l.algebra.fold_combine]
    refine l.algebra.fold_congr _ _ _ fun i hi => ?_
    simp only [level, hhalf, hi, if_true]

/-- Once no half is left, cell 0 has the reduction of the block's numbers. -/
theorem level_zero (l : Launch) (m : Nat → UInt32) (b k j : Nat) (hk : l.threads = 2 ^ k) (h : half l j = 0) :
    level l m b j 0 = l.algebra.fold l.threads fun i => l.seed m (b * l.threads + i) := by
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
  have hs := level_fold l m b k hk k (Nat.le_refl k)
  have he := hstay (j - k)
  rw [show k + (j - k) = j by omega] at he
  rw [he, hk]
  simpa [ReductionAlgebra.fold, l.algebra.leftIdentity, level, hk] using hs

/-! ## One thread -/

section
variable (l : Launch) (m : Nat → UInt32) (b i : Nat)

/-- What the registers hold that the instruction at `t.pc` and those after it use, for thread `i` of block `b` after
`phase` barriers. -/
def HerePlain (phase : Nat) (t : Thread) : Prop :=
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

-- Counted kernels share the plain layout after the input guard. Compare-and-branch reductions
-- have four more instructions in each round and use one more predicate at the output guard.
def HereCounted (n phase : Nat) (t : Thread) : Prop :=
  let small (r v : Nat) := t.r r = UInt32.ofNat v
  let wide (r v : Nat) := t.rd r = .num (BitVec.ofNat 64 v)
  let x := b * l.threads + i
  let own := level l m b 0 i
  let rest (pc : Nat) := HerePlain l m b i phase
    { t with pc, r := fun r => t.r (r + 1), p := fun p => t.p (if p = 2 then l.kernel.join.outputPred else p + 1) }
  let selecting (s : Select32) (chosen : Bool → Prop) :=
    ∃ q, phase = q + 1 ∧ 0 < half l q ∧ small 9 (half l q) ∧ i < half l q ∧
      t.rd 10 = .shared (BitVec.ofNat 64 (i * 4)) ∧ t.r 10 = level l m b q i ∧
      t.r 12 = level l m b q (i + half l q) ∧ chosen (s.prefersRight (level l m b q i) (level l m b q (i + half l q)))
  match t.pc with
  | 0 | 1 | 2 | 3 | 4 | 6 => phase = 0
  | 5 => phase = 0 ∧ t.rd 2 = .offset 0
  | 7 => phase = 0 ∧ small 2 b
  | 8 => phase = 0 ∧ small 2 b ∧ small 3 l.threads
  | 9 => phase = 0 ∧ small 4 (b * l.threads)
  | 10 => phase = 0 ∧ small 4 (b * l.threads) ∧ small 5 i
  | 11 => phase = 0 ∧ small 6 x
  | 12 => phase = 0 ∧ small 6 x ∧ t.p 0 = decide (x < n)
  | 13 => phase = 0 ∧ x < n ∧ small 6 x
  | 14 => phase = 0 ∧ x < n ∧ wide 3 x
  | 15 => phase = 0 ∧ x < n ∧ wide 4 (x * 4)
  | 16 => phase = 0 ∧ x < n ∧ t.rd 5 = .num (l.inp + BitVec.ofNat 64 (x * 4))
  | 17 => phase = 0 ∧ t.r 7 = own
  | 18 => phase = 0 ∧ ¬ x < n
  | 45 => match l.kernel.join with
    | .add => rest 40
    | .select s => selecting s (· = t.p 3)
  | 46 => match l.kernel.join with
    | .add => rest 41
    | .select s => selecting s (· = true)
  | 47 => match l.kernel.join with
    | .add => rest 42
    | .select _ => rest 40
  | 48 => match l.kernel.join with
    | .add => rest 43
    | .select s => selecting s (· = false)
  | _ => rest (t.pc - 5 - (if 49 ≤ t.pc then l.kernel.join.extra else 0))

def Here (phase : Nat) (t : Thread) : Prop :=
  match l.length with
  | none => HerePlain l m b i phase t
  | some n => HereCounted l m b i n phase t

def Launch.tidPc (l : Launch) : Nat := if l.length.isSome then 4 else 3

def Launch.basePc (l : Launch) : Nat := l.tidPc + 2

structure Local (phase : Nat) (t : Thread) : Prop where
  block : t.block = b
  index : t.index = i
  inp : 1 ≤ t.pc → t.rd 0 = .num l.inp
  out : 2 ≤ t.pc → t.rd 1 = .num l.out
  tid : l.tidPc ≤ t.pc → t.r (l.tidPc - 3) = UInt32.ofNat i
  base : l.basePc ≤ t.pc → t.rd 2 = .shared 0
  length : ∀ n, l.length = some n → 3 ≤ t.pc → t.r 0 = UInt32.ofNat n
  waits : t.waits = none ∨ t.waits = some 0 ∧ t.pc = l.waitPc
  done : t.done = true → t.pc = l.exitPc
  here : Here l m b i phase t

/-- Whether the thread's own shared cell already has the number of this phase. -/
def wrote (phase : Nat) (t : Thread) : Bool :=
  if phase = 0 then 18 + l.offset ≤ t.pc
  else t.pc < l.waitPc || 41 + l.offset + l.extra ≤ t.pc || t.waits.isSome

/-- It falls with each step, so every run ends. -/
def rank (phase : Nat) (t : Thread) : Nat :=
  if t.done then 0
  else if t.pc < l.waitPc then 64 * half l phase + 50 + l.offset - t.pc
  else if t.pc = l.waitPc ∧ t.waits.isSome then 64 * half l phase + 25
  else if t.pc ≤ 41 + l.offset + l.extra then 64 * half l (phase - 1) + 49 + l.offset - t.pc
  else if t.pc = 42 + l.offset + l.extra then 64 * half l phase + 31
  else 69 + l.offset + l.extra - t.pc

/-- What an act does to the thread that does it. -/
structure Moves (phase : Nat) (t t' : Thread) : Prop where
  good : Local l m b i phase t'
  less : rank l phase t' < rank l phase t

/-- What the next instruction may ask for. -/
def Fine (phase : Nat) (t : Thread) : Act → Prop
  | .next t' => Moves l m b i phase t t' ∧ (i = 0 → (t'.pc = l.exitPc ↔ t.pc = l.exitPc)) ∧
    -- A thread past the half has nothing to write.
    (wrote l phase t' = wrote l phase t ∨ wrote l phase t' = true ∧ ∃ q, phase = q + 1 ∧ half l q ≤ i)
  | .load width addr k => width = 4 ∧
    ((b * l.threads + i < l.inputWords ∧ addr = .num (l.inp + BitVec.ofNat 64 ((b * l.threads + i) * 4)) ∧
        Moves l m b i phase t (k (level l m b 0 i).toUInt64) ∧
        ∀ v, wrote l phase (k v) = wrote l phase t ∧ (k v).pc ≠ l.exitPc ∧ t.pc ≠ l.exitPc) ∨
      ∃ j v, addr = .shared (BitVec.ofNat 64 (j * 4)) ∧ j < l.threads ∧
        ((j = i ∧ wrote l phase t = true ∧ v = level l m b phase i) ∨
          ∃ q, phase = q + 1 ∧ v = level l m b q j ∧ (j = i ∧ wrote l phase t = false ∨ half l q ≤ j)) ∧
        Moves l m b i phase t (k v.toUInt64) ∧
        wrote l phase (k v.toUInt64) = wrote l phase t ∧ (k v.toUInt64).pc ≠ l.exitPc ∧ t.pc ≠ l.exitPc)
  | .store width addr v t' => width = 4 ∧ Moves l m b i phase t t' ∧ t.pc ≠ l.exitPc ∧ wrote l phase t' = true ∧
    ((addr = .shared (BitVec.ofNat 64 (i * 4)) ∧ v.toUInt32 = level l m b phase i ∧ t'.pc ≠ l.exitPc ∧
        ∀ q, phase = q + 1 → i < half l q) ∨
      (addr = .num (l.out + BitVec.ofNat 64 (b * 4)) ∧ i = 0 ∧ t'.pc = l.exitPc ∧ half l phase = 0 ∧
        v.toUInt32 = level l m b phase 0 ∧ wrote l phase t = true))
  | .atom .. => False

end

theorem small_toNat (n : Nat) (h : n < 2 ^ 32) : (UInt32.ofNat n).toNat = n := by
  simp only [UInt32.toNat_ofNat']; omega

private theorem small_add (a b : Nat) : UInt32.ofNat a + UInt32.ofNat b = UInt32.ofNat (a + b) := by
  apply UInt32.toNat_inj.mp
  simpa only [UInt32.toNat_add, UInt32.toNat_ofNat'] using (Nat.add_mod a b (2 ^ 32)).symm

private theorem small_mul (a b : Nat) : UInt32.ofNat a * UInt32.ofNat b = UInt32.ofNat (a * b) := by
  apply UInt32.toNat_inj.mp
  simpa only [UInt32.toNat_mul, UInt32.toNat_ofNat'] using (Nat.mul_mod a b (2 ^ 32)).symm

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
      (2 ≤ t.pc → t.rd 1 = .num l.out) ∧ (l.tidPc ≤ t.pc → t.r (l.tidPc - 3) = UInt32.ofNat i) ∧
      (l.basePc ≤ t.pc → t.rd 2 = .shared 0) ∧ (∀ n, l.length = some n → 3 ≤ t.pc → t.r 0 = UInt32.ofNat n) ∧
      (t.waits = none ∨ t.waits = some 0 ∧ t.pc = l.waitPc) ∧
      (t.done = true → t.pc = l.exitPc) ∧ Here l m b i phase t :=
  ⟨fun h => ⟨h.block, h.index, h.inp, h.out, h.tid, h.base, h.length, h.waits, h.done, h.here⟩,
    fun ⟨h1, h2, h3, h4, h5, h6, h7, h8, h9, h10⟩ => ⟨h1, h2, h3, h4, h5, h6, h7, h8, h9, h10⟩⟩

theorem wide_small (n : Nat) (h : n < 2 ^ 32) :
    BitVec.ofNat 64 (UInt32.ofNat n).toNat = BitVec.ofNat 64 n := by rw [small_toNat n h]

/-- The next instruction of a thread is there, is no fault and asks only for what `Fine` allows. -/
def Goes (l : Launch) (m : Nat → UInt32) (b i phase : Nat) (t : Thread) : Prop :=
  match l.runGrid.code[t.pc]? with
  | some instr => match step l.runGrid.env t instr with
    | some act => Fine l m b i phase t act
    | none => False
  | none => False

set_option maxHeartbeats 16000000 in
theorem goes_plain (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (plain : l.length = none) (b i phase : Nat) (hb : b < l.blocks) (hi : i < l.threads)
    (t : Thread) (h : Local l m b i phase t) (can : t.CanGo) : Goes l m b i phase t := by
  obtain ⟨hblock, hindex, hinp, hout, htid, hbase, -, -, -, hhere⟩ := h
  obtain ⟨hdone, hwaits⟩ := can
  obtain ⟨block, index, pc, done, waits, p, r, rd, f⟩ := t
  simp only at hblock hindex hinp hout htid hbase hdone hwaits
  subst b i done waits
  have hx := index_lt l block index hb hi
  have hlow := fits.numbered
  have hread : block * l.threads + index < l.inputWords := by simpa [Launch.inputWords, plain] using hx
  have hshared := fits.sharedLow (by omega : 0 < l.blocks)
  have hN : l.threads < 2 ^ 32 := by omega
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
    simp [Here, plain, HerePlain, Nat.add_comm 52 n] at hhere
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
      | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl :
      pc = 0 ∨ pc = 1 ∨ pc = 2 ∨ pc = 3 ∨ pc = 4 ∨ pc = 5 ∨ pc = 6 ∨ pc = 7 ∨ pc = 8 ∨ pc = 9 ∨ pc = 10 ∨ pc = 11 ∨ pc
      = 12 ∨ pc = 13 ∨ pc = 14 ∨ pc = 15 ∨ pc = 16 ∨ pc = 17 ∨ pc = 18 ∨ pc = 19 ∨ pc = 20 ∨ pc = 21 ∨ pc = 22 ∨ pc =
      23 ∨ pc = 24 ∨ pc = 25 ∨ pc = 26 ∨ pc = 27 ∨ pc = 28 ∨ pc = 29 ∨ pc = 30 ∨ pc = 31 ∨ pc = 32 ∨ pc = 33 ∨ pc = 34
      ∨ pc = 35 ∨ pc = 36 ∨ pc = 37 ∨ pc = 38 ∨ pc = 39 ∨ pc = 40 ∨ pc = 41 ∨ pc = 42 ∨ pc = 43 ∨ pc = 44 ∨ pc = 45 ∨
      pc = 46 ∨ pc = 47 ∨ pc = 48 ∨ pc = 49 ∨ pc = 50 ∨ pc = 51 := by omega
  all_goals simp [Here, plain, HerePlain, Launch.tidPc, Launch.basePc] at hhere hinp hout htid hbase
  all_goals try obtain ⟨q, rfl, hq, hr, hhere⟩ := hhere
  all_goals try obtain ⟨q, rfl, hq, hr⟩ := hhere
  -- The three branches: 21, 26 and 44.
  rotate_left 21
  by_cases hc : 0 < half l phase
  rotate_left 6
  by_cases hc : index < half l q
  rotate_left 19
  by_cases hc : index = 0
  all_goals simp [Goes, code, step, plus, Thread.value, Thread.gets32, Launch.runGrid, Fine, wrote,
    Launch.waitPc, Launch.exitPc, Launch.offset, Launch.extra, *]
  all_goals try simp [moves_iff, local_iff, Here, HerePlain, rank, set, BitVec.ofNat_mul, BitVec.ofNat_add,
    Launch.tidPc, Launch.basePc, Launch.waitPc, Launch.exitPc, Launch.offset, Launch.extra, *]
  all_goals first
    | exact ⟨0, by simp, by omega, Or.inl (by omega)⟩
    | exact ⟨index, rfl, hi, rfl, Or.inl rfl⟩
    | exact ⟨index + half l q, by rw [BitVec.ofNat_add], half_add_lt l q index hhere.1, rfl, Or.inr (by omega)⟩
    | (simp [level, hhere.1, Launch.algebra, plain, Reduction32.algebra, Reduction32.sum, Join32.combine]; done)
    | (simp [level, Launch.seed, Launch.inputWords, *]; done)
    | have := half_add_lt l q index hhere.1
      rw [Nat.mod_eq_of_lt (by omega : index + half l q < 2 ^ 32), BitVec.ofNat_add]
      done
    | have := half_succ l q
      omega
    | omega

-- The numbered instruction cases now cover both the add and compare-and-branch layouts.
set_option maxHeartbeats 32000000 in
theorem goes_counted (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (n : Nat) (counted : l.length = some n) (b i phase : Nat) (hb : b < l.blocks) (hi : i < l.threads)
    (t : Thread) (h : Local l m b i phase t) (can : t.CanGo) : Goes l m b i phase t := by
  obtain ⟨hblock, hindex, hinp, hout, htid, hbase, hlen, -, -, hhere⟩ := h
  obtain ⟨hdone, hwaits⟩ := can
  obtain ⟨block, index, pc, done, waits, p, r, rd, f⟩ := t
  simp only at hblock hindex hinp hout htid hbase hdone hwaits
  subst b i done waits
  have hx := index_lt l block index hb hi
  have hlow := fits.numbered
  have hwords : l.inputWords = n := by simp [Launch.inputWords, counted]
  have hn : n < 2 ^ 32 := by have h := fits.inpLow; rw [hwords] at h; omega
  have hcompare : UInt32.ofNat (block * l.threads + index) < UInt32.ofNat n ↔
      block * l.threads + index < n := by
    simp only [UInt32.lt_iff_toNat_lt, small_toNat _ (by omega : block * l.threads + index < 2 ^ 32),
      small_toNat _ hn]
  have hshared := fits.sharedLow (by omega : 0 < l.blocks)
  have hN : l.threads < 2 ^ 32 := by omega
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
  have hpc : pc < 61 := by
    apply Nat.lt_of_not_le
    intro hge
    obtain ⟨d, rfl⟩ := Nat.exists_eq_add_of_le hge
    have hge : 49 ≤ d + 61 := by omega
    cases hj : l.kernel.join <;>
      simp [Here, counted, HereCounted, HerePlain, Nat.add_comm 61 d, hge, hj, Join32.extra] at hhere
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
      | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
      | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
      | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl :
      pc = 0 ∨ pc = 1 ∨ pc = 2 ∨ pc = 3 ∨ pc = 4 ∨ pc = 5 ∨ pc = 6 ∨ pc = 7 ∨ pc = 8 ∨ pc = 9
      ∨ pc = 10 ∨ pc = 11 ∨ pc = 12 ∨ pc = 13 ∨ pc = 14 ∨ pc = 15 ∨ pc = 16 ∨ pc = 17 ∨ pc = 18 ∨ pc = 19
      ∨ pc = 20 ∨ pc = 21 ∨ pc = 22 ∨ pc = 23 ∨ pc = 24 ∨ pc = 25 ∨ pc = 26 ∨ pc = 27 ∨ pc = 28 ∨ pc = 29
      ∨ pc = 30 ∨ pc = 31 ∨ pc = 32 ∨ pc = 33 ∨ pc = 34 ∨ pc = 35 ∨ pc = 36 ∨ pc = 37 ∨ pc = 38 ∨ pc = 39
      ∨ pc = 40 ∨ pc = 41 ∨ pc = 42 ∨ pc = 43 ∨ pc = 44 ∨ pc = 45 ∨ pc = 46 ∨ pc = 47 ∨ pc = 48 ∨ pc = 49
      ∨ pc = 50 ∨ pc = 51 ∨ pc = 52 ∨ pc = 53 ∨ pc = 54 ∨ pc = 55 ∨ pc = 56 ∨ pc = 57 ∨ pc = 58
      ∨ pc = 59 ∨ pc = 60 := by omega
  -- The input guard, loop head and working half; then the comparison and two possible output guards.
  rotate_left 12
  by_cases hc : block * l.threads + index < n
  rotate_left 15
  by_cases hc : 0 < half l phase
  rotate_left 6
  by_cases hc : index < half l (phase - 1)
  rotate_left 15
  by_cases pick : p 3 = true
  rotate_left 5
  by_cases hc : index = 0
  rotate_left 5
  by_cases hc : index = 0
  all_goals cases hj : l.kernel.join
  all_goals try simp [counted, Here, HereCounted, HerePlain, Launch.tidPc, Launch.basePc, hj, Join32.extra,
    Join32.outputPred] at hhere hinp hout htid hbase hlen
  all_goals try obtain ⟨q, rfl, hq, hr, hhere⟩ := hhere
  all_goals try obtain ⟨q, rfl, hq, hr⟩ := hhere
  all_goals try simp only [Nat.add_sub_cancel] at hc
  all_goals simp [Goes, Reduction32.code, Join32.instructions, Join32.outputPred, Join32.extra,
    ↓Select32.executes, step, plus, Thread.value, Thread.gets32, Launch.runGrid, Fine, wrote,
    Launch.waitPc, Launch.exitPc, Launch.offset, Launch.extra, *]
  all_goals try simp [moves_iff, local_iff, Here, HereCounted, HerePlain, rank, set, BitVec.ofNat_mul, BitVec.ofNat_add,
    Join32.outputPred, Join32.extra, Launch.tidPc, Launch.basePc, Launch.waitPc, Launch.exitPc, Launch.offset,
    Launch.extra, *]
  all_goals first
    | exact ⟨0, by simp, by omega, Or.inl (by omega)⟩
    | exact ⟨index, rfl, hi, rfl, Or.inl rfl⟩
    | exact ⟨index + half l q, by rw [BitVec.ofNat_add], half_add_lt l q index hhere.1, rfl, Or.inr (by omega)⟩
    | (simp [level, Launch.algebra, Reduction32.algebra, Join32.combine, *]; done)
    | (simp [level, Launch.seed, *]; done)
    | have := half_add_lt l q index hhere.1
      rw [Nat.mod_eq_of_lt (by omega : index + half l q < 2 ^ 32), BitVec.ofNat_add]
      done
    | have := half_succ l q
      omega
    | omega
    | simpa only [UInt32.ofNat_add, UInt32.ofNat_mul] using hcompare
    | (simp [level, Launch.seed, Launch.algebra, Reduction32.algebra, hwords, counted, Nat.not_lt.mpr hhere.2]; done)
    | exact (hc trivial).elim

theorem goes (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (b i phase : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (t : Thread) (h : Local l m b i phase t)
    (can : t.CanGo) : Goes l m b i phase t := by
  cases e : l.length with
  | none => exact goes_plain l m fits e b i phase hb hi t h can
  | some n => exact goes_counted l m fits n e b i phase hb hi t h can

/-! ## The launch -/

def total (l : Launch) (m : Nat → UInt32) (b : Nat) : UInt32 :=
  l.algebra.fold l.threads fun i => l.seed m (b * l.threads + i)

/-- The accesses that the kernel makes. -/
def Allowed (l : Launch) (e : CtaAccessEvent) : Prop :=
  e.width = 4 ∧ e.device = 0 ∧ ∃ b i, b < l.blocks ∧ i < l.threads ∧ e.cta = UInt32.ofNat b ∧
    e.threadIdx = UInt32.ofNat i ∧
    ((e.space = .global ∧ e.kind = .read ∧ b * l.threads + i < l.inputWords ∧ e.address.toNat = l.inp.toNat + (b * l.threads + i) * 4) ∨
      (e.space = .global ∧ e.kind = .write ∧ i = 0 ∧ e.address.toNat = l.out.toNat + b * 4) ∨
      (e.space = .shared ∧ e.kind = .write ∧ e.address.toNat = i * 4 ∧
        ∀ q, e.phase = q + 1 → i < half l q) ∨
      (e.space = .shared ∧ e.kind = .read ∧ ∃ j, j < l.threads ∧ e.address.toNat = j * 4 ∧
        (j = i ∨ ∃ q, e.phase = q + 1 ∧ half l q ≤ j)))

def OutputWrite (l : Launch) (b : Nat) (e : CtaAccessEvent) : Prop :=
  e.space = .global ∧ e.kind = .write ∧ e.address.toNat = l.out.toNat + b * 4

/-- What holds in every state of a launch. -/
structure Inv (l : Launch) (m : Nat → UInt32) (c : World) : Prop where
  thread : ∀ b i, b < l.blocks → i < l.threads → Local l m b i (c.phases b) (c.threads b i)
  written : ∀ b i, b < l.blocks → i < l.threads → wrote l (c.phases b) (c.threads b i) = true →
    c.shared b (i * 4) = some (level l m b (c.phases b) i)
  before : ∀ b i q, b < l.blocks → i < l.threads → c.phases b = q + 1 → wrote l (c.phases b) (c.threads b i) = false →
    c.shared b (i * 4) = some (level l m b q i)
  stored : ∀ b, b < l.blocks → (c.threads b 0).pc = l.exitPc →
    c.memory (l.out.toNat + b * 4) = total l m b ∧ ∃ e ∈ c.trace, OutputWrite l b e
  others : ∀ a, (∀ b, b < l.blocks → (c.threads b 0).pc = l.exitPc → a ≠ l.out.toNat + b * 4) → c.memory a = m a
  trace : ∀ e ∈ c.trace, Allowed l e

theorem inv_start (l : Launch) (m : Nat → UInt32) : Inv l m (World.start m) := by
  cases h : l.length <;> cases hj : l.kernel.join <;>
    constructor <;> simp [World.start, wrote, local_iff, Here, HerePlain, HereCounted,
      Launch.tidPc, Launch.basePc, Launch.waitPc, Launch.exitPc, Launch.offset, Launch.extra, Join32.extra, h, hj]

/-- The cells past the half stay what they are in a round. -/
theorem Inv.past {l : Launch} {m : Nat → UInt32} {c : World} (inv : Inv l m c) (b j q : Nat) (hb : b < l.blocks)
    (hj : j < l.threads) (hq : c.phases b = q + 1) (h : half l q ≤ j) :
    c.shared b (j * 4) = some (level l m b q j) := by
  cases hw : wrote l (c.phases b) (c.threads b j)
  · exact inv.before b j q hb hj hq hw
  · rw [inv.written b j hb hj hw, hq, level, if_neg (by omega)]

/-- A turn that changes no memory. -/
theorem Inv.moves {l : Launch} {m : Nat → UInt32} {c : World} (inv : Inv l m c) (b i : Nat) (hb : b < l.blocks)
    (hi : i < l.threads) (t : Thread) (trace : List CtaAccessEvent) (good : Local l m b i (c.phases b) t)
    (same : wrote l (c.phases b) t = wrote l (c.phases b) (c.threads b i) ∨
      wrote l (c.phases b) t = true ∧ ∃ q, c.phases b = q + 1 ∧ half l q ≤ i)
    (last : i = 0 → (t.pc = l.exitPc ↔ (c.threads b i).pc = l.exitPc))
    (includes : ∀ e ∈ c.trace, e ∈ trace) (allowed : ∀ e ∈ trace, Allowed l e) :
    Inv l m { c with threads := put c.threads b i t, trace } := by
  have hlast : ∀ b', (put c.threads b i t b' 0).pc = l.exitPc ↔ (c.threads b' 0).pc = l.exitPc := by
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
      simp only [put, eq_self, and_self, if_true] at hw
      rcases same with same | ⟨-, q, hq, hle⟩
      · exact inv.written b' i' hb hi (same ▸ hw)
      · show c.shared b' (i' * 4) = some (level l m b' (c.phases b') i')
        rw [inv.past b' i' q hb hi hq hle, hq, level, if_neg (by omega)]
    · simp only [put, h, if_false] at hw
      exact inv.written b' i' hb' hi' hw
  · intro b' i' q hb' hi' hq hw
    by_cases h : b' = b ∧ i' = i
    · obtain ⟨rfl, rfl⟩ := h
      simp only [put, eq_self, and_self, if_true] at hw
      rcases same with same | ⟨yes, -⟩
      · exact inv.before b' i' q hb hi hq (same ▸ hw)
      · rw [yes] at hw; cases hw
    · simp only [put, h, if_false] at hw
      exact inv.before b' i' q hb' hi' hq hw
  · intro b' hb' h
    obtain ⟨value, e, mem, write⟩ := inv.stored b' hb' ((hlast b').mp h)
    exact ⟨value, e, includes e mem, write⟩
  · intro a h
    exact inv.others a fun b' hb' h' => h b' hb' ((hlast b').mpr h')

theorem toNat_add_mul (p : BitVec 64) (n x : Nat) (h : p.toNat + 4 * n ≤ 2 ^ 32) (hx : x < n) :
    (p + BitVec.ofNat 64 (x * 4)).toNat = p.toNat + x * 4 := by
  rw [BitVec.toNat_add, BitVec.toNat_ofNat]
  omega

theorem toNat_mul (n x : Nat) (h : n ≤ 2 ^ 32) (hx : x < n) : (BitVec.ofNat 64 (x * 4)).toNat = x * 4 := by
  rw [BitVec.toNat_ofNat]
  omega

theorem Launch.Ready.threads_le {l : Launch} (fits : l.Ready) {b : Nat} (hb : b < l.blocks) :
    4 * l.threads ≤ 2 ^ 32 :=
  fits.sharedLow (by omega)

theorem Goes.fine {l : Launch} {m : Nat → UInt32} {b i phase : Nat} {t : Thread} (h : Goes l m b i phase t)
    {instr : Instr} {act : Act} (at_ : l.runGrid.code[t.pc]? = some instr) (does : step l.runGrid.env t instr = some act) :
    Fine l m b i phase t act := by
  simpa [Goes, at_, does] using h

theorem turn_inv (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (k : Nat) (hk : l.threads = 2 ^ k) (c c' : World)
    (inv : Inv l m c) (b i : Nat) (hb : b < l.blocks) (hi : i < l.threads) (can : (c.threads b i).CanGo)
    (turn : l.runGrid.Turn c b i c') :
    Inv l m c' ∧ c'.phases = c.phases ∧ ∃ t, c'.threads = put c.threads b i t ∧
      rank l (c.phases b) t < rank l (c.phases b) (c.threads b i) := by
  have hgoes := goes l m fits b i (c.phases b) hb hi _ (inv.thread b i hb hi) can
  have hN := fits.threads_le hb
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
    exact ⟨inv.moves b i hb hi t c.trace moves.good same last (fun _ h => h) inv.trace, rfl, t, rfl, moves.less⟩
  | @loadGlobal instr addr f a at_ does leads =>
    obtain ⟨-, ⟨hread, haddr, moves, keeps⟩ | ⟨j, v, haddr, -⟩⟩ := hgoes.fine at_ does
    · subst haddr
      cases leads
      have ha := toNat_add_mul l.inp _ _ hinpLow hread
      have hvalue : c.memory (l.inp + BitVec.ofNat 64 ((b * l.threads + i) * 4)).toNat = level l m b 0 i := by
        rw [ha, inv.others]
        · simp [level, Launch.seed, hread]
        · intro b' hb' _
          omega
      rw [hvalue]
      refine ⟨inv.moves b i hb hi _ _ moves.good (Or.inl (keeps _).1)
        (fun _ => ⟨fun h => absurd h (keeps _).2.1, fun h => absurd h (keeps 0).2.2⟩)
        (fun _ h => List.mem_cons_of_mem _ h) (allow _ ?_),
        rfl, _, rfl, moves.less⟩
      refine ⟨rfl, rfl, b, i, hb, hi, rfl, rfl, Or.inl ⟨rfl, rfl, hread, ?_⟩⟩
      simp only [World.event, ha]
      exact small_toNat _ (by omega)
    · subst haddr; cases leads
  | @loadShared instr addr f a w at_ does leads written =>
    obtain ⟨-, ⟨_, haddr, -⟩ | ⟨j, v, haddr, hj, hwhich, moves, keeps, hpc', hpc⟩⟩ := hgoes.fine at_ does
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
        (fun _ => ⟨fun h => absurd h hpc', fun h => absurd h hpc⟩)
        (fun _ h => List.mem_cons_of_mem _ h) (allow _ ?_), rfl, _, rfl, moves.less⟩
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
        simp [put, hw'] at h1
      · simp only [put, h, if_false] at h1
        exact inv.before b' i' q hb' hi' hq h1
    · intro b' hb' h1
      by_cases h : b' = b
      · subst b'
        refine ⟨?_, c.event b 0 .global (l.out.toNat + b * 4) .write, by simp, rfl, rfl, ?_⟩
        · simp only [hv]
          exact level_zero l m b k _ hk hzero
        · exact small_toNat _ (by omega)
      · simp only [hpast b' h] at h1
        have hne : ¬ l.out.toNat + b' * 4 = l.out.toNat + b * 4 := by omega
        obtain ⟨value, e, mem, write⟩ := inv.stored b' hb' h1
        exact ⟨by simpa only [hne, if_false] using value, e, List.mem_cons_of_mem _ mem, write⟩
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
    have hlast : ∀ b', (put c.threads b i t b' 0).pc = l.exitPc ↔ (c.threads b' 0).pc = l.exitPc := by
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
        simp [put, hw'] at h1
      · simp only [hcell b' i' h]
        simp only [put, h, if_false] at h1
        exact inv.before b' i' q hb' hi' hq h1
    · intro b' hb' h1
      obtain ⟨value, e, mem, write⟩ := inv.stored b' hb' ((hlast b').mp h1)
      exact ⟨value, e, List.mem_cons_of_mem _ mem, write⟩
    · intro a h
      exact inv.others a fun b' hb' h1 => h b' hb' ((hlast b').mpr h1)
    · exact ⟨rfl, rfl, b, i, hb, hi, rfl, rfl, Or.inr (Or.inr (Or.inl ⟨rfl, rfl, small_toNat _ (by omega), hhalf⟩))⟩
  | @atomGlobal instr addr change f a at_ does leads => exact (hgoes.fine at_ does).elim

/-- What a thread that waits knows. -/
theorem Local.waiting {l : Launch} {m : Nat → UInt32} {b i phase n : Nat} {t : Thread} (h : Local l m b i phase t)
    (w : t.waits = some n) : t.pc = l.waitPc ∧ t.waits = some 0 ∧ t.r (l.tidPc + 5) = UInt32.ofNat (half l phase) ∧ 0 < half l phase := by
  rcases h.waits with h1 | ⟨h1, h2⟩
  · rw [h1] at w; cases w
  · have := h.here
    refine ⟨h2, h1, ?_⟩
    cases hl : l.length <;>
      simpa [Here, HereCounted, HerePlain, Launch.waitPc, Launch.offset, Launch.tidPc, hl, h2, h1] using this

theorem release_inv (l : Launch) (m : Nat → UInt32) (c : World) (inv : Inv l m c) (b n : Nat) (hb : b < l.blocks)
    (all : ∀ i, i < l.threads → (c.threads b i).done = false ∧ (c.threads b i).waits = some n) :
    Inv l m { c with
      threads := fun b' i => if b' = b then { c.threads b i with waits := none } else c.threads b' i,
      phases := fun b' => if b' = b then c.phases b + 1 else c.phases b' } ∧
    ∀ i, i < l.threads →
      rank l (c.phases b + 1) { c.threads b i with waits := none } < rank l (c.phases b) (c.threads b i) := by
  have hwait := fun i hi => (inv.thread b i hb hi).waiting (all i hi).2
  have hold : ∀ i, i < l.threads → wrote l (c.phases b) (c.threads b i) = true := fun i hi => by
    obtain ⟨h1, h2, -⟩ := hwait i hi
    cases hl : l.length <;> simp [wrote, Launch.waitPc, Launch.offset, hl, h1, h2]
  have hlast : ∀ b', (if b' = b then { c.threads b 0 with waits := none } else c.threads b' 0).pc = l.exitPc ↔
      (c.threads b' 0).pc = l.exitPc := by
    intro b'
    by_cases h : b' = b
    · subst b'; simp
    · simp [h]
  refine ⟨⟨?_, ?_, ?_, ?_, ?_, inv.trace⟩, ?_⟩
  · intro b' i hb' hi
    by_cases h : b' = b
    · subst b'
      obtain ⟨h1, h2, h3, h4⟩ := hwait i hi
      have old := inv.thread b i hb hi
      simp only
      refine ⟨old.block, old.index, old.inp, old.out, old.tid, old.base, old.length, Or.inl rfl, old.done, ?_⟩
      cases hl : l.length <;>
        simp [Launch.tidPc, hl] at h3 <;>
        simp [Here, HereCounted, HerePlain, Launch.waitPc, Launch.offset, hl, h1, h3, h4]
    · simpa [h] using inv.thread b' i hb' hi
  · intro b' i hb' hi hw
    by_cases h : b' = b
    · subst b'
      cases hl : l.length <;> cases hj : l.kernel.join <;>
        simp [wrote, Launch.waitPc, Launch.offset, Launch.extra, Join32.extra, hl, hj, (hwait i hi).1] at hw
    · simp only [h, if_false] at hw ⊢
      exact inv.written b' i hb' hi hw
  · intro b' i q hb' hi hq hw
    by_cases h : b' = b
    · subst b'
      have same : q = c.phases b := (by simpa using hq : c.phases b = q).symm
      subst q
      exact inv.written b i hb hi (hold i hi)
    · simp only [h, if_false] at hw hq
      exact inv.before b' i q hb' hi hq hw
  · intro b' hb' h
    exact inv.stored b' hb' ((hlast b').mp h)
  · intro a h
    exact inv.others a fun b' hb' h1 => h b' hb' ((hlast b').mpr h1)
  · intro i hi
    obtain ⟨h1, h2, -⟩ := hwait i hi
    cases hl : l.length <;> cases hj : l.kernel.join <;>
      simp [rank, Launch.waitPc, Launch.offset, Launch.extra, Join32.extra, hl, hj, h1, h2, (all i hi).1] <;> omega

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

theorem step_inv (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (k : Nat) (hk : l.threads = 2 ^ k) (c c' : World)
    (inv : Inv l m c) (step : l.runGrid.Step c c') : Inv l m c' ∧ left l c' < left l c := by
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

theorem can_turn (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (c : World) (inv : Inv l m c) (b i : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (can : (c.threads b i).CanGo) : ∃ c', l.runGrid.Turn c b i c' := by
  have hgoes := goes l m fits b i (c.phases b) hb hi _ (inv.thread b i hb hi) can
  have hN := fits.threads_le hb
  have hinpLow := fits.inpLow
  have houtLow := fits.outLow
  have hinp := fits.inpAligned
  have hout := fits.outAligned
  have sharedAt : ∀ j, j < l.threads → l.runGrid.Leads (.shared (BitVec.ofNat 64 (j * 4))) .shared (j * 4) := by
    intro j hj
    have ha := toNat_mul _ j (by omega) hj
    have := Grid.Leads.shared (G := l.runGrid) (BitVec.ofNat 64 (j * 4)) (by omega)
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
    obtain ⟨rfl, ⟨hread, rfl, -⟩ | ⟨j, v, rfl, hj, hwhich, -⟩⟩ := hgoes
    · have ha := toNat_add_mul l.inp _ _ hinpLow hread
      exact ⟨_, .loadGlobal at_ does (.global _ (by omega) (by omega) (Or.inl ⟨_, hread, ha⟩))⟩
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

theorem can_step (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (c : World) (inv : Inv l m c) (b i : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (busy : (c.threads b i).done = false) : ∃ c', l.runGrid.Step c c' := by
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
    cases hl : l.length <;> cases hj : l.kernel.join <;>
      simp [Here, HereCounted, HerePlain, Launch.exitPc, Launch.offset, Launch.extra, Join32.extra, hl, hj,
        good.done hdone] at this <;> omega

theorem no_race (l : Launch) (fits : l.Ready) (x y : CtaAccessEvent) (hx : Allowed l x) (hy : Allowed l y) :
    ctaConflicts x y = false := by
  obtain ⟨xw, xd, b, i, hb, hi, xc, xt, hx⟩ := hx
  obtain ⟨yw, yd, b', i', hb', hi', yc, yt, hy⟩ := hy
  have hN := fits.threads_le hb
  have hinpLow := fits.inpLow
  have houtLow := fits.outLow
  have hapart := fits.apart
  have sameBlock : x.cta = y.cta ↔ b = b' := by
    rw [xc, yc, ← UInt32.toNat_inj, small_toNat b (by omega), small_toNat b' (by omega)]
  have sameThread : x.threadIdx = y.threadIdx ↔ i = i' := by
    rw [xt, yt, ← UInt32.toNat_inj, small_toNat i (by omega), small_toNat i' (by omega)]
  rw [Bool.eq_false_iff]
  intro h
  simp only [ctaConflicts, Bool.and_eq_true, and_assoc] at h
  obtain ⟨near, over, kinds⟩ := h
  simp only [CtaAccessEvent.overlaps, Bool.and_eq_true, decide_eq_true_eq, xw, yw] at over
  have near : (b = b' ∧ x.phase = y.phase ∧ x.space = y.space ∧ i ≠ i') ∨
      (b ≠ b' ∧ x.space = .global ∧ y.space = .global) := by
    simp only [ctaConcurrent, CtaAccessEvent.sameCta, xd, yd, beq_self_eq_true, Bool.true_and] at near
    by_cases hbb : b = b'
    · have := sameBlock.mpr hbb
      simp [this, and_assoc] at near
      exact Or.inl ⟨hbb, near.1, near.2.1, fun e => near.2.2 (sameThread.mpr e)⟩
    · have : ¬ x.cta = y.cta := fun e => hbb (sameBlock.mp e)
      simp [this] at near
      exact Or.inr ⟨hbb, near⟩
  rcases hx with ⟨sx, kx, hreadx, ax⟩ | ⟨sx, kx, ix, ax⟩ | ⟨sx, kx, ax, px⟩ | ⟨sx, kx, j, hj, ax, px⟩ <;>
    rcases hy with ⟨sy, ky, hready, ay⟩ | ⟨sy, ky, iy, ay⟩ | ⟨sy, ky, ay, py⟩ | ⟨sy, ky, j', hj', ay, py⟩ <;>
    simp [sx, sy, kx, ky, CtaAccessKind.isRead, atomicsFit] at near kinds <;> try omega
  · rcases py with rfl | ⟨q, hq, hle⟩
    · omega
    · have := px q (by omega)
      omega
  · rcases px with rfl | ⟨q, hq, hle⟩
    · omega
    · have := py q (by omega)
      omega

theorem steps_inv (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (k : Nat) (hk : l.threads = 2 ^ k) (n : Nat)
    (c c' : World) (inv : Inv l m c) (steps : l.runGrid.Steps n c c') : Inv l m c' ∧ n + left l c' ≤ left l c := by
  induction steps with
  | none => exact ⟨inv, by omega⟩
  | more before last ih =>
    obtain ⟨inv', hn⟩ := ih inv
    obtain ⟨inv'', hlast⟩ := step_inv l m fits k hk _ _ inv' last
    exact ⟨inv'', by omega⟩

/-- For every ready reduction launch whose blocks have a power of two of threads, and every state
`c` that it can reach, in any order that its barriers allow:

1. no thread faults: one that neither waits nor has returned can do its next instruction;
2. the launch isn't stuck: while a thread hasn't returned, there is a next step;
3. it ends: no run is longer than the number given;
4. no two accesses so far are a data race;
5. once every thread has returned, each block's output holds its reduction and all other cells have their initial value. -/
theorem reduction (l : Launch) (m : Nat → UInt32) (fits : l.Ready) (k : Nat) (hk : l.threads = 2 ^ k) (n : Nat)
    (c : World) (steps : l.runGrid.Steps n (World.start m) c) :
    (∀ b i, b < l.blocks → i < l.threads → (c.threads b i).CanGo → ∃ c', l.runGrid.Turn c b i c') ∧
    ((∃ b i, b < l.blocks ∧ i < l.threads ∧ (c.threads b i).done = false) → ∃ c', l.runGrid.Step c c') ∧
    n ≤ l.blocks * (l.threads * (32 * l.threads + 50 + l.offset)) ∧
    (∀ x ∈ c.trace, ∀ y ∈ c.trace, ctaConflicts x y = false) ∧
    ((∀ b i, b < l.blocks → i < l.threads → (c.threads b i).done = true) →
      (∀ b, b < l.blocks →
        c.memory (l.out.toNat + b * 4) = total l m b) ∧
      ∀ a, (∀ b, b < l.blocks → a ≠ l.out.toNat + b * 4) → c.memory a = m a) := by
  obtain ⟨inv, hn⟩ := steps_inv l m fits k hk n _ _ (inv_start l m) steps
  have hpos : 0 < l.threads := by rw [hk]; exact Nat.two_pow_pos k
  refine ⟨can_turn l m fits c inv, ?_, ?_, ?_, fun hdone => ⟨fun b hb => ?_, fun a ha => ?_⟩⟩
  · intro ⟨b, i, hb, hi, busy⟩
    exact can_step l m fits c inv b i hb hi busy
  · have hstart : left l (World.start m) ≤ l.blocks * (l.threads * (32 * l.threads + 50 + l.offset)) := by
      rw [← count_const, ← count_const]
      refine count_le _ _ _ fun b _ => count_le _ _ _ fun i _ => ?_
      have : half l 0 = l.threads / 2 := by simp [half]
      cases h : l.length <;> simp [World.start, rank, Launch.waitPc, Launch.offset, h] <;> omega
    omega
  · exact fun x hx y hy => no_race l fits x y (inv.trace x hx) (inv.trace y hy)
  · exact (inv.stored b hb ((inv.thread b 0 hb hpos).done (hdone b 0 hb hpos))).1
  · exact inv.others a fun b hb _ => ha b hb

/-- The original kernel reads all the lanes of every block. -/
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
  let plain := { l with length := none }
  obtain ⟨turn, progress, bound, races, post⟩ := reduction plain m fits.ready k hk n c steps
  refine ⟨turn, progress, bound, races, fun done => ?_⟩
  obtain ⟨outputs, others⟩ := post done
  refine ⟨fun b hb => (outputs b hb).trans ?_, others⟩
  change Reduction32.sum.algebra.fold l.threads (fun i => plain.seed m (b * l.threads + i)) = _
  rw [fold_sum]
  apply sum_congr
  intro i hi
  have hx := index_lt l b i hb hi
  simp [plain, Launch.seed, Launch.inputWords, hx]

/-- The hypotheses can be met: up to 2¹⁸ blocks of up to 2¹⁰ threads, with the result below the input. -/
theorem one_below_the_other (blocks threads : Nat) (hb : blocks ≤ 2 ^ 18) (ht : threads ≤ 2 ^ 10) :
    Launch.Fits { inp := 0x80000000, out := 0, blocks, threads } := by
  have := Nat.mul_le_mul hb ht
  constructor <;> simp <;> omega

#print axioms block_sums

end PTXModel.EmittedGroup.BlockSums

namespace PTXModel.EmittedGroup

open BlockSums (Launch sum fold_sum total)

/-- The ABI arguments, geometry, code and allowed memory of a counted launch. -/
def Reduction32.launch (op : Reduction32) (inp out : BitVec 64) (blocks threads length : Nat) : Launch :=
  { inp, out, blocks, threads, length := some length, kernel := op }

/-- The ABI arguments, geometry, code and allowed memory for a launch of the emitted `sum_u32`. -/
def sumU32Launch (inp out : BitVec 64) (blocks threads length : Nat) : Launch :=
  Reduction32.sum.launch inp out blocks threads length

def LaunchDone (l : Launch) (c : World) : Prop :=
  ∀ b i, b < l.blocks → i < l.threads → (c.threads b i).done = true

private theorem fold_pad (op : ReductionAlgebra UInt32) (n k : Nat) (h : n ≤ k) (f : Nat → UInt32) :
    op.fold k (fun i => if i < n then f i else op.identity) = op.fold n f := by
  induction k with
  | zero =>
    have hn : n = 0 := by omega
    subst n
    rfl
  | succ k ih =>
    by_cases hn : n = k + 1
    · subst n
      exact op.fold_congr _ _ _ fun i hi => if_pos hi
    · rw [ReductionAlgebra.fold, if_neg (show ¬ k < n by omega), op.rightIdentity]
      exact ih (by omega)

private theorem total_eq_slice (op : Reduction32) (inp out : BitVec 64) (blocks threads length : Nat)
    (m : Nat → UInt32) (b : Nat) :
    total (op.launch inp out blocks threads length) m b =
      op.algebra.fold (min threads (length - b * threads)) (fun i => m (inp.toNat + (b * threads + i) * 4)) := by
  let take := min threads (length - b * threads)
  have ht : take ≤ threads := Nat.min_le_left _ _
  change op.algebra.fold threads (fun i => if b * threads + i < length then
    m (inp.toNat + (b * threads + i) * 4) else op.algebra.identity) = op.algebra.fold take _
  rw [← fold_pad op.algebra take threads ht]
  refine op.algebra.fold_congr _ _ _ fun i hi => ?_
  have h : b * threads + i < length ↔ i < take := by
    dsimp [take]
    omega
  simp only [h]

/-- Every finite prefix of every schedule for emitted `sum_u32` is safe and bounded. Each output of a completed
launch is the wrapped sum of its actual slice. In particular, the sum of an empty slice is zero. -/
theorem sum_u32 (inp out : BitVec 64) (blocks k length : Nat) (m : Nat → UInt32)
    (l : Launch) (layout : l = sumU32Launch inp out blocks (2 ^ k) length)
    (ready : l.Ready) (_covers : length ≤ blocks * 2 ^ k)
    (n : Nat) (c : World) (steps : l.runGrid.Steps n (World.start m) c) :
    (∀ b i, b < blocks → i < 2 ^ k → (c.threads b i).CanGo → ∃ c', l.runGrid.Turn c b i c') ∧
    ((∃ b i, b < blocks ∧ i < 2 ^ k ∧ (c.threads b i).done = false) → ∃ c', l.runGrid.Step c c') ∧
    n ≤ blocks * (2 ^ k * (32 * 2 ^ k + 55)) ∧
    (∀ x ∈ c.trace, ∀ y ∈ c.trace, ctaConflicts x y = false) ∧
    (∀ a, (∀ b, b < blocks → a ≠ out.toNat + b * 4) → c.memory a = m a) ∧
    (∀ i, i < length → c.memory (inp.toNat + i * 4) = m (inp.toNat + i * 4)) ∧
    (LaunchDone l c → ∀ b, b < blocks →
      (∃ e ∈ c.trace, BlockSums.OutputWrite l b e) ∧ c.memory (out.toNat + b * 4) =
        sum (min (2 ^ k) (length - b * 2 ^ k)) (fun i => m (inp.toNat + (b * 2 ^ k + i) * 4))) := by
  subst l
  let l := sumU32Launch inp out blocks (2 ^ k) length
  change l.runGrid.Steps n (World.start m) c at steps
  have ready' : l.Ready := ready
  obtain ⟨inv, _⟩ := BlockSums.steps_inv l m ready' k rfl n _ _ (BlockSums.inv_start l m) steps
  obtain ⟨turn, progress, bound, races, post⟩ := BlockSums.reduction l m ready' k rfl n c steps
  have frame : ∀ a, (∀ b, b < blocks → a ≠ out.toNat + b * 4) → c.memory a = m a :=
    fun a h => inv.others a (fun b hb _ => h b hb)
  refine ⟨turn, progress, by simpa [l, sumU32Launch, Reduction32.launch, Launch.offset] using bound, races, frame, ?_, ?_⟩
  · intro i hi
    apply frame
    intro b hb
    have apart : inp.toNat + 4 * length ≤ out.toNat ∨ out.toNat + 4 * blocks ≤ inp.toNat := ready'.apart
    omega
  · intro done b hb
    have zero : 0 < l.threads := Nat.two_pow_pos k
    have terminal := (inv.thread b 0 hb zero).done (done b 0 hb zero)
    refine ⟨(inv.stored b hb terminal).2, ((post done).1 b hb).trans ?_⟩
    exact (total_eq_slice Reduction32.sum inp out blocks (2 ^ k) length m b).trans (fold_sum _ _)

/-- A schedule prefix of a counted reduction can always be extended to a completed execution. -/
theorem Reduction32.finishes (op : Reduction32) (inp out : BitVec 64) (blocks k length : Nat) (m : Nat → UInt32)
    (l : Launch) (layout : l = op.launch inp out blocks (2 ^ k) length)
    (ready : l.Ready) (n : Nat) (c : World) (steps : l.runGrid.Steps n (World.start m) c) :
    ∃ more final, l.runGrid.Steps more c final ∧ LaunchDone l final := by
  subst l
  let l := op.launch inp out blocks (2 ^ k) length
  have ready' : l.Ready := ready
  have extend (fuel : Nat) : ∀ n c, l.runGrid.Steps n (World.start m) c → BlockSums.left l c ≤ fuel →
      ∃ more final, l.runGrid.Steps more c final ∧ LaunchDone l final := by
    induction fuel <;> intro n c path bound
    all_goals by_cases done : LaunchDone l c
    all_goals try exact ⟨0, c, .none c, done⟩
    all_goals
      have busy : ∃ b i, b < l.blocks ∧ i < l.threads ∧ (c.threads b i).done = false := by
        apply Classical.byContradiction
        intro noBusy
        apply done
        intro b i hb hi
        cases hd : (c.threads b i).done with
        | true => rfl
        | false => exact (noBusy ⟨b, i, hb, hi, hd⟩).elim
      obtain ⟨inv, _⟩ := BlockSums.steps_inv l m ready' k rfl n _ _ (BlockSums.inv_start l m) path
      obtain ⟨b, i, hb, hi, waiting⟩ := busy
      obtain ⟨next, step⟩ := BlockSums.can_step l m ready' c inv b i hb hi waiting
      have less := (BlockSums.step_inv l m ready' k rfl c next inv step).2
    · omega
    · rename_i fuel ih _
      obtain ⟨more, final, extended, completed⟩ := ih (n + 1) next (.more path step) (by omega)
      exact ⟨1 + more, final, Grid.Steps.append (.more (.none c) step) extended, completed⟩
  exact extend _ n c steps (Nat.le_refl _)

theorem sum_u32_finishes (inp out : BitVec 64) (blocks k length : Nat) (m : Nat → UInt32)
    (l : Launch) (layout : l = sumU32Launch inp out blocks (2 ^ k) length)
    (ready : l.Ready) (n : Nat) (c : World) (steps : l.runGrid.Steps n (World.start m) c) :
    ∃ more final, l.runGrid.Steps more c final ∧ LaunchDone l final :=
  Reduction32.sum.finishes inp out blocks k length m l layout ready n c steps

/-! ## Repeated launches -/

private theorem blocks_cover {threads : Nat} (pos : 0 < threads) (n : Nat) :
    n ≤ reductionBlocks threads n * threads := by
  have hmod := Nat.mod_lt (n + threads - 1) pos
  have hdiv := Nat.mod_add_div (n + threads - 1) threads
  have hmul := Nat.mul_le_mul_right threads (Nat.le_max_right 1 ((n + threads - 1) / threads))
  rw [Nat.mul_comm threads ((n + threads - 1) / threads)] at hdiv
  unfold reductionBlocks
  omega

private theorem blocks_shrink {threads n : Nat} (wide : 1 < threads) (again : reductionBlocks threads n ≠ 1) :
    reductionBlocks threads n < n := by
  let q := (n + threads - 1) / threads
  have hq : reductionBlocks threads n = q ∧ 2 ≤ q := by
    change max 1 q ≠ 1 at again
    have h : 1 < q := by omega
    exact ⟨Nat.max_eq_right (by omega), by omega⟩
  have hdiv : (n + threads - 1) % threads + threads * q = n + threads - 1 := Nat.mod_add_div _ _
  have hmul := Nat.mul_le_mul_right (q - 1) (show 2 ≤ threads by omega)
  have hsplit : threads * q = threads + threads * (q - 1) := by
    obtain ⟨p, hp⟩ : ∃ p, q = p + 1 := ⟨q - 1, by omega⟩
    rw [hp, Nat.mul_add, Nat.mul_one, Nat.add_sub_cancel, Nat.add_comm]
  rw [hq.1]
  omega

/-- A pass receives the length and the input cells and gives back the output cells. The host launches
even for an empty input, stops on a single output, and otherwise supplies all of a pass's outputs
as the next input. Cells outside the given length are ignored. -/
def reductionHost (threads : Nat) (wide : 1 < threads) (pass : Nat → (Nat → UInt32) → Nat → UInt32)
    (n : Nat) (values : Nat → UInt32) : UInt32 :=
  let blocks := reductionBlocks threads n
  let next := pass n values
  if _h : blocks = 1 then next 0 else reductionHost threads wide pass blocks next
termination_by n
decreasing_by exact blocks_shrink wide _h

/-- A pass is realized by a completed execution of the emitted kernel for these input cells. -/
def Reduction32.Pass (op : Reduction32) (inp out : BitVec 64) (threads : Nat)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32)
    (n : Nat) (values : Nat → UInt32) : Prop :=
  let l := op.launch inp out (reductionBlocks threads n) threads n
  l.Ready ∧ ∃ m c steps, (∀ i, i < n → m (inp.toNat + i * 4) = values i) ∧
    l.runGrid.Steps steps (World.start m) c ∧ LaunchDone l c ∧
    ∀ b, b < l.blocks → pass n values b = c.memory (out.toNat + b * 4)

private theorem fold_blocks (op : ReductionAlgebra UInt32) (threads blocks : Nat) (f : Nat → UInt32) :
    op.fold blocks (fun b => op.fold threads (fun i => f (b * threads + i))) = op.fold (blocks * threads) f := by
  induction blocks with
  | zero => simp [ReductionAlgebra.fold]
  | succ b ih =>
    rw [Nat.succ_mul, op.fold_append (b * threads) threads f, ReductionAlgebra.fold, ih]
    apply congrArg (op.combine (op.fold (b * threads) f))
    exact op.fold_congr _ _ _ fun i _ => by rw [Nat.add_comm i (b * threads)]

private theorem fold_pass (op : Reduction32) (inp out : BitVec 64) (k n : Nat)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32) (values : Nat → UInt32)
    (run : op.Pass inp out (2 ^ k) pass n values) :
    op.algebra.fold (reductionBlocks (2 ^ k) n) (pass n values) = op.algebra.fold n values := by
  let threads := 2 ^ k
  let blocks := reductionBlocks threads n
  let l := op.launch inp out blocks threads n
  let padded (i : Nat) := if i < n then values i else op.algebra.identity
  have covers : n ≤ blocks * threads := blocks_cover (Nat.two_pow_pos k) n
  obtain ⟨ready, m, c, steps, input, path, done, result⟩ := run
  have outputs := (BlockSums.reduction l m ready k rfl steps c path).2.2.2.2 done
  calc
    op.algebra.fold blocks (pass n values) =
        op.algebra.fold blocks (fun b => op.algebra.fold threads (fun i => padded (b * threads + i))) := by
      refine op.algebra.fold_congr _ _ _ fun b hb => (result b hb).trans ((outputs.1 b hb).trans ?_)
      refine op.algebra.fold_congr _ _ _ fun i _ => ?_
      change (if b * threads + i < n then m (inp.toNat + (b * threads + i) * 4) else op.algebra.identity) = _
      by_cases h : b * threads + i < n
      · simp [padded, h, input _ h]
      · simp [padded, h]
    _ = op.algebra.fold (blocks * threads) padded := fold_blocks op.algebra threads blocks padded
    _ = op.algebra.fold n values := fold_pad op.algebra _ _ covers _

/-- Any choices of completed schedules for the passes give the same fold. -/
theorem Reduction32.host (op : Reduction32) (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32) (values : Nat → UInt32)
    (runs : ∀ n, n ≤ length → ∀ v, op.Pass inp out (2 ^ k) pass n v) :
    reductionHost (2 ^ k) wide pass length values = op.algebra.fold length values := by
  have correct (n : Nat) : n ≤ length → ∀ v, reductionHost (2 ^ k) wide pass n v = op.algebra.fold n v := by
    induction n using Nat.strongRecOn
    rename_i n ih
    intro hn v
    have pass_fold := fold_pass op inp out k n pass v (runs n hn v)
    rw [reductionHost]
    split
    next one =>
      simpa [one, ReductionAlgebra.fold, op.algebra.leftIdentity] using pass_fold
    next again =>
      have smaller := blocks_shrink wide again
      rw [ih _ smaller (by omega) (pass n v)]
      exact pass_fold
  exact correct length (Nat.le_refl _) values

/-- Suitable buffers at each length suffice to realize the host by completed emitted launches. -/
theorem Reduction32.host_exists (op : Reduction32) (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (ready : ∀ n, n ≤ length → (op.launch inp out (reductionBlocks (2 ^ k) n) (2 ^ k) n).Ready) :
    ∃ pass, (∀ n, n ≤ length → ∀ v, op.Pass inp out (2 ^ k) pass n v) ∧
      ∀ values, reductionHost (2 ^ k) wide pass length values = op.algebra.fold length values := by
  let initial (v : Nat → UInt32) : Nat → UInt32 := fun a => v ((a - inp.toNat) / 4)
  have reaches (n : Nat) (hn : n ≤ length) (v : Nat → UInt32) :
      let l := op.launch inp out (reductionBlocks (2 ^ k) n) (2 ^ k) n
      ∃ c steps, l.runGrid.Steps steps (World.start (initial v)) c ∧ LaunchDone l c := by
    obtain ⟨steps, c, path, done⟩ :=
      op.finishes inp out _ k n (initial v) _ rfl (ready n hn) 0 _ (.none _)
    exact ⟨c, steps, path, done⟩
  let pass (n : Nat) (v : Nat → UInt32) (b : Nat) : UInt32 :=
    if h : n ≤ length then (Classical.choose (reaches n h v)).memory (out.toNat + b * 4) else op.algebra.identity
  have runs (n : Nat) (h : n ≤ length) (v : Nat → UInt32) : op.Pass inp out (2 ^ k) pass n v := by
    obtain ⟨steps, path, done⟩ := Classical.choose_spec (reaches n h v)
    refine ⟨ready n h, initial v, Classical.choose (reaches n h v), steps, ?_, path, done, ?_⟩
    · intro i _
      simp [initial]
    · intro b _
      simp [pass, h]
  exact ⟨pass, runs, fun v => op.host inp out k length wide pass v runs⟩

def sumU32Host := reductionHost

def SumU32Pass := Reduction32.sum.Pass

/-- Any choices of completed schedules for the passes give the same wrapped sum. -/
theorem sum_u32_host (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32) (values : Nat → UInt32)
    (runs : ∀ n, n ≤ length → ∀ v, SumU32Pass inp out (2 ^ k) pass n v) :
    sumU32Host (2 ^ k) wide pass length values = sum length values := by
  simpa only [sumU32Host, fold_sum] using Reduction32.sum.host inp out k length wide pass values runs

/-- Suitable buffers at each length suffice to realize the host by completed emitted launches. -/
theorem sum_u32_host_exists (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (ready : ∀ n, n ≤ length → (sumU32Launch inp out (reductionBlocks (2 ^ k) n) (2 ^ k) n).Ready) :
    ∃ pass, (∀ n, n ≤ length → ∀ v, SumU32Pass inp out (2 ^ k) pass n v) ∧
      ∀ values, sumU32Host (2 ^ k) wide pass length values = sum length values := by
  simpa only [SumU32Pass, sumU32Host, fold_sum] using Reduction32.sum.host_exists inp out k length wide ready

/-- Repeated launches of `least_u32` give the unsigned minimum, or `0xFFFFFFFF` for length zero. -/
theorem least_u32_host (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32) (values : Nat → UInt32)
    (runs : ∀ n, n ≤ length → ∀ v, leastU32.Pass inp out (2 ^ k) pass n v) :
    (reductionHost (2 ^ k) wide pass length values).toBitVec =
      leastU32.algebra.onBits.fold length (fun i => (values i).toBitVec) := by
  rw [leastU32.algebra.fold_onBits, leastU32.host inp out k length wide pass values runs]

/-- Repeated launches of `greatest_u32` give the unsigned maximum, or zero for length zero. -/
theorem greatest_u32_host (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32) (values : Nat → UInt32)
    (runs : ∀ n, n ≤ length → ∀ v, greatestU32.Pass inp out (2 ^ k) pass n v) :
    (reductionHost (2 ^ k) wide pass length values).toBitVec =
      greatestU32.algebra.onBits.fold length (fun i => (values i).toBitVec) := by
  rw [greatestU32.algebra.fold_onBits, greatestU32.host inp out k length wide pass values runs]

/-- Repeated launches of `least_i32` give the signed minimum, or the bits of `i32::MAX` for length zero. -/
theorem least_i32_host (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32) (values : Nat → UInt32)
    (runs : ∀ n, n ≤ length → ∀ v, leastI32.Pass inp out (2 ^ k) pass n v) :
    (reductionHost (2 ^ k) wide pass length values).toBitVec =
      leastI32.algebra.onBits.fold length (fun i => (values i).toBitVec) := by
  rw [leastI32.algebra.fold_onBits, leastI32.host inp out k length wide pass values runs]

/-- Repeated launches of `greatest_i32` give the signed maximum, or the bits of `i32::MIN` for length zero. -/
theorem greatest_i32_host (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32) (values : Nat → UInt32)
    (runs : ∀ n, n ≤ length → ∀ v, greatestI32.Pass inp out (2 ^ k) pass n v) :
    (reductionHost (2 ^ k) wide pass length values).toBitVec =
      greatestI32.algebra.onBits.fold length (fun i => (values i).toBitVec) := by
  rw [greatestI32.algebra.fold_onBits, greatestI32.host inp out k length wide pass values runs]

/-- A left fold of signed wrapping addition. -/
def sumI32 : Nat → (Nat → Int32) → Int32
  | 0, _ => 0
  | n + 1, f => sumI32 n f + f n

private theorem sum_as_i32 (n : Nat) (values : Nat → Int32) :
    (sum n (fun i => (values i).toUInt32)).toInt32 = sumI32 n values := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [sum, sumI32, ← ih] <;> rfl

/-- The stack uses the emitted `sum_u32` entry for signed wrapping addition too. -/
theorem sum_i32_host (inp out : BitVec 64) (k length : Nat) (wide : 1 < 2 ^ k)
    (pass : Nat → (Nat → UInt32) → Nat → UInt32) (values : Nat → Int32)
    (runs : ∀ n, n ≤ length → ∀ v, SumU32Pass inp out (2 ^ k) pass n v) :
    (sumU32Host (2 ^ k) wide pass length (fun i => (values i).toUInt32)).toInt32 = sumI32 length values := by
  rw [sum_u32_host inp out k length wide pass _ runs, sum_as_i32]

private theorem example_ready (n : Nat) (hn : n ≤ 5) :
    (sumU32Launch 4096 65536 (reductionBlocks 4 n) 4 n).Ready := by
  have hb : reductionBlocks 4 n ≤ 2 := by unfold reductionBlocks; omega
  constructor <;> simp [sumU32Launch, Reduction32.launch, Launch.inputWords] <;> omega

private def fiveValues : Nat → UInt32
  | 0 => 0xFFFFFFFF
  | 1 => 2
  | 2 => 3
  | 3 => 4
  | _ => 5

-- The four-thread launches used by the tests give two blocks, then one, and the sum wraps.
example : ∃ pass, SumU32Pass 4096 65536 4 pass 5 fiveValues ∧
    SumU32Pass 4096 65536 4 pass 2 (pass 5 fiveValues) ∧ sumU32Host 4 (by decide) pass 5 fiveValues = 13 := by
  obtain ⟨pass, runs, result⟩ := sum_u32_host_exists 4096 65536 2 5 (by decide) example_ready
  have value : sum 5 fiveValues = 13 := by decide
  exact ⟨pass, runs 5 (by decide) fiveValues, runs 2 (by decide) (pass 5 fiveValues), (result fiveValues).trans value⟩

-- Length zero still launches one block, whose input slice is empty.
example : ∃ pass, SumU32Pass 4096 65536 4 pass 0 (fun _ => 7) ∧
    sumU32Host 4 (by decide) pass 0 (fun _ => 7) = 0 := by
  obtain ⟨pass, runs, result⟩ :=
    sum_u32_host_exists 4096 65536 2 0 (by decide) (fun n h => example_ready n (by omega))
  exact ⟨pass, runs 0 (by decide) _, result _⟩

#print axioms sum_u32
#print axioms sum_u32_finishes
#print axioms sum_u32_host
#print axioms sum_u32_host_exists
#print axioms least_u32_host
#print axioms greatest_u32_host
#print axioms least_i32_host
#print axioms greatest_i32_host
#print axioms sum_i32_host

end PTXModel.EmittedGroup
