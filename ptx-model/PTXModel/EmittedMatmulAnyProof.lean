-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedMatmulAnyMemory

@[expose] public section

namespace PTXModel.Emitted.MatmulAny

open Elementwise (Config update write)

def action (l : Launch) (code : List Instr) (p : Point) (s : Thread) : Option Act :=
  code[s.pc]? >>= exec 0 (l.env p) s

abbrev step (l : Launch) (code : List Instr) (valid : BitVec 64 → Bool)
    (c : Config) (p : Point) : Option Config :=
  Scheduler.step l.InGrid (fun q => inferInstance) (action l code) valid c p

def observe (l : Launch) (code : List Instr) (c : Config) (p : Point) : List GlobalAccess :=
  if ¬ l.InGrid p then [] else observeAccess p (c.threads p.1 p.2) (action l code p (c.threads p.1 p.2))

def Fine (l : Launch) (code : List Instr) (m : Global) (p : Point) (s s' : Thread) (q q' : Nat) : Prop :=
  if s.done then s' = s ∧ q' = q else
  match action l code p s with
  | some (.next next) => s' = next ∧ q' = q
  | some (.load x after) => Input l x ∧ s' = after (m x) ∧ q' = q
  | some (.store x value next) =>
    q < visitCount l p ∧ x = outCell l p.1 (visitColumn l p q) ∧
      value = result l m p.1 (visitColumn l p q) ∧ s' = next ∧ q' = q + 1
  | none => False

/-- What the instruction proof supplies for each thread, running with the initial input bits. -/
structure SoloTrace (l : Launch) (code : List Instr) (m : Global) where
  state : Point → Nat → Thread
  completed : Point → Nat → Nat
  turns : Point → Nat
  initial : ∀ p, state p 0 = Thread.start
  initialVisits : ∀ p, completed p 0 = 0
  instruction : ∀ p k, l.InGrid p →
    Fine l code m p (state p k) (state p (k + 1)) (completed p k) (completed p (k + 1))
  finished : ∀ p k, l.InGrid p → turns p ≤ k →
    (state p k).done = true ∧ completed p k = visitCount l p

variable {l : Launch} {code : List Instr} {m : Global} {valid : BitVec 64 → Bool}

private def Written (solo : SoloTrace l code m) (k : Point → Nat) (row col : Nat) : Prop :=
  Output l row col ∧ col / l.threads < solo.completed (owner l row col) (k (owner l row col))

private structure Inv (solo : SoloTrace l code m) (c : Config) (k : Point → Nat) : Prop where
  threads : ∀ p, l.InGrid p → c.threads p.1 p.2 = solo.state p (k p)
  other : ∀ x, (∀ row col, Written solo k row col → x ≠ outCell l row col) → c.mem x = m x
  stored : ∀ row col, Written solo k row col → c.mem (outCell l row col) = result l m row col

private theorem inv_start (solo : SoloTrace l code m) : Inv solo (Config.start m) (fun _ => 0) := by
  refine ⟨fun p _ => (solo.initial p).symm, fun _ _ => rfl, ?_⟩
  intro row col h
  have past := h.2
  rw [solo.initialVisits] at past
  exact absurd past (Nat.not_lt_zero _)

private def advance (l : Launch) (p : Point) (k : Point → Nat) (r : Point) : Nat :=
  if r = p ∧ l.InGrid p then k r + 1 else k r

