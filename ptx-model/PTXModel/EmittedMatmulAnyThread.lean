-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedMatmulAny
public import PTXModel.EmittedMatmulAnyProof

@[expose] public section

namespace PTXModel.Emitted.MatmulAny

private abbrev Snapshot := Thread × Nat

/-- One solo instruction, together with the number of stores already performed. -/
private def tick (l : Launch) (m : Global) (p : Point) (s : Snapshot) : Snapshot :=
  if s.1.done then s else
  match action l code p s.1 with
  | some (.next next) => (next, s.2)
  | some (.load x after) => (after (m x), s.2)
  | some (.store _ _ next) => (next, s.2 + 1)
  | none => s

private def play (l : Launch) (m : Global) (p : Point) : Snapshot → Nat → Snapshot
  | s, 0 => s
  | s, n + 1 => play l m p (tick l m p s) n

private def Checked (l : Launch) (m : Global) (p : Point) : Snapshot → Nat → Prop
  | _, 0 => True
  | s, n + 1 =>
    let next := tick l m p s
    Fine l code m p s.1 next.1 s.2 next.2 ∧ Checked l m p next n

private def Segment (l : Launch) (m : Global) (p : Point) (s : Snapshot) (n : Nat)
    (Post : Snapshot → Prop) : Prop :=
  Checked l m p s n ∧ Post (play l m p s n)

private theorem play_add (l : Launch) (m : Global) (p : Point) (s : Snapshot) (a b : Nat) :
    play l m p s (a + b) = play l m p (play l m p s a) b := by
  induction a generalizing s with
  | zero => simp [play]
  | succ a ih => simpa [Nat.succ_add, play] using ih (tick l m p s)

private theorem checked_add (l : Launch) (m : Global) (p : Point) (s : Snapshot) (a b : Nat) :
    Checked l m p s (a + b) ↔ Checked l m p s a ∧ Checked l m p (play l m p s a) b := by
  induction a generalizing s with
  | zero => simp [Checked, play]
  | succ a ih =>
    simp only [Nat.succ_add, Checked, play, ih, and_assoc]

private theorem Segment.andThen {l : Launch} {m : Global} {p : Point} {s : Snapshot} {a b : Nat}
    {P Q : Snapshot → Prop} (first : Segment l m p s a P)
    (next : ∀ t, P t → Segment l m p t b Q) :
    Segment l m p s (a + b) Q := by
  have second := next _ first.2
  exact ⟨(checked_add l m p s a b).mpr ⟨first.1, second.1⟩,
    by rw [play_add]; exact second.2⟩

private theorem fine_at (l : Launch) (m : Global) (p : Point) (s : Snapshot) (k n : Nat)
    (hk : k < n) (good : Checked l m p s n) :
    Fine l code m p (play l m p s k).1 (play l m p s (k + 1)).1
      (play l m p s k).2 (play l m p s (k + 1)).2 := by
  induction k generalizing s n with
  | zero =>
    cases n with
    | zero => omega
    | succ n => exact good.1
  | succ k ih =>
    cases n with
    | zero => omega
    | succ n => exact ih (tick l m p s) n (by omega) good.2

private theorem play_returned (l : Launch) (m : Global) (p : Point) (s : Snapshot)
    (done : s.1.done = true) (k : Nat) : play l m p s k = s := by
  induction k with
  | zero => rfl
  | succ k ih => simpa [play, tick, done] using ih

private theorem ult_ofNat (n : Nat) (v : BitVec 32) (h : n < 2 ^ 32) :
    (BitVec.ofNat 32 n).ult v = decide (n < v.toNat) := by
  simp [BitVec.ult, BitVec.toNat_ofNat, Nat.mod_eq_of_lt h]

private theorem mul_param (n : Nat) (v : BitVec 32) :
    BitVec.ofNat 32 n * v = BitVec.ofNat 32 (n * v.toNat) := by
  rw [BitVec.ofNat_mul] <;> simp

private theorem address (base : BitVec 64) (i : Nat) (h : i < 2 ^ 32) :
    base + (BitVec.ofNat 32 i).setWidth 64 * 4#64 = Matmul.cell base i := by
  have widen : (BitVec.ofNat 32 i).setWidth 64 = BitVec.ofNat 64 i := by
    apply BitVec.eq_of_toNat_eq
    simp [BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.mod_eq_of_lt h]
  rw [widen, ← BitVec.ofNat_mul, Nat.mul_comm i 4] <;> rfl

private def product (l : Launch) (m : Global) (p : Point) (q k : Nat) : Float32 :=
  m (leftCell l p.1 k) * m (rightCell l (visitColumn l p q) k)

