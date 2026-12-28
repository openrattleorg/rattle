-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedAccessTrace
public import PTXModel.EmittedVectorAddProof
public import PTXModel.EmittedSaxpyProof

/-! Every finite schedule of the two emitted kernels is free of conflicting global accesses. -/

@[expose] public section

namespace PTXModel.Emitted
namespace Elementwise

variable (K : Elementwise)

private theorem shared_byte_eq (x y : GlobalAccess) (hx : isAligned x.address = true)
    (hy : isAligned y.address = true) (overlap : ∃ byte, x.touches byte ∧ y.touches byte) :
    x.address = y.address := by
  obtain ⟨byte, hxbyte, hybyte⟩ := overlap
  unfold GlobalAccess.touches at hxbyte hybyte
  simp only [isAligned, beq_iff_eq] at hx hy
  apply BitVec.eq_of_toNat_eq
  omega

private theorem access_aligned {valid : BitVec 64 → Bool} (fits : K.Fits valid)
    {e : GlobalAccess} (h : K.AccessIn e) : isAligned e.address = true := by
  obtain ⟨_, _, hx⟩ := h
  cases hw : e.write
  · obtain ⟨p, hp, he⟩ := by simpa only [hw, Bool.false_eq_true, if_false] using hx
    rw [he]
    exact element_aligned _ _ (fits.aligned p (Or.inr hp))
  · have he := by simpa only [hw, if_true] using hx
    rw [he]
    exact element_aligned _ _ (fits.aligned _ (Or.inl rfl))

private theorem write_address_ne {valid : BitVec 64 → Bool} (fits : K.Fits valid)
    {x y : GlobalAccess} (hx : K.AccessIn x) (hy : K.AccessIn y)
    (different : x.thread ≠ y.thread) (writes : x.write = true) : x.address ≠ y.address := by
  obtain ⟨xgrid, xi, xaddr⟩ := hx
  obtain ⟨ygrid, yi, yaddr⟩ := hy
  have index_ne : K.index x.thread.1 x.thread.2 ≠ K.index y.thread.1 y.thread.2 := by
    intro eq
    obtain ⟨g, t⟩ := K.index_inj fits.numbered xgrid ygrid eq
    exact different (Prod.ext g t)
  have hsame : element K.out (K.index x.thread.1 x.thread.2) ≠
      element K.out (K.index y.thread.1 y.thread.2) := fun h => index_ne (element_inj _ _ _ h)
  simp only [writes, if_true] at xaddr
  rw [xaddr]
  cases hw : y.write
  · simp only [hw, Bool.false_eq_true, if_false] at yaddr
    obtain ⟨p, hp, he⟩ := yaddr
    rw [he]
    by_cases same : p = K.out
    · simpa only [same] using hsame
    · exact fits.apart p hp same _ _ xi yi
  · simp only [hw, if_true] at yaddr
    rwa [yaddr]

theorem noConflicts {valid : BitVec 64 → Bool} (fits : K.Fits valid)
    (events : List GlobalAccess) (within : ∀ e ∈ events, K.AccessIn e) : NoConflicts events := by
  intro x hx y hy ⟨different, overlap, writes⟩
  have xin := within x hx
  have yin := within y hy
  have same := shared_byte_eq x y (K.access_aligned fits xin) (K.access_aligned fits yin) overlap
  rcases writes with w | w
  · exact K.write_address_ne fits xin yin different w same
  · exact K.write_address_ne fits yin xin (Ne.symm different) w same.symm

end Elementwise

namespace VectorAdd

/-- Describe the arrays of the existing vector-add machine for the common access proof. -/
def accessKernel (l : Launch) : Elementwise :=
  { code, values := valuesBytes, env := l.env, blocks := l.blocks, threads := l.threads, n := l.n, out := l.out,
    reads := [l.a, l.b],
    result := fun m i => m (cell l.a i) + m (cell l.b i),
    inside := 45, outside := 23, store := 43 }

def observe (l : Launch) (c : Config) (p : Point) : List GlobalAccess :=
  let s := c.threads p.1 p.2
  observeAccess p s (action l p.1 p.2 s)

def runWithTrace (l : Launch) (valid : BitVec 64 → Bool) (schedule : List Point) (c : Config) :
    Option (Config × List GlobalAccess) :=
  runWithAccess (Config.step l valid) (observe l) schedule c

theorem runWithTrace_fst (l : Launch) (valid : BitVec 64 → Bool) (schedule : List Point) (c : Config) :
    (runWithTrace l valid schedule c).map Prod.fst = Config.run l valid schedule c :=
  runWithAccess_fst _ _ (Config.run l valid) (fun _ => rfl) (fun _ _ _ => rfl) _ _

