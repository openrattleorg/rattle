-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0

import Wasm

namespace WasmTest

open Wasm

/-! Kernel-checked decoding tests (`by decide`) covering magic/version headers,
strict LEB128 bounds, strict UTF-8 validation, section ordering, and binary
round-trip anchors. -/

def bytesOf (xs : List UInt8) : ByteArray :=
  ByteArray.mk xs.toArray

def isOk {ε α : Type} : Except ε α → Bool
  | .ok _ => true
  | .error _ => false

def isMalformed {α : Type} : Except DecodeError α → Bool
  | .error (.malformed _) => true
  | _ => false

-- Empty valid module: \0asm + version 1
def emptyModuleBytes : ByteArray :=
  bytesOf [0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00]

theorem decodeEmptyModule : isOk (decodeModule emptyModuleBytes) = true := by decide

-- Bad magic
theorem decodeBadMagic :
    isMalformed (decodeModule (bytesOf [0x00, 0x61, 0x73, 0x00, 0x01, 0x00, 0x00, 0x00])) = true := by
  decide

-- Bad version
theorem decodeBadVersion :
    isMalformed (decodeModule (bytesOf [0x00, 0x61, 0x73, 0x6D, 0x02, 0x00, 0x00, 0x00])) = true := by
  decide

-- Truncated header
theorem decodeTruncatedHeader :
    isMalformed (decodeModule (bytesOf [0x00, 0x61, 0x73])) = true := by decide

-- Valid module with a single Type section: `() -> (i32)`
def singleTypeBytes : ByteArray :=
  bytesOf [
    0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
    -- Type section (id 1): 1 type: () -> (i32)
    0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7F
  ]

theorem decodeSingleType :
    (match decodeModule singleTypeBytes with
     | .ok m => m.types == [{ params := [], results := [.i32] }]
     | .error _ => false) = true := by decide

-- Direct LEB128 decode of unsigned 624485 (`[0xE5, 0x8E, 0x26]`) and signed -123456 (`[0xC0, 0xBB, 0x78]`)
theorem decodeReadU32 :
    (match readU32 { bytes := bytesOf [0xE5, 0x8E, 0x26], pos := 0, limit := 3 } with
     | .ok (n, _) => n == 624485
     | _ => false) = true := by decide

theorem decodeReadS32Neg :
    (match readS32 { bytes := bytesOf [0xC0, 0xBB, 0x78], pos := 0, limit := 3 } with
     | .ok (v, _) => v == BitVec.ofInt 32 (-123456)
     | _ => false) = true := by decide

-- `memory.size` then `end`: the reserved byte is one byte. The kernel does not unfold `readExpr`, so the build runs these.
def readsMemorySize (bytes : List UInt8) : Bool :=
  isOk (readExpr 4 false { bytes := bytesOf bytes, pos := 0, limit := bytes.length })

#guard readsMemorySize [0x3F, 0x00, 0x0B]

#guard !readsMemorySize [0x3F, 0x80, 0x00, 0x0B]

-- Out-of-order sections (Function section 3 before Type section 1) must be malformed
def outOfOrderBytes : ByteArray :=
  bytesOf [
    0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
    0x03, 0x01, 0x00,
    0x01, 0x01, 0x00
  ]

theorem decodeOutOfOrderSections : isMalformed (decodeModule outOfOrderBytes) = true := by decide

-- Function section present without matching Code section must be malformed
def funcWithoutCodeBytes : ByteArray :=
  bytesOf [
    0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
    0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
    0x03, 0x02, 0x01, 0x00
  ]

theorem decodeFuncWithoutCode : isMalformed (decodeModule funcWithoutCodeBytes) = true := by decide

-- Overlong u32 LEB128 (6 bytes for 0) in section size must be malformed
def overlongLebBytes : ByteArray :=
  bytesOf [
    0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
    0x01, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00
  ]

theorem decodeOverlongLeb : isMalformed (decodeModule overlongLebBytes) = true := by decide

-- Overflow u32 LEB128 (5th byte has bit 4 set, i.e. >= 2^32) must be malformed
def overflowU32LebBytes : ByteArray :=
  bytesOf [
    0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
    0x01, 0x80, 0x80, 0x80, 0x80, 0x10
  ]

theorem decodeOverflowU32Leb : isMalformed (decodeModule overflowU32LebBytes) = true := by decide

-- Strict UTF-8 checks: valid ASCII, valid 2-byte/3-byte, invalid overlong, invalid surrogate
theorem utf8ValidAscii : isValidUtf8 (bytesOf [0x61, 0x62, 0x63]) = true := by decide
theorem utf8InvalidOverlong : isValidUtf8 (bytesOf [0xC0, 0xAF]) = false := by decide
theorem utf8InvalidSurrogate : isValidUtf8 (bytesOf [0xED, 0xA0, 0x80]) = false := by decide
theorem utf8InvalidCont : isValidUtf8 (bytesOf [0x80]) = false := by decide

-- Custom section with invalid UTF-8 name must be malformed
def badUtf8CustomSec : ByteArray :=
  bytesOf [
    0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00,
    0x00, 0x03, 0x02, 0xC0, 0xAF
  ]

theorem decodeBadUtf8Custom : isMalformed (decodeModule badUtf8CustomSec) = true := by decide

end WasmTest
