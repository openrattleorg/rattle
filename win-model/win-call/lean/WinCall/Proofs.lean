-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinCall.Call
import X86.Proofs.Bytes

/-! What the caller may rely on across a call: memory that the call may not write, and that no other
thread writes, reads the same after it. -/

namespace WinCall
open WinUser (Api Arg Reply number)
open X86 (Agent BufferEntry ByteUpdate Byte Bytes Loc MemEvent Memory PAddr Profile Table UserRegs
  byteAfter newBytes overlap written_cons written_outside)

/-! ## One byte of memory, at `a` -/

section
variable (a : PAddr)

theorem hits_false {a : PAddr} {q : List BufferEntry} :
    hits a q = false ↔ ∀ e ∈ q, a ∉ e.bytes.loc := by
  simp [hits]

def through (b : Byte) (q : List BufferEntry) : Byte :=
  (q.map BufferEntry.bytes).foldl (byteAfter a) b

theorem through_append (b : Byte) (q r : List BufferEntry) :
    through a b (q ++ r) = through a (through a b q) r := by
  simp only [through, List.map_append, List.foldl_append]

theorem through_cons (b : Byte) (e : BufferEntry) (q : List BufferEntry) :
    through a b (e :: q) = through a (byteAfter a b e.bytes) q := rfl

variable {a}

theorem through_miss {q : List BufferEntry} (h : hits a q = false) (b : Byte) :
    through a b q = b := by
  induction q generalizing b with
  | nil => rfl
  | cons e q ih =>
    have h := hits_false.1 h
    rw [through_cons, written_outside (h e (List.mem_cons_self ..))]
    exact ih (hits_false.2 fun x m => h x (List.mem_cons_of_mem _ m)) b

theorem value_eq (m : Memory Nat) (i : Agent Nat) :
    (m.view i).get a = through a (m.contents.get a) (m.buffer.get i) := rfl

/-- Writing the same bytes twice is writing them once. -/
theorem hit_forgets {bytes : Bytes} (h : a ∈ bytes.loc) (b c : Byte) :
    byteAfter a b bytes = byteAfter a c bytes := by
  induction bytes generalizing b c with
  | nil => simp [Bytes.loc] at h
  | cons x bytes ih =>
    rw [written_cons, written_cons]
    by_cases e : a = x.1
    · rw [if_pos e, if_pos e]
    · rw [if_neg e, if_neg e]
      refine ih ?_ b c
      simpa [Bytes.loc, e] using h

/-- What passes the older entries shares no byte with them. -/
theorem passed_miss {p : Profile} {e : BufferEntry} {older : List BufferEntry}
    (h : a ∈ e.bytes.loc) (ready : older.all (e.passes p) = true) : hits a older = false := by
  refine hits_false.2 fun o m c => ?_
  have apart := List.all_eq_true.1 ready o m
  have both : overlap e.bytes.loc o.bytes.loc = true :=
    List.any_eq_true.2 ⟨a, h, by simpa using c⟩
  simp [BufferEntry.passes, both] at apart

/-- An entry that may leave the buffer does not change what its own thread sees, whether it stays
there or not. -/
theorem leaves_same {p : Profile} {older newer : List BufferEntry} {e : BufferEntry}
    (ready : older.all (e.passes p) = true) (b : Byte) :
    through a (byteAfter a b e.bytes) (older ++ newer) = through a b (older ++ e :: newer) ∧
      through a (byteAfter a b e.bytes) (older ++ e :: newer) =
        through a b (older ++ e :: newer) := by
  by_cases h : a ∈ e.bytes.loc
  · have miss := passed_miss h ready
    simp only [through_append, through_cons, through_miss miss]
    exact ⟨trivial, congrArg (through a · newer) (hit_forgets h _ _)⟩
  · simp only [through_append, through_cons, written_outside h, and_self]

variable (a) in
/-- After a step of agent `j` that does not write the byte, memory has the same byte and the buffers
have no new entry that writes it. -/
structure Untouched (m : Memory Nat) (j : Agent Nat) (n : Memory Nat) : Prop where
  contents : n.contents.get a = m.contents.get a
  others : ∀ k, k ≠ j → n.buffer.get k = m.buffer.get k
  own : ∃ added, hits a added = false ∧ n.buffer.get j = m.buffer.get j ++ added

variable {m n : Memory Nat} {j : Agent Nat}