/-- The registers common to both loop headers and the entry to the store. -/
private def At (l : Launch) (p : Point) (q pc : Nat) (s : Snapshot) : Prop :=
  s.1.pc = pc ∧ s.1.done = false ∧ s.2 = q ∧
    s.1.r 1 = l.inner ∧ s.1.r 2 = l.columns ∧
    s.1.r 3 = BitVec.ofNat 32 p.1 ∧ s.1.r 4 = BitVec.ofNat 32 l.threads ∧
    s.1.r 5 = BitVec.ofNat 32 (visitColumn l p q) ∧
    s.1.r 6 = BitVec.ofNat 32 (p.1 * l.inner.toNat) ∧
    s.1.rd 0 = .num l.a ∧ s.1.rd 1 = .num l.b ∧ s.1.rd 2 = .num l.out

private def AtInner (l : Launch) (m : Global) (p : Point) (q k : Nat) (s : Snapshot) : Prop :=
  At l p q 29 s ∧ s.1.r 7 = BitVec.ofNat 32 k ∧ s.1.f 0 = foldProducts (product l m p q) k

private def AtStore (l : Launch) (m : Global) (p : Point) (q : Nat) (s : Snapshot) : Prop :=
  At l p q 49 s ∧ s.1.f 0 = result l m p.1 (visitColumn l p q)

private def Returned (q : Nat) (s : Snapshot) : Prop :=
  s.1.done = true ∧ s.2 = q

set_option maxHeartbeats 10000000
set_option maxRecDepth 4096

private theorem enter (l : Launch) (m : Global) (p : Point) (hg : p.1 < 2 ^ 32)
    (row : p.1 < l.rows.toNat) :
    Segment l m p (Thread.start, 0) 12 (At l p 0 12) := by
  have guard : (BitVec.ofNat 32 p.1).ult l.rows = true := by
    simpa [row] using ult_ofNat p.1 l.rows hg
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, Thread.start, Launch.env, Matmul.Launch.env,
    Env.special, At, visitColumn, column, guard, mul_param]

private theorem reject_row (l : Launch) (m : Global) (p : Point) (hg : p.1 < 2 ^ 32)
    (row : ¬ p.1 < l.rows.toNat) :
    Segment l m p (Thread.start, 0) 10 (Returned 0) := by
  have guard : (BitVec.ofNat 32 p.1).ult l.rows = false := by
    simpa [row] using ult_ofNat p.1 l.rows hg
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, Thread.start, Launch.env, Matmul.Launch.env,
    Env.special, Returned, guard]

private theorem select_column {l : Launch} {m : Global} {p : Point} {q : Nat} {s : Snapshot}
    (h : At l p q 12 s) (col : visitColumn l p q < l.columns.toNat) :
    Segment l m p s 3 (At l p q 16) := by
  have guard : (BitVec.ofNat 32 (visitColumn l p q)).ult l.columns = true := by
    simpa [col] using ult_ofNat _ l.columns (Nat.lt_trans col l.columns.isLt)
  rcases h with ⟨pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out⟩
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, At, pc, live, visits, r1, r2, r3, r4, r5,
    r6, a, b, out, guard]

private theorem reject_column {l : Launch} {m : Global} {p : Point} {q : Nat} {s : Snapshot}
    (h : At l p q 12 s) (fit : visitColumn l p q < 2 ^ 32) (col : ¬ visitColumn l p q < l.columns.toNat) :
    Segment l m p s 4 (Returned q) := by
  have guard : (BitVec.ofNat 32 (visitColumn l p q)).ult l.columns = false := by
    simpa [col] using ult_ofNat _ l.columns fit
  rcases h with ⟨pc, live, visits, _, r2, _, _, r5, _, _, _, _⟩
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, Returned, pc, live, visits, r2, r5, guard]

private theorem seed_empty {l : Launch} {m : Global} {p : Point} {q : Nat} {s : Snapshot}
    (h : At l p q 16 s) (empty : l.inner.toNat = 0) :
    Segment l m p s 3 (AtStore l m p q) := by
  have guard : (0#32).ult l.inner = false := by simp [BitVec.ult, empty]
  rcases h with ⟨pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out⟩
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, AtStore, At, result, foldProducts,
    pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out, guard, empty]

