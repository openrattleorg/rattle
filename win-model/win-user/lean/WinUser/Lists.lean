-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Sound

/-! What the changes to the lists of `State` keep. -/

namespace WinUser

/-! ## Handles -/

theorem isOpen_cons (v : Nat) (h : Handle) (l : List Handle) :
    isOpen v (h :: l) = ((h.value == v && !h.closing) || isOpen v l) := by
  simp only [isOpen, open?]
  split <;> simp_all

theorem isOpen_startClosing_ne {v w : Nat} (ne : v ≠ w) (l : List Handle) :
    isOpen v (startClosing w l) = isOpen v l := by
  induction l with
  | nil => rfl
  | cons h l ih =>
    simp only [startClosing]
    split <;> simp_all [isOpen_cons]
    intro e; omega

theorem isOpen_startClosing_le (v w : Nat) (l : List Handle)
    (o : isOpen v (startClosing w l) = true) : isOpen v l = true := by
  by_cases e : v = w
  · subst e
    induction l with
    | nil => simp [startClosing, isOpen, open?] at o
    | cons h l ih =>
      simp only [startClosing] at o
      split at o
      · simp_all [isOpen_cons]
      · simp only [isOpen_cons, Bool.or_eq_true] at o ⊢
        exact o.imp id ih
  · rw [isOpen_startClosing_ne e] at o; exact o

/-- After a close starts, no handle is open under its number. -/
theorem isOpen_startClosing_self {v : Nat} {l : List Handle} (sound : soundHandles l = true) :
    isOpen v (startClosing v l) = false := by
  induction l with
  | nil => rfl
  | cons h l ih =>
    simp only [soundHandles, Bool.and_eq_true, Bool.or_eq_true] at sound
    simp only [startClosing]
    split <;> simp_all [isOpen_cons]

theorem isOpen_dropClosing (v w : Nat) (l : List Handle) :
    isOpen v (dropClosing w l) = isOpen v l := by
  induction l with
  | nil => rfl
  | cons h l ih =>
    simp only [dropClosing]
    split <;> simp_all [isOpen_cons]

theorem isOpen_setFlags (v w : Nat) (i k : Option Bool) (l : List Handle) :
    isOpen v (setFlags w i k l) = isOpen v l := by
  induction l with
  | nil => rfl
  | cons h l ih =>
    simp only [setFlags]
    split <;> simp_all [isOpen_cons]

theorem sound_startClosing (w : Nat) {l : List Handle} (sound : soundHandles l = true) :
    soundHandles (startClosing w l) = true := by
  induction l with
  | nil => rfl
  | cons h l ih =>
    simp only [soundHandles, Bool.and_eq_true, Bool.or_eq_true] at sound
    simp only [startClosing]
    split
    · simp [soundHandles, sound.2]
    · have le := isOpen_startClosing_le h.value w l
      simp only [soundHandles, Bool.and_eq_true, Bool.or_eq_true, ih sound.2, and_true]
      refine sound.1.imp id fun c => ⟨c.1, ?_⟩
      cases e : isOpen h.value (startClosing w l) <;> simp_all

theorem sound_dropClosing (w : Nat) {l : List Handle} (sound : soundHandles l = true) :
    soundHandles (dropClosing w l) = true := by
  induction l with
  | nil => rfl
  | cons h l ih =>
    simp only [soundHandles, Bool.and_eq_true, Bool.or_eq_true] at sound
    simp only [dropClosing]
    split <;> simp_all [soundHandles, isOpen_dropClosing]

theorem sound_setFlags (w : Nat) (i k : Option Bool) {l : List Handle}
    (sound : soundHandles l = true) : soundHandles (setFlags w i k l) = true := by
  induction l with
  | nil => rfl
  | cons h l ih =>
    simp only [soundHandles, Bool.and_eq_true, Bool.or_eq_true] at sound
    simp only [setFlags]
    split <;> simp_all [soundHandles, isOpen_setFlags]

theorem addHandle_eq {h : Handle} {l l' : List Handle} (e : addHandle h l = some l') :
    l' = h :: l ∧ isHandle h.value = true ∧ isOpen h.value l = false := by
  simp only [addHandle] at e
  split at e <;> simp_all

