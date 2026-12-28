-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Lists

/-! Every step keeps `State.Sound`, and a reply writes only where the program lets it. -/

namespace WinUser

/-- What an effect may change, seen from `State.Sound`: the threads stay, and the rest is sound. -/
structure Fine (s s' : State) : Prop where
  threads : s'.threads = s.threads
  handles : soundHandles s'.handles = true
  regions : soundRegions s'.regions = true
  loans : soundLoans s'.loans = true
  served : allServed s'.handles s'.threads = true

/-- The handles stay open, and the mappings and blocks are the same. -/
theorem Fine.keep {s s' : State} (sound : s.Sound) (t : s'.threads = s.threads)
    (h : soundHandles s'.handles = true) (k : Keeps s.handles s'.handles)
    (r : s'.regions = s.regions) (l : s'.loans = s.loans) : Fine s s' :=
  ⟨t, h, r ▸ sound.regions, l ▸ sound.loans, by rw [t]; exact allServed_mono k sound.served⟩

theorem Fine.same {s s' : State} (sound : s.Sound) (t : s'.threads = s.threads)
    (h : s'.handles = s.handles) (r : s'.regions = s.regions) (l : s'.loans = s.loans) :
    Fine s s' :=
  .keep sound t (h ▸ sound.handles) (h ▸ .refl _) r l

theorem Fine.sound {s s' : State} (sound : s.Sound) (f : Fine s s') : s'.Sound :=
  ⟨f.handles, f.regions, f.loans, by rw [f.threads]; exact sound.threads, f.served⟩

theorem Fine.trans {a b c : State} (f : Fine a b) (g : Fine b c) : Fine a c :=
  ⟨g.threads.trans f.threads, g.handles, g.regions, g.loans, g.served⟩

theorem fine_setFlags {s : State} (sound : s.Sound) (v : Nat) (i k : Option Bool) :
    Fine s { s with handles := setFlags v i k s.handles } :=
  .keep sound rfl (sound_setFlags v i k sound.handles) (setFlags_keeps v i k _) rfl rfl

/-! ## The start of a call -/

theorem startEffect_fine {s s' : State} {args : List Arg} {e : Effect} (sound : s.Sound)
    (h : startEffect s args e = .next s') : Fine s s' := by
  cases e <;> simp only [startEffect] at h
  case closes | closesSocket =>
    split at h
    · simp at h
    · rename_i no
      simp only [Outcome.next.injEq] at h; subst h
      exact ⟨rfl, sound_startClosing _ sound.handles, sound.regions, sound.loans,
        allServed_startClosing (by simpa using no) sound.served⟩
  case frees =>
    split at h
    · simp at h
    · split at h <;> simp only [Outcome.next.injEq] at h <;> subst h
      · exact ⟨rfl, sound.handles, sound_startFreeing _ sound.regions, sound.loans, sound.served⟩
      · exact .same sound rfl rfl rfl rfl
  case takesBack =>
    split at h <;> simp only [Outcome.next.injEq, reduceCtorEq] at h
    subst h
    exact ⟨rfl, sound.handles, sound.regions, sound_erase _ sound.loans, sound.served⟩
  case stopsWinsock =>
    split at h
    · simp at h
    · split at h
      · simp at h
      · simp only [Outcome.next.injEq] at h; subst h; exact .same sound rfl rfl rfl rfl
  case setsFlags =>
    split at h <;> simp only [Outcome.next.injEq] at h <;> subst h
    · exact fine_setFlags sound _ _ _
    · exact .same sound rfl rfl rfl rfl
  all_goals simp only [Outcome.next.injEq] at h; subst h; exact .same sound rfl rfl rfl rfl

/-- The handles of a call that starts are open once it has started, unless it closes them. -/
theorem started_served {s s' : State} {args : List Arg} {api : Api}
    (fits : paramsFit s.handles args (row api).params args = true)
    (h : startEffect s args (row api).effect = .next s') (n : Nat) :
    Pending.served s'.handles { api, args, ticks := n, begun := false } = true := by
  simp only [Pending.served, Bool.or_eq_true]
  cases c : (row api).effect.isClose with
  | true => exact Or.inl rfl
  | false =>
    refine Or.inr (allOpen_mono ?_ (allOpen_of_fits fits))
    generalize (row api).effect = e at h c
    cases e <;> simp only [Effect.isClose, reduceCtorEq] at c <;> simp only [startEffect] at h
    case frees =>
      split at h
      · simp at h
      · split at h <;> simp only [Outcome.next.injEq] at h <;> subst h <;> exact .refl _
    case takesBack =>
      split at h <;> simp only [Outcome.next.injEq, reduceCtorEq] at h
      subst h; exact .refl _
    case stopsWinsock =>
      split at h
      · simp at h
      · split at h
        · simp at h
        · simp only [Outcome.next.injEq] at h; subst h; exact .refl _
    case setsFlags =>
      split at h <;> simp only [Outcome.next.injEq] at h <;> subst h
      · exact setFlags_keeps _ _ _ _
      · exact .refl _
    all_goals simp only [Outcome.next.injEq] at h; subst h; exact .refl _

theorem start_sound {s s' : State} {id : Nat} {api : Api} {args : List Arg} (sound : s.Sound)
    (h : start s id api args = .next s') : s'.Sound := by
  simp only [start] at h
  split at h
  · simp at h
  · split at h
    · simp at h
    · split at h
      · simp at h
      · rename_i fits
        split at h
        · simp at h
        · split at h
          · rename_i s₁ e
            have g := (startEffect_fine sound e).sound sound
            simp only [Outcome.next.injEq] at h; subst h
            refine ⟨g.handles, g.regions, g.loans, sound_setThread _ g.threads, ?_⟩
            refine allServed_setThread g.served ?_
            intro p hp
            simp only [Option.some.injEq] at hp
            subst hp
            exact started_served (by simpa using fits) e _
          · rename_i no; exact absurd h (no s')

/-! ## The return of a call -/

theorem giveHandle_fine {s s' : State} {x : Handle} (sound : s.Sound)
    (h : giveHandle s x = .next s') : Fine s s' := by
  simp only [giveHandle] at h
  split at h
  · rename_i l e
    simp only [Outcome.next.injEq] at h; subst h
    exact .keep sound rfl (sound_addHandle sound.handles e) (fun _ o => isOpen_addHandle e o) rfl rfl
  · simp at h

theorem giveFact_fine {s s' : State} {k v : Nat} (sound : s.Sound)
    (h : giveFact s k v = .next s') : Fine s s' := by
  simp only [giveFact] at h
  split at h
  · simp only [Outcome.next.injEq] at h; subst h; exact .same sound rfl rfl rfl rfl
  · split at h <;> simp only [Outcome.next.injEq, reduceCtorEq] at h
    subst h; exact .same sound rfl rfl rfl rfl

theorem giveStandard_fine {s s' : State} {k v : Nat} (sound : s.Sound)
    (h : giveStandard s k v = .next s') : Fine s s' := by
  simp only [giveStandard] at h
  split at h
  · split at h <;> simp only [Outcome.next.injEq, reduceCtorEq] at h
    subst h; exact .same sound rfl rfl rfl rfl
  · have f : Fine s { s with facts := (k, v) :: s.facts } := .same sound rfl rfl rfl rfl
    split at h
    · simp only [Outcome.next.injEq] at h; subst h; exact f
    · exact f.trans (giveHandle_fine (f.sound sound) h)

theorem successEffect_fine {s s' : State} {t : Thread} {p : Pending} {reply : Reply} {e : Effect}
    (sound : s.Sound) (h : successEffect s t p reply e = .next s') : Fine s s' := by
  cases e <;> simp only [successEffect] at h
  case opens => exact giveHandle_fine sound h
  case startsThread =>
    have f : Fine s { s with unborn := s.unborn + if p.begun then 0 else 1 } :=
      .same sound rfl rfl rfl rfl
    exact f.trans (giveHandle_fine (f.sound sound) h)
  case opensPipe =>
    split at h
    · rename_i s₁ e₁
      have f := giveHandle_fine sound e₁
      exact f.trans (giveHandle_fine (f.sound sound) h)
    · rename_i no; exact absurd h (no s')
  case copies =>
    split at h
    · exact giveHandle_fine sound h
    · simp at h
  case closes | closesSocket =>
    split at h
    · simp only [Outcome.next.injEq] at h; subst h
      exact .keep sound rfl (sound_dropClosing _ sound.handles) (dropClosing_keeps _ _) rfl rfl
    · simp at h
  case tellsFlags =>
    split at h
    · split at h <;> simp only [Outcome.next.injEq, reduceCtorEq] at h
      subst h; exact .same sound rfl rfl rfl rfl
    · simp at h
  case opensSocket => exact giveHandle_fine sound h
  case accepts => exact giveHandle_fine sound h
  case allocates =>
    split at h
    · rename_i l e
      simp only [Outcome.next.injEq] at h; subst h
      exact ⟨rfl, sound.handles, sound_addRegion sound.regions e, sound.loans, sound.served⟩
    · simp at h
  case frees =>
    split at h <;> simp only [Outcome.next.injEq, reduceCtorEq] at h
    subst h
    exact ⟨rfl, sound.handles, sound_dropFreeing _ sound.regions, sound.loans, sound.served⟩
  case lends =>
    split at h
    · simp at h
    · rename_i no
      simp only [Outcome.next.injEq] at h; subst h
      exact ⟨rfl, sound.handles, sound.regions, by simp_all [soundLoans, sound.loans], sound.served⟩
  case standard => exact giveStandard_fine sound h
  case constant => exact giveFact_fine sound h
  case constantOut =>
    split at h
    · simp at h
    · exact giveFact_fine sound h
  all_goals
    first
      | (simp only [Outcome.next.injEq] at h; subst h; exact .same sound rfl rfl rfl rfl)
      | (split at h <;> simp only [Outcome.next.injEq, reduceCtorEq] at h
         subst h; exact .same sound rfl rfl rfl rfl)
      | simp at h

theorem failureEffect_fine {s s' : State} {p : Pending} {e : Effect} (sound : s.Sound)
    (h : failureEffect s p e = .next s') : Fine s s' := by
  cases e <;> simp only [failureEffect] at h
  case startsThread =>
    split at h <;> simp only [Outcome.next.injEq, reduceCtorEq] at h
    subst h; exact .same sound rfl rfl rfl rfl
  case closesSocket =>
    split at h
    · split at h
      · rename_i l e
        simp only [Outcome.next.injEq] at h; subst h
        refine .keep sound rfl (sound_addHandle (sound_dropClosing _ sound.handles) e) ?_ rfl rfl
        exact fun v o => isOpen_addHandle e (dropClosing_keeps _ _ v o)
      · simp at h
    · simp at h
  all_goals simp only [Outcome.next.injEq] at h; subst h; exact .same sound rfl rfl rfl rfl

theorem finish_sound {s s' : State} {id : Nat} {reply : Reply} (sound : s.Sound)
    (h : finish s id reply = .next s') : s'.Sound := by
  simp only [finish] at h
  split at h
  · simp at h
  · split at h
    · simp at h
    · split at h
      · simp at h
      · split at h
        · simp at h
        · split at h
          · simp at h
          · split at h
            · rename_i s₁ e
              have f : Fine s s₁ := by
                split at e
                · exact successEffect_fine sound e
                · exact failureEffect_fine sound e
              have g := f.sound sound
              simp only [Outcome.next.injEq] at h; subst h
              exact ⟨g.handles, g.regions, g.loans, sound_setThread _ g.threads,
                allServed_setThread g.served (by simp)⟩
            · rename_i no; exact absurd h (no s')

/-! ## Threads and runs -/

theorem begin_sound {s s' : State} {id : Nat} {parent : Option Nat} (sound : s.Sound)
    (h : begin s id parent = .next s') : s'.Sound := by
  simp only [begin] at h
  split at h
  · simp at h
  · rename_i new
    have none : (thread? id s.threads).isNone = true := by
      cases e : thread? id s.threads <;> simp_all
    split at h
    · split at h
      · simp at h
      · simp only [Outcome.next.injEq] at h; subst h
        exact ⟨sound.handles, sound.regions, sound.loans, by simp [soundThreads, none, sound.threads],
          by simp [allServed, sound.served]⟩
    · split at h
      · simp at h
      · split at h
        · simp at h
        · rename_i t e _ p q
          split at h
          · simp only [Outcome.next.injEq] at h; subst h
            refine ⟨sound.handles, sound.regions, sound.loans, ?_, ?_⟩
            · simp only [soundThreads, thread?_setThread_none, none, sound_setThread _ sound.threads,
                Bool.and_self]
            · simp only [allServed, Bool.true_and]
              refine allServed_setThread sound.served ?_
              intro p' hp
              simp only [Option.some.injEq] at hp
              subst hp
              have old := served_of_thread? sound.served e q
              simpa only [Pending.served] using old
          · simp at h

theorem leave_sound {s s' : State} {id : Nat} (sound : s.Sound)
    (h : leave s id = .next s') : s'.Sound := by
  simp only [leave] at h
  split at h
  · simp at h
  · split at h
    · simp at h
    · simp only [Outcome.next.injEq] at h; subst h
      exact ⟨sound.handles, sound.regions, sound.loans, sound_dropThread _ sound.threads,
        allServed_dropThread _ sound.served⟩

/-- Every step that the model allows keeps the process sound. -/
theorem step_sound {s s' : State} {e : Event} (sound : s.Sound) (h : step s e = .next s') :
    s'.Sound := by
  cases e with
  | start => exact start_sound sound h
  | finish => exact finish_sound sound h
  | begin => exact begin_sound sound h
  | leave => exact leave_sound sound h

theorem initial_sound : State.initial.Sound := ⟨rfl, rfl, rfl, rfl, rfl⟩

theorem run_sound {s s' : State} {es : List Event} (sound : s.Sound) (h : run s es = .next s') :
    s'.Sound := by
  induction es generalizing s with
  | nil => simp only [run, Outcome.next.injEq] at h; exact h ▸ sound
  | cons e es ih =>
    simp only [run] at h
    split at h
    · rename_i s₁ e₁; exact ih (step_sound sound e₁) h
    · rename_i no; exact absurd h (no s')

/-- So is every process that a run reaches. -/
theorem reached_sound {s : State} {es : List Event} (h : run .initial es = .next s) : s.Sound :=
  run_sound initial_sound h

/-! ## Where a reply writes -/

/-- How many bytes Windows may write for a parameter: none, unless the program gave a buffer to
write to. -/
def roomOf : Param → Arg → Nat
  | .writes _ _ _, .room n => n
  | .updates _ _ _, .cell b | .polled _, .cell b => b.length
  | _, _ => 0

theorem outputFits_room {args : List Arg} {reply : Reply} {ok : Bool} {p : Param} {a : Arg}
    {w : List Nat} (f : outputFits args reply ok p a (some w) = true) :
    w.length ≤ roomOf p a ∧ areBytes w = true := by
  cases p <;> cases a <;>
    simp_all [outputFits, outputFits.filled, roomOf]

theorem outputsFit_room {all : List Arg} {reply : Reply} {ok : Bool} {ps : List Param}
    {as : List Arg} {start i : Nat} {p : Param} {a : Arg} {w : List Nat}
    (f : outputsFit all reply ok start ps as = true) (hp : at? ps i = some p) (ha : at? as i = some a)
    (hw : find (start + i) reply.outputs = some w) :
    w.length ≤ roomOf p a ∧ areBytes w = true := by
  induction ps generalizing as start i with
  | nil => simp [at?] at hp
  | cons q ps ih =>
    cases as with
    | nil => simp [at?] at ha
    | cons b as =>
      simp only [outputsFit, Bool.and_eq_true] at f
      cases i with
      | zero =>
        simp only [at?, Option.some.injEq] at hp ha
        subst hp ha
        rw [Nat.add_zero] at hw
        rw [hw] at f
        exact outputFits_room f.1
      | succ i =>
        simp only [at?] at hp ha
        exact ih f.2 hp ha (by rw [← hw]; congr 1; omega)

/-- In every return that the model allows, what Windows wrote for a parameter lies in the buffer
that the program gave for it, whether the call succeeded or not. -/
theorem finish_writes {s s' : State} {id : Nat} {reply : Reply} {t : Thread} {c : Pending}
    (h : finish s id reply = .next s') (ht : thread? id s.threads = some t)
    (hc : t.pending = some c) {i : Nat} {p : Param} {a : Arg} {w : List Nat}
    (hp : at? (row c.api).params i = some p) (ha : at? c.args i = some a)
    (hw : find i reply.outputs = some w) :
    w.length ≤ roomOf p a ∧ areBytes w = true := by
  simp only [finish, ht, hc] at h
  split at h
  · simp at h
  · split at h
    · simp at h
    · split at h
      · simp at h
      · rename_i fits
        simp only [replyFits, Bool.not_eq_true', Bool.not_eq_false, Bool.and_eq_true] at fits
        exact outputsFit_room fits.1.1 hp ha (by rw [Nat.zero_add]; exact hw)

theorem closes_next {s s' : State} {args : List Arg}
    (h : startEffect s args .closes = .next s') :
    s'.handles = startClosing (firstNumber args) s.handles := by
  simp only [startEffect] at h
  split at h
  · simp at h
  · simp only [Outcome.next.injEq] at h; subst h; rfl

/-- Once a close has started, no call may start with that handle, until Windows gives its number
again. -/
theorem closed_is_not_open {s s' : State} {id : Nat} {v : Nat} (sound : s.Sound)
    (h : start s id .CloseHandle [.num v] = .next s') : isOpen v s'.handles = false := by
  simp only [start] at h
  split at h
  · simp at h
  · split at h
    · simp at h
    · split at h
      · simp at h
      · split at h
        · simp at h
        · split at h
          · rename_i s₁ e
            have c := closes_next (args := [.num v]) e
            simp only [Outcome.next.injEq] at h
            subst h
            rw [show s₁.handles = startClosing v s.handles from c]
            exact isOpen_startClosing_self sound.handles
          · rename_i no; exact absurd h (no s')

end WinUser
