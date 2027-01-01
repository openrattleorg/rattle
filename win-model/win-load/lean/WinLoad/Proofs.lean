-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinLoad.Loading

/-! About the model alone, not about Windows: what an accepted file is sure to have, that the
assumptions about its process do not contradict each other, and that a byte of the file is still
there when the program starts. -/

namespace WinLoad

/-! ## What an accepted file is sure to have -/

structure Checked (file : File) (image : Image) : Prop where
  no_writable_code : every (fun s => !isWritableCode s) image.sections = true
  in_file : every (isInFile file) image.sections = true
  /-- No two sections have a byte of the file in common. -/
  in_file_order : inFileOrder 4096 image.sections = true
  /-- No two sections overlap, and the first is behind the page of headers. -/
  in_order : adjacent 4096 image.sections = true
  size_is : image.size = endOf 4096 image.sections
  is_small : image.size < 0x80000000
  starts_in_code : isCode image.sections image.entry = true
  stack_fits : image.stackCommit + 8192 ≤ image.stackReserve ∧ image.stackReserve < 0x80000000
  slots_in_table : every (isInTable image) image.slots = true

theorem demand_is {α : Type} {holds : Bool} {why : Reason} {next : Result α} {x : α}
    (h : demand holds why next = .accepted x) : holds = true ∧ next = .accepted x := by
  cases holds with
  | true => exact ⟨rfl, h⟩
  | false => simp [demand] at h

theorem andThen_is {α β : Type} {r : Result α} {next : α → Result β} {y : β}
    (h : andThen r next = .accepted y) : ∃ x, next x = .accepted y := by
  cases r with
  | accepted x => exact ⟨x, h⟩
  | refused why => simp [andThen] at h

theorem readImage_checked {file : File} {sections : List Section} {image : Image}
    (h : readImage file sections = .accepted image) : Checked file image := by
  simp only [readImage, imageChecks, demandAll] at h
  obtain ⟨code, h⟩ := demand_is h
  obtain ⟨_, h⟩ := demand_is h
  obtain ⟨_, h⟩ := demand_is h
  obtain ⟨inside, h⟩ := demand_is h
  obtain ⟨filed, h⟩ := demand_is h
  obtain ⟨order, h⟩ := demand_is h
  obtain ⟨size, h⟩ := demand_is h
  obtain ⟨entry, h⟩ := demand_is h
  obtain ⟨stack, h⟩ := demand_is h
  obtain ⟨_, h⟩ := demand_is h
  obtain ⟨_, h⟩ := demand_is h
  obtain ⟨_, h⟩ := demand_is h
  obtain ⟨_, h⟩ := demand_is h
  obtain ⟨_, h⟩ := demand_is h
  obtain ⟨_, h⟩ := demand_is h
  obtain ⟨slots, h⟩ := andThen_is h
  obtain ⟨table, h⟩ := demand_is h
  simp only [Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq] at size
  simp only [isStack, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq] at stack
  injection h with h
  subst h
  exact ⟨code, inside, filed, order, size.1, size.2, entry, ⟨stack.1.2, stack.2⟩, table⟩

theorem parse_checked {file : File} {image : Image} (h : parse file = .accepted image) :
    Checked file image := by
  simp only [parse, demandAll] at h
  exact readImage_checked (demand_is (demand_is (demand_is h).2).2).2

/-! ## Each address is in one section -/

theorem pages_reach (n : Nat) : n ≤ roundUp 4096 n := by
  simp only [roundUp]; omega

theorem adjacent_cons {start : Nat} {s : Section} {rest : List Section}
    (h : adjacent start (s :: rest) = true) :
    s.rva = start ∧ adjacent (start + roundUp 4096 s.memory) rest = true := by
  simpa only [adjacent, Bool.and_eq_true, beq_iff_eq] using h

theorem at_below (sections : List Section) (start a : Nat) (h : adjacent start sections = true)
    (below : a < start) : sectionAt sections a = none := by
  induction sections generalizing start with
  | nil => rfl
  | cons s rest ih =>
    obtain ⟨e, later⟩ := adjacent_cons h
    have no : ¬(s.rva ≤ a ∧ a < s.rva + s.memory) := by omega
    simp only [sectionAt, if_neg no]
    exact ih _ later (by omega)

