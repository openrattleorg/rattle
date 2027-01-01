-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedAccessTrace
public import PTXModel.EmittedMatmulProof

@[expose] public section

namespace PTXModel.Emitted.Matmul

open Elementwise (Config)

def observe (l : Launch) (c : Config) (p : Point) : List GlobalAccess :=
  if ¬ l.InGrid p.1 p.2 then [] else
  let s := c.threads p.1 p.2
  observeAccess p s (action l p.1 p.2 s)

def runWithTrace (l : Launch) (valid : BitVec 64 → Bool) (schedule : List Point) (c : Config) :
    Option (Config × List GlobalAccess) :=
  runWithAccess (step l valid) (observe l) schedule c

theorem runWithTrace_fst (l : Launch) (valid : BitVec 64 → Bool) (schedule : List Point) (c : Config) :
    (runWithTrace l valid schedule c).map Prod.fst = run l valid schedule c :=
  runWithAccess_fst _ _ (run l valid) (fun _ => rfl) (fun _ _ _ => rfl) _ _

/-- Every store uses the output cell belonging to the executing thread. Loads use only the inputs. -/
def AccessIn (l : Launch) (e : GlobalAccess) : Prop :=
  l.InGrid e.thread.1 e.thread.2 ∧ active l e.thread.1 e.thread.2 ∧
    if e.write then e.address = outCell l e.thread.1 e.thread.2 else Input l e.address

private theorem observed (l : Launch) (m : Global) (valid : BitVec 64 → Bool) (fits : Fits l valid)
    (c : Config) (k : Nat → Nat → Nat) (inv : Inv l m c k)
    (p : Point) (e : GlobalAccess) (he : e ∈ observe l c p) : AccessIn l e := by
  obtain ⟨g, t⟩ := p
  by_cases grid : l.InGrid g t
  case neg => simp [observe, grid] at he
  by_cases done : (c.threads g t).done = true
  · simp [observe, observeAccess, grid, done] at he
  obtain ⟨s, hs, fine, _⟩ := fits.trace m grid (inv.bound g t grid)
  rw [inv.thread g t grid] at hs
  have hs' := Option.some.inj hs
  subst s
  unfold Fine at fine
  rcases fine with h | fine
  · exact absurd h done
  cases ha : action l g t (c.threads g t) with
  | none => simp [ha] at fine
  | some act =>
    cases act with
    | next s => simp [observe, observeAccess, grid, done, ha] at he
    | load x after =>
      simp [observe, observeAccess, grid, done, ha] at he
      subst e
      simp only [ha] at fine
      exact ⟨grid, fine.1, read_input l fine.1 fine.2.2⟩
    | store x v s =>
      simp [observe, observeAccess, grid, done, ha] at he
      subst e
      simp only [ha] at fine
      exact ⟨grid, fine.1, fine.2.2.1⟩

private theorem access_aligned (l : Launch) {valid : BitVec 64 → Bool} (fits : Fits l valid)
    {e : GlobalAccess} (h : AccessIn l e) : isAligned e.address = true := by
  have addr := h.2.2
  cases hw : e.write
  · exact fits.input_aligned (by simpa only [hw, Bool.false_eq_true, if_false] using addr)
  · have eq : e.address = outCell l e.thread.1 e.thread.2 := by simpa only [hw, if_true] using addr
    rw [eq]
    exact fits.output_aligned h.2.1

private theorem write_address_ne (l : Launch) {valid : BitVec 64 → Bool} (fits : Fits l valid)
    {x y : GlobalAccess} (hx : AccessIn l x) (hy : AccessIn l y)
    (different : x.thread ≠ y.thread) (writes : x.write = true) : x.address ≠ y.address := by
  have xaddr : x.address = outCell l x.thread.1 x.thread.2 := by simpa only [writes, if_true] using hx.2.2
  have yaddr := hy.2.2
  rw [xaddr]
  cases hw : y.write
  · exact fits.apart _ _ _ hx.2.1 (by simpa only [hw, Bool.false_eq_true, if_false] using yaddr)
  · have eq : y.address = outCell l y.thread.1 y.thread.2 := by simpa only [hw, if_true] using yaddr
    rw [eq]
    intro same
    obtain ⟨row, column⟩ := outCell_inj l hx.2.1 hy.2.1 fits.outFit same
    exact different (Prod.ext row column)

