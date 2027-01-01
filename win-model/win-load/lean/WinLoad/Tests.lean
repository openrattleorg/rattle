-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinLoad.Proofs

/-! A small file, written by hand from the "PE Format" page, that is accepted, and the same file with
one fault each, which is refused for the right reason. -/

namespace WinLoad.Tests

/-- `width` bytes of a number, least first. -/
def le : (width n : Nat) → List Nat
  | 0, _ => []
  | width + 1, n => n % 256 :: le width (n / 256)

/-- An entry of the section table, behind the name. -/
def entry (memory rva raw offset flags : Nat) : List Nat :=
  le 4 memory ++ le 4 rva ++ le 4 raw ++ le 4 offset ++ le 12 0 ++ le 4 flags

def kernel32 : List Nat := [75, 69, 82, 78, 69, 76, 51, 50, 46, 100, 108, 108]
def user32 : List Nat := [85, 83, 69, 82, 51, 50, 46, 100, 108, 108]
def exitProcess : List Nat := [69, 120, 105, 116, 80, 114, 111, 99, 101, 115, 115]
def writeFile : List Nat := [87, 114, 105, 116, 101, 70, 105, 108, 101]
def beep : List Nat := [66, 101, 101, 112]

/-- Four pages: the headers, code, variables, and the tables, which lie at 16384 in memory and at
12288 in the file, since the variables have a page more in memory. -/
def pieces : List Piece := [
  ⟨0, [77, 90]⟩,
  ⟨60, le 4 128⟩,
  ⟨128, [80, 69, 0, 0] ++ le 2 0x8664 ++ le 2 3⟩,
  ⟨148, le 2 240 ++ le 2 0x22 ++ le 2 0x20B⟩,
  ⟨168, le 4 4097 ++ le 4 4096 ++ le 8 0x140000000 ++ le 4 4096 ++ le 4 4096⟩,
  ⟨192, le 4 6 ++ le 4 0 ++ le 4 6 ++ le 4 0 ++ le 4 20480 ++ le 4 4096⟩,
  ⟨220, le 2 3 ++ le 2 0x160 ++ le 8 0x800000 ++ le 8 0x7FE000⟩,
  ⟨240, le 8 0x100000 ++ le 8 4096 ++ le 4 0 ++ le 4 16⟩,
  ⟨272, le 4 16424 ++ le 4 60⟩,
  ⟨304, le 4 16584 ++ le 4 12 ++ le 4 16596 ++ le 4 28⟩,
  ⟨360, le 4 16384 ++ le 4 40⟩,
  ⟨392, [46, 116, 101, 120, 116, 0, 0, 0] ++ entry 16 4096 4096 4096 0x60000020⟩,
  ⟨432, [46, 100, 97, 116, 97, 0, 0, 0] ++ entry 5000 8192 4096 8192 0xC0000040⟩,
  ⟨472, [46, 105, 100, 97, 116, 97, 0, 0] ++ entry 4096 16384 4096 12288 0x40000040⟩,
  -- The code: `ret`, `ud2`.
  ⟨4096, [195, 15, 11]⟩,
  ⟨8192, [7]⟩,
  -- The import address table.
  ⟨12288, le 8 16524 ++ le 8 16538 ++ le 8 0 ++ le 8 16550 ++ le 8 0⟩,
  -- The import directory table.
  ⟨12328, le 4 16484 ++ le 8 0 ++ le 4 16558 ++ le 4 16384⟩,
  ⟨12348, le 4 16508 ++ le 8 0 ++ le 4 16571 ++ le 4 16408⟩,
  -- The lookup tables.
  ⟨12388, le 8 16524 ++ le 8 16538 ++ le 8 0 ++ le 8 16550 ++ le 8 0⟩,
  -- The hints and names, and the names of the DLLs.
  ⟨12430, exitProcess⟩,
  ⟨12444, writeFile⟩,
  ⟨12456, beep⟩,
  ⟨12462, kernel32⟩,
  ⟨12475, user32⟩,
  -- The relocation block, and the debug directory.
  ⟨12488, le 4 0 ++ le 4 12⟩,
  ⟨12512, le 4 16 ++ le 4 36 ++ le 4 16624 ++ le 4 12528 ++ le 4 32⟩]