theorem starts_from (sections : List Section) (start : Nat) (s : Section)
    (h : adjacent start sections = true) (m : s ∈ sections) : start ≤ s.rva := by
  induction sections generalizing start with
  | nil => simp at m
  | cons t rest ih =>
    obtain ⟨e, later⟩ := adjacent_cons h
    rcases List.mem_cons.mp m with rfl | m
    · omega
    · have := ih _ later m; omega

theorem at_inside (sections : List Section) (start : Nat) (s : Section) (o : Nat)
    (h : adjacent start sections = true) (m : s ∈ sections) (inside : o < s.memory) :
    sectionAt sections (s.rva + o) = some s := by
  induction sections generalizing start with
  | nil => simp at m
  | cons t rest ih =>
    obtain ⟨e, later⟩ := adjacent_cons h
    rcases List.mem_cons.mp m with rfl | m
    · have yes : s.rva ≤ s.rva + o ∧ s.rva + o < s.rva + s.memory := by omega
      simp only [sectionAt, if_pos yes]
    · have after := starts_from rest _ s later m
      have reach := pages_reach t.memory
      have no : ¬(t.rva ≤ s.rva + o ∧ s.rva + o < t.rva + t.memory) := by omega
      simp only [sectionAt, if_neg no]
      exact ih _ later m

theorem ends_below (sections : List Section) (start : Nat) : start ≤ endOf start sections := by
  induction sections generalizing start with
  | nil => exact Nat.le_refl _
  | cons s rest ih => have := ih (start + roundUp 4096 s.memory); simp only [endOf]; omega

theorem inside_image (sections : List Section) (start : Nat) (s : Section) (o : Nat)
    (h : adjacent start sections = true) (m : s ∈ sections) (inside : o < s.memory) :
    s.rva + o < endOf start sections := by
  induction sections generalizing start with
  | nil => simp at m
  | cons t rest ih =>
    obtain ⟨e, later⟩ := adjacent_cons h
    simp only [endOf]
    rcases List.mem_cons.mp m with rfl | m
    · have reach := pages_reach s.memory
      have := ends_below rest (start + roundUp 4096 s.memory)
      omega
    · exact ih _ later m

/-! ## The assumptions do not contradict each other

A process that meets all of them, for any accepted file. The stack ends where the image starts,
and the addresses of the functions are 0: the model does not say where the functions are.

It does not say either what the page of headers holds, or whether the memory below the committed
stack can be used. So both are free here: `headers` has the bytes of that page, and `below` says
whether that memory can be read and written. -/

def preferred : Nat := 0x140000000

def flagAt (test : Section → Bool) (sections : List Section) (a : Nat) : Bool :=
  match sectionAt sections a with
  | none => false
  | some s => test s

def orElse (otherwise : Nat) : Option Nat → Nat
  | none => otherwise
  | some n => n

def afterMapping (headers : Nat → Nat) (below : Bool) (file : File) (image : Image) : Memory where
  byte x := orElse (headers (x - preferred)) (imageByte file image.sections (x - preferred))
  readable x := if x < preferred - image.stackCommit then below else true
  writable x :=
    if x < preferred then (if x < preferred - image.stackCommit then below else true)
    else flagAt mayWrite image.sections (x - preferred)
  executable x := flagAt mayExecute image.sections (x - preferred)

def exampleProcess (headers : Nat → Nat) (below : Bool) (file : File) (image : Image) :
    Process where
  base := preferred
  mapped := afterMapping headers below file image
  memory := { afterMapping headers below file image with
    byte := fun x =>
      if inTable image (x - preferred) then 0
      else orElse (headers (x - preferred)) (imageByte file image.sections (x - preferred)) }
  target _ := 0
  stackLow := preferred - image.stackCommit
  stackTop := preferred
  rip := preferred + image.entry
  rsp := preferred
  direction := false
  mxcsr := 0x1F80
  x87Control := 0x27F
  stackLimit := preferred - image.stackCommit

theorem back (a : Nat) : preferred + a - preferred = a := by omega