private theorem seed_first {l : Launch} {m : Global} {valid : BitVec 64 → Bool} {p : Point} {q : Nat}
    {s : Snapshot} (fits : Fits l valid) (h : At l p q 16 s)
    (output : Output l p.1 (visitColumn l p q)) (positive : 0 < l.inner.toNat) :
    Segment l m p s 13 (AtInner l m p q 1) := by
  have guard : (0#32).ult l.inner = true := by simp [BitVec.ult, positive]
  have ha := left_input (l := l) output.1 positive
  have hb := right_input (l := l) output.2 positive
  have leftFit := Nat.lt_trans (packed_index_lt output.1 positive) fits.leftCount
  have rightFit := Nat.lt_trans (packed_index_lt positive output.2) fits.rightCount
  have la : l.a + (BitVec.ofNat 32 (p.1 * l.inner.toNat)).setWidth 64 * 4#64 = leftCell l p.1 0 := by
    simpa [leftCell] using address l.a (p.1 * l.inner.toNat) (by simpa using leftFit)
  have ra : l.b + (BitVec.ofNat 32 (visitColumn l p q)).setWidth 64 * 4#64 =
      rightCell l (visitColumn l p q) 0 := by
    simpa [rightCell] using address l.b (visitColumn l p q) (by simpa using rightFit)
  rcases h with ⟨pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out⟩
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, number, plus, AtInner, At, product,
    pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out, guard, la, ra, ha, hb, fold_first]

private theorem inner_body {l : Launch} {m : Global} {valid : BitVec 64 → Bool}
    {p : Point} {q k : Nat} {s : Snapshot} (fits : Fits l valid) (h : AtInner l m p q k s)
    (output : Output l p.1 (visitColumn l p q)) (positive : 0 < k) (inside : k < l.inner.toNat) :
    Segment l m p s 19 (AtInner l m p q (k + 1)) := by
  have guard : (BitVec.ofNat 32 k).ult l.inner = true := by
    simpa [inside] using ult_ofNat k l.inner (Nat.lt_trans inside l.inner.isLt)
  have ha := left_input (l := l) output.1 inside
  have hb := right_input (l := l) output.2 inside
  have la : l.a + (BitVec.ofNat 32 (p.1 * l.inner.toNat) + BitVec.ofNat 32 k).setWidth 64 * 4#64 =
      leftCell l p.1 k := by
    rw [← BitVec.ofNat_add]
    exact address l.a _ (Nat.lt_trans (packed_index_lt output.1 inside) fits.leftCount)
  have ra : l.b + (BitVec.ofNat 32 k * l.columns + BitVec.ofNat 32 (visitColumn l p q)).setWidth 64 * 4#64 =
      rightCell l (visitColumn l p q) k := by
    rw [mul_param, ← BitVec.ofNat_add]
    exact address l.b _ (Nat.lt_trans (packed_index_lt inside output.2) fits.rightCount)
  have inc : BitVec.ofNat 32 k + 1#32 = BitVec.ofNat 32 (k + 1) := by rw [BitVec.ofNat_add]
  have extend : foldProducts (product l m p q) (k + 1) =
      foldProducts (product l m p q) k + m (leftCell l p.1 k) * m (rightCell l (visitColumn l p q) k) :=
    fold_next (product l m p q) positive
  rcases h with ⟨⟨pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out⟩, counter, acc⟩
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, number, plus, AtInner, At,
    pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out, counter, acc, guard, la, ra, ha, hb, inc, extend]

private theorem finish_inner {l : Launch} {m : Global} {p : Point} {q : Nat} {s : Snapshot}
    (h : AtInner l m p q l.inner.toNat s) :
    Segment l m p s 3 (AtStore l m p q) := by
  have guard : (BitVec.ofNat 32 l.inner.toNat).ult l.inner = false := by
    simpa using ult_ofNat l.inner.toNat l.inner l.inner.isLt
  have guard' : l.inner.ult l.inner = false := by simpa using guard
  rcases h with ⟨⟨pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out⟩, counter, acc⟩
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, AtStore, At, result,
    pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out, counter, acc, guard']
  rfl

private theorem store_column {l : Launch} {m : Global} {valid : BitVec 64 → Bool} {p : Point} {q : Nat}
    {s : Snapshot} (fits : Fits l valid) (h : AtStore l m p q s) (inside : q < visitCount l p) :
    Segment l m p s 9 (At l p (q + 1) 12) := by
  have output : Output l p.1 (visitColumn l p q) := (visit_output_iff fits.positiveWidth).mp inside
  have dst : l.out + (BitVec.ofNat 32 p.1 * l.columns + BitVec.ofNat 32 (visitColumn l p q)).setWidth 64 * 4#64 =
      outCell l p.1 (visitColumn l p q) := by
    rw [mul_param, ← BitVec.ofNat_add]
    exact address l.out _ (Nat.lt_trans (Matmul.outIndex_lt l.toLaunch output) fits.outCount)
  have advanceColumn : BitVec.ofNat 32 (visitColumn l p q) + BitVec.ofNat 32 l.threads =
      BitVec.ofNat 32 (visitColumn l p (q + 1)) := by
    simp only [visitColumn, column_next, BitVec.ofNat_add]
  rcases h with ⟨⟨pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out⟩, acc⟩
  simp [Segment, Checked, play, tick, Fine, action, code, exec, set, number, plus, At,
    pc, live, visits, r1, r2, r3, r4, r5, r6, a, b, out, acc, dst, inside, advanceColumn]