def sample : File := fileOf 16384 pieces

def sampleImage : Image where
  entry := 4097
  size := 20480
  stackReserve := 0x800000
  stackCommit := 0x7FE000
  sections := [
    { rva := 4096, memory := 16, offset := 4096, raw := 4096, flags := 0x60000020 },
    { rva := 8192, memory := 5000, offset := 8192, raw := 4096, flags := 0xC0000040 },
    { rva := 16384, memory := 4096, offset := 12288, raw := 4096, flags := 0x40000040 }]
  tableAt := 16384
  tableSize := 40
  slots := [
    { rva := 16384, dll := kernel32, function := exitProcess },
    { rva := 16392, dll := kernel32, function := writeFile },
    { rva := 16408, dll := user32, function := beep }]

theorem sample_is_accepted : parse sample = .accepted sampleImage := by decide +kernel

/-- The sample can be loaded: a process meets all assumptions, with 1 MiB of stack free. That holds
whatever the page of headers has, and whether or not there is memory below the stack. -/
theorem sample_documented (headers : Nat → Nat) (below : Bool) :
    Documented sample sampleImage (exampleProcess headers below sample sampleImage) :=
  example_documented headers below sample_is_accepted

theorem sample_assumed (headers : Nat → Nat) (below : Bool) :
    Assumed 0x100000 sampleImage (exampleProcess headers below sample sampleImage) :=
  example_assumed headers below sample_is_accepted (by decide)

/-! ## Planted claims

Claims that the model must not make, since Windows breaks them (`docs/CLAIM.md`, Testing). Each
would follow if a field of `Documented` or `Assumed` said too much. -/

abbrev WhenSampleIsLoaded (P : Process → Prop) : Prop := WhenLoaded 0x100000 sample P

/-- Windows writes the address of the image into ImageBase, which is at 176. -/
abbrev HeadersAreTheFile (p : Process) : Prop :=
  ∀ a < 4096, p.mapped.byte (p.base + a) = sample.byte a

theorem headers_are_not_claimed : ¬WhenSampleIsLoaded HeadersAreTheFile := by
  intro claim
  have said := claim sampleImage _ sample_is_accepted (sample_documented (fun _ => 1) true)
    (sample_assumed (fun _ => 1) true) 178 (by decide)
  have there := example_headers (fun _ => 1) true sample_is_accepted (a := 178) (by decide)
  have zero : sample.byte 178 = 0 := by decide +kernel
  exact absurd (there.symm.trans (said.trans zero)) (by decide)

/-- The byte below the committed stack: it can't be used if it is in a guard page, or in memory that
is only reserved. The model says neither that it can be used nor that it can't. -/
abbrev BelowStackIs (usable : Bool) (p : Process) : Prop :=
  p.memory.readable (p.stackLow - 1) = usable

theorem no_use_is_not_claimed : ¬WhenSampleIsLoaded (BelowStackIs false) := by
  intro claim
  have said := claim sampleImage _ sample_is_accepted (sample_documented sample.byte true)
    (sample_assumed sample.byte true)
  exact absurd ((example_below sample.byte true sample_is_accepted).symm.trans said) (by decide)

theorem use_is_not_claimed : ¬WhenSampleIsLoaded (BelowStackIs true) := by
  intro claim
  have said := claim sampleImage _ sample_is_accepted (sample_documented sample.byte false)
    (sample_assumed sample.byte false)
  exact absurd ((example_below sample.byte false sample_is_accepted).symm.trans said) (by decide)

/-! ## Planted faults -/

/-- The sample with other bytes at one place. -/
def planted (start : Nat) (bytes : List Nat) : File := fileOf 16384 (⟨start, bytes⟩ :: pieces)

def plantedBoth (start₁ : Nat) (bytes₁ : List Nat) (start₂ : Nat) (bytes₂ : List Nat) : File :=
  fileOf 16384 (⟨start₁, bytes₁⟩ :: ⟨start₂, bytes₂⟩ :: pieces)

