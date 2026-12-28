-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedVectorAdd

/-!
What `vector_add` of `emitted/vector_add.ptx` does, for every launch and every interleaving of its threads'
instructions.
-/

@[expose] public section

namespace PTXModel.Emitted.VectorAdd

/-- Global memory, as cells of 4 bytes by their address. -/
abbrev Mem := BitVec 64 → Float32

/-- What a host passes, and the shape of the grid. -/
structure Launch where
  a : BitVec 64
  b : BitVec 64
  out : BitVec 64
  n : BitVec 32
  blocks : Nat
  threads : Nat

def Launch.env (l : Launch) (g t : Nat) : Env :=
  { param64 := fun k => if k = 0 then l.a else if k = 1 then l.b else l.out,
    param32 := fun _ => l.n,
    ctaid := BitVec.ofNat 32 g, ntid := BitVec.ofNat 32 l.threads, tid := BitVec.ofNat 32 t }

/-- The number of thread `t` of block `g` in the launch, as the kernel computes it, wrapping. -/
def Launch.index (l : Launch) (g t : Nat) : BitVec 32 :=
  BitVec.ofNat 32 g * BitVec.ofNat 32 l.threads + BitVec.ofNat 32 t

/-- The address of the number `i` of the array at `p`. -/
def cell (p : BitVec 64) (i : BitVec 32) : BitVec 64 :=
  p + i.setWidth 64 * 4#64

def action (l : Launch) (g t : Nat) (s : Thread) : Option Act :=
  code[s.pc]? >>= exec valuesBytes (l.env g t) s

