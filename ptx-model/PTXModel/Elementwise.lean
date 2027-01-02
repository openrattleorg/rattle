-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Emitted

/-!
What holds of every kernel whose thread `i` reads the numbers at `i` of some arrays and then writes one number at `i`
of one array, which may be among them. Such a kernel says what one thread does when nothing else runs (`Traces`), and
`Elementwise.runs` says what the whole launch does under every interleaving.

A thread may read the number that it then writes, as `saxpy` does, so doing an item twice would give another result.
The launch has at most 2³² threads, which no two number alike.
-/

@[expose] public section

namespace PTXModel.Emitted

/-- Global memory, as cells of 4 bytes by their address. -/
abbrev Global := BitVec 64 → Float32

/-- The address of the number `i` of the array at `p`. -/
def element (p : BitVec 64) (i : BitVec 32) : BitVec 64 :=
  p + i.setWidth 64 * 4#64

/-- An access of 4 bytes has to be at a multiple of 4. So two cells are the same or share no byte. -/
def isAligned (x : BitVec 64) : Bool :=
  x.toNat % 4 == 0

theorem element_inj (p : BitVec 64) (i j : BitVec 32) (h : element p i = element p j) : i = j := by
  have h4 : i.setWidth 64 * 4#64 = j.setWidth 64 * 4#64 := by
    unfold element at h
    exact (BitVec.add_right_inj p).mp h
  have hn := congrArg BitVec.toNat h4
  have hi := i.isLt
  have hj := j.isLt
  simp [BitVec.toNat_mul, BitVec.toNat_setWidth] at hn
  apply BitVec.eq_of_toNat_eq
  omega

theorem element_aligned (p : BitVec 64) (i : BitVec 32) (h : p.toNat % 4 = 0) : isAligned (element p i) = true := by
  have hi := i.isLt
  simp [isAligned, element, BitVec.toNat_add, BitVec.toNat_mul, BitVec.toNat_setWidth]
  omega

/-- A launch of an elementwise kernel, and what its threads are meant to do. -/
structure Elementwise where
  code : List Instr
  /-- The bytes of the kernel's `values`. -/
  values : Nat
  /-- What thread `t` of block `g` is given. -/
  env : Nat → Nat → Env
  blocks : Nat
  threads : Nat
  /-- The threads numbered below `n` have something to do. -/
  n : BitVec 32
  /-- The array that is written. -/
  out : BitVec 64
  /-- The arrays that are read. -/
  reads : List (BitVec 64)
  /-- The number that belongs at `i`, from the memory before the launch. -/
  result : Global → BitVec 32 → Float32
  /-- The instructions of a thread numbered below `n`, of any other, and how many come before the store. -/
  inside : Nat
  outside : Nat
  store : Nat

namespace Elementwise

/-- Every thread, by its block and its number in it, and the global memory they share. -/
structure Config where
  threads : Nat → Nat → Thread
  mem : Global

def Config.start (m : Global) : Config :=
  { threads := fun _ _ => Thread.start, mem := m }

def update {α : Type} (f : Nat → Nat → α) (g t : Nat) (v : α) : Nat → Nat → α :=
  fun g' t' => if g' = g ∧ t' = t then v else f g' t'

def write (m : Global) (x : BitVec 64) (v : Float32) : Global :=
  fun y => if y = x then v else m y

end Elementwise

namespace Scheduler

open Elementwise (Config update write)

