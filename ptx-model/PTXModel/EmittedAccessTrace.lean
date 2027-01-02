-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Elementwise

@[expose] public section

namespace PTXModel.Emitted

abbrev Point := Nat × Nat

structure GlobalAccess where
  thread : Point
  address : BitVec 64
  write : Bool
  deriving DecidableEq, Repr

/-- A global load or store of these kernels touches four consecutive bytes. -/
def GlobalAccess.touches (e : GlobalAccess) (byte : Nat) : Prop :=
  e.address.toNat ≤ byte ∧ byte < e.address.toNat + 4

theorem GlobalAccess.address_eq_of_overlap (x y : GlobalAccess) (hx : isAligned x.address = true)
    (hy : isAligned y.address = true) (overlap : ∃ byte, x.touches byte ∧ y.touches byte) :
    x.address = y.address := by
  obtain ⟨byte, hxbyte, hybyte⟩ := overlap
  unfold GlobalAccess.touches at hxbyte hybyte
  simp only [isAligned, beq_iff_eq] at hx hy
  apply BitVec.eq_of_toNat_eq
  omega

def GlobalAccess.conflicts (x y : GlobalAccess) : Prop :=
  x.thread ≠ y.thread ∧ (∃ byte, x.touches byte ∧ y.touches byte) ∧
    (x.write = true ∨ y.write = true)

def NoConflicts (events : List GlobalAccess) : Prop :=
  ∀ x ∈ events, ∀ y ∈ events, ¬ x.conflicts y

/-- Observe the global action of the thread at the start of its turn. The caller records it only if the step succeeds. -/
def observeAccess (p : Point) (s : Thread) (action : Option Act) : List GlobalAccess :=
  if s.done then [] else
  match action with
  | some (.load x _) => [⟨p, x, false⟩]
  | some (.store x _ _) => [⟨p, x, true⟩]
  | _ => []

def Elementwise.access (K : Elementwise) (p : Point) (s : Thread) : List GlobalAccess :=
  if ¬ K.InGrid p.1 p.2 then [] else observeAccess p s (K.action p.1 p.2 s)

/-- Use the original step for every turn. An unsuccessful run has no resulting state or trace. -/
def runWithAccess {C : Type} (step : C → Point → Option C) (access : C → Point → List GlobalAccess) :
    List Point → C → Option (C × List GlobalAccess)
  | [], c => some (c, [])
  | p :: rest, c => do
    let next ← step c p
    let (final, events) ← runWithAccess step access rest next
    return (final, access c p ++ events)

theorem runWithAccess_fst {C : Type} (step : C → Point → Option C) (access : C → Point → List GlobalAccess)
    (run : List Point → C → Option C) (empty : ∀ c, run [] c = some c)
    (turn : ∀ p rest c, run (p :: rest) c = step c p >>= run rest) (schedule : List Point) (c : C) :
    (runWithAccess step access schedule c).map Prod.fst = run schedule c := by
  induction schedule generalizing c with
  | nil => simp [runWithAccess, empty]
  | cons p rest ih =>
    rw [turn]
    cases h : step c p with
    | none => simp [runWithAccess, h]
    | some next =>
      change _ = run rest next
      rw [← ih next]
      cases hrest : runWithAccess step access rest next <;> simp [runWithAccess, h, hrest]

theorem runWithAccess_preserves {C : Type} (step : C → Point → Option C)
    (access : C → Point → List GlobalAccess) (Good : C → Prop) (Allowed : Point → Prop)
    (Within : GlobalAccess → Prop)
    (turn : ∀ c p, Good c → Allowed p →
      ∃ next, step c p = some next ∧ Good next ∧ ∀ e ∈ access c p, Within e)
    (schedule : List Point) (c : C) (start : Good c) (allowed : ∀ p ∈ schedule, Allowed p) :
    ∃ final events, runWithAccess step access schedule c = some (final, events) ∧
      Good final ∧ ∀ e ∈ events, Within e := by
  induction schedule generalizing c with
  | nil => exact ⟨c, [], rfl, start, by simp⟩
  | cons p rest ih =>
    obtain ⟨next, hnext, hgood, hhead⟩ := turn c p start (allowed p (by simp))
    obtain ⟨final, events, hrun, hfinal, hrest⟩ := ih next hgood (fun q hq => allowed q (by simp [hq]))
    refine ⟨final, access c p ++ events, by simp [runWithAccess, hnext, hrun], hfinal, ?_⟩
    intro e he
    rcases List.mem_append.mp he with h | h
    · exact hhead e h
    · exact hrest e h

namespace Elementwise

variable (K : Elementwise)

/-- The instruction uses the executing thread's own element of an input or of the output. -/
def AccessIn (e : GlobalAccess) : Prop :=
  let i := K.index e.thread.1 e.thread.2
  K.InGrid e.thread.1 e.thread.2 ∧ i.ult K.n = true ∧
    if e.write then e.address = element K.out i
    else ∃ p, p ∈ K.reads ∧ e.address = element p i

end Elementwise
end PTXModel.Emitted
