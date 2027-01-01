-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedMatmulThread

@[expose] public section

namespace PTXModel.Emitted.Matmul

open Elementwise (Config update write)

def Input (l : Launch) (x : BitVec 64) : Prop :=
  (∃ i, i < 3 * l.rows.toNat ∧ x = cell l.a i) ∨
    (∃ i, i < 3 * l.columns.toNat ∧ x = cell l.b i)

theorem read_input (l : Launch) {g t : Nat} {x : BitVec 64} (h : active l g t) (hx : Reads l g t x) :
    Input l x := by
  have left (j : Nat) (hj : j < 3) (eq : x = leftCell l g j) : Input l x :=
    Or.inl ⟨3 * g + j, by have := h.1; omega, eq⟩
  have right (j : Nat) (hj : j < 3) (eq : x = rightCell l t j) : Input l x := by
    have bound := Nat.mul_le_mul_right l.columns.toNat (show j ≤ 2 by omega)
    exact Or.inr ⟨j * l.columns.toNat + t, by have := h.2; omega, eq⟩
  rcases hx with hx | hx | hx | hx | hx | hx
  · exact left 0 (by decide) hx
  · exact right 0 (by decide) hx
  · exact left 1 (by decide) hx
  · exact right 1 (by decide) hx
  · exact left 2 (by decide) hx
  · exact right 2 (by decide) hx

theorem cell_toNat (base : BitVec 64) (i n : Nat)
    (fits : base.toNat + 4 * n ≤ 2 ^ 64) (hi : i < n) :
    (cell base i).toNat = base.toNat + 4 * i := by
  have h : base.toNat + 4 * i < 2 ^ 64 := by omega
  have off : 4 * i < 2 ^ 64 := by omega
  simp [cell, BitVec.toNat_add, BitVec.toNat_ofNat, Nat.mod_eq_of_lt h, Nat.mod_eq_of_lt off]

theorem cell_aligned (base : BitVec 64) (i n : Nat) (fits : base.toNat + 4 * n ≤ 2 ^ 64)
    (hi : i < n) (aligned : base.toNat % 4 = 0) : isAligned (cell base i) = true := by
  simp only [isAligned, beq_iff_eq, cell_toNat base i n fits hi]
  omega