theorem sound_addHandle {h : Handle} {l l' : List Handle} (sound : soundHandles l = true)
    (e : addHandle h l = some l') : soundHandles l' = true := by
  obtain ⟨rfl, a, b⟩ := addHandle_eq e
  simp [soundHandles, a, b, sound]

theorem isOpen_addHandle {v : Nat} {h : Handle} {l l' : List Handle}
    (e : addHandle h l = some l') (o : isOpen v l = true) : isOpen v l' = true := by
  obtain ⟨rfl, _, _⟩ := addHandle_eq e
  simp [isOpen_cons, o]

/-! ## Mappings -/

theorem apartFromAll_startFreeing (b : Nat) {r : Region} {l : List Region}
    (a : apartFromAll r l = true) : apartFromAll r (startFreeing b l) = true := by
  induction l with
  | nil => rfl
  | cons x l ih =>
    simp only [apartFromAll, Bool.and_eq_true] at a
    simp only [startFreeing]
    split <;> simp_all [apartFromAll]

theorem apartFromAll_dropFreeing (b : Nat) {r : Region} {l : List Region}
    (a : apartFromAll r l = true) : apartFromAll r (dropFreeing b l) = true := by
  induction l with
  | nil => rfl
  | cons x l ih =>
    simp only [apartFromAll, Bool.and_eq_true] at a
    simp only [dropFreeing]
    split <;> simp_all [apartFromAll]

theorem sound_startFreeing (b : Nat) {l : List Region} (sound : soundRegions l = true) :
    soundRegions (startFreeing b l) = true := by
  induction l with
  | nil => rfl
  | cons x l ih =>
    simp only [soundRegions, Bool.and_eq_true, Bool.or_eq_true] at sound
    simp only [startFreeing]
    split
    · simp [soundRegions, sound.2]
    · simp only [soundRegions, Bool.and_eq_true, Bool.or_eq_true, ih sound.2, and_true]
      exact sound.1.imp id fun c => ⟨c.1, apartFromAll_startFreeing b c.2⟩

theorem sound_dropFreeing (b : Nat) {l : List Region} (sound : soundRegions l = true) :
    soundRegions (dropFreeing b l) = true := by
  induction l with
  | nil => rfl
  | cons x l ih =>
    simp only [soundRegions, Bool.and_eq_true, Bool.or_eq_true] at sound
    simp only [dropFreeing]
    split
    · exact sound.2
    · simp only [soundRegions, Bool.and_eq_true, Bool.or_eq_true, ih sound.2, and_true]
      exact sound.1.imp id fun c => ⟨c.1, apartFromAll_dropFreeing b c.2⟩

theorem sound_addRegion {r : Region} {l l' : List Region} (sound : soundRegions l = true)
    (e : addRegion r l = some l') : soundRegions l' = true := by
  simp only [addRegion] at e
  split at e
  · rename_i c
    simp only [Bool.and_eq_true] at c
    simp only [Option.some.injEq] at e
    subst e
    simp [soundRegions, c, sound]
  · simp at e

/-! ## Blocks that were lent -/

theorem has_erase_le (x y : Nat) (l : List Nat) (o : has x (l.erase y) = true) :
    has x l = true := by
  induction l with
  | nil => simp [has] at o
  | cons z l ih =>
    simp only [List.erase_cons] at o
    split at o
    · simp [has, o]
    · simp only [has, Bool.or_eq_true] at o ⊢
      exact o.imp id ih

theorem sound_erase (y : Nat) {l : List Nat} (sound : soundLoans l = true) :
    soundLoans (l.erase y) = true := by
  induction l with
  | nil => rfl
  | cons z l ih =>
    simp only [soundLoans, Bool.and_eq_true] at sound
    simp only [List.erase_cons]
    split
    · exact sound.2
    · have le := has_erase_le z y l
      simp only [soundLoans, Bool.and_eq_true, ih sound.2, and_true]
      cases e : has z (l.erase y) <;> simp_all

/-! ## Threads -/

theorem thread?_id {i : Nat} {l : List Thread} {t : Thread} (e : thread? i l = some t) :
    t.id = i := by
  induction l with
  | nil => simp [thread?] at e
  | cons x l ih =>
    simp only [thread?] at e
    split at e
    · rename_i c; simp only [Option.some.injEq] at e; subst e; simpa using c
    · exact ih e

theorem thread?_setThread_none {i : Nat} {t : Thread} {l : List Thread} :
    (thread? i (setThread t l)).isNone = (thread? i l).isNone := by
  induction l with
  | nil => rfl
  | cons x l ih =>
    simp only [setThread]
    split
    · rename_i e
      simp only [beq_iff_eq] at e
      simp only [thread?, e]
      split <;> simp
    · simp only [thread?]
      split <;> simp [ih]

theorem sound_setThread (t : Thread) {l : List Thread} (sound : soundThreads l = true) :
    soundThreads (setThread t l) = true := by
  induction l with
  | nil => rfl
  | cons x l ih =>
    simp only [soundThreads, Bool.and_eq_true] at sound
    simp only [setThread]
    split
    · rename_i e
      simp only [beq_iff_eq] at e
      simp only [soundThreads, ← e, sound, Bool.and_self]
    · simp only [soundThreads, thread?_setThread_none, sound.1, ih sound.2, Bool.and_self]

theorem thread?_dropThread_none (i j : Nat) (l : List Thread)
    (n : (thread? i l).isNone = true) : (thread? i (dropThread j l)).isNone = true := by
  induction l with
  | nil => rfl
  | cons x l ih =>
    simp only [thread?] at n
    split at n
    · simp at n
    · rename_i ne
      simp only [dropThread]
      split
      · exact n
      · simp only [thread?, ne]; exact ih n

theorem sound_dropThread (j : Nat) {l : List Thread} (sound : soundThreads l = true) :
    soundThreads (dropThread j l) = true := by
  induction l with
  | nil => rfl
  | cons x l ih =>
    simp only [soundThreads, Bool.and_eq_true] at sound
    simp only [dropThread]
    split
    · exact sound.2
    · simp only [soundThreads, thread?_dropThread_none _ _ _ sound.1, ih sound.2, Bool.and_self]

/-! ## What calls use -/

/-- Each handle that is open in one list is open in the other. -/
def Keeps (l l' : List Handle) : Prop := ∀ v, isOpen v l = true → isOpen v l' = true

theorem Keeps.refl (l : List Handle) : Keeps l l := fun _ o => o

theorem setFlags_keeps (v : Nat) (i k : Option Bool) (l : List Handle) :
    Keeps l (setFlags v i k l) := fun w o => by rw [isOpen_setFlags]; exact o

theorem dropClosing_keeps (v : Nat) (l : List Handle) : Keeps l (dropClosing v l) :=
  fun w o => by rw [isOpen_dropClosing]; exact o

theorem allOpen_mono {l l' : List Handle} (k : Keeps l l') {vs : List Nat}
    (a : allOpen l vs = true) : allOpen l' vs = true := by
  induction vs with
  | nil => rfl
  | cons v vs ih =>
    simp only [allOpen, Bool.and_eq_true, Bool.or_eq_true] at a ⊢
    exact ⟨a.1.imp id (k v), ih a.2⟩

theorem served_mono {l l' : List Handle} (k : Keeps l l') {p : Pending}
    (a : p.served l = true) : p.served l' = true := by
  simp only [Pending.served, Bool.or_eq_true] at a ⊢
  exact a.imp id (allOpen_mono k)

theorem allServed_mono {l l' : List Handle} (k : Keeps l l') {ts : List Thread}
    (a : allServed l ts = true) : allServed l' ts = true := by
  induction ts with
  | nil => rfl
  | cons t ts ih =>
    simp only [allServed, Bool.and_eq_true] at a ⊢
    refine ⟨?_, ih a.2⟩
    cases e : t.pending with
    | none => rfl
    | some p => simp only [e] at a; exact served_mono k a.1

theorem allServed_setThread {l : List Handle} {t : Thread} {ts : List Thread}
    (a : allServed l ts = true)
    (new : ∀ p, t.pending = some p → p.served l = true) : allServed l (setThread t ts) = true := by
  induction ts with
  | nil => rfl
  | cons x ts ih =>
    simp only [allServed, Bool.and_eq_true] at a
    simp only [setThread]
    split
    · simp only [allServed, Bool.and_eq_true]
      refine ⟨?_, a.2⟩
      cases e : t.pending with
      | none => rfl
      | some p => exact new p e
    · simp only [allServed, Bool.and_eq_true]
      exact ⟨a.1, ih a.2⟩

theorem allServed_dropThread {l : List Handle} (i : Nat) {ts : List Thread}
    (a : allServed l ts = true) : allServed l (dropThread i ts) = true := by
  induction ts with
  | nil => rfl
  | cons x ts ih =>
    simp only [allServed, Bool.and_eq_true] at a
    simp only [dropThread]
    split
    · exact a.2
    · simp only [allServed, Bool.and_eq_true]; exact ⟨a.1, ih a.2⟩

theorem served_of_thread? {l : List Handle} {i : Nat} {ts : List Thread} {t : Thread} {p : Pending}
    (a : allServed l ts = true) (e : thread? i ts = some t) (q : t.pending = some p) :
    p.served l = true := by
  induction ts with
  | nil => simp [thread?] at e
  | cons x ts ih =>
    simp only [allServed, Bool.and_eq_true] at a
    simp only [thread?] at e
    split at e
    · simp only [Option.some.injEq] at e; subst e; simp only [q] at a; exact a.1
    · exact ih a.2 e

theorem allOpen_startClosing {w : Nat} {l : List Handle} {vs : List Nat}
    (no : has w vs = false) (a : allOpen l vs = true) : allOpen (startClosing w l) vs = true := by
  induction vs with
  | nil => rfl
  | cons v vs ih =>
    simp only [has, Bool.or_eq_false_iff, beq_eq_false_iff_ne] at no
    simp only [allOpen, Bool.and_eq_true] at a ⊢
    rw [isOpen_startClosing_ne no.1]
    exact ⟨a.1, ih no.2 a.2⟩

/-- A close that may start leaves open what the calls of the other threads use. -/
theorem allServed_startClosing {w : Nat} {l : List Handle} {ts : List Thread}
    (no : inUse w ts = false) (a : allServed l ts = true) :
    allServed (startClosing w l) ts = true := by
  induction ts with
  | nil => rfl
  | cons t ts ih =>
    simp only [inUse, Bool.or_eq_false_iff] at no
    simp only [allServed, Bool.and_eq_true] at a ⊢
    refine ⟨?_, ih no.2 a.2⟩
    cases e : t.pending with
    | none => rfl
    | some p =>
      simp only [e, Pending.uses, Pending.served, Bool.or_eq_true] at no a ⊢
      cases c : (row p.api).effect.isClose with
      | true => exact .inl rfl
      | false =>
        simp only [c, Bool.not_false, Bool.true_and] at no
        exact .inr (allOpen_startClosing no.1 (a.1.resolve_left (by simp [c])))

/-! ## The handles that fit a row are open -/

theorem open_of_fits {l : List Handle} {n : Need} {v : Nat} (f : handleFits l n v = true) :
    (isNoHandle v || isOpen v l) = true := by
  simp only [handleFits] at f
  cases e : open? v l with
  | some h => simp [isOpen, e]
  | none => simp [e] at f; simp [f.2]

theorem allOpen_of_sockets {l : List Handle} {vs : List Nat} (f : allSockets l vs = true) :
    allOpen l vs = true := by
  induction vs with
  | nil => rfl
  | cons v vs ih =>
    simp only [allSockets, Bool.and_eq_true] at f
    simp only [allOpen, Bool.and_eq_true]
    exact ⟨open_of_fits f.1, ih f.2⟩

theorem allOpen_append {l : List Handle} {a b : List Nat} (f : allOpen l a = true)
    (g : allOpen l b = true) : allOpen l (a ++ b) = true := by
  induction a with
  | nil => exact g
  | cons v a ih =>
    simp only [allOpen, Bool.and_eq_true, List.cons_append] at f ⊢
    exact ⟨f.1, ih f.2⟩

theorem allOpen_of_fits {l : List Handle} {all : List Arg} {ps : List Param} {as : List Arg}
    (f : paramsFit l all ps as = true) : allOpen l (handlesIn ps as) = true := by
  induction ps generalizing as with
  | nil => cases as <;> simp [handlesIn, allOpen]
  | cons p ps ih =>
    cases as with
    | nil => simp [paramsFit] at f
    | cons a as =>
      simp only [paramsFit, Bool.and_eq_true] at f
      have rest := ih f.2
      cases p <;> cases a <;> simp only [handlesIn] <;> try exact rest
      · simp only [paramFits] at f
        simp only [allOpen, Bool.and_eq_true]
        exact ⟨open_of_fits f.1, rest⟩
      · simp only [paramFits, Bool.and_eq_true] at f
        exact allOpen_append (allOpen_of_sockets f.1.2) rest

end WinUser