private theorem inner_loop {l : Launch} {m : Global} {valid : BitVec 64 → Bool} {p : Point} {q : Nat}
    (fits : Fits l valid) (output : Output l p.1 (visitColumn l p q))
    (fuel k : Nat) (s : Snapshot) (remaining : l.inner.toNat - k = fuel)
    (positive : 0 < k) (notPast : k ≤ l.inner.toNat) (head : AtInner l m p q k s) :
    Segment l m p s (fuel * 19 + 3) (AtStore l m p q) := by
  induction fuel generalizing k s with
  | zero =>
    have eq : k = l.inner.toNat := by omega
    rw [eq] at head
    simpa using finish_inner head
  | succ fuel ih =>
    have guard : k < l.inner.toNat := by omega
    have next : l.inner.toNat - (k + 1) = fuel := by omega
    have body := inner_body fits head output positive guard
    have done := body.andThen (fun t ht => ih (k + 1) t next (by omega) (by omega) ht)
    have cost : (fuel + 1) * 19 + 3 = 19 + (fuel * 19 + 3) := by omega
    rw [cost]
    exact done

/-- Instruction cost of one complete visit, including the guards and the store. -/
def columnTurns (l : Launch) : Nat :=
  if l.inner.toNat = 0 then 15 else 28 + (l.inner.toNat - 1) * 19

private theorem one_column {l : Launch} {m : Global} {valid : BitVec 64 → Bool}
    {p : Point} {q : Nat} {s : Snapshot} (fits : Fits l valid)
    (head : At l p q 12 s) (inside : q < visitCount l p) :
    Segment l m p s (columnTurns l) (At l p (q + 1) 12) := by
  have output : Output l p.1 (visitColumn l p q) := (visit_output_iff fits.positiveWidth).mp inside
  have select := select_column (m := m) head output.2
  by_cases empty : l.inner.toNat = 0
  · have dot := select.andThen (fun _ ht => seed_empty ht empty)
    have done := dot.andThen (fun _ ht => store_column fits ht inside)
    simpa [columnTurns, empty] using done
  · have positive : 0 < l.inner.toNat := by omega
    have start := select.andThen (fun _ ht => seed_first fits ht output positive)
    have dot := start.andThen (fun t ht =>
      inner_loop fits output (l.inner.toNat - 1) 1 t rfl (by omega) positive ht)
    have done := dot.andThen (fun _ ht => store_column fits ht inside)
    have cost : columnTurns l = (3 + 13 + ((l.inner.toNat - 1) * 19 + 3)) + 9 := by
      simp [columnTurns, empty] <;> omega
    rw [cost]
    exact done

private theorem column_fits {l : Launch} {valid : BitVec 64 → Bool} {p : Point} {q : Nat}
    (fits : Fits l valid) (grid : l.InGrid p) (h : q ≤ visitCount l p) :
    visitColumn l p q < 2 ^ 32 := by
  cases q with
  | zero => simpa [visitColumn, column] using Nat.lt_trans grid.2 fits.width32
  | succ q =>
    have earlier : q < visitCount l p := by omega
    have output : Output l p.1 (visitColumn l p q) := (visit_output_iff fits.positiveWidth).mp earlier
    exact column_increment_fits output.2 (fits.columnIncrement (Nat.lt_of_le_of_lt (Nat.zero_le _) output.2))