theorem flag_is (test : Section → Bool) {sections : List Section} {s : Section} {o : Nat}
    (h : adjacent 4096 sections = true) (m : s ∈ sections) (inside : o < s.memory) :
    flagAt test sections (preferred + (s.rva + o) - preferred) = test s := by
  simp only [flagAt, back, at_inside sections 4096 s o h m inside]

theorem flag_below (test : Section → Bool) {sections : List Section} {a : Nat}
    (h : adjacent 4096 sections = true) (below : a < 4096) :
    flagAt test sections (preferred + a - preferred) = false := by
  simp only [flagAt, back, at_below sections 4096 a h below]

theorem not_below (a : Nat) : ¬(preferred + a < preferred) := by omega

theorem not_low (a commit : Nat) : ¬(preferred + a < preferred - commit) := by omega

theorem byte_is (otherwise : Nat) (file : File) {sections : List Section} {s : Section} {o : Nat}
    (h : adjacent 4096 sections = true) (m : s ∈ sections) (inside : o < s.memory) :
    orElse otherwise (imageByte file sections (preferred + (s.rva + o) - preferred))
      = sectionByte file s o := by
  simp only [imageByte, orElse, at_inside sections 4096 s o h m inside,
    Nat.add_sub_cancel_left]

theorem of_every {α : Type} (test : α → Bool) (xs : List α) (x : α) (h : every test xs = true)
    (m : x ∈ xs) : test x = true := by
  induction xs with
  | nil => simp at m
  | cons y rest ih =>
    simp only [every, Bool.and_eq_true] at h
    rcases List.mem_cons.mp m with rfl | m
    · exact h.1
    · exact ih h.2 m

theorem zero_byte (k : Nat) : byteOf 0 k = 0 := by
  induction k with
  | zero => rfl
  | succ k ih => simpa only [byteOf, Nat.zero_div] using ih

theorem in_table {image : Image} {slot : Slot} {k : Nat} (h : isInTable image slot = true)
    (small : k < 8) : inTable image (slot.rva + k) = true := by
  simp only [isInTable, inTable, within, Bool.and_eq_true, decide_eq_true_eq] at h ⊢
  omega

theorem example_documented (headers : Nat → Nat) (below : Bool) {file : File} {image : Image}
    (h : parse file = .accepted image) :
    Documented file image (exampleProcess headers below file image) := by
  have c := parse_checked h
  have fits := c.stack_fits
  constructor
  case section_bytes => intro s m o i; exact byte_is _ file c.in_order m i
  case section_readable => intro s _ o _ _; exact if_neg (not_low (s.rva + o) image.stackCommit)
  case section_writable =>
    intro s m o i f
    exact (if_neg (not_below (s.rva + o))).trans ((flag_is mayWrite c.in_order m i).trans f)
  case section_executable => intro s m o i f; exact (flag_is mayExecute c.in_order m i).trans f
  case starts_at_entry => rfl
  case stack_committed =>
    change preferred - image.stackCommit + image.stackCommit ≤ preferred
    unfold preferred; omega
  case mxcsr_control => change 0x1F80 / 64 % 1024 = 0x7E; decide
  case x87_control => change 0x27F % 8192 = 0x27F; decide