private theorem access_fits (l : Launch) (valid : BitVec 64 → Bool) (sep : Separate l) (holds : Holds l valid)
    (aligned : Aligned l) (numbered : l.blocks * l.threads ≤ 2 ^ 32) : (accessKernel l).Fits valid := by
  refine ⟨numbered, ?_, ?_, ?_, (by decide : 43 < 45)⟩
  · intro p hp _ i j hi hj
    have hp : p = l.a ∨ p = l.b := by simpa [accessKernel] using hp
    rcases hp with rfl | rfl
    · exact (sep i j hi hj).1
    · exact (sep i j hi hj).2
  · intro p hp i hi
    have hp : p = l.out ∨ p = l.a ∨ p = l.b := by simpa [accessKernel] using hp
    rcases hp with rfl | rfl | rfl
    · exact (holds i hi).2.2
    · exact (holds i hi).1
    · exact (holds i hi).2.1
  · intro p hp
    have hp : p = l.out ∨ p = l.a ∨ p = l.b := by simpa [accessKernel] using hp
    rcases hp with rfl | rfl | rfl
    · exact aligned.2.2
    · exact aligned.1
    · exact aligned.2.1

private theorem access_in (l : Launch) (m : Mem) (c : Config) (k : Nat → Nat → Nat) (inv : Inv l m c k)
    (p : Point) (grid : (accessKernel l).InGrid p.1 p.2)
    (e : GlobalAccess) (he : e ∈ observe l c p) : (accessKernel l).AccessIn e := by
  obtain ⟨g, t⟩ := p
  by_cases done : (c.threads g t).done = true
  · simp [observe, observeAccess, done] at he
  obtain ⟨s, hs, fine, _⟩ := trace l m g t (k g t) (inv.bound g t)
  rw [inv.thread g t] at hs
  have hs' := Option.some.inj hs
  subst s
  unfold Fine at fine
  rcases fine with h | fine
  · exact absurd h done
  cases hact : action l g t (c.threads g t) with
  | none => simp [hact] at fine
  | some act =>
    cases act with
    | next s => simp [observe, observeAccess, done, hact] at he
    | load x after =>
      simp [observe, observeAccess, done, hact] at he
      subst e
      simp only [hact] at fine
      obtain ⟨hi, _, hx | hx⟩ := fine
      · exact ⟨grid, hi, l.a, by simp [accessKernel], hx⟩
      · exact ⟨grid, hi, l.b, by simp [accessKernel], hx⟩
    | store x v s =>
      simp [observe, observeAccess, done, hact] at he
      subst e
      simp only [hact] at fine
      exact ⟨grid, fine.1, fine.2.2.1⟩

/-- For every finite in-grid order, the emitted vector-add execution succeeds and its trace has no conflicting pair. -/
theorem vector_add_no_conflicts (l : Launch) (m : Mem) (valid : BitVec 64 → Bool) (sep : Separate l)
    (holds : Holds l valid) (aligned : Aligned l) (numbered : l.blocks * l.threads ≤ 2 ^ 32)
    (schedule : List Point) (inGrid : ∀ p ∈ schedule, p.1 < l.blocks ∧ p.2 < l.threads) :
    ∃ final events, runWithTrace l valid schedule (Config.start m) = some (final, events) ∧
      Config.run l valid schedule (Config.start m) = some final ∧ NoConflicts events := by
  let K := accessKernel l
  have turn (c : Config) (p : Point) (good : ∃ k, Inv l m c k) (inside : K.InGrid p.1 p.2) :
      ∃ next, Config.step l valid c p = some next ∧ (∃ k, Inv l m next k) ∧ ∀ e ∈ observe l c p, K.AccessIn e := by
    obtain ⟨k, inv⟩ := good
    obtain ⟨next, k', hs, inv', _⟩ := step_inv l m valid sep holds aligned c k inv p.1 p.2
    exact ⟨next, hs, ⟨k', inv'⟩, fun e he => access_in l m c k inv p inside e he⟩
  obtain ⟨final, events, hrun, _, hwithin⟩ := runWithAccess_preserves (Config.step l valid) (observe l)
    (fun c => ∃ k, Inv l m c k) (fun p => K.InGrid p.1 p.2) K.AccessIn turn schedule _ ⟨_, inv_start l m⟩ inGrid
  change runWithTrace l valid schedule (Config.start m) = some (final, events) at hrun
  have projection := runWithTrace_fst l valid schedule (Config.start m)
  rw [hrun] at projection
  exact ⟨final, events, hrun, projection.symm, K.noConflicts (access_fits l valid sep holds aligned numbered) _ hwithin⟩

end VectorAdd

namespace Saxpy

def runWithTrace (l : Launch) (valid : BitVec 64 → Bool) (schedule : List Point) (c : Elementwise.Config) :
    Option (Elementwise.Config × List GlobalAccess) :=
  runWithAccess ((kernel l).step valid) (fun c p => (kernel l).access p (c.threads p.1 p.2)) schedule c

theorem runWithTrace_fst (l : Launch) (valid : BitVec 64 → Bool) (schedule : List Point) (c : Elementwise.Config) :
    (runWithTrace l valid schedule c).map Prod.fst = (kernel l).run valid schedule c :=
  runWithAccess_fst _ _ ((kernel l).run valid) (fun _ => rfl) (fun _ _ _ => rfl) _ _

