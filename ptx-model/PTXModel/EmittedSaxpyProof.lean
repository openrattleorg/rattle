-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Elementwise
public import PTXModel.EmittedSaxpy

/-!
What `saxpy` of `emitted/saxpy.ptx` does, for every launch of at most 2³² threads and every interleaving of its
threads' instructions.
-/

@[expose] public section

namespace PTXModel.Emitted.Saxpy

/-- What a host passes, and the shape of the grid. -/
structure Launch where
  a : Float32
  x : BitVec 64
  y : BitVec 64
  n : BitVec 32
  blocks : Nat
  threads : Nat

def Launch.env (l : Launch) (g t : Nat) : Env :=
  { param64 := fun k => if k = 1 then l.x else l.y,
    param32 := fun _ => l.n,
    paramF32 := fun _ => l.a,
    ctaid := BitVec.ofNat 32 g, ntid := BitVec.ofNat 32 l.threads, tid := BitVec.ofNat 32 t }

/-- `y = a * x + y`: two arrays are read, one of which is written. -/
def kernel (l : Launch) : Elementwise :=
  { code, values := valuesBytes, env := l.env, blocks := l.blocks, threads := l.threads, n := l.n, out := l.y,
    reads := [l.x, l.y],
    result := fun m i => l.a * m (element l.x i) + m (element l.y i),
    inside := 50, outside := 20, store := 48 }