/-- Only the copies of code that were fetched early have changed. -/
theorem same_data (c : n.contents = m.contents) (b : n.buffer = m.buffer) : Untouched a m j n :=
  ⟨by rw [c], fun _ _ => by rw [b], [], rfl, by rw [b, List.append_nil]⟩

theorem queued (e : BufferEntry) (c : n.contents = m.contents)
    (b : n.buffer = m.buffer.set j (m.buffer.get j ++ [e])) (h : a ∉ e.bytes.loc) :
    Untouched a m j n :=
  ⟨by rw [c], fun k d => by rw [b, Table.get_set', if_neg d], [e],
    hits_false.2 fun x m => by rw [List.mem_singleton.1 m]; exact h, by rw [b, Table.get_set_self]⟩

theorem landed (bytes : Bytes) (c : n.contents = m.contents.write bytes) (b : n.buffer = m.buffer)
    (h : a ∉ bytes.loc) : Untouched a m j n :=
  ⟨by rw [c, X86.Contents.get_write, written_outside h], fun _ _ => by rw [b], [], rfl,
    by rw [b, List.append_nil]⟩

theorem new_loc (changes : List ByteUpdate) : (newBytes changes).loc = changes.map (·.addr) := by
  simp [newBytes, Bytes.loc]

theorem served {p : Profile} {e : MemEvent} (step : m.Serve p j e n) (h : a ∉ written e) :
    Untouched a m j n := by
  cases step with
  | store kind bytes => exact queued (.write kind bytes) rfl rfl h
  | buffered k => exact queued (.fence k) rfl rfl (by simp [BufferEntry.bytes, Bytes.loc])
  | rmw _ changes => exact landed (newBytes changes) rfl rfl (new_loc changes ▸ h)
  | walkUpdate changes => exact landed (newBytes changes) rfl rfl (new_loc changes ▸ h)
  | _ => exact same_data rfl rfl

theorem Untouched.value (h : Untouched a m j n) (i : Agent Nat) :
    (n.view i).get a = (m.view i).get a := by
  rw [value_eq, value_eq, h.contents]
  by_cases d : i = j
  · obtain ⟨added, miss, own⟩ := h.own
    rw [d, own, through_append, through_miss miss]
  · rw [h.others i d]

theorem Untouched.quiet {t : Nat} (h : Untouched a m j n) (q : Quiet a t m) : Quiet a t n := by
  intro i other
  by_cases d : i = j
  · obtain ⟨added, miss, own⟩ := h.own
    subst d
    rw [own]
    exact hits_false.2 fun e k => (List.mem_append.1 k).elim (hits_false.1 (q i other) e)
      (hits_false.1 miss e)
  · rw [h.others i d]
    exact q i other

/-- What both ways for a store to land have in common: `kept` is what stays in the buffer. -/
theorem lands_at {t : Nat} {e : BufferEntry} {older newer kept : List BufferEntry}
    (held : m.buffer.get j = older ++ e :: newer) (c : n.contents = m.contents.write e.bytes)
    (others : ∀ k, k ≠ j → n.buffer.get k = m.buffer.get k) (own : n.buffer.get j = kept)
    (same : through a (byteAfter a (m.contents.get a) e.bytes) kept =
      through a (m.contents.get a) (older ++ e :: newer))
    (fewer : ∀ x ∈ kept, x ∈ older ++ e :: newer) (q : Quiet a t m) :
    (n.view (.processor t)).get a = (m.view (.processor t)).get a ∧ Quiet a t n := by
  constructor
  · rw [value_eq, value_eq, c, X86.Contents.get_write]
    by_cases d : Agent.processor t = j
    · rw [d, own, held, same]
    · have quiet := hits_false.1 (held ▸ q j fun x => d x.symm)
      rw [others _ d, written_outside (quiet e (by simp))]
  · intro k d
    by_cases x : k = j
    · subst x
      rw [own]
      have quiet := hits_false.1 (held ▸ q k d)
      exact hits_false.2 fun y l => quiet y (fewer y l)
    · rw [others k x]
      exact q k d

theorem lands_same {p : Profile} {t : Nat} (step : m.Internal p j n) (q : Quiet a t m) :
    (n.view (.processor t)).get a = (m.view (.processor t)).get a ∧ Quiet a t n := by
  cases step with
  | propagate older e newer held ready =>
    refine lands_at (kept := older ++ newer) held rfl (fun k d => ?_) ?_ (leaves_same ready _).1
      (fun x l => ?_) q
    · exact (Table.get_set' ..).trans (if_neg d)
    · exact Table.get_set_self ..
    · exact (List.mem_append.1 l).elim (fun o => List.mem_append_left _ o) fun o =>
        List.mem_append_right _ (List.mem_cons_of_mem _ o)
  | repeatStore older e newer held ready =>
    exact lands_at held rfl (fun _ _ => rfl) held (leaves_same ready _).2 (fun _ l => l) q

end

/-! ## The call -/

variable {P : Program} {p : Profile} {rely : Rely} {t : Nat} {x : Moment} {args : List Arg}

theorem during_same {la : Nat} (own : P.own la = true) (outside : mayWrite P t x args la = false)
    (others : ∀ j e, rely j e → P.place la ∉ written e) {m n : Memory Nat}
    (during : During P p rely t x args m n) (q : Quiet (P.place la) t m) :
    (n.view (.processor t)).get (P.place la) = (m.view (.processor t)).get (P.place la) ∧
      Quiet (P.place la) t n := by
  induction during with
  | done => exact ⟨rfl, q⟩
  | call j e allowed step _ ih =>
    have h := served (a := P.place la) step fun c => by simp [allowed la own c] at outside
    have r := ih (h.quiet q)
    exact ⟨r.1.trans (h.value _), r.2⟩
  | other j e _ relied step _ ih =>
    have h := served step (others j e relied)
    have r := ih (h.quiet q)
    exact ⟨r.1.trans (h.value _), r.2⟩
  | lands j step _ ih =>
    have h := lands_same step q
    have r := ih h.2
    exact ⟨r.1.trans h.1, r.2⟩

variable {A : Assumed} {made : Option Nat} {api : Api} {reply : Reply} {y : Moment}

theorem relied {j : Agent Nat} {e : MemEvent} (r : NotMade made rely j e) : rely j e := by
  cases made with
  | none => exact r
  | some _ => exact r.2

/-- A byte of the program that the call may not write, and that nobody else writes, is as before. -/
theorem byte_kept (returns : Returns P A p rely t made api args reply x y) {la : Nat}
    (own : P.own la = true) (outside : mayWrite P t x args la = false)
    (alone : LeftAlone P rely t x.memory la) :
    seen P t y.memory la = seen P t x.memory la := by
  obtain ⟨middle, first, second, _⟩ := returns.memory
  have f := during_same own outside (fun j e r => alone.2 j e (relied r)) first alone.1
  have s := during_same own outside alone.2 second f.2
  exact congrArg (·.toNat) (s.1.trans f.1)

theorem bytes_same {see old : Nat → Nat} (a n : Nat) (h : ∀ la, a ≤ la → la < a + n → see la = old la) :
    bytesAt see a n = bytesAt old a n := by
  induction n generalizing a with
  | zero => rfl
  | succ n ih =>
    rw [bytesAt, bytesAt, h a (by omega) (by omega), ih (a + 1) fun la l u => h la (by omega) (by omega)]

/-- So is a word of the caller's frame above the shadow space and the arguments, unless it lies in a
buffer that the call writes. -/
theorem word_kept (returns : Returns P A p rely t made api args reply x y) {a : Nat}
    (above : argumentsEnd x args ≤ a)
    (free : ∀ la, a ≤ la → la < a + 8 → P.own la = true ∧
      inWritten (spans P t x args) la = false ∧ LeftAlone P rely t x.memory la) :
    wordAt (seen P t y.memory) a = wordAt (seen P t x.memory) a := by
  refine congrArg number (bytes_same a 8 fun la l u => ?_)
  obtain ⟨own, apart, alone⟩ := free la l u
  refine byte_kept returns own ?_ alone
  have : ¬la < argumentsEnd x args := by omega
  simp [mayWrite, isScratch, apart, this]

theorem rbx_kept (returns : Returns P A p rely t made api args reply x y) :
    gpr y.user .rbx = gpr x.user .rbx :=
  congrArg (·.toNat) (returns.registers.kept .rbx rfl)

/-- The fifth argument lies at `rsp + 32` at the call, where `rsp` is 8 more than after it. -/
theorem fifth_argument (see : Nat → Nat) (u : UserRegs) :
    argumentWord see u 4 = wordAt see ((gpr u .rsp + 8) + 32) := by
  simp [argumentWord, Nat.add_assoc]

end WinCall
