-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinLoad.Parse

/-! The process at the moment when its first thread is about to run the program's first instruction.
`Documented` has what a page of Microsoft's says, and `Assumed` what no known page says.
`docs/CLAIM.md` names the page for each field. What neither says is unknown. -/

namespace WinLoad

/-- Bytes and rights by address. A byte means something only where the memory may be read. -/
structure Memory where
  byte : Nat → Nat
  readable : Nat → Bool
  writable : Nat → Bool
  executable : Nat → Bool

structure Process where
  /-- Where the image starts. -/
  base : Nat
  /-- The memory right after Windows has mapped the image. Between this and the first instruction, the
  loader and the start code of DLLs run in the process. -/
  mapped : Memory
  /-- The memory at the first instruction. -/
  memory : Memory
  /-- The address of the function for each slot of the import address table. -/
  target : Slot → Nat
  /-- The committed part of the first thread's stack: from `stackLow` up to, not including,
  `stackTop`. -/
  stackLow : Nat
  stackTop : Nat
  /-- The registers of which something is known. -/
  rip : Nat
  rsp : Nat
  direction : Bool
  mxcsr : Nat
  x87Control : Nat
  /-- The 64-bit number at gs:[0x10]. -/
  stackLimit : Nat

structure Documented (file : File) (image : Image) (p : Process) : Prop where
  /-- A section has the file's bytes, and zeros behind them. -/
  section_bytes : ∀ s ∈ image.sections, ∀ o < s.memory,
    p.mapped.byte (p.base + (s.rva + o)) = sectionByte file s o
  /-- What a flag allows may be done. -/
  section_readable : ∀ s ∈ image.sections, ∀ o < s.memory,
    mayRead s = true → p.mapped.readable (p.base + (s.rva + o)) = true
  section_writable : ∀ s ∈ image.sections, ∀ o < s.memory,
    mayWrite s = true → p.mapped.writable (p.base + (s.rva + o)) = true
  section_executable : ∀ s ∈ image.sections, ∀ o < s.memory,
    mayExecute s = true → p.mapped.executable (p.base + (s.rva + o)) = true
  starts_at_entry : p.rip = p.base + image.entry
  /-- At least SizeOfStackCommit bytes of the stack are there. -/
  stack_committed : p.stackLow + image.stackCommit ≤ p.stackTop
  /-- Bits 6 to 15: no denormals as zeros, all exceptions masked, round to nearest, no flush to
  zero. -/
  mxcsr_control : p.mxcsr / 64 % 1024 = 0x7E
  /-- Bits 0 to 12: all exceptions masked, double precision, round to nearest. -/
  x87_control : p.x87Control % 8192 = 0x27F

/-- `room` is how much of the committed stack the loader leaves free below `rsp`. No page has a
number for it, so whoever uses the model has to name one. -/
structure Assumed (room : Nat) (image : Image) (p : Process) : Prop where
  -- ## Where things are
  base_aligned : p.base % 65536 = 0
  base_positive : 0 < p.base
  /-- User space ends at 128 TiB. -/
  image_below_top : p.base + image.size ≤ 0x800000000000
  stack_below_top : p.stackTop ≤ 0x800000000000
  stack_apart : p.stackTop ≤ p.base ∨ p.base + image.size ≤ p.stackLow
  -- ## Rights
  /-- What no flag allows may not be done. -/
  not_writable : ∀ s ∈ image.sections, ∀ o < s.memory,
    mayWrite s = false → p.mapped.writable (p.base + (s.rva + o)) = false
  not_executable : ∀ s ∈ image.sections, ∀ o < s.memory,
    mayExecute s = false → p.mapped.executable (p.base + (s.rva + o)) = false
  headers_read_only : ∀ a < 4096,
    p.mapped.readable (p.base + a) = true ∧ p.mapped.writable (p.base + a) = false
      ∧ p.mapped.executable (p.base + a) = false
  stack_usable : ∀ a, p.stackLow ≤ a → a < p.stackTop →
    p.memory.readable a = true ∧ p.memory.writable a = true
  -- ## What runs before the program: the loader and the start code of DLLs
  /-- It writes to no section but in the import address table. -/
  sections_kept : ∀ s ∈ image.sections, ∀ o < s.memory, inTable image (s.rva + o) = false →
    p.memory.byte (p.base + (s.rva + o)) = p.mapped.byte (p.base + (s.rva + o))
  /-- It leaves the image's rights as they were. -/
  rights_kept : ∀ a < image.size,
    p.memory.readable (p.base + a) = p.mapped.readable (p.base + a)
      ∧ p.memory.writable (p.base + a) = p.mapped.writable (p.base + a)
      ∧ p.memory.executable (p.base + a) = p.mapped.executable (p.base + a)
  /-- The import address table is filled before the program starts. -/
  slots_filled : ∀ slot ∈ image.slots, ∀ k < 8,
    p.memory.byte (p.base + (slot.rva + k)) = byteOf (p.target slot) k
  /-- The functions are not in the image, and their addresses are user addresses. -/
  targets_outside : ∀ slot ∈ image.slots,
    p.target slot < p.base ∨ p.base + image.size ≤ p.target slot
  targets_below_top : ∀ slot ∈ image.slots, p.target slot < 0x800000000000
  -- ## Registers
  rsp_in_stack : p.stackLow + room ≤ p.rsp ∧ p.rsp ≤ p.stackTop
  /-- A larger `room` than the file commits would leave no real start, and `WhenLoaded` empty. -/
  room_committed : room ≤ image.stackCommit
  /-- gs:[0x10] has the lowest committed address of the stack. -/
  stack_limit : p.stackLimit = p.stackLow
  direction_clear : p.direction = false

/-- One more assumption without a page: `rsp` is as at the first instruction of a function that was
called. It is not in `Assumed`, since our start code aligns `rsp` itself. -/
def EnteredAsFunction (p : Process) : Prop := p.rsp % 16 = 8

/-- `P` holds of every process that `Documented` and `Assumed` allow for the file. That these cover
the processes that Windows makes is the claim of `docs/CLAIM.md`, not a theorem. -/
def WhenLoaded (room : Nat) (file : File) (P : Process → Prop) : Prop :=
  ∀ (image : Image) (p : Process),
    parse file = .accepted image → Documented file image p → Assumed room image p → P p

/-- What may be done with a byte, besides reading it. -/
structure Rights where
  may_write : Bool
  may_execute : Bool

/-- One of the file's sections puts this byte at this address, outside the import address table. -/
structure HasByte (file : File) (image : Image) (p : Process) (address : Nat) (rights : Rights)
    (byte : Nat) where
  part : Section
  offset : Nat
  is_listed : part ∈ image.sections
  is_inside : offset < part.memory
  is_outside_table : inTable image (part.rva + offset) = false
  is_at : p.base + (part.rva + offset) = address
  is_byte : sectionByte file part offset = byte
  is_readable : mayRead part = true
  has_rights : mayWrite part = rights.may_write ∧ mayExecute part = rights.may_execute

end WinLoad