/-- One thread run alone against a memory that nothing writes. -/
def soloStep (l : Launch) (m : Mem) (g t : Nat) (s : Thread) : Option Thread :=
  if s.done then some s else
  match action l g t s with
  | some (.next s') => some s'
  | some (.load x k) => some (k (m x))
  | some (.store _ _ s') => some s'
  | none => none

def solo (l : Launch) (m : Mem) (g t : Nat) : Nat → Option Thread
  | 0 => some Thread.start
  | k + 1 => solo l m g t k >>= soloStep l m g t

/-- What may happen at step `k` of a thread. -/
def Fine (l : Launch) (m : Mem) (g t k : Nat) (s : Thread) : Prop :=
  s.done = true ∨
  match action l g t s with
  | some (.next _) => ¬ (k = 43 ∧ (l.index g t).ult l.n = true)
  | some (.load x _) =>
    (l.index g t).ult l.n = true ∧ k ≠ 43 ∧ (x = cell l.a (l.index g t) ∨ x = cell l.b (l.index g t))
  | some (.store x v _) =>
    (l.index g t).ult l.n = true ∧ k = 43 ∧ x = cell l.out (l.index g t) ∧
      v = m (cell l.a (l.index g t)) + m (cell l.b (l.index g t))
  | none => False

/-- The number of instructions of a thread: it skips the body when its number is past the end. -/
def length (l : Launch) (g t : Nat) : Nat :=
  if (l.index g t).ult l.n then 45 else 23

def Trace (l : Launch) (m : Mem) (g t k : Nat) : Prop :=
  ∃ s, solo l m g t k = some s ∧ Fine l m g t k s ∧ (s.done = true ↔ length l g t ≤ k)

theorem trace_past (l : Launch) (m : Mem) (g t : Nat) (h : (l.index g t).ult l.n = false) (k : Nat) (hk : k ≤ 23) :
    Trace l m g t k := by
  have h' : (BitVec.ofNat 32 g * BitVec.ofNat 32 l.threads + BitVec.ofNat 32 t).ult l.n = false := h
  unfold Trace length
  rw [h]
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 ∨ k = 7 ∨ k = 8 ∨
      k = 9 ∨ k = 10 ∨ k = 11 ∨ k = 12 ∨ k = 13 ∨ k = 14 ∨ k = 15 ∨ k = 16 ∨ k = 17 ∨ k = 18 ∨ k = 19 ∨ k = 20 ∨
      k = 21 ∨ k = 22 ∨ k = 23 := by omega
  all_goals
    simp [solo, soloStep, action, Fine, code, exec, set, plus, isCell, valuesBytes, Launch.env, Launch.index,
      Env.special, Thread.start, cell, h']

set_option maxHeartbeats 8000000 in
theorem trace_in (l : Launch) (m : Mem) (g t : Nat) (h : (l.index g t).ult l.n = true) (k : Nat) (hk : k ≤ 45) :
    Trace l m g t k := by
  have h' : (BitVec.ofNat 32 g * BitVec.ofNat 32 l.threads + BitVec.ofNat 32 t).ult l.n = true := h
  unfold Trace length
  rw [h]
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl :
      k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 ∨ k = 7 ∨ k = 8 ∨ k = 9 ∨ k = 10 ∨ k = 11 ∨ k = 12 ∨ k =
      13 ∨ k = 14 ∨ k = 15 ∨ k = 16 ∨ k = 17 ∨ k = 18 ∨ k = 19 ∨ k = 20 ∨ k = 21 ∨ k = 22 ∨ k = 23 ∨ k = 24 ∨
      k = 25 ∨ k = 26 ∨ k = 27 ∨ k = 28 ∨ k = 29 ∨ k = 30 ∨ k = 31 ∨ k = 32 ∨ k = 33 ∨ k = 34 ∨ k = 35 ∨ k =
      36 ∨ k = 37 ∨ k = 38 ∨ k = 39 ∨ k = 40 ∨ k = 41 ∨ k = 42 ∨ k = 43 ∨ k = 44 ∨ k = 45 := by omega
  all_goals
    simp [solo, soloStep, action, Fine, code, exec, set, plus, number, isCell, valuesBytes, Launch.env, Launch.index,
      Env.special, Thread.start, cell, h']

theorem trace (l : Launch) (m : Mem) (g t k : Nat) (hk : k ≤ length l g t) : Trace l m g t k := by
  cases h : (l.index g t).ult l.n
  · exact trace_past l m g t h k (by simpa [length, h] using hk)
  · exact trace_in l m g t h k (by simpa [length, h] using hk)

/-! ## The launch -/

/-- Every thread, by its block and its number in it, and the global memory they share. -/
structure Config where
  threads : Nat → Nat → Thread
  mem : Mem

def Config.start (m : Mem) : Config :=
  { threads := fun _ _ => Thread.start, mem := m }

def update {α : Type} (f : Nat → Nat → α) (g t : Nat) (v : α) : Nat → Nat → α :=
  fun g' t' => if g' = g ∧ t' = t then v else f g' t'

def write (m : Mem) (x : BitVec 64) (v : Float32) : Mem :=
  fun y => if y = x then v else m y

/-- An access of 4 bytes has to be at a multiple of 4. So two cells are the same or share no byte. -/
def aligned (x : BitVec 64) : Bool :=
  x.toNat % 4 == 0

/-- One turn: thread `p` does its next instruction, or nothing once it has returned. `valid` says which cells of
global memory may be touched; `none` is a fault. -/
def Config.step (l : Launch) (valid : BitVec 64 → Bool) (c : Config) (p : Nat × Nat) : Option Config :=
  if (c.threads p.1 p.2).done then some c else
  match action l p.1 p.2 (c.threads p.1 p.2) with
  | some (.next s) => some { c with threads := update c.threads p.1 p.2 s }
  | some (.load x k) =>
    if valid x && aligned x then some { c with threads := update c.threads p.1 p.2 (k (c.mem x)) } else none
  | some (.store x v s) =>
    if valid x && aligned x then some { threads := update c.threads p.1 p.2 s, mem := write c.mem x v } else none
  | none => none

/-- A schedule says which thread has each turn: any order of the threads' instructions. -/
def Config.run (l : Launch) (valid : BitVec 64 → Bool) : List (Nat × Nat) → Config → Option Config
  | [], c => some c
  | p :: rest, c => Config.step l valid c p >>= Config.run l valid rest

/-- The result's numbers aren't those of an input. -/
def Separate (l : Launch) : Prop :=
  ∀ i j : BitVec 32, i.ult l.n = true → j.ult l.n = true →
    cell l.out i ≠ cell l.a j ∧ cell l.out i ≠ cell l.b j

/-- The three arrays start at multiples of 4. -/
def Aligned (l : Launch) : Prop :=
  l.a.toNat % 4 = 0 ∧ l.b.toNat % 4 = 0 ∧ l.out.toNat % 4 = 0

theorem cell_aligned (p : BitVec 64) (i : BitVec 32) (h : p.toNat % 4 = 0) : aligned (cell p i) = true := by
  have hi := i.isLt
  simp [aligned, cell, BitVec.toNat_add, BitVec.toNat_mul, BitVec.toNat_setWidth]
  omega

/-- The three arrays may be touched. -/
def Holds (l : Launch) (valid : BitVec 64 → Bool) : Prop :=
  ∀ i : BitVec 32, i.ult l.n = true →
    valid (cell l.a i) = true ∧ valid (cell l.b i) = true ∧ valid (cell l.out i) = true

theorem cell_inj (p : BitVec 64) (i j : BitVec 32) (h : cell p i = cell p j) : i = j := by
  have h4 : i.setWidth 64 * 4#64 = j.setWidth 64 * 4#64 := by
    unfold cell at h
    exact (BitVec.add_right_inj p).mp h
  have hn := congrArg BitVec.toNat h4
  have hi := i.isLt
  have hj := j.isLt
  simp [BitVec.toNat_mul, BitVec.toNat_setWidth] at hn
  apply BitVec.eq_of_toNat_eq
  omega

/-- What thread `g`, `t` leaves in the result once it has done `k` instructions. -/
def Stored (l : Launch) (g t k : Nat) : Prop :=
  (l.index g t).ult l.n = true ∧ 44 ≤ k

/-- The number that belongs at `i`. -/
def sum (l : Launch) (m : Mem) (i : BitVec 32) : Float32 :=
  m (cell l.a i) + m (cell l.b i)

/-- Each thread is where it would be alone after its `k` instructions; global memory is what it was, but for the
results already stored. -/
structure Inv (l : Launch) (m : Mem) (c : Config) (k : Nat → Nat → Nat) : Prop where
  thread : ∀ g t, solo l m g t (k g t) = some (c.threads g t)
  bound : ∀ g t, k g t ≤ length l g t
  other : ∀ x, (∀ g t, Stored l g t (k g t) → x ≠ cell l.out (l.index g t)) → c.mem x = m x
  stored : ∀ g t, Stored l g t (k g t) → c.mem (cell l.out (l.index g t)) = sum l m (l.index g t)

theorem inv_start (l : Launch) (m : Mem) : Inv l m (Config.start m) (fun _ _ => 0) := by
  refine ⟨fun g t => rfl, fun g t => Nat.zero_le _, fun x _ => rfl, fun g t h => ?_⟩
  exact absurd h.2 (by omega)

theorem step_inv (l : Launch) (m : Mem) (valid : BitVec 64 → Bool) (sep : Separate l) (holds : Holds l valid)
    (al : Aligned l) (c : Config) (k : Nat → Nat → Nat) (inv : Inv l m c k) (g t : Nat) :
    ∃ c' k', Config.step l valid c (g, t) = some c' ∧ Inv l m c' k' ∧ (∀ g' t', k g' t' ≤ k' g' t') ∧
      ((c'.threads g t).done = true ∨ k g t + 1 ≤ k' g t) ∧
      (∀ g' t', (c.threads g' t').done = true → (c'.threads g' t').done = true) := by
  by_cases hdone : (c.threads g t).done = true
  · exact ⟨c, k, by simp [Config.step, hdone], inv, fun _ _ => Nat.le_refl _, Or.inl hdone, fun _ _ h => h⟩
  have hdone' : (c.threads g t).done = false := by simpa using hdone
  obtain ⟨s, hs, hfine, hiff⟩ := trace l m g t (k g t) (inv.bound g t)
  have hsame : s = c.threads g t := by
    rw [inv.thread g t] at hs
    exact (Option.some.inj hs).symm
  subst hsame
  have hlt : k g t + 1 ≤ length l g t := by
    have : ¬ length l g t ≤ k g t := fun h => hdone (hiff.mpr h)
    omega
  obtain ⟨s1, hs1, -, -⟩ := trace l m g t (k g t + 1) hlt
  have hstep : soloStep l m g t (c.threads g t) = some s1 := by
    have : solo l m g t (k g t + 1) = soloStep l m g t (c.threads g t) := by
      simp [solo, inv.thread g t]
    rw [← this]; exact hs1
  let k' := update k g t (k g t + 1)
  have hk'same : k' g t = k g t + 1 := by simp [k', update]
  have hk'other : ∀ g' t', ¬ (g' = g ∧ t' = t) → k' g' t' = k g' t' := fun g' t' h => by simp [k', update, h]
  have hmono : ∀ g' t', k g' t' ≤ k' g' t' := by
    intro g' t'
    by_cases h : g' = g ∧ t' = t
    · obtain ⟨rfl, rfl⟩ := h; omega
    · rw [hk'other g' t' h]; exact Nat.le_refl _
  have hbound : ∀ g' t', k' g' t' ≤ length l g' t' := by
    intro g' t'
    by_cases h : g' = g ∧ t' = t
    · obtain ⟨rfl, rfl⟩ := h; omega
    · rw [hk'other g' t' h]; exact inv.bound g' t'
  have hthread : ∀ g' t', solo l m g' t' (k' g' t') = some (update c.threads g t s1 g' t') := by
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
  have hsame_stored : ¬ (k g t = 43 ∧ (l.index g t).ult l.n = true) →
      ∀ g' t', Stored l g' t' (k' g' t') ↔ Stored l g' t' (k g' t') := by
    intro hno g' t'
    by_cases h : g' = g ∧ t' = t
    · obtain ⟨rfl, rfl⟩ := h
      unfold Stored
      rw [hk'same]
      constructor
      · intro ⟨hi, hge⟩
        refine ⟨hi, ?_⟩
        have : k g' t' ≠ 43 := fun e => hno ⟨e, hi⟩
        omega
      · intro ⟨hi, hge⟩
        exact ⟨hi, by omega⟩
    · rw [hk'other g' t' h]
  have hdone_or : ∀ s2 : Thread, (s2.done = true ∨ k g t + 1 ≤ k' g t) := fun _ => Or.inr (by omega)
  unfold Fine at hfine
  rcases hfine with h | hfine
  · exact absurd h hdone
  unfold soloStep at hstep
  simp only [hdone', Bool.false_eq_true, if_false] at hstep
  cases hact : action l g t (c.threads g t) with
  | none => simp [hact] at hfine
  | some act =>
    cases act with
    | next s' =>
      simp only [hact] at hfine hstep
      have he : s' = s1 := Option.some.inj hstep
      subst he
      refine ⟨{ c with threads := update c.threads g t s' }, k',
        by simp [Config.step, hdone', hact], ⟨hthread, hbound, ?_, ?_⟩, hmono, hdone_or _, hkeep⟩
      · intro x hx
        exact inv.other x fun g' t' h => hx g' t' ((hsame_stored hfine g' t').mpr h)
      · intro g' t' h
        exact inv.stored g' t' ((hsame_stored hfine g' t').mp h)
    | load x f =>
      simp only [hact] at hfine hstep
      obtain ⟨hi, hne, hx⟩ := hfine
      have hvalid : valid x = true := by
        rcases hx with rfl | rfl
        · exact (holds _ hi).1
        · exact (holds _ hi).2.1
      have halign : aligned x = true := by
        rcases hx with rfl | rfl
        · exact cell_aligned _ _ al.1
        · exact cell_aligned _ _ al.2.1
      have hmem : c.mem x = m x := by
        refine inv.other x fun g' t' h => ?_
        rcases hx with rfl | rfl
        · exact fun e => (sep _ _ h.1 hi).1 e.symm
        · exact fun e => (sep _ _ h.1 hi).2 e.symm
      have he : f (c.mem x) = s1 := by
        rw [hmem]; exact Option.some.inj hstep
      have hno : ¬ (k g t = 43 ∧ (l.index g t).ult l.n = true) := fun h => hne h.1
      refine ⟨{ c with threads := update c.threads g t s1 }, k',
        by simp [Config.step, hdone', hact, hvalid, halign, he], ⟨hthread, hbound, ?_, ?_⟩, hmono, hdone_or _, hkeep⟩
      · intro y hy
        exact inv.other y fun g' t' h => hy g' t' ((hsame_stored hno g' t').mpr h)
      · intro g' t' h
        exact inv.stored g' t' ((hsame_stored hno g' t').mp h)
    | store x v s' =>
      simp only [hact] at hfine hstep
      obtain ⟨hi, h43, hx, hv⟩ := hfine
      have he : s' = s1 := Option.some.inj hstep
      subst he
      have hvalid : valid x = true := by rw [hx]; exact (holds _ hi).2.2
      have halign : aligned x = true := by rw [hx]; exact cell_aligned _ _ al.2.2
      have hnew : Stored l g t (k' g t) := ⟨hi, by omega⟩
      refine ⟨{ threads := update c.threads g t s', mem := write c.mem x v }, k',
        by simp [Config.step, hdone', hact, hvalid, halign], ⟨hthread, hbound, ?_, ?_⟩, hmono, hdone_or _, hkeep⟩
      · intro y hy
        have hyx : y ≠ x := by rw [hx]; exact hy g t hnew
        show write c.mem x v y = m y
        simp only [write, hyx, if_false]
        refine inv.other y fun g' t' h => hy g' t' ⟨h.1, ?_⟩
        exact Nat.le_trans h.2 (hmono g' t')
      · intro g' t' h
        show write c.mem x v (cell l.out (l.index g' t')) = sum l m (l.index g' t')
        by_cases hc : cell l.out (l.index g' t') = x
        · have hidx : l.index g' t' = l.index g t := cell_inj l.out _ _ (hc.trans hx)
          rw [hidx] at hc ⊢
          simp [write, hc, hv, sum]
        · simp only [write, hc, if_false]
          have hnot : ¬ (g' = g ∧ t' = t) := by
            intro ⟨e1, e2⟩
            subst e1; subst e2
            exact hc hx.symm
          refine inv.stored g' t' ?_
          rw [hk'other g' t' hnot] at h
          exact h

theorem run_inv (l : Launch) (m : Mem) (valid : BitVec 64 → Bool) (sep : Separate l) (holds : Holds l valid)
    (al : Aligned l) (schedule : List (Nat × Nat)) (c : Config) (k : Nat → Nat → Nat) (inv : Inv l m c k) :
    ∃ c' k', Config.run l valid schedule c = some c' ∧ Inv l m c' k' ∧
      (∀ g t, (c.threads g t).done = true → (c'.threads g t).done = true) ∧
      (∀ g t, (c'.threads g t).done = true ∨ k g t + schedule.count (g, t) ≤ k' g t) := by
  induction schedule generalizing c k with
  | nil => exact ⟨c, k, rfl, inv, fun _ _ h => h, fun g t => Or.inr (by simp)⟩
  | cons p rest ih =>
    obtain ⟨c1, k1, hstep, inv1, hmono, hturn, hkeep⟩ := step_inv l m valid sep holds al c k inv p.1 p.2
    obtain ⟨c2, k2, hrun, inv2, hkeep2, hcount⟩ := ih c1 k1 inv1
    refine ⟨c2, k2, ?_, inv2, fun g t h => hkeep2 g t (hkeep g t h), fun g t => ?_⟩
    · simp only [Config.run, show (p.1, p.2) = p from rfl] at hstep ⊢
      simp [hstep, hrun]
    by_cases hp : p = (g, t)
    · subst hp
      rcases hturn with h | h
      · exact Or.inl (hkeep2 g t h)
      rcases hcount g t with h2 | h2
      · exact Or.inl h2
      · refine Or.inr ?_
        simp only [List.count_cons_self]
        simp only at h
        omega
    · rcases hcount g t with h2 | h2
      · exact Or.inl h2
      · refine Or.inr ?_
        rw [List.count_cons_of_ne hp]
        exact Nat.le_trans (Nat.add_le_add_right (hmono g t) _) h2

/-- **What `vector_add` does.** For every memory, every launch whose arrays are aligned and whose result is apart from
its inputs, and every schedule that gives each thread of the grid 45 turns or more, in any order: no thread touches anything but the three
arrays, every thread returns, the result has `a[i] + b[i]` at each `i` below `n` that the grid covers, and no cell
outside the result has changed. `valid` may be true of the three arrays alone: that is the sense in which nothing else is touched. -/
theorem vector_add (l : Launch) (m : Mem) (valid : BitVec 64 → Bool) (sep : Separate l) (holds : Holds l valid)
    (al : Aligned l) (schedule : List (Nat × Nat))
    (fair : ∀ g t, g < l.blocks → t < l.threads → 45 ≤ schedule.count (g, t)) :
    ∃ c, Config.run l valid schedule (Config.start m) = some c ∧
      (∀ g t, g < l.blocks → t < l.threads → (c.threads g t).done = true) ∧
      (∀ i : BitVec 32, i.ult l.n = true → i.toNat < l.blocks * l.threads →
        c.mem (cell l.out i) = m (cell l.a i) + m (cell l.b i)) ∧
      (∀ x, (∀ i : BitVec 32, i.ult l.n = true → x ≠ cell l.out i) → c.mem x = m x) := by
  obtain ⟨c, k, hrun, inv, -, hcount⟩ :=
    run_inv l m valid sep holds al schedule _ _ (inv_start l m)
  have hlength : ∀ g t, length l g t ≤ 45 := fun g t => by unfold length; split <;> omega
  have hdone : ∀ g t, g < l.blocks → t < l.threads → (c.threads g t).done = true := by
    intro g t hg ht
    rcases hcount g t with h | h
    · exact h
    obtain ⟨s, hs, -, hiff⟩ := trace l m g t (k g t) (inv.bound g t)
    have : s = c.threads g t := by
      rw [inv.thread g t] at hs
      exact (Option.some.inj hs).symm
    subst this
    refine hiff.mpr ?_
    have := fair g t hg ht
    have := hlength g t
    omega
  refine ⟨c, hrun, hdone, fun i hi hcover => ?_, fun x hx => inv.other x fun g t h => hx _ h.1⟩
  have hpos : 0 < l.threads := by
    rcases Nat.eq_zero_or_pos l.threads with h | h
    · simp [h] at hcover
    · exact h
  have hg : i.toNat / l.threads < l.blocks := Nat.div_lt_of_lt_mul (by rw [Nat.mul_comm]; exact hcover)
  have ht : i.toNat % l.threads < l.threads := Nat.mod_lt _ hpos
  have hidx : l.index (i.toNat / l.threads) (i.toNat % l.threads) = i := by
    unfold Launch.index
    rw [← BitVec.ofNat_mul, ← BitVec.ofNat_add, Nat.mul_comm, Nat.div_add_mod]
    simp
  have hstored : Stored l (i.toNat / l.threads) (i.toNat % l.threads)
      (k (i.toNat / l.threads) (i.toNat % l.threads)) := by
    refine ⟨by rw [hidx]; exact hi, ?_⟩
    obtain ⟨s, hs, -, hiff⟩ := trace l m _ _ _ (inv.bound (i.toNat / l.threads) (i.toNat % l.threads))
    have : s = c.threads (i.toNat / l.threads) (i.toNat % l.threads) := by
      rw [inv.thread] at hs
      exact (Option.some.inj hs).symm
    subst this
    have := hiff.mp (hdone _ _ hg ht)
    simp [length, hidx, hi] at this
    omega
  have := inv.stored _ _ hstored
  rw [hidx] at this
  exact this

/-- The hypotheses can be met for any `n`: arrays 2⁴⁰ bytes apart. -/
theorem apart (n : BitVec 32) (blocks threads : Nat) :
    Separate { a := 0, b := 0x10000000000, out := 0x20000000000, n, blocks, threads } := by
  intro i j _ _
  have hi := i.isLt
  have hj := j.isLt
  constructor <;> intro h <;> have hn := congrArg BitVec.toNat h <;>
    simp [cell, BitVec.toNat_add, BitVec.toNat_mul, BitVec.toNat_setWidth] at hn <;> omega

end PTXModel.Emitted.VectorAdd