private theorem access_fits (l : Launch) (valid : BitVec 64 → Bool)
    (numbered : l.blocks * l.threads ≤ 2 ^ 32)
    (apart : l.x ≠ l.y → ∀ i j : BitVec 32, i.ult l.n = true → j.ult l.n = true → element l.y i ≠ element l.x j)
    (holds : ∀ i : BitVec 32, i.ult l.n = true → valid (element l.x i) = true ∧ valid (element l.y i) = true)
    (aligned : l.x.toNat % 4 = 0 ∧ l.y.toNat % 4 = 0) : (kernel l).Fits valid := by
  refine ⟨numbered, ?_, ?_, ?_, (by decide : 48 < 50)⟩
  · intro p hp hne
    have hp : p = l.x ∨ p = l.y := by simpa [kernel] using hp
    rcases hp with rfl | rfl
    · exact apart hne
    · exact absurd rfl hne
  · intro p hp i hi
    simp [kernel] at hp
    rcases hp with rfl | rfl | rfl
    · exact (holds i hi).2
    · exact (holds i hi).1
    · exact (holds i hi).2
  · intro p hp
    simp [kernel] at hp
    rcases hp with rfl | rfl | rfl
    · exact aligned.2
    · exact aligned.1
    · exact aligned.2

private theorem access_in (l : Launch) (m : Global) (c : Elementwise.Config) (k : Nat → Nat → Nat)
    (inv : (kernel l).Inv m c k) (p : Point)
    (e : GlobalAccess) (he : e ∈ (kernel l).access p (c.threads p.1 p.2)) : (kernel l).AccessIn e := by
  obtain ⟨g, t⟩ := p
  by_cases grid : (kernel l).InGrid g t
  case neg => simp [Elementwise.access, grid] at he
  by_cases done : (c.threads g t).done = true
  · simp [Elementwise.access, observeAccess, grid, done] at he
  obtain ⟨s, hs, fine, _⟩ := traces l m g t (k g t) (inv.bound g t)
  rw [inv.thread g t] at hs
  have hs' := Option.some.inj hs
  subst s
  unfold Elementwise.Fine at fine
  rcases fine with h | fine
  · exact absurd h done
  cases hact : (kernel l).action g t (c.threads g t) with
  | none => simp [hact] at fine
  | some act =>
    cases act with
    | next s => simp [Elementwise.access, observeAccess, grid, done, hact] at he
    | load x after =>
      simp [Elementwise.access, observeAccess, grid, done, hact] at he
      subst e
      simp only [hact] at fine
      exact ⟨grid, fine.1, fine.2.2⟩
    | store x v s =>
      simp [Elementwise.access, observeAccess, grid, done, hact] at he
      subst e
      simp only [hact] at fine
      exact ⟨grid, fine.1, fine.2.2.1⟩

/-- For every finite order, emitted SAXPY succeeds and its trace has no conflicting pair. The output `y` is read
by the same thread that writes it. Turns outside the grid are ignored by the runner. -/
theorem saxpy_no_conflicts (l : Launch) (m : Global) (valid : BitVec 64 → Bool)
    (numbered : l.blocks * l.threads ≤ 2 ^ 32)
    (apart : l.x ≠ l.y → ∀ i j : BitVec 32, i.ult l.n = true → j.ult l.n = true → element l.y i ≠ element l.x j)
    (holds : ∀ i : BitVec 32, i.ult l.n = true → valid (element l.x i) = true ∧ valid (element l.y i) = true)
    (aligned : l.x.toNat % 4 = 0 ∧ l.y.toNat % 4 = 0) (schedule : List Point) :
    ∃ final events, runWithTrace l valid schedule (Elementwise.Config.start m) = some (final, events) ∧
      (kernel l).run valid schedule (Elementwise.Config.start m) = some final ∧ NoConflicts events := by
  let K := kernel l
  let fits := access_fits l valid numbered apart holds aligned
  let seen := fun (c : Elementwise.Config) (p : Point) => K.access p (c.threads p.1 p.2)
  have turn (c : Elementwise.Config) (p : Point) (good : ∃ k, K.Inv m c k) (_ : True) :
      ∃ next, K.step valid c p = some next ∧ (∃ k, K.Inv m next k) ∧ ∀ e ∈ seen c p, K.AccessIn e := by
    obtain ⟨k, inv⟩ := good
    obtain ⟨next, k', hs, inv', _⟩ := K.step_inv (traces l) m valid fits c k inv p.1 p.2
    exact ⟨next, hs, ⟨k', inv'⟩, fun e he => access_in l m c k inv p e he⟩
  obtain ⟨final, events, hrun, _, hwithin⟩ := runWithAccess_preserves (K.step valid) seen
    (fun c => ∃ k, K.Inv m c k) (fun _ => True) K.AccessIn turn schedule _ ⟨_, K.inv_start m⟩ (fun _ _ => trivial)
  change runWithTrace l valid schedule (Elementwise.Config.start m) = some (final, events) at hrun
  have projection := runWithTrace_fst l valid schedule (Elementwise.Config.start m)
  rw [hrun] at projection
  exact ⟨final, events, hrun, projection.symm, K.noConflicts fits _ hwithin⟩

end Saxpy
end PTXModel.Emitted