private theorem step_inv (fits : Fits l valid) (solo : SoloTrace l code m)
    (c : Config) (k : Point → Nat) (inv : Inv solo c k) (p : Point) :
    ∃ next, step l code valid c p = some next ∧ Inv solo next (advance l p k) ∧
      ∀ e ∈ observe l code c p, AccessIn l e := by
  by_cases grid : l.InGrid p
  case neg =>
    refine ⟨c, by simp [step, Scheduler.step, grid], ?_, by simp [observe, grid]⟩
    have same : advance l p k = k := by
      funext r
      simp [advance, grid]
    rw [same]
    exact inv
  let k' := advance l p k
  have here : k' p = k p + 1 := by simp [k', advance, grid]
  have elsewhere {r : Point} (ne : r ≠ p) : k' r = k r := by simp [k', advance, ne]
  have before := inv.threads p grid
  have fine := solo.instruction p (k p) grid
  rw [← before] at fine
  let s' := solo.state p (k p + 1)
  let q := solo.completed p (k p)
  have updated (r : Point) (hr : l.InGrid r) :
      update c.threads p.1 p.2 s' r.1 r.2 = solo.state r (k' r) := by
    by_cases eq : r = p
    · subst r
      simp [update, here, s']
    · have hne : ¬ (r.1 = p.1 ∧ r.2 = p.2) := fun h => eq (Prod.ext h.1 h.2)
      rw [elsewhere eq]
      simpa [update, hne] using inv.threads r hr
  have noWrite (d : Config) (threads : ∀ r, l.InGrid r → d.threads r.1 r.2 = solo.state r (k' r))
      (mem : d.mem = c.mem) (same : solo.completed p (k p + 1) = q) : Inv solo d k' := by
    have counts (r : Point) : solo.completed r (k' r) = solo.completed r (k r) := by
      by_cases eq : r = p
      · subst r
        rwa [here]
      · rw [elsewhere eq]
    have written (row col : Nat) : Written solo k' row col ↔ Written solo k row col := by
      unfold Written
      rw [counts]
    refine ⟨threads, ?_, ?_⟩
    · intro x hx
      rw [mem]
      exact inv.other x (fun r t h => hx r t ((written r t).mpr h))
    · intro r t h
      rw [mem]
      exact inv.stored r t ((written r t).mp h)
  by_cases done : (c.threads p.1 p.2).done = true
  · obtain ⟨state, same⟩ := show s' = c.threads p.1 p.2 ∧ solo.completed p (k p + 1) = q by
      simpa [Fine, done] using fine
    refine ⟨c, by simp [step, Scheduler.step, grid, done], noWrite c ?_ rfl same,
      by simp [observe, observeAccess, grid, done]⟩
    intro r hr
    by_cases eq : r = p
    · subst r
      rw [here]
      exact state.symm
    · rw [elsewhere eq]
      exact inv.threads r hr
  cases ha : action l code p (c.threads p.1 p.2) with
  | none => simp [Fine, done, ha] at fine
  | some act =>
    cases act with
    | next next =>
      obtain ⟨state, same⟩ := show s' = next ∧ solo.completed p (k p + 1) = q by
        simpa [Fine, done, ha] using fine
      exact ⟨{ c with threads := update c.threads p.1 p.2 s' }, by simp [step, Scheduler.step, grid, done, ha, state],
        noWrite _ updated rfl same, by simp [observe, observeAccess, grid, done, ha]⟩
    | load x after =>
      obtain ⟨input, state, same⟩ := show Input l x ∧ s' = after (m x) ∧ solo.completed p (k p + 1) = q by
        simpa [Fine, done, ha] using fine
      have mem : c.mem x = m x := inv.other x (fun row col h => Ne.symm (fits.apart row col x h.1 input))
      refine ⟨{ c with threads := update c.threads p.1 p.2 s' },
        by simp [step, Scheduler.step, grid, done, ha, fits.inputValid x input, fits.input_aligned input, mem, state],
        noWrite _ updated rfl same, ?_⟩
      intro e he
      simp [observe, observeAccess, grid, done, ha] at he
      subst e
      exact input
    | store x value next =>
      let col := visitColumn l p q
      obtain ⟨bound, addr, val, state, count⟩ := show q < visitCount l p ∧ x = outCell l p.1 col ∧
          value = result l m p.1 col ∧ s' = next ∧ solo.completed p (k p + 1) = q + 1 by
        simpa [Fine, done, ha] using fine
      have output : Output l p.1 col := (visit_output_iff fits.positiveWidth).mp bound
      have writable : valid x = true := by rw [addr]; exact fits.outValid p.1 col output
      have aligned : isAligned x = true := by rw [addr]; exact fits.output_aligned output
      have wrote : Written solo k' p.1 col := by
        refine ⟨output, ?_⟩
        change visitColumn l p q / l.threads <
          solo.completed (owner l p.1 (visitColumn l p q)) (k' (owner l p.1 (visitColumn l p q)))
        rw [quotient_of_visit grid, owner_of_visit grid, here, count]
        omega
      have old (row col' : Nat) (h : Written solo k row col') : Written solo k' row col' := by
        refine ⟨h.1, ?_⟩
        by_cases eq : owner l row col' = p
        · have past := h.2
          rw [eq] at past
          rw [eq, here, count]
          exact Nat.lt_trans past (Nat.lt_succ_self _)
        · rw [elsewhere eq]
          exact h.2
      refine ⟨{ threads := update c.threads p.1 p.2 s', mem := write c.mem x value },
        by simp [step, Scheduler.step, grid, done, ha, writable, aligned, state], ⟨updated, ?_, ?_⟩, ?_⟩
      · intro y hy
        have ne : y ≠ x := by rw [addr]; exact hy p.1 col wrote
        simp only [write, ne, if_false]
        exact inv.other y (fun r t h => hy r t (old r t h))
      · intro row col' (h : Written solo k' row col')
        show write c.mem x value (outCell l row col') = result l m row col'
        by_cases eq : outCell l row col' = x
        · obtain ⟨rowEq, colEq⟩ := Matmul.outCell_inj l.toLaunch h.1 output fits.outFit (eq.trans addr)
          rw [write, if_pos eq, rowEq, colEq]
          exact val
        · simp only [write, eq, if_false]
          apply inv.stored row col'
          refine ⟨h.1, ?_⟩
          have past := h.2
          by_cases own : owner l row col' = p
          · rw [own, here, count] at past
            rw [own]
            have ne : col' / l.threads ≠ q := by
              intro same
              have hr := congrArg Prod.fst own
              have ht := congrArg Prod.snd own
              change row = p.1 at hr
              change col' % l.threads = p.2 at ht
              have hc := column_cover l.threads col'
              rw [ht, same] at hc
              exact eq (by rw [hr, ← hc, addr]; rfl)
            change col' / l.threads < q
            omega
          · rw [elsewhere own] at past
            exact past
      · intro e he
        simp [observe, observeAccess, grid, done, ha] at he
        subst e
        exact ⟨grid, q, output, addr⟩

private theorem run_inv (fits : Fits l valid) (solo : SoloTrace l code m)
    (schedule : List Point) (c : Config) (k : Point → Nat) (inv : Inv solo c k) :
    ∃ final events k', runWithAccess (step l code valid) (observe l code) schedule c = some (final, events) ∧
      Inv solo final k' ∧ (∀ e ∈ events, AccessIn l e) ∧
      ∀ p, l.InGrid p → k' p = k p + schedule.count p := by
  induction schedule generalizing c k with
  | nil => exact ⟨c, [], k, rfl, inv, by simp, by simp⟩
  | cons p rest ih =>
    obtain ⟨next, hstep, inv', observed⟩ := step_inv fits solo c k inv p
    obtain ⟨final, events, k', run, good, within, count⟩ := ih next _ inv'
    refine ⟨final, observe l code c p ++ events, k', by simp [runWithAccess, hstep, run], good, ?_, ?_⟩
    · intro e he
      rcases List.mem_append.mp he with h | h
      · exact observed e h
      · exact within e h
    · intro r grid
      rw [count r grid]
      by_cases eq : p = r
      · subst r
        simp [advance, grid, List.count_cons_self, Nat.add_comm, Nat.add_left_comm]
      · simp [advance, Ne.symm eq, List.count_cons_of_ne eq]

/-- Every finite schedule is race-free. A schedule with enough turns also completes every dot product. -/
theorem matmul_any_of_solo_trace (l : Launch) (code : List Instr) (m : Global) (valid : BitVec 64 → Bool)
    (fits : Fits l valid) (solo : SoloTrace l code m) (schedule : List Point) :
    ∃ final events, runWithAccess (step l code valid) (observe l code) schedule (Config.start m) =
        some (final, events) ∧
      NoConflicts events ∧
      (∀ x, Input l x → final.mem x = m x) ∧
      (∀ x, (∀ row col, Output l row col → x ≠ outCell l row col) → final.mem x = m x) ∧
      ((∀ p, l.InGrid p → solo.turns p ≤ schedule.count p) →
        (∀ p, l.InGrid p → (final.threads p.1 p.2).done = true) ∧
        ∀ row col, Output l row col → final.mem (outCell l row col) = result l m row col) := by
  obtain ⟨final, events, k, run, inv, within, count⟩ :=
    run_inv fits solo schedule _ _ (inv_start solo)
  refine ⟨final, events, run, no_conflicts fits events within, ?_, ?_, ?_⟩
  · exact fun x input => inv.other x (fun row col h => Ne.symm (fits.apart row col x h.1 input))
  · exact fun x outside => inv.other x (fun row col h => outside row col h.1)
  · intro fair
    have finished (p : Point) (grid : l.InGrid p) :=
      solo.finished p (k p) grid (by simpa [count p grid] using fair p grid)
    refine ⟨fun p grid => by rw [inv.threads p grid]; exact (finished p grid).1, ?_⟩
    intro row col h
    apply inv.stored row col
    refine ⟨h, ?_⟩
    rw [(finished _ (fits.owner_in_grid h)).2]
    exact fits.owner_visit h

end PTXModel.Emitted.MatmulAny