/-- One thread run alone against a memory that nothing writes. -/
def soloStep (action : Nat → Nat → Thread → Option Act) (m : Global) (g t : Nat) (s : Thread) : Option Thread :=
  if s.done then some s else
  match action g t s with
  | some (.next s') => some s'
  | some (.load x k) => some (k (m x))
  | some (.store _ _ s') => some s'
  | none => none

def solo (action : Nat → Nat → Thread → Option Act) (m : Global) (g t : Nat) : Nat → Option Thread
  | 0 => some Thread.start
  | k + 1 => solo action m g t k >>= soloStep action m g t

/-- One turn: thread `p` does its next instruction, or nothing when the grid has no such thread or it has returned.
`valid` says which cells of global memory may be touched; `none` is a fault. -/
def step (inGrid : (Nat × Nat) → Prop) (gridDecidable : ∀ p, Decidable (inGrid p))
    (action : (Nat × Nat) → Thread → Option Act) (valid : BitVec 64 → Bool) (c : Config) (p : Nat × Nat) :
    Option Config :=
  letI : Decidable (inGrid p) := gridDecidable p
  if ¬ inGrid p then some c else
  if (c.threads p.1 p.2).done then some c else
  match action p (c.threads p.1 p.2) with
  | some (.next s) => some { c with threads := update c.threads p.1 p.2 s }
  | some (.load x k) =>
    if valid x && isAligned x then some { c with threads := update c.threads p.1 p.2 (k (c.mem x)) } else none
  | some (.store x v s) =>
    if valid x && isAligned x then some { threads := update c.threads p.1 p.2 s, mem := write c.mem x v } else none
  | none => none

/-- A schedule says which thread has each turn: any order of the threads' instructions. -/
def run (step : Config → (Nat × Nat) → Option Config) : List (Nat × Nat) → Config → Option Config
  | [], c => some c
  | p :: rest, c => step c p >>= run step rest

end Scheduler

namespace Elementwise

variable (K : Elementwise)

/-- The number of thread `t` of block `g`, as the kernel computes it, wrapping. -/
def index (g t : Nat) : BitVec 32 :=
  BitVec.ofNat 32 g * BitVec.ofNat 32 K.threads + BitVec.ofNat 32 t

def InGrid (g t : Nat) : Prop :=
  g < K.blocks ∧ t < K.threads

instance (g t : Nat) : Decidable (K.InGrid g t) :=
  inferInstanceAs (Decidable (_ ∧ _))

def action (g t : Nat) (s : Thread) : Option Act :=
  K.code[s.pc]? >>= exec K.values (K.env g t) s

abbrev soloStep (m : Global) (g t : Nat) (s : Thread) : Option Thread :=
  Scheduler.soloStep K.action m g t s

abbrev solo (m : Global) (g t : Nat) : Nat → Option Thread :=
  Scheduler.solo K.action m g t

/-- What may happen at turn `k` of a thread. -/
def Fine (m : Global) (g t k : Nat) (s : Thread) : Prop :=
  s.done = true ∨
  match K.action g t s with
  | some (.next _) => ¬ (k = K.store ∧ (K.index g t).ult K.n = true)
  | some (.load x _) => (K.index g t).ult K.n = true ∧ k < K.store ∧ ∃ p, p ∈ K.reads ∧ x = element p (K.index g t)
  | some (.store x v _) =>
    (K.index g t).ult K.n = true ∧ k = K.store ∧ x = element K.out (K.index g t) ∧ v = K.result m (K.index g t)
  | none => False

def length (g t : Nat) : Nat :=
  if (K.index g t).ult K.n then K.inside else K.outside

/-- What a kernel has to show of one thread: after each of its `k` instructions it may go on, and it has returned
once it has done all of them. -/
def Traces : Prop :=
  ∀ m g t k, k ≤ K.length g t →
    ∃ s, K.solo m g t k = some s ∧ K.Fine m g t k s ∧ (s.done = true ↔ K.length g t ≤ k)

/-! ## The launch -/

abbrev step (valid : BitVec 64 → Bool) (c : Config) (p : Nat × Nat) : Option Config :=
  Scheduler.step (fun q => K.InGrid q.1 q.2) (fun q => inferInstance) (fun q => K.action q.1 q.2) valid c p

abbrev run (valid : BitVec 64 → Bool) : List (Nat × Nat) → Config → Option Config :=
  Scheduler.run (K.step valid)

/-- What a launch has to satisfy. -/
structure Fits (valid : BitVec 64 → Bool) : Prop where
  /-- No two threads of the grid have the same number. -/
  numbered : K.blocks * K.threads ≤ 2 ^ 32
  /-- An array that is read is the one written or shares no cell with it. -/
  apart : ∀ p, p ∈ K.reads → p ≠ K.out →
    ∀ i j : BitVec 32, i.ult K.n = true → j.ult K.n = true → element K.out i ≠ element p j
  /-- The arrays may be touched. -/
  holds : ∀ p, p = K.out ∨ p ∈ K.reads → ∀ i : BitVec 32, i.ult K.n = true → valid (element p i) = true
  /-- The arrays start at multiples of 4. -/
  aligned : ∀ p, p = K.out ∨ p ∈ K.reads → p.toNat % 4 = 0
  stores : K.store < K.inside

theorem index_toNat (h : K.blocks * K.threads ≤ 2 ^ 32) {g t : Nat} (a : K.InGrid g t) :
    (K.index g t).toNat = g * K.threads + t ∧ g * K.threads + t < K.blocks * K.threads := by
  have hlt : g * K.threads + t < K.blocks * K.threads := by
    have h1 : (g + 1) * K.threads ≤ K.blocks * K.threads := Nat.mul_le_mul_right _ a.1
    rw [Nat.add_mul, Nat.one_mul] at h1
    exact Nat.lt_of_lt_of_le (Nat.add_lt_add_left a.2 _) h1
  refine ⟨?_, hlt⟩
  unfold index
  rw [← BitVec.ofNat_mul, ← BitVec.ofNat_add, BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (Nat.lt_of_lt_of_le hlt h)

theorem index_inj (h : K.blocks * K.threads ≤ 2 ^ 32) {g t g' t' : Nat} (a : K.InGrid g t) (b : K.InGrid g' t')
    (e : K.index g t = K.index g' t') : g = g' ∧ t = t' := by
  have hn : g * K.threads + t = g' * K.threads + t' := by
    rw [← (K.index_toNat h a).1, ← (K.index_toNat h b).1, e]
  have pos : 0 < K.threads := Nat.lt_of_le_of_lt (Nat.zero_le _) a.2
  have quotient : ∀ g t : Nat, t < K.threads → (g * K.threads + t) / K.threads = g := by
    intro g t ht
    rw [Nat.mul_comm, Nat.mul_add_div pos, Nat.div_eq_of_lt ht, Nat.add_zero]
  have rest : ∀ g t : Nat, t < K.threads → (g * K.threads + t) % K.threads = t := by
    intro g t ht
    rw [Nat.mul_comm, Nat.mul_add_mod, Nat.mod_eq_of_lt ht]
  constructor
  · rw [← quotient g t a.2, ← quotient g' t' b.2, hn]
  · rw [← rest g t a.2, ← rest g' t' b.2, hn]

/-- What thread `g`, `t` has left in the result once it has done `k` instructions. -/
def Stored (g t k : Nat) : Prop :=
  K.InGrid g t ∧ (K.index g t).ult K.n = true ∧ K.store < k

/-- Each thread is where it would be alone after its `k` instructions; global memory is what it was, but for the
results already stored. -/
structure Inv (m : Global) (c : Config) (k : Nat → Nat → Nat) : Prop where
  thread : ∀ g t, K.solo m g t (k g t) = some (c.threads g t)
  bound : ∀ g t, k g t ≤ K.length g t
  other : ∀ x, (∀ g t, K.Stored g t (k g t) → x ≠ element K.out (K.index g t)) → c.mem x = m x
  stored : ∀ g t, K.Stored g t (k g t) → c.mem (element K.out (K.index g t)) = K.result m (K.index g t)

theorem inv_start (m : Global) : K.Inv m (Config.start m) (fun _ _ => 0) := by
  refine ⟨fun g t => rfl, fun g t => Nat.zero_le _, fun x _ => rfl, fun g t h => ?_⟩
  exact absurd h.2.2 (by omega)

theorem step_inv (traces : K.Traces) (m : Global) (valid : BitVec 64 → Bool) (fits : K.Fits valid)
    (c : Config) (k : Nat → Nat → Nat) (inv : K.Inv m c k) (g t : Nat) :
    ∃ c' k', K.step valid c (g, t) = some c' ∧ K.Inv m c' k' ∧ (∀ g' t', k g' t' ≤ k' g' t') ∧
      (K.InGrid g t → (c'.threads g t).done = true ∨ k g t + 1 ≤ k' g t) ∧
      (∀ g' t', (c.threads g' t').done = true → (c'.threads g' t').done = true) := by
  by_cases grid : K.InGrid g t
  case neg =>
    exact ⟨c, k, by simp [step, Scheduler.step, grid], inv, fun _ _ => Nat.le_refl _, fun h => absurd h grid,
      fun _ _ h => h⟩
  by_cases hdone : (c.threads g t).done = true
  · exact ⟨c, k, by simp [step, Scheduler.step, grid, hdone], inv, fun _ _ => Nat.le_refl _, fun _ => Or.inl hdone,
      fun _ _ h => h⟩
  have hdone' : (c.threads g t).done = false := by simpa using hdone
  obtain ⟨s, hs, hfine, hiff⟩ := traces m g t (k g t) (inv.bound g t)
  have hsame : s = c.threads g t := by
    rw [inv.thread g t] at hs
    exact (Option.some.inj hs).symm
  subst hsame
  have hlt : k g t + 1 ≤ K.length g t := by
    have : ¬ K.length g t ≤ k g t := fun h => hdone (hiff.mpr h)
    omega
  obtain ⟨s1, hs1, -, -⟩ := traces m g t (k g t + 1) hlt
  have hstep : K.soloStep m g t (c.threads g t) = some s1 := by
    have oneTurn := hs1
    change (K.solo m g t (k g t) >>= K.soloStep m g t) = some s1 at oneTurn
    rw [inv.thread g t] at oneTurn
    exact oneTurn
  let k' := update k g t (k g t + 1)
  have hk'same : k' g t = k g t + 1 := by simp [k', update]
  have hk'other : ∀ g' t', ¬ (g' = g ∧ t' = t) → k' g' t' = k g' t' := fun g' t' h => by simp [k', update, h]
  have hmono : ∀ g' t', k g' t' ≤ k' g' t' := by
    intro g' t'
    by_cases h : g' = g ∧ t' = t
    · obtain ⟨rfl, rfl⟩ := h; omega
    · rw [hk'other g' t' h]; exact Nat.le_refl _
  have hbound : ∀ g' t', k' g' t' ≤ K.length g' t' := by
    intro g' t'
    by_cases h : g' = g ∧ t' = t
    · obtain ⟨rfl, rfl⟩ := h; omega
    · rw [hk'other g' t' h]; exact inv.bound g' t'
  have hthread : ∀ g' t', K.solo m g' t' (k' g' t') = some (update c.threads g t s1 g' t') := by
    intro g' t'
    by_cases h : g' = g ∧ t' = t
    · obtain ⟨rfl, rfl⟩ := h
      rw [hk'same]; simpa [update] using hs1
    · rw [hk'other g' t' h]; simpa [update, h] using inv.thread g' t'
  have hkeep : ∀ g' t', (c.threads g' t').done = true → (update c.threads g t s1 g' t').done = true := by
    intro g' t' h'
    by_cases h : g' = g ∧ t' = t
    · obtain ⟨rfl, rfl⟩ := h; exact absurd h' hdone
    · simpa [update, h] using h'
  -- Without a store, no thread's result appears.
  have hsame_stored : ¬ (k g t = K.store ∧ (K.index g t).ult K.n = true) →
      ∀ g' t', K.Stored g' t' (k' g' t') ↔ K.Stored g' t' (k g' t') := by
    intro hno g' t'
    by_cases h : g' = g ∧ t' = t
    · obtain ⟨rfl, rfl⟩ := h
      unfold Stored
      rw [hk'same]
      constructor
      · intro ⟨hg, hi, hge⟩
        refine ⟨hg, hi, ?_⟩
        have : k g' t' ≠ K.store := fun e => hno ⟨e, hi⟩
        omega
      · intro ⟨hg, hi, hge⟩
        exact ⟨hg, hi, by omega⟩
    · rw [hk'other g' t' h]
  have hturn : K.InGrid g t → s1.done = true ∨ k g t + 1 ≤ k' g t := fun _ => Or.inr (by omega)
  have hturn' : K.InGrid g t → (update c.threads g t s1 g t).done = true ∨ k g t + 1 ≤ k' g t :=
    fun _ => Or.inr (by omega)
  unfold Fine at hfine
  rcases hfine with h | hfine
  · exact absurd h hdone
  simp only [soloStep, Scheduler.soloStep, hdone', Bool.false_eq_true, if_false] at hstep
  cases hact : K.action g t (c.threads g t) with
  | none => simp [hact] at hfine
  | some act =>
    cases act with
    | next s' =>
      simp only [hact] at hfine hstep
      have he : s' = s1 := Option.some.inj hstep
      subst he
      refine ⟨{ c with threads := update c.threads g t s' }, k',
        by simp [step, Scheduler.step, grid, hdone', hact], ⟨hthread, hbound, ?_, ?_⟩, hmono, hturn', hkeep⟩
      · intro x hx
        exact inv.other x fun g' t' h => hx g' t' ((hsame_stored hfine g' t').mpr h)
      · intro g' t' h
        exact inv.stored g' t' ((hsame_stored hfine g' t').mp h)
    | load x f =>
      simp only [hact] at hfine hstep
      obtain ⟨hi, hbefore, p, hp, hx⟩ := hfine
      have hvalid : valid x = true := by rw [hx]; exact fits.holds p (Or.inr hp) _ hi
      have halign : isAligned x = true := by rw [hx]; exact element_aligned _ _ (fits.aligned p (Or.inr hp))
      have hmem : c.mem x = m x := by
        refine inv.other x fun g' t' h e => ?_
        by_cases hpo : p = K.out
        · -- It is the thread's own cell of the result, which it hasn't stored yet.
          rw [hx, hpo] at e
          have hidx := element_inj K.out _ _ e
          obtain ⟨rfl, rfl⟩ := K.index_inj fits.numbered grid h.1 hidx
          have := h.2.2
          omega
        · rw [hx] at e
          exact fits.apart p hp hpo _ _ h.2.1 hi e.symm
      have he : f (c.mem x) = s1 := by
        rw [hmem]; exact Option.some.inj hstep
      have hno : ¬ (k g t = K.store ∧ (K.index g t).ult K.n = true) := fun h => by omega
      refine ⟨{ c with threads := update c.threads g t s1 }, k',
        by simp [step, Scheduler.step, grid, hdone', hact, hvalid, halign, he],
        ⟨hthread, hbound, ?_, ?_⟩, hmono, hturn', hkeep⟩
      · intro y hy
        exact inv.other y fun g' t' h => hy g' t' ((hsame_stored hno g' t').mpr h)
      · intro g' t' h
        exact inv.stored g' t' ((hsame_stored hno g' t').mp h)
    | store x v s' =>
      simp only [hact] at hfine hstep
      obtain ⟨hi, hat, hx, hv⟩ := hfine
      have he : s' = s1 := Option.some.inj hstep
      subst he
      have hvalid : valid x = true := by rw [hx]; exact fits.holds K.out (Or.inl rfl) _ hi
      have halign : isAligned x = true := by rw [hx]; exact element_aligned _ _ (fits.aligned K.out (Or.inl rfl))
      have hnew : K.Stored g t (k' g t) := ⟨grid, hi, by omega⟩
      refine ⟨{ threads := update c.threads g t s', mem := write c.mem x v }, k',
        by simp [step, Scheduler.step, grid, hdone', hact, hvalid, halign],
        ⟨hthread, hbound, ?_, ?_⟩, hmono, hturn', hkeep⟩
      · intro y hy
        have hyx : y ≠ x := by rw [hx]; exact hy g t hnew
        show write c.mem x v y = m y
        simp only [write, hyx, if_false]
        refine inv.other y fun g' t' h => hy g' t' ⟨h.1, h.2.1, ?_⟩
        exact Nat.lt_of_lt_of_le h.2.2 (hmono g' t')
      · intro g' t' h
        show write c.mem x v (element K.out (K.index g' t')) = K.result m (K.index g' t')
        by_cases hc : element K.out (K.index g' t') = x
        · have hidx : K.index g' t' = K.index g t := element_inj K.out _ _ (hc.trans hx)
          rw [hidx] at hc ⊢
          simp [write, hc, hv]
        · simp only [write, hc, if_false]
          have hnot : ¬ (g' = g ∧ t' = t) := by
            intro ⟨e1, e2⟩
            subst e1; subst e2
            exact hc hx.symm
          refine inv.stored g' t' ?_
          rw [hk'other g' t' hnot] at h
          exact h

theorem run_inv (traces : K.Traces) (m : Global) (valid : BitVec 64 → Bool) (fits : K.Fits valid)
    (schedule : List (Nat × Nat)) (c : Config) (k : Nat → Nat → Nat) (inv : K.Inv m c k) :
    ∃ c' k', K.run valid schedule c = some c' ∧ K.Inv m c' k' ∧
      (∀ g t, (c.threads g t).done = true → (c'.threads g t).done = true) ∧
      (∀ g t, K.InGrid g t → (c'.threads g t).done = true ∨ k g t + schedule.count (g, t) ≤ k' g t) := by
  induction schedule generalizing c k with
  | nil => exact ⟨c, k, rfl, inv, fun _ _ h => h, fun g t _ => Or.inr (by simp)⟩
  | cons p rest ih =>
    obtain ⟨c1, k1, hstep, inv1, hmono, hturn, hkeep⟩ := K.step_inv traces m valid fits c k inv p.1 p.2
    obtain ⟨c2, k2, hrun, inv2, hkeep2, hcount⟩ := ih c1 k1 inv1
    refine ⟨c2, k2, ?_, inv2, fun g t h => hkeep2 g t (hkeep g t h), fun g t grid => ?_⟩
    · change K.step valid c p = some c1 at hstep
      change (K.step valid c p >>= K.run valid rest) = some c2
      simp [hstep, hrun]
    by_cases hp : p = (g, t)
    · subst hp
      rcases hturn grid with h | h
      · exact Or.inl (hkeep2 g t h)
      rcases hcount g t grid with h2 | h2
      · exact Or.inl h2
      · refine Or.inr ?_
        simp only [List.count_cons_self]
        simp only at h
        omega
    · rcases hcount g t grid with h2 | h2
      · exact Or.inl h2
      · refine Or.inr ?_
        rw [List.count_cons_of_ne hp]
        exact Nat.le_trans (Nat.add_le_add_right (hmono g t) _) h2

/-- **What an elementwise kernel does.** For every memory, every launch that fits, and every schedule that gives each
thread of the grid as many turns as it has instructions, in any order: no thread touches a cell that `valid` refuses,
every thread returns, the result has its number at each `i` below `n` that the grid covers, and no other cell has
changed. -/
theorem runs (traces : K.Traces) (m : Global) (valid : BitVec 64 → Bool) (fits : K.Fits valid)
    (schedule : List (Nat × Nat))
    (fair : ∀ g t, K.InGrid g t → K.length g t ≤ schedule.count (g, t)) :
    ∃ c, K.run valid schedule (Config.start m) = some c ∧
      (∀ g t, K.InGrid g t → (c.threads g t).done = true) ∧
      (∀ i : BitVec 32, i.ult K.n = true → i.toNat < K.blocks * K.threads →
        c.mem (element K.out i) = K.result m i) ∧
      (∀ x, (∀ i : BitVec 32, i.ult K.n = true → i.toNat < K.blocks * K.threads → x ≠ element K.out i) →
        c.mem x = m x) := by
  obtain ⟨c, k, hrun, inv, -, hcount⟩ :=
    K.run_inv traces m valid fits schedule _ _ (K.inv_start m)
  have hdone : ∀ g t, K.InGrid g t → (c.threads g t).done = true := by
    intro g t grid
    rcases hcount g t grid with h | h
    · exact h
    obtain ⟨s, hs, -, hiff⟩ := traces m g t (k g t) (inv.bound g t)
    have : s = c.threads g t := by
      rw [inv.thread g t] at hs
      exact (Option.some.inj hs).symm
    subst this
    refine hiff.mpr ?_
    have := fair g t grid
    omega
  refine ⟨c, hrun, hdone, fun i hi hcover => ?_, fun x hx => ?_⟩
  case refine_2 =>
    refine inv.other x fun g t h => ?_
    have at_ := K.index_toNat fits.numbered h.1
    exact hx _ h.2.1 (by rw [at_.1]; exact at_.2)
  have hpos : 0 < K.threads := by
    rcases Nat.eq_zero_or_pos K.threads with h | h
    · simp [h] at hcover
    · exact h
  have grid : K.InGrid (i.toNat / K.threads) (i.toNat % K.threads) :=
    ⟨Nat.div_lt_of_lt_mul (by rw [Nat.mul_comm]; exact hcover), Nat.mod_lt _ hpos⟩
  have hidx : K.index (i.toNat / K.threads) (i.toNat % K.threads) = i := by
    unfold index
    rw [← BitVec.ofNat_mul, ← BitVec.ofNat_add, Nat.mul_comm, Nat.div_add_mod]
    simp
  have hstored : K.Stored (i.toNat / K.threads) (i.toNat % K.threads)
      (k (i.toNat / K.threads) (i.toNat % K.threads)) := by
    refine ⟨grid, by rw [hidx]; exact hi, ?_⟩
    obtain ⟨s, hs, -, hiff⟩ := traces m _ _ _ (inv.bound (i.toNat / K.threads) (i.toNat % K.threads))
    have : s = c.threads (i.toNat / K.threads) (i.toNat % K.threads) := by
      rw [inv.thread] at hs
      exact (Option.some.inj hs).symm
    subst this
    have := hiff.mp (hdone _ _ grid)
    have stores := fits.stores
    simp [length, hidx, hi] at this
    omega
  have := inv.stored _ _ hstored
  rw [hidx] at this
  exact this

end Elementwise

end PTXModel.Emitted
