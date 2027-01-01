-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinLoad.Bytes

/-! What the model keeps of an `.exe`. An address here counts from the start of the image (an RVA). -/

namespace WinLoad

/-- "Section Table": `memory` is VirtualSize, `offset` PointerToRawData, `raw` SizeOfRawData. -/
structure Section where
  rva : Nat
  memory : Nat
  offset : Nat
  raw : Nat
  flags : Nat
  deriving DecidableEq, Repr

/-- "Section Flags": IMAGE_SCN_MEM_EXECUTE (0x20000000), _READ (0x40000000), _WRITE (0x80000000). -/
def mayExecute (s : Section) : Bool := s.flags / 0x20000000 % 2 == 1
def mayRead (s : Section) : Bool := s.flags / 0x40000000 % 2 == 1
def mayWrite (s : Section) : Bool := s.flags / 0x80000000 % 2 == 1

/-- The byte that the loader maps at `o` in the section: the file's, and zero behind them. It is
meant for `o` below `memory`. The model doesn't say what is in the rest of the last page. -/
def sectionByte (file : File) (s : Section) (o : Nat) : Nat :=
  if o < s.raw then file.byte (s.offset + o) else 0

def sectionAt : List Section → Nat → Option Section
  | [], _ => none
  | s :: rest, a => if s.rva ≤ a ∧ a < s.rva + s.memory then some s else sectionAt rest a

/-- A place in the import address table, and the function whose address the loader puts there. -/
structure Slot where
  rva : Nat
  dll : List Nat
  function : List Nat
  deriving DecidableEq, Repr

structure Image where
  entry : Nat
  /-- SizeOfImage: the headers and all sections, in whole pages. -/
  size : Nat
  stackReserve : Nat
  stackCommit : Nat
  sections : List Section
  /-- The import address table, with the zero behind each DLL's part. -/
  tableAt : Nat
  tableSize : Nat
  slots : List Slot
  deriving DecidableEq, Repr

def within (start size a : Nat) : Bool := start ≤ a && a < start + size

def inTable (image : Image) (a : Nat) : Bool := within image.tableAt image.tableSize a

end WinLoad