private theorem noConflicts (l : Launch) {valid : BitVec 64 → Bool} (fits : Fits l valid)
    (events : List GlobalAccess) (within : ∀ e ∈ events, AccessIn l e) : NoConflicts events := by
  intro x hx y hy ⟨different, overlap, writes⟩
  have xin := within x hx
  have yin := within y hy
  have eq := GlobalAccess.address_eq_of_overlap x y (access_aligned l fits xin) (access_aligned l fits yin) overlap
  rcases writes with w | w
  · exact write_address_ne l fits xin yin different w eq
  · exact write_address_ne l fits yin xin (Ne.symm different) w eq.symm

/-- Every finite instruction order has a conflict-free global trace, including schedules that end before all returns. -/
theorem matmul_no_conflicts (l : Launch) (m : Global) (valid : BitVec 64 → Bool)
    (blocks32 : l.blocks ≤ 2 ^ 32) (threads32 : l.threads ≤ 2 ^ 32)
    (rightIndex : 0 < l.rows.toNat → 3 * l.columns.toNat ≤ 2 ^ 32)
    (outIndex : l.rows.toNat * l.columns.toNat ≤ 2 ^ 32)
    (leftFit : l.a.toNat + 4 * (3 * l.rows.toNat) ≤ 2 ^ 64)
    (rightFit : l.b.toNat + 4 * (3 * l.columns.toNat) ≤ 2 ^ 64)
    (outFit : l.out.toNat + 4 * (l.rows.toNat * l.columns.toNat) ≤ 2 ^ 64)
    (apart : ∀ g t x, active l g t → Input l x → outCell l g t ≠ x)
    (leftAligned : l.a.toNat % 4 = 0) (rightAligned : l.b.toNat % 4 = 0) (outAligned : l.out.toNat % 4 = 0)
    (inputValid : ∀ x, Input l x → valid x = true)
    (outValid : ∀ g t, active l g t → valid (outCell l g t) = true)
    (schedule : List Point) :
    ∃ final events, runWithTrace l valid schedule (Config.start m) = some (final, events) ∧
      run l valid schedule (Config.start m) = some final ∧ NoConflicts events := by
  let fits : Fits l valid := ⟨blocks32, threads32, rightIndex, outIndex, leftFit, rightFit, outFit,
    apart, leftAligned, rightAligned, outAligned, inputValid, outValid⟩
  have turn (c : Config) (p : Point) (good : ∃ k, Inv l m c k) (_ : True) :
      ∃ next, step l valid c p = some next ∧ (∃ k, Inv l m next k) ∧ ∀ e ∈ observe l c p, AccessIn l e := by
    obtain ⟨k, inv⟩ := good
    obtain ⟨next, k', hstep, inv', _⟩ := step_inv l m valid fits c k inv p.1 p.2
    exact ⟨next, hstep, ⟨k', inv'⟩, fun e he => observed l m valid fits c k inv p e he⟩
  obtain ⟨final, events, hrun, _, within⟩ := runWithAccess_preserves (step l valid) (observe l)
    (fun c => ∃ k, Inv l m c k) (fun _ => True) (AccessIn l) turn schedule _ ⟨_, inv_start l m⟩ (by simp)
  change runWithTrace l valid schedule (Config.start m) = some (final, events) at hrun
  have projection := runWithTrace_fst l valid schedule (Config.start m)
  rw [hrun] at projection
  exact ⟨final, events, hrun, projection.symm, noConflicts l fits events within⟩

end PTXModel.Emitted.Matmul