private theorem outer_loop {l : Launch} {m : Global} {valid : BitVec 64 → Bool} {p : Point}
    (fits : Fits l valid) (grid : l.InGrid p) (row : p.1 < l.rows.toNat) (fuel q : Nat) (s : Snapshot)
    (remaining : visitCount l p - q = fuel) (notPast : q ≤ visitCount l p) (head : At l p q 12 s) :
    Segment l m p s (fuel * columnTurns l + 4) (Returned (visitCount l p)) := by
  induction fuel generalizing q s with
  | zero =>
    have eq : q = visitCount l p := by omega
    have guard : ¬ visitColumn l p q < l.columns.toNat := by
      intro h
      have inside := (visit_output_iff fits.positiveWidth).mpr ⟨row, h⟩
      omega
    simpa [eq] using reject_column (m := m) head (column_fits fits grid notPast) guard
  | succ fuel ih =>
    have inside : q < visitCount l p := by omega
    have next : visitCount l p - (q + 1) = fuel := by omega
    have body := one_column (m := m) fits head inside
    have done := body.andThen (fun t ht => ih (q + 1) t next (by omega) ht)
    have cost : (fuel + 1) * columnTurns l + 4 = columnTurns l + (fuel * columnTurns l + 4) := by
      rw [Nat.succ_mul]
      omega
    rw [cost]
    exact done

/-- Turns needed by each thread, including exit paths for padded blocks and lanes. -/
def turns (l : Launch) (p : Point) : Nat :=
  if p.1 < l.rows.toNat then 12 + (visitCount l p * columnTurns l + 4) else 10

private theorem complete_trace {l : Launch} {m : Global} {valid : BitVec 64 → Bool}
    (fits : Fits l valid) (p : Point) (grid : l.InGrid p) :
    Segment l m p (Thread.start, 0) (turns l p) (Returned (visitCount l p)) := by
  have hg : p.1 < 2 ^ 32 := Nat.lt_of_lt_of_le grid.1 fits.blocks32
  by_cases row : p.1 < l.rows.toNat
  · have start := enter l m p hg row
    have done := start.andThen (fun s h =>
      outer_loop fits grid row (visitCount l p) 0 s (Nat.sub_zero _) (Nat.zero_le _) h)
    simpa [turns, row] using done
  · simpa [turns, visitCount, row] using reject_row l m p hg row

private theorem finish_at {l : Launch} {m : Global} {valid : BitVec 64 → Bool}
    (fits : Fits l valid) (p : Point) (grid : l.InGrid p) {k : Nat} (enough : turns l p ≤ k) :
    Returned (visitCount l p) (play l m p (Thread.start, 0) k) := by
  have terminal := (complete_trace (m := m) fits p grid).2
  have eq : turns l p + (k - turns l p) = k := by omega
  rw [← eq, play_add, play_returned l m p _ terminal.1]
  exact terminal

/-- The concrete solo execution of the decoded compiler output. -/
private def soloTrace (l : Launch) (m : Global) (valid : BitVec 64 → Bool) (fits : Fits l valid) :
    SoloTrace l code m where
  state := fun p k => (play l m p (Thread.start, 0) k).1
  completed := fun p k => (play l m p (Thread.start, 0) k).2
  turns := turns l
  initial := fun _ => rfl
  initialVisits := fun _ => rfl
  instruction := by
    intro p k grid
    by_cases h : k < turns l p
    · exact fine_at l m p (Thread.start, 0) k (turns l p) h (complete_trace fits p grid).1
    · have terminal := finish_at (m := m) fits p grid (show turns l p ≤ k by omega)
      have same : play l m p (Thread.start, 0) (k + 1) = play l m p (Thread.start, 0) k := by
        rw [play_add, play_returned l m p _ terminal.1]
      change Fine l code m p (play l m p (Thread.start, 0) k).1 (play l m p (Thread.start, 0) (k + 1)).1
        (play l m p (Thread.start, 0) k).2 (play l m p (Thread.start, 0) (k + 1)).2
      simp [Fine, terminal.1, same]
  finished := fun p _ grid enough => finish_at fits p grid enough

/-- The compiler's `matmul_any` computes the seeded FP32 fold under every schedule with enough turns.
Every finite schedule preserves the inputs and other cells and is free of conflicting global accesses. -/
theorem matmul_any (l : Launch) (m : Global) (valid : BitVec 64 → Bool) (fits : Fits l valid)
    (schedule : List Point) :
    ∃ final events,
      runWithAccess (step l code valid) (observe l code) schedule (Elementwise.Config.start m) =
        some (final, events) ∧
      NoConflicts events ∧
      (∀ x, Input l x → final.mem x = m x) ∧
      (∀ x, (∀ row col, Output l row col → x ≠ outCell l row col) → final.mem x = m x) ∧
      ((∀ p, l.InGrid p → turns l p ≤ schedule.count p) →
        (∀ p, l.InGrid p → (final.threads p.1 p.2).done = true) ∧
        ∀ row col, Output l row col → final.mem (outCell l row col) = result l m row col) := by
  exact matmul_any_of_solo_trace l code m valid fits (soloTrace l m valid fits) schedule

end PTXModel.Emitted.MatmulAny