/-- A file, and the reason for which it is refused. -/
def faults : List (Reason × File) := [
  -- The last byte is missing.
  (.beyondFile, fileOf 16383 pieces),
  -- The last section lies behind the end of the file.
  (.beyondFile, planted 492 (le 4 16384)),
  -- The code has a page in the file that it does not have in memory.
  (.sectionSize, planted 408 (le 4 8192)),
  -- The variables have no bytes in the file, but a place.
  (.sectionSize, planted 448 (le 4 0)),
  -- A section is empty.
  (.sectionSize, planted 440 (le 4 0)),
  -- The variables are the bytes of the code.
  (.filePlace, planted 452 (le 4 4096)),
  -- In the file, the variables come before the code.
  (.filePlace, plantedBoth 412 (le 4 8192) 452 (le 4 4096)),
  -- The variables lie on the code.
  (.sectionPlace, planted 444 (le 4 4096)),
  -- The code reaches into the variables.
  (.sectionPlace, planted 400 (le 4 5000)),
  -- A page lies between two sections.
  (.sectionPlace, planted 444 (le 4 12288)),
  -- The code may be written.
  (.writableCode, planted 428 (le 4 0xE0000020)),
  -- The constants are shared.
  (.sectionFlags, planted 508 (le 4 0x50000040)),
  -- The import address table is in a section with code.
  (.tablePlace, planted 508 (le 4 0x60000020)),
  -- The import address table lies over the entry point.
  (.tablePlace, plantedBoth 508 (le 4 0x60000020) 168 (le 4 16384)),
  -- The import directory lies over the import address table.
  (.tablePlace, planted 272 (le 4 16384)),
  -- The debug directory lies over the relocation block.
  (.tablePlace, planted 312 (le 4 16584)),
  -- The relocation block lies over the lookup tables.
  (.tablePlace, planted 304 (le 4 16520 ++ le 4 12 ++ le 4 16532)),
  -- The import address table is not aligned.
  (.tableAlignment, planted 360 (le 4 16388)),
  -- The relocation block is not aligned.
  (.tableAlignment, planted 304 (le 4 16586)),
  -- The lookup table of a DLL is its import address table.
  (.imports, planted 12328 (le 4 16384)),
  -- The name of a DLL lies in the lookup tables.
  (.imports, planted 12360 (le 4 16484)),
  -- The hint of a function has an odd address.
  (.imports, plantedBoth 12312 (le 8 16551) 12412 (le 8 16551)),
  -- The two tables name different functions.
  (.imports, planted 12312 (le 8 16538)),
  -- A function has no name.
  (.noImportName, planted 12430 [0]),
  -- A DLL has no name.
  (.noImportName, planted 12475 [0]),
  -- A function is imported by its number.
  (.imports, plantedBoth 12288 (le 8 0x8000000000000001) 12388 (le 8 0x8000000000000001)),
  -- The import directory has no last entry.
  (.imports, planted 12368 [1]),
  -- The file says that it can't be moved.
  (.header, planted 150 (le 2 0x23)),
  -- The relocation block has an entry that is not skipped.
  (.relocations, planted 12496 (le 2 0xA000)),
  -- The debug entry has a reserved field that is not 0.
  (.buildId, planted 12500 [1]),
  -- The debug entry is of another type.
  (.buildId, planted 12512 (le 4 2)),
  -- The debug data is larger than the hash.
  (.buildId, planted 12516 (le 4 40)),
  -- The debug data is said to be elsewhere.
  (.buildId, planted 12520 (le 4 16384)),
  -- The place of the debug data was never filled in.
  (.buildId, planted 12524 (le 4 0)),
  -- There is a directory for thread-local storage.
  (.directory, planted 336 (le 4 8192 ++ le 4 40)),
  -- The entry point is not in code.
  (.entryPoint, planted 168 (le 4 8192)),
  -- The image is a page larger than its sections.
  (.imageSize, planted 208 (le 4 24576)),
  -- The whole stack is committed.
  (.stackSize, planted 232 (le 8 0x800000)),
  -- The stack is committed but for one page.
  (.stackSize, planted 232 (le 8 0x7FF000)),
  -- It is no PE file.
  (.header, planted 0 [0]),
  -- The file has no section.
  (.sectionCount, planted 134 (le 2 0)),
  -- The file is empty.
  (.tooShort, fileOf 0 [])]

theorem faults_are_refused :
    faults.map (fun f => parse f.2) = faults.map (fun f => Result.refused f.1) := by
  decide +kernel

end WinLoad.Tests