/-- `room` may be as large as the committed stack. -/
theorem example_assumed {room : Nat} (headers : Nat → Nat) (below : Bool) {file : File}
    {image : Image}
    (h : parse file = .accepted image) (fits : room ≤ image.stackCommit) :
    Assumed room image (exampleProcess headers below file image) := by
  have c := parse_checked h
  have stack := c.stack_fits
  have small := c.is_small
  constructor
  case base_aligned => change preferred % 65536 = 0; unfold preferred; decide
  case base_positive => change 0 < preferred; unfold preferred; omega
  case image_below_top =>
    change preferred + image.size ≤ 0x800000000000
    unfold preferred; omega
  case stack_below_top => change preferred ≤ 0x800000000000; unfold preferred; omega
  case stack_apart => exact Or.inl (Nat.le_refl _)
  case not_writable =>
    intro s m o i f
    exact (if_neg (not_below (s.rva + o))).trans ((flag_is mayWrite c.in_order m i).trans f)
  case not_executable => intro s m o i f; exact (flag_is mayExecute c.in_order m i).trans f
  case headers_read_only =>
    intro a i
    exact ⟨if_neg (not_low a image.stackCommit),
      (if_neg (not_below a)).trans (flag_below mayWrite c.in_order i),
      flag_below mayExecute c.in_order i⟩
  case stack_usable =>
    intro a low high
    have there : ¬(a < preferred - image.stackCommit) := Nat.not_lt.mpr low
    exact ⟨if_neg there, (if_pos high).trans (if_neg there)⟩
  case sections_kept =>
    intro s m o i f
    simp only [exampleProcess, afterMapping, back, f, Bool.false_eq_true, if_false]
  case rights_kept => intros; exact ⟨rfl, rfl, rfl⟩
  case slots_filled =>
    intro slot m k i
    simp only [exampleProcess, back, zero_byte, if_true,
      in_table (of_every (isInTable image) image.slots slot c.slots_in_table m) i]
  case targets_outside => intros; left; change 0 < preferred; unfold preferred; omega
  case targets_below_top => intros; change 0 < 0x800000000000; omega
  case room_committed => exact fits
  case rsp_in_stack =>
    change preferred - image.stackCommit + room ≤ preferred ∧ preferred ≤ preferred
    unfold preferred; omega
  case stack_limit => rfl
  case direction_clear => rfl

/-- The page of headers may hold anything: Windows changes ImageBase there. -/
theorem example_headers (headers : Nat → Nat) (below : Bool) {file : File} {image : Image} {a : Nat}
    (h : parse file = .accepted image) (small : a < 4096) :
    (exampleProcess headers below file image).mapped.byte
      ((exampleProcess headers below file image).base + a) = headers a := by
  have c := parse_checked h
  simp only [exampleProcess, afterMapping, imageByte, orElse, back,
    at_below image.sections 4096 a c.in_order small]

/-- So may the memory below the committed stack: usable, or a guard page, or only reserved. -/
theorem example_below (headers : Nat → Nat) (below : Bool) {file : File} {image : Image}
    (h : parse file = .accepted image) :
    (exampleProcess headers below file image).memory.readable
      ((exampleProcess headers below file image).stackLow - 1) = below := by
  have fits := (parse_checked h).stack_fits
  have low : preferred - image.stackCommit - 1 < preferred - image.stackCommit := by
    unfold preferred; omega
  exact if_pos low

/-! ## A byte of the file is there when the program starts -/

/-- The right that the flag gives or withholds. -/
theorem right_is {flag wanted right : Bool} (allows : flag = true → right = true)
    (forbids : flag = false → right = false) (h : flag = wanted) : right = wanted := by
  cases wanted with
  | true => exact allows h
  | false => exact forbids h

/-- `HasByte` speaks of the file. This is what it means for the memory. -/
theorem byte_at_start {room : Nat} {file : File} {image : Image} {p : Process} {address : Nat}
    {rights : Rights} {byte : Nat} (h : parse file = .accepted image)
    (d : Documented file image p) (a : Assumed room image p)
    (has : HasByte file image p address rights byte) :
    p.memory.byte address = byte ∧ p.memory.readable address = true
      ∧ p.memory.writable address = rights.may_write
      ∧ p.memory.executable address = rights.may_execute := by
  have c := parse_checked h
  obtain ⟨s, o, m, i, outside, rfl, rfl, reads, writes, executes⟩ := has
  have inside : s.rva + o < image.size := by
    rw [c.size_is]; exact inside_image image.sections 4096 s o c.in_order m i
  have kept := a.rights_kept (s.rva + o) inside
  refine ⟨(a.sections_kept s m o i outside).trans (d.section_bytes s m o i),
    kept.1.trans (d.section_readable s m o i reads), ?_, ?_⟩
  · exact kept.2.1.trans
      (right_is (d.section_writable s m o i) (a.not_writable s m o i) writes)
  · exact kept.2.2.trans
      (right_is (d.section_executable s m o i) (a.not_executable s m o i) executes)

end WinLoad