theorem outCell_inj (l : Launch) {g t g' t' : Nat} (h : active l g t) (h' : active l g' t')
    (fits : l.out.toNat + 4 * (l.rows.toNat * l.columns.toNat) ≤ 2 ^ 64)
    (eq : outCell l g t = outCell l g' t') : g = g' ∧ t = t' := by
  have addr := congrArg BitVec.toNat eq
  unfold outCell at addr
  rw [cell_toNat _ _ _ fits (outIndex_lt l h), cell_toNat _ _ _ fits (outIndex_lt l h')] at addr
  have index : g * l.columns.toNat + t = g' * l.columns.toNat + t' := by omega
  have pos : 0 < l.columns.toNat := Nat.lt_of_le_of_lt (Nat.zero_le t) h.2
  have quotient (r c : Nat) (hc : c < l.columns.toNat) : (r * l.columns.toNat + c) / l.columns.toNat = r := by
    rw [Nat.mul_comm, Nat.mul_add_div pos, Nat.div_eq_of_lt hc, Nat.add_zero]
  have remainder (r c : Nat) (hc : c < l.columns.toNat) : (r * l.columns.toNat + c) % l.columns.toNat = c := by
    rw [Nat.mul_comm, Nat.mul_add_mod, Nat.mod_eq_of_lt hc]
  exact ⟨by rw [← quotient g t h.2, ← quotient g' t' h'.2, index],
    by rw [← remainder g t h.2, ← remainder g' t' h'.2, index]⟩

/-- One turn is ignored if the point is outside the grid or the thread has returned. -/
def step (l : Launch) (valid : BitVec 64 → Bool) (c : Config) (p : Nat × Nat) : Option Config :=
  if ¬ l.InGrid p.1 p.2 then some c else
  if (c.threads p.1 p.2).done then some c else
  match action l p.1 p.2 (c.threads p.1 p.2) with
  | some (.next s) => some { c with threads := update c.threads p.1 p.2 s }
  | some (.load x after) =>
    if valid x && isAligned x then some { c with threads := update c.threads p.1 p.2 (after (c.mem x)) } else none
  | some (.store x v s) =>
    if valid x && isAligned x then some { threads := update c.threads p.1 p.2 s, mem := write c.mem x v } else none
  | none => none

def run (l : Launch) (valid : BitVec 64 → Bool) : List (Nat × Nat) → Config → Option Config
  | [], c => some c
  | p :: rest, c => step l valid c p >>= run l valid rest

/-- Shared hypotheses for the instruction-order and access-trace proofs. -/
structure Fits (l : Launch) (valid : BitVec 64 → Bool) : Prop where
  blocks32 : l.blocks ≤ 2 ^ 32
  threads32 : l.threads ≤ 2 ^ 32
  rightIndex : 0 < l.rows.toNat → 3 * l.columns.toNat ≤ 2 ^ 32
  outIndex : l.rows.toNat * l.columns.toNat ≤ 2 ^ 32
  leftFit : l.a.toNat + 4 * (3 * l.rows.toNat) ≤ 2 ^ 64
  rightFit : l.b.toNat + 4 * (3 * l.columns.toNat) ≤ 2 ^ 64
  outFit : l.out.toNat + 4 * (l.rows.toNat * l.columns.toNat) ≤ 2 ^ 64
  apart : ∀ g t x, active l g t → Input l x → outCell l g t ≠ x
  leftAligned : l.a.toNat % 4 = 0
  rightAligned : l.b.toNat % 4 = 0
  outAligned : l.out.toNat % 4 = 0
  inputValid : ∀ x, Input l x → valid x = true
  outValid : ∀ g t, active l g t → valid (outCell l g t) = true

theorem Fits.input_aligned {l : Launch} {valid : BitVec 64 → Bool} (fits : Fits l valid)
    {x : BitVec 64} (hx : Input l x) : isAligned x = true := by
  rcases hx with ⟨i, hi, rfl⟩ | ⟨i, hi, rfl⟩
  · exact cell_aligned _ _ _ fits.leftFit hi fits.leftAligned
  · exact cell_aligned _ _ _ fits.rightFit hi fits.rightAligned

theorem Fits.output_aligned {l : Launch} {valid : BitVec 64 → Bool} (fits : Fits l valid)
    {g t : Nat} (h : active l g t) : isAligned (outCell l g t) = true :=
  cell_aligned _ _ _ fits.outFit (outIndex_lt l h) fits.outAligned

theorem Fits.trace {l : Launch} {valid : BitVec 64 → Bool} (fits : Fits l valid)
    (m : Global) {g t k : Nat} (grid : l.InGrid g t) (hk : k ≤ length l g t) : Trace l m g t k :=
  Matmul.trace l m g t k (Nat.lt_of_lt_of_le grid.1 fits.blocks32) (Nat.lt_of_lt_of_le grid.2 fits.threads32)
    fits.rightIndex fits.outIndex hk

def Stored (l : Launch) (g t k : Nat) : Prop :=
  l.InGrid g t ∧ active l g t ∧ 48 < k

/-- After `k` instructions a thread is where its solo execution would be. The memory differs from its initial state
only at output cells already stored. -/
structure Inv (l : Launch) (m : Global) (c : Config) (k : Nat → Nat → Nat) : Prop where
  thread : ∀ g t, l.InGrid g t → solo l m g t (k g t) = some (c.threads g t)
  bound : ∀ g t, l.InGrid g t → k g t ≤ length l g t
  other : ∀ x, (∀ g t, Stored l g t (k g t) → x ≠ outCell l g t) → c.mem x = m x
  stored : ∀ g t, Stored l g t (k g t) → c.mem (outCell l g t) = result l m g t

theorem inv_start (l : Launch) (m : Global) : Inv l m (Config.start m) (fun _ _ => 0) := by
  refine ⟨fun _ _ _ => rfl, fun _ _ _ => Nat.zero_le _, fun _ _ => rfl, ?_⟩
  intro g t h
  exact absurd h.2.2 (by decide)

theorem step_inv (l : Launch) (m : Global) (valid : BitVec 64 → Bool) (fits : Fits l valid)
    (c : Config) (k : Nat → Nat → Nat) (inv : Inv l m c k) (g t : Nat) :
    ∃ c' k', step l valid c (g, t) = some c' ∧ Inv l m c' k' ∧
      (∀ r s, k r s ≤ k' r s) ∧
      (l.InGrid g t → (c'.threads g t).done = true ∨ k g t + 1 ≤ k' g t) ∧
      (∀ r s, (c.threads r s).done = true → (c'.threads r s).done = true) := by
  by_cases grid : l.InGrid g t
  case neg =>
    exact ⟨c, k, by simp [step, grid], inv, fun _ _ => Nat.le_refl _, fun h => absurd h grid, fun _ _ h => h⟩
  by_cases done : (c.threads g t).done = true
  · exact ⟨c, k, by simp [step, grid, done], inv, fun _ _ => Nat.le_refl _, fun _ => Or.inl done,
      fun _ _ h => h⟩
  obtain ⟨s, hs, fine, returned⟩ := fits.trace m grid (inv.bound g t grid)
  rw [inv.thread g t grid] at hs
  have hs' := Option.some.inj hs
  subst s
  have nextBound : k g t + 1 ≤ length l g t := by
    have h : ¬ length l g t ≤ k g t := fun h => done (returned.mpr h)
    omega
  obtain ⟨s1, hs1, _, _⟩ := fits.trace m grid nextBound
  have soloNext : soloStep l m g t (c.threads g t) = some s1 := by
    simpa [solo, inv.thread g t grid] using hs1
  let k' := update k g t (k g t + 1)
  have inc : k' g t = k g t + 1 := by simp [k', update]
  have unchanged (r s : Nat) (ne : ¬ (r = g ∧ s = t)) : k' r s = k r s := by simp [k', update, ne]
  have mono (r s : Nat) : k r s ≤ k' r s := by
    by_cases eq : r = g ∧ s = t
    · obtain ⟨rfl, rfl⟩ := eq; omega
    · exact Nat.le_of_eq (unchanged r s eq).symm
  have bound (r s : Nat) (hg : l.InGrid r s) : k' r s ≤ length l r s := by
    by_cases eq : r = g ∧ s = t
    · obtain ⟨rfl, rfl⟩ := eq; rwa [inc]
    · rw [unchanged r s eq]; exact inv.bound r s hg
  have thread (r s : Nat) (hg : l.InGrid r s) :
      solo l m r s (k' r s) = some (update c.threads g t s1 r s) := by
    by_cases eq : r = g ∧ s = t
    · obtain ⟨rfl, rfl⟩ := eq; rw [inc]; simpa [update] using hs1
    · rw [unchanged r s eq]; simpa [update, eq] using inv.thread r s hg
  have keep (r s : Nat) (h : (c.threads r s).done = true) :
      (update c.threads g t s1 r s).done = true := by
    by_cases eq : r = g ∧ s = t
    · obtain ⟨rfl, rfl⟩ := eq; exact absurd h done
    · simpa [update, eq] using h
  have same (noStore : ¬ (active l g t ∧ k g t = 48)) (r s : Nat) :
      Stored l r s (k' r s) ↔ Stored l r s (k r s) := by
    by_cases eq : r = g ∧ s = t
    · obtain ⟨rfl, rfl⟩ := eq
      unfold Stored
      rw [inc]
      constructor
      · intro ⟨hg, ha, hn⟩
        have ne : k r s ≠ 48 := fun e => noStore ⟨ha, e⟩
        exact ⟨hg, ha, by omega⟩
      · intro ⟨hg, ha, hn⟩
        exact ⟨hg, ha, by omega⟩
    · rw [unchanged r s eq]
  have noStoreInv (noStore : ¬ (active l g t ∧ k g t = 48)) :
      Inv l m { c with threads := update c.threads g t s1 } k' :=
    ⟨thread, bound, fun x hx => inv.other x fun r s h => hx r s ((same noStore r s).mpr h),
      fun r s h => inv.stored r s ((same noStore r s).mp h)⟩
  unfold Fine at fine
  rcases fine with h | fine
  · exact absurd h done
  unfold soloStep at soloNext
  simp only [done] at soloNext
  cases ha : action l g t (c.threads g t) with
  | none => simp [ha] at fine
  | some act =>
    cases act with
    | next next =>
      simp only [ha] at fine soloNext
      have eq := Option.some.inj soloNext
      subst next
      exact ⟨{ c with threads := update c.threads g t s1 }, k', by simp [step, grid, done, ha],
        noStoreInv fine, mono, fun _ => Or.inr (by omega), keep⟩
    | load x after =>
      simp only [ha] at fine soloNext
      obtain ⟨on, before, hx⟩ := fine
      have input := read_input l on hx
      have hmem : c.mem x = m x := inv.other x fun r s h => Ne.symm (fits.apart r s x h.2.1 input)
      have eq : after (c.mem x) = s1 := by rw [hmem]; exact Option.some.inj soloNext
      exact ⟨{ c with threads := update c.threads g t s1 }, k',
        by simp [step, grid, done, ha, fits.inputValid x input, fits.input_aligned input, eq],
        noStoreInv (fun h => by have := h.2; omega), mono, fun _ => Or.inr (by omega), keep⟩
    | store x v next =>
      simp only [ha] at fine soloNext
      obtain ⟨on, atStore, hx, hv⟩ := fine
      have eq := Option.some.inj soloNext
      subst next
      have writable : valid x = true := by rw [hx]; exact fits.outValid g t on
      have aligned : isAligned x = true := by rw [hx]; exact fits.output_aligned on
      have written : Stored l g t (k' g t) := ⟨grid, on, by omega⟩
      refine ⟨{ threads := update c.threads g t s1, mem := write c.mem x v }, k',
        by simp [step, grid, done, ha, writable, aligned], ⟨thread, bound, ?_, ?_⟩, mono,
        fun _ => Or.inr (by omega), keep⟩
      · intro y hy
        have ne : y ≠ x := by rw [hx]; exact hy g t written
        show write c.mem x v y = m y
        simp only [write, ne, if_false]
        exact inv.other y fun r s h => hy r s ⟨h.1, h.2.1, Nat.lt_of_lt_of_le h.2.2 (mono r s)⟩
      · intro r s h
        show write c.mem x v (outCell l r s) = result l m r s
        by_cases eq : outCell l r s = x
        · obtain ⟨rfl, rfl⟩ := outCell_inj l h.2.1 on fits.outFit (eq.trans hx)
          simp [write, eq, hv]
        · simp only [write, eq, if_false]
          have ne : ¬ (r = g ∧ s = t) := by
            rintro ⟨rfl, rfl⟩
            exact eq hx.symm
          rw [unchanged r s ne] at h
          exact inv.stored r s h

theorem run_inv (l : Launch) (m : Global) (valid : BitVec 64 → Bool) (fits : Fits l valid)
    (schedule : List (Nat × Nat)) (c : Config) (k : Nat → Nat → Nat) (inv : Inv l m c k) :
    ∃ c' k', run l valid schedule c = some c' ∧ Inv l m c' k' ∧
      (∀ g t, (c.threads g t).done = true → (c'.threads g t).done = true) ∧
      (∀ g t, l.InGrid g t → (c'.threads g t).done = true ∨ k g t + schedule.count (g, t) ≤ k' g t) := by
  induction schedule generalizing c k with
  | nil => exact ⟨c, k, rfl, inv, fun _ _ h => h, fun _ _ _ => Or.inr (by simp)⟩
  | cons p rest ih =>
    obtain ⟨c1, k1, hstep, inv1, mono, turn, keep⟩ := step_inv l m valid fits c k inv p.1 p.2
    obtain ⟨c2, k2, hrun, inv2, keep2, count⟩ := ih c1 k1 inv1
    refine ⟨c2, k2, ?_, inv2, fun g t h => keep2 g t (keep g t h), ?_⟩
    · change step l valid c p = some c1 at hstep
      simp [run, hstep, hrun]
    intro g t grid
    rcases count g t grid with h | h
    · exact Or.inl h
    by_cases eq : p = (g, t)
    · subst p
      rcases turn grid with hd | advance
      · exact Or.inl (keep2 g t hd)
      · refine Or.inr ?_
        simp only [List.count_cons_self]
        change k g t + 1 ≤ k1 g t at advance
        omega
    · exact Or.inr (by rw [List.count_cons_of_ne eq]; exact Nat.le_trans (Nat.add_le_add_right (mono g t) _) h)

/-- For any instruction order that gives each thread enough turns, the emitted kernel returns and writes the three
products and two additions of each dot product in PTX order. The input cells and all cells outside the output retain
their initial values. -/
theorem matmul (l : Launch) (m : Global) (valid : BitVec 64 → Bool)
    (blocks32 : l.blocks ≤ 2 ^ 32) (threads32 : l.threads ≤ 2 ^ 32)
    (coverRows : l.rows.toNat ≤ l.blocks) (coverColumns : l.columns.toNat ≤ l.threads)
    (rightIndex : 0 < l.rows.toNat → 3 * l.columns.toNat ≤ 2 ^ 32)
    (outIndex : l.rows.toNat * l.columns.toNat ≤ 2 ^ 32)
    (leftFit : l.a.toNat + 4 * (3 * l.rows.toNat) ≤ 2 ^ 64)
    (rightFit : l.b.toNat + 4 * (3 * l.columns.toNat) ≤ 2 ^ 64)
    (outFit : l.out.toNat + 4 * (l.rows.toNat * l.columns.toNat) ≤ 2 ^ 64)
    (apart : ∀ g t x, active l g t → Input l x → outCell l g t ≠ x)
    (leftAligned : l.a.toNat % 4 = 0) (rightAligned : l.b.toNat % 4 = 0) (outAligned : l.out.toNat % 4 = 0)
    (inputValid : ∀ x, Input l x → valid x = true)
    (outValid : ∀ g t, active l g t → valid (outCell l g t) = true)
    (schedule : List (Nat × Nat))
    (fair : ∀ g t, g < l.blocks → t < l.threads → length l g t ≤ schedule.count (g, t)) :
    ∃ c, run l valid schedule (Config.start m) = some c ∧
      (∀ g t, g < l.blocks → t < l.threads → (c.threads g t).done = true) ∧
      (∀ g t, active l g t → c.mem (outCell l g t) = result l m g t) ∧
      (∀ x, Input l x → c.mem x = m x) ∧
      (∀ x, (∀ g t, active l g t → x ≠ outCell l g t) → c.mem x = m x) := by
  let fits : Fits l valid := ⟨blocks32, threads32, rightIndex, outIndex, leftFit, rightFit, outFit,
    apart, leftAligned, rightAligned, outAligned, inputValid, outValid⟩
  obtain ⟨c, k, hrun, inv, _, count⟩ := run_inv l m valid fits schedule _ _ (inv_start l m)
  have returned (g t : Nat) (grid : l.InGrid g t) :
      (c.threads g t).done = true ↔ length l g t ≤ k g t := by
    obtain ⟨s, hs, _, hd⟩ := fits.trace m grid (inv.bound g t grid)
    rw [inv.thread g t grid] at hs
    have eq := Option.some.inj hs
    subst s
    exact hd
  have done (g t : Nat) (grid : l.InGrid g t) : (c.threads g t).done = true := by
    rcases count g t grid with h | h
    · exact h
    · exact (returned g t grid).mpr (by have := fair g t grid.1 grid.2; omega)
  refine ⟨c, hrun, fun g t hg ht => done g t ⟨hg, ht⟩, ?_, ?_, ?_⟩
  · intro g t on
    have grid : l.InGrid g t := ⟨Nat.lt_of_lt_of_le on.1 coverRows, Nat.lt_of_lt_of_le on.2 coverColumns⟩
    have enough := (returned g t grid).mp (done g t grid)
    have len : length l g t = 50 := by simp [length, on.1, on.2]
    exact inv.stored g t ⟨grid, on, by omega⟩
  · exact fun x hx => inv.other x fun g t h => Ne.symm (apart g t x h.2.1 hx)
  · exact fun x hx => inv.other x fun g t h => hx g t h.2.1

end PTXModel.Emitted.Matmul