set_option maxHeartbeats 8000000 in
theorem trace_past (l : Launch) (m : Global) (g t : Nat) (h : ((kernel l).index g t).ult l.n = false) (k : Nat)
    (hk : k ≤ 20) :
    ∃ s, (kernel l).solo m g t k = some s ∧ (kernel l).Fine m g t k s ∧ (s.done = true ↔ 20 ≤ k) := by
  have h' : (BitVec.ofNat 32 g * BitVec.ofNat 32 l.threads + BitVec.ofNat 32 t).ult l.n = false := h
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl :
      k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 ∨ k = 7 ∨ k = 8 ∨ k = 9 ∨ k = 10 ∨ k = 11 ∨ k = 12 ∨ k
      = 13 ∨ k = 14 ∨ k = 15 ∨ k = 16 ∨ k = 17 ∨ k = 18 ∨ k = 19 ∨ k = 20 := by omega
  all_goals
    simp [Elementwise.solo, Scheduler.solo, Scheduler.soloStep, Elementwise.action, Elementwise.Fine, Elementwise.index,
      kernel, code, exec, set, plus, isCell, valuesBytes, Launch.env, Env.special, Thread.start, element, h']

set_option maxHeartbeats 40000000 in
theorem trace_in (l : Launch) (m : Global) (g t : Nat) (h : ((kernel l).index g t).ult l.n = true) (k : Nat)
    (hk : k ≤ 50) :
    ∃ s, (kernel l).solo m g t k = some s ∧ (kernel l).Fine m g t k s ∧ (s.done = true ↔ 50 ≤ k) := by
  have h' : (BitVec.ofNat 32 g * BitVec.ofNat 32 l.threads + BitVec.ofNat 32 t).ult l.n = true := h
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl :
      k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 ∨ k = 7 ∨ k = 8 ∨ k = 9 ∨ k = 10 ∨ k = 11 ∨ k = 12 ∨ k
      = 13 ∨ k = 14 ∨ k = 15 ∨ k = 16 ∨ k = 17 ∨ k = 18 ∨ k = 19 ∨ k = 20 ∨ k = 21 ∨ k = 22 ∨ k = 23 ∨ k =
      24 ∨ k = 25 ∨ k = 26 ∨ k = 27 ∨ k = 28 ∨ k = 29 ∨ k = 30 ∨ k = 31 ∨ k = 32 ∨ k = 33 ∨ k = 34 ∨ k = 35
      ∨ k = 36 ∨ k = 37 ∨ k = 38 ∨ k = 39 ∨ k = 40 ∨ k = 41 ∨ k = 42 ∨ k = 43 ∨ k = 44 ∨ k = 45 ∨ k = 46 ∨ k
      = 47 ∨ k = 48 ∨ k = 49 ∨ k = 50 := by omega
  all_goals
    simp [Elementwise.solo, Scheduler.solo, Scheduler.soloStep, Elementwise.action, Elementwise.Fine, Elementwise.index,
      kernel, code, exec, set, plus, number, isCell, valuesBytes, Launch.env, Env.special, Thread.start, element, h']

theorem traces (l : Launch) : (kernel l).Traces := by
  intro m g t k hk
  unfold Elementwise.length at hk ⊢
  change k ≤ (if ((kernel l).index g t).ult l.n then 50 else 20) at hk
  change ∃ s : Thread, _ ∧ _ ∧ (s.done = true ↔ (if ((kernel l).index g t).ult l.n then 50 else 20) ≤ k)
  cases h : ((kernel l).index g t).ult l.n
  · rw [h] at hk
    exact trace_past l m g t h k hk
  · rw [h] at hk
    exact trace_in l m g t h k hk

/-- **What `saxpy` does.** For every memory, every launch of at most 2³² threads on arrays that are aligned and that
are the same or apart, and every schedule that gives each thread of the grid 50 turns or more, in any order: no thread
touches a cell that `valid` refuses, every thread returns, `y[i]` becomes `a * x[i] + y[i]` at each `i` below `n` that
the grid covers, and no other cell has changed. `valid` may be true of the two arrays alone. -/
theorem saxpy (l : Launch) (m : Global) (valid : BitVec 64 → Bool)
    (numbered : l.blocks * l.threads ≤ 2 ^ 32)
    (apart : l.x ≠ l.y → ∀ i j : BitVec 32, i.ult l.n = true → j.ult l.n = true → element l.y i ≠ element l.x j)
    (holds : ∀ i : BitVec 32, i.ult l.n = true → valid (element l.x i) = true ∧ valid (element l.y i) = true)
    (aligned : l.x.toNat % 4 = 0 ∧ l.y.toNat % 4 = 0)
    (schedule : List (Nat × Nat))
    (fair : ∀ g t, g < l.blocks → t < l.threads → 50 ≤ schedule.count (g, t)) :
    ∃ c, (kernel l).run valid schedule (Elementwise.Config.start m) = some c ∧
      (∀ g t, g < l.blocks → t < l.threads → (c.threads g t).done = true) ∧
      (∀ i : BitVec 32, i.ult l.n = true → i.toNat < l.blocks * l.threads →
        c.mem (element l.y i) = l.a * m (element l.x i) + m (element l.y i)) ∧
      (∀ x, (∀ i : BitVec 32, i.ult l.n = true → i.toNat < l.blocks * l.threads → x ≠ element l.y i) →
        c.mem x = m x) := by
  have fits : (kernel l).Fits valid := by
    refine ⟨numbered, fun p hp hne => ?_, fun p hp i hi => ?_, fun p hp => ?_, (by decide : 48 < 50)⟩
    · have hp : p = l.x ∨ p = l.y := by simpa [kernel] using hp
      rcases hp with rfl | rfl
      · exact apart hne
      · exact absurd rfl hne
    · have hp : p = l.y ∨ p = l.x := by
        rcases hp with h | h
        · exact Or.inl h
        · have h : p = l.x ∨ p = l.y := by simpa [kernel] using h
          exact h.symm
      rcases hp with rfl | rfl
      · exact (holds i hi).2
      · exact (holds i hi).1
    · have hp : p = l.y ∨ p = l.x := by
        rcases hp with h | h
        · exact Or.inl h
        · have h : p = l.x ∨ p = l.y := by simpa [kernel] using h
          exact h.symm
      rcases hp with rfl | rfl
      · exact aligned.2
      · exact aligned.1
  have fair' : ∀ g t, (kernel l).InGrid g t → (kernel l).length g t ≤ schedule.count (g, t) := by
    intro g t grid
    have h := fair g t grid.1 grid.2
    refine Nat.le_trans ?_ h
    unfold Elementwise.length
    split
    · exact (by decide : 50 ≤ 50)
    · exact (by decide : 20 ≤ 50)
  obtain ⟨c, hrun, hdone, hresult, hframe⟩ := (kernel l).runs (traces l) m valid fits schedule fair'
  exact ⟨c, hrun, fun g t hg ht => hdone g t ⟨hg, ht⟩, hresult, hframe⟩

end PTXModel.Emitted.Saxpy
