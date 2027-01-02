-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import Wasm.Syntax

public section

namespace Wasm

/-! Binary format decoder for core WebAssembly 32-bit modules.

Follows the WebAssembly 1.0 binary specification strictly:
- magic header and version 1
- strict unsigned/signed LEB128 (unused high bits checked)
- strict UTF-8 validation on all names
- strictly increasing section order (custom sections allowed anywhere)
- exact section and function-body byte boundaries
- distinguishes genuine `malformed` binaries from `unsupported` post-MVP proposals -/

/-- Decoding error distinguishing malformed core binaries from out-of-scope proposals. -/
inductive DecodeError where
  | malformed (msg : String)
  | unsupported (msg : String)
  deriving DecidableEq, Repr

/-- Byte cursor over a `ByteArray`. -/
structure Cursor where
  bytes : ByteArray
  pos : Nat
  limit : Nat

abbrev DecodeM (α : Type) := Cursor → Except DecodeError (α × Cursor)

def DecodeM.pure {α : Type} (a : α) : DecodeM α :=
  fun c => .ok (a, c)

def DecodeM.bind {α β : Type} (m : DecodeM α) (f : α → DecodeM β) : DecodeM β :=
  fun c =>
    match m c with
    | .error e => .error e
    | .ok (a, c') => f a c'

instance : Monad DecodeM where
  pure := DecodeM.pure
  bind := DecodeM.bind

def failMalformed {α : Type} (msg : String) : DecodeM α :=
  fun _ => .error (.malformed msg)

def failUnsupported {α : Type} (msg : String) : DecodeM α :=
  fun _ => .error (.unsupported msg)

def remaining : DecodeM Nat :=
  fun c => .ok (c.limit - c.pos, c)

def getPos : DecodeM Nat :=
  fun c => .ok (c.pos, c)

def readByte : DecodeM UInt8 :=
  fun c =>
    if _h : c.pos < c.limit then
      if h2 : c.pos < c.bytes.size then
        .ok (c.bytes.get c.pos h2, { c with pos := c.pos + 1 })
      else
        .error (.malformed "unexpected end of binary")
    else
      .error (.malformed "unexpected end of binary")

def peekByte : DecodeM (Option UInt8) :=
  fun c =>
    if c.pos < c.limit then
      if h2 : c.pos < c.bytes.size then
        .ok (some (c.bytes.get c.pos h2), c)
      else
        .ok (none, c)
    else
      .ok (none, c)

def readBytes (n : Nat) : DecodeM ByteArray :=
  fun c =>
    if c.pos + n <= c.limit && c.pos + n <= c.bytes.size then
      .ok (c.bytes.extract c.pos (c.pos + n), { c with pos := c.pos + n })
    else
      .error (.malformed "unexpected end of binary")

/-- Validate strict UTF-8 encoding of a byte sequence (RFC 3629). -/
def isValidUtf8 (bs : ByteArray) : Bool :=
  go 0 bs.size
where
  go (i : Nat) : Nat → Bool
    | 0 => i >= bs.size
    | fuel + 1 =>
      if h : i < bs.size then
        let b0 := (bs.get i h).toNat
        if b0 <= 0x7F then
          go (i + 1) fuel
        else if b0 >= 0xC2 && b0 <= 0xDF then
          if h1 : i + 1 < bs.size then
            let b1 := (bs.get (i + 1) h1).toNat
            if (b1 &&& 0xC0) == 0x80 then go (i + 2) fuel else false
          else false
        else if b0 >= 0xE0 && b0 <= 0xEF then
          if h2 : i + 2 < bs.size then
            let b1 := (bs.get (i + 1) (by omega)).toNat
            let b2 := (bs.get (i + 2) h2).toNat
            let ok1 :=
              if b0 == 0xE0 then b1 >= 0xA0 && b1 <= 0xBF
              else if b0 == 0xED then b1 >= 0x80 && b1 <= 0x9F
              else (b1 &&& 0xC0) == 0x80
            if ok1 && (b2 &&& 0xC0) == 0x80 then go (i + 3) fuel else false
          else false
        else if b0 >= 0xF0 && b0 <= 0xF4 then
          if h3 : i + 3 < bs.size then
            let b1 := (bs.get (i + 1) (by omega)).toNat
            let b2 := (bs.get (i + 2) (by omega)).toNat
            let b3 := (bs.get (i + 3) h3).toNat
            let ok1 :=
              if b0 == 0xF0 then b1 >= 0x90 && b1 <= 0xBF
              else if b0 == 0xF4 then b1 >= 0x80 && b1 <= 0x8F
              else (b1 &&& 0xC0) == 0x80
            if ok1 && (b2 &&& 0xC0) == 0x80 && (b3 &&& 0xC0) == 0x80 then
              go (i + 4) fuel
            else false
          else false
        else false
      else true

/-- Decode unsigned LEB128 of bit width `bits` (e.g. 32). -/
def readULEB (bits : Nat) : DecodeM Nat :=
  let maxBytes := (bits + 6) / 7
  go maxBytes 0 0
where
  go : Nat → Nat → Nat → DecodeM Nat
    | 0, _, _ => failMalformed "integer representation too long"
    | rem + 1, shift, acc => do
      let b ← readByte
      let low := (b.toNat &&& 0x7F)
      let cont := (b.toNat &&& 0x80) != 0
      if !cont then
        -- Check unused high bits on the final byte if this is the last allowed byte
        if rem == 0 then
          let usedBits := bits - shift
          if low >= (1 <<< usedBits) then
            failMalformed "integer too large"
          else
            pure (acc ||| (low <<< shift))
        else
          pure (acc ||| (low <<< shift))
      else
        if rem == 0 then
          failMalformed "integer representation too long"
        else
          go rem (shift + 7) (acc ||| (low <<< shift))

def readU32 : DecodeM Nat := readULEB 32

/-- Decode signed LEB128 of bit width `bits` (32, 33, or 64) as an `Int`. -/
def readSLEB (bits : Nat) : DecodeM Int :=
  let maxBytes := (bits + 6) / 7
  go maxBytes 0 0
where
  go : Nat → Nat → Nat → DecodeM Int
    | 0, _, _ => failMalformed "integer representation too long"
    | rem + 1, shift, acc => do
      let b ← readByte
      let low := (b.toNat &&& 0x7F)
      let cont := (b.toNat &&& 0x80) != 0
      let acc' := acc ||| (low <<< shift)
      if !cont then
        if rem == 0 then
          -- Final allowed byte: check sign extension bits
          let usedBits := bits - shift
          let signBit := (low >>> (usedBits - 1)) &&& 1
          let upperBits := low >>> usedBits
          let expectedUpper := if signBit == 0 then 0 else (1 <<< (7 - usedBits)) - 1
          if upperBits != expectedUpper then
            failMalformed "integer too large"
          else
            let raw := acc' % (1 <<< bits)
            if signBit == 1 then
              pure (Int.ofNat raw - Int.ofNat (1 <<< bits))
            else
              pure (Int.ofNat raw)
        else
          let signBit := (low >>> 6) &&& 1
          let totalShift := shift + 7
          if signBit == 1 && totalShift < bits then
            let raw := acc'
            pure (Int.ofNat raw - Int.ofNat (1 <<< totalShift))
          else
            let raw := acc' % (1 <<< bits)
            if signBit == 1 then
              pure (Int.ofNat raw - Int.ofNat (1 <<< bits))
            else
              pure (Int.ofNat raw)
      else
        if rem == 0 then
          failMalformed "integer representation too long"
        else
          go rem (shift + 7) acc'

def readS32 : DecodeM (BitVec 32) := do
  let n ← readSLEB 32
  pure (BitVec.ofInt 32 n)

def readS64 : DecodeM (BitVec 64) := do
  let n ← readSLEB 64
  pure (BitVec.ofInt 64 n)

def readF32Bits : DecodeM (BitVec 32) := do
  let bs ← readBytes 4
  let b0 := (bs.get! 0).toNat
  let b1 := (bs.get! 1).toNat
  let b2 := (bs.get! 2).toNat
  let b3 := (bs.get! 3).toNat
  pure (BitVec.ofNat 32 (b0 ||| (b1 <<< 8) ||| (b2 <<< 16) ||| (b3 <<< 24)))

def readF64Bits : DecodeM (BitVec 64) := do
  let bs ← readBytes 8
  let b0 := (bs.get! 0).toNat
  let b1 := (bs.get! 1).toNat
  let b2 := (bs.get! 2).toNat
  let b3 := (bs.get! 3).toNat
  let b4 := (bs.get! 4).toNat
  let b5 := (bs.get! 5).toNat
  let b6 := (bs.get! 6).toNat
  let b7 := (bs.get! 7).toNat
  let v := b0 ||| (b1 <<< 8) ||| (b2 <<< 16) ||| (b3 <<< 24) |||
           (b4 <<< 32) ||| (b5 <<< 40) ||| (b6 <<< 48) ||| (b7 <<< 56)
  pure (BitVec.ofNat 64 v)

def readName : DecodeM String := do
  let len ← readU32
  let bs ← readBytes len
  if !isValidUtf8 bs then
    failMalformed "malformed UTF-8 encoding"
  else
    pure (String.fromUTF8! bs)

def readVec {α : Type} (elem : DecodeM α) : DecodeM (List α) := do
  let count ← readU32
  let rem ← remaining
  -- A valid vector of `count` non-empty elements needs at least 0 bytes; guard with fuel
  -- Use `count` directly since structural recursion on `count` is total!
  if count > rem && count > 10000000 then
    failMalformed "unexpected end of binary"
  else
    go count []
where
  go : Nat → List α → DecodeM (List α)
    | 0, acc => pure acc.reverse
    | n + 1, acc => do
      let x ← elem
      go n (x :: acc)

def readValType : DecodeM ValType := do
  let b ← readByte
  match b.toNat with
  | 0x7F => pure .i32
  | 0x7E => pure .i64
  | 0x7D => pure .f32
  | 0x7C => pure .f64
  | 0x7B => failUnsupported "SIMD v128 value type"
  | 0x70 => failUnsupported "reference type funcref as value type"
  | 0x6F => failUnsupported "reference type externref"
  | 0x6E | 0x6D | 0x6C | 0x6B | 0x6A | 0x69 | 0x68 | 0x64 | 0x63 =>
    failUnsupported "GC/typed-function reference type"
  | _ => failMalformed s!"invalid value type: {b.toNat}"

def readFuncType : DecodeM FuncType := do
  let tag ← readByte
  if tag.toNat == 0x60 then
    let params ← readVec readValType
    let results ← readVec readValType
    pure { params, results }
  else if tag.toNat == 0x5F || tag.toNat == 0x5E || tag.toNat == 0x50 || tag.toNat == 0x4F || tag.toNat == 0x4E then
    failUnsupported "GC/subtyping type definition"
  else
    failMalformed s!"expected functype tag 0x60, got {tag.toNat}"

def readLimits : DecodeM Limits := do
  let flag ← readByte
  match flag.toNat with
  | 0x00 => do
    let min ← readU32
    pure { min, max := none }
  | 0x01 => do
    let min ← readU32
    let max ← readU32
    pure { min, max := some max }
  | 0x02 | 0x03 => failUnsupported "shared memory (threads proposal)"
  | 0x04 | 0x05 | 0x06 | 0x07 => failUnsupported "memory64 limits"
  | _ => failMalformed s!"invalid limits flag: {flag.toNat}"

def readTableType : DecodeM Limits := do
  let elemType ← readByte
  if elemType.toNat == 0x70 then
    readLimits
  else if elemType.toNat == 0x40 then
    failUnsupported "table initializer expression (function-references/GC)"
  else if elemType.toNat == 0x6F || elemType.toNat == 0x63 || elemType.toNat == 0x64 then
    failUnsupported "non-funcref table element type"
  else
    failMalformed s!"invalid table element type: {elemType.toNat}"

def readGlobalType : DecodeM GlobalType := do
  let valType ← readValType
  let mutByte ← readByte
  match mutByte.toNat with
  | 0x00 => pure { valType, mutable := false }
  | 0x01 => pure { valType, mutable := true }
  | _ => failMalformed s!"invalid global mutability: {mutByte.toNat}"

def readBlockType : DecodeM BlockType := do
  let p ← peekByte
  match p with
  | none => failMalformed "unexpected end of block type"
  | some b =>
    match b.toNat with
    | 0x40 => let _ ← readByte; pure .empty
    | 0x7F => let _ ← readByte; pure (.val .i32)
    | 0x7E => let _ ← readByte; pure (.val .i64)
    | 0x7D => let _ ← readByte; pure (.val .f32)
    | 0x7C => let _ ← readByte; pure (.val .f64)
    | 0x7B | 0x70 | 0x6F | 0x64 | 0x63 =>
      failUnsupported "post-MVP value type in blocktype"
    | _ =>
      let idx ← readSLEB 33
      if idx < 0 then
        failMalformed "negative blocktype index"
      else
        pure (.typeIdx idx.toNat)

def readMemArg : DecodeM MemArg := do
  let align ← readU32
  if align >= 64 then
    failUnsupported "multi-memory memarg flag"
  else
    let offset ← readU32
    pure { align, offset }

/-- Decode a float arithmetic/comparison/conversion opcode into `Instr.unsupportedFloat`
with its exact core WebAssembly 1.0 type signature so validation works accurately. -/
def decodeFloatOp (op : UInt8) : Option Instr :=
  match op.toNat with
  -- f32 relops (0x5B..0x60)
  | 0x5B | 0x5C | 0x5D | 0x5E | 0x5F | 0x60 =>
    some (.unsupportedFloat op [.f32, .f32] [.i32])
  -- f64 relops (0x61..0x66)
  | 0x61 | 0x62 | 0x63 | 0x64 | 0x65 | 0x66 =>
    some (.unsupportedFloat op [.f64, .f64] [.i32])
  -- f32 unops (0x8D..0x91: ceil, floor, trunc, nearest, sqrt)
  | 0x8D | 0x8E | 0x8F | 0x90 | 0x91 =>
    some (.unsupportedFloat op [.f32] [.f32])
  -- f32 binops (0x92..0x97: add, sub, mul, div, min, max)
  | 0x92 | 0x93 | 0x94 | 0x95 | 0x96 | 0x97 =>
    some (.unsupportedFloat op [.f32, .f32] [.f32])
  -- f64 unops (0x9B..0x9F: ceil, floor, trunc, nearest, sqrt)
  | 0x9B | 0x9C | 0x9D | 0x9E | 0x9F =>
    some (.unsupportedFloat op [.f64] [.f64])
  -- f64 binops (0xA0..0xA5: add, sub, mul, div, min, max)
  | 0xA0 | 0xA1 | 0xA2 | 0xA3 | 0xA4 | 0xA5 =>
    some (.unsupportedFloat op [.f64, .f64] [.f64])
  -- conversions involving float (0xA8..0xBB)
  | 0xA8 | 0xA9 => some (.unsupportedFloat op [.f32] [.i32]) -- i32.trunc_f32_s/u
  | 0xAA | 0xAB => some (.unsupportedFloat op [.f64] [.i32]) -- i32.trunc_f64_s/u
  | 0xAE | 0xAF => some (.unsupportedFloat op [.f32] [.i64]) -- i64.trunc_f32_s/u
  | 0xB0 | 0xB1 => some (.unsupportedFloat op [.f64] [.i64]) -- i64.trunc_f64_s/u
  | 0xB2 | 0xB3 => some (.unsupportedFloat op [.i32] [.f32]) -- f32.convert_i32_s/u
  | 0xB4 | 0xB5 => some (.unsupportedFloat op [.i64] [.f32]) -- f32.convert_i64_s/u
  | 0xB6 => some (.unsupportedFloat op [.f64] [.f32])        -- f32.demote_f64
  | 0xB7 | 0xB8 => some (.unsupportedFloat op [.i32] [.f64]) -- f64.convert_i32_s/u
  | 0xB9 | 0xBA => some (.unsupportedFloat op [.i64] [.f64]) -- f64.convert_i64_s/u
  | 0xBB => some (.unsupportedFloat op [.f32] [.f64])        -- f64.promote_f32
  | _ => none

/-- Decode an instruction sequence until `0x0B` (end) or, if `allowElse`, `0x05` (else).
Returns `(instrs, endedWithElse)`. Total via explicit `fuel`. -/
def readExpr (fuel : Nat) (allowElse : Bool) : DecodeM (List Instr × Bool) :=
  go fuel []
where
  go : Nat → List Instr → DecodeM (List Instr × Bool)
    | 0, _ => failMalformed "expression nesting or length limit exceeded"
    | f + 1, acc => do
      let op ← readByte
      match op.toNat with
      | 0x0B => pure (acc.reverse, false)
      | 0x05 =>
        if allowElse then pure (acc.reverse, true)
        else failMalformed "unexpected else opcode"
      | 0x00 => go f (.unreachable :: acc)
      | 0x01 => go f (.nop :: acc)
      | 0x02 => do
        let bt ← readBlockType
        let (body, _) ← readExpr f false
        go f (.block bt body :: acc)
      | 0x03 => do
        let bt ← readBlockType
        let (body, _) ← readExpr f false
        go f (.loop bt body :: acc)
      | 0x04 => do
        let bt ← readBlockType
        let (thenBody, hasElse) ← readExpr f true
        if hasElse then
          let (elseBody, _) ← readExpr f false
          go f (.if_ bt thenBody elseBody :: acc)
        else
          go f (.if_ bt thenBody [] :: acc)
      | 0x0C => do
        let l ← readU32
        go f (.br l :: acc)
      | 0x0D => do
        let l ← readU32
        go f (.brIf l :: acc)
      | 0x0E => do
        let ls ← readVec readU32
        let d ← readU32
        go f (.brTable ls d :: acc)
      | 0x0F => go f (.return_ :: acc)
      | 0x10 => do
        let x ← readU32
        go f (.call x :: acc)
      | 0x11 => do
        let y ← readU32
        let tbl ← readU32
        if tbl != 0 then
          failUnsupported "non-zero table index in call_indirect (reference-types)"
        else
          go f (.callIndirect y tbl :: acc)
      | 0x12 | 0x13 | 0x14 | 0x15 =>
        failUnsupported "tail-call or typed-function-references opcode"
      | 0x06 | 0x07 | 0x08 | 0x09 | 0x0A | 0x18 | 0x19 | 0x1F =>
        failUnsupported "exception handling opcode"
      | 0x1A => go f (.drop :: acc)
      | 0x1B => go f (.select :: acc)
      | 0x1C => failUnsupported "typed select (reference-types proposal)"
      | 0x20 => do let x ← readU32; go f (.localGet x :: acc)
      | 0x21 => do let x ← readU32; go f (.localSet x :: acc)
      | 0x22 => do let x ← readU32; go f (.localTee x :: acc)
      | 0x23 => do let x ← readU32; go f (.globalGet x :: acc)
      | 0x24 => do let x ← readU32; go f (.globalSet x :: acc)
      | 0x25 | 0x26 => failUnsupported "table.get/table.set (reference-types proposal)"
      | 0x28 => do let a ← readMemArg; go f (.i32Load a :: acc)
      | 0x29 => do let a ← readMemArg; go f (.i64Load a :: acc)
      | 0x2A => do let a ← readMemArg; go f (.f32Load a :: acc)
      | 0x2B => do let a ← readMemArg; go f (.f64Load a :: acc)
      | 0x2C => do let a ← readMemArg; go f (.i32Load8S a :: acc)
      | 0x2D => do let a ← readMemArg; go f (.i32Load8U a :: acc)
      | 0x2E => do let a ← readMemArg; go f (.i32Load16S a :: acc)
      | 0x2F => do let a ← readMemArg; go f (.i32Load16U a :: acc)
      | 0x30 => do let a ← readMemArg; go f (.i64Load8S a :: acc)
      | 0x31 => do let a ← readMemArg; go f (.i64Load8U a :: acc)
      | 0x32 => do let a ← readMemArg; go f (.i64Load16S a :: acc)
      | 0x33 => do let a ← readMemArg; go f (.i64Load16U a :: acc)
      | 0x34 => do let a ← readMemArg; go f (.i64Load32S a :: acc)
      | 0x35 => do let a ← readMemArg; go f (.i64Load32U a :: acc)
      | 0x36 => do let a ← readMemArg; go f (.i32Store a :: acc)
      | 0x37 => do let a ← readMemArg; go f (.i64Store a :: acc)
      | 0x38 => do let a ← readMemArg; go f (.f32Store a :: acc)
      | 0x39 => do let a ← readMemArg; go f (.f64Store a :: acc)
      | 0x3A => do let a ← readMemArg; go f (.i32Store8 a :: acc)
      | 0x3B => do let a ← readMemArg; go f (.i32Store16 a :: acc)
      | 0x3C => do let a ← readMemArg; go f (.i64Store8 a :: acc)
      | 0x3D => do let a ← readMemArg; go f (.i64Store16 a :: acc)
      | 0x3E => do let a ← readMemArg; go f (.i64Store32 a :: acc)
      | 0x3F => do
        -- One reserved byte, not a LEB128 index: `80 00` is no other way to write it.
        let m ← readByte
        if m != 0 then failUnsupported "non-zero memory index (multi-memory proposal)"
        else go f (.memorySize 0 :: acc)
      | 0x40 => do
        -- One reserved byte, not a LEB128 index: `80 00` is no other way to write it.
        let m ← readByte
        if m != 0 then failUnsupported "non-zero memory index (multi-memory proposal)"
        else go f (.memoryGrow 0 :: acc)
      | 0x41 => do let v ← readS32; go f (.i32Const v :: acc)
      | 0x42 => do let v ← readS64; go f (.i64Const v :: acc)
      | 0x43 => do let v ← readF32Bits; go f (.f32Const v :: acc)
      | 0x44 => do let v ← readF64Bits; go f (.f64Const v :: acc)
      | 0x45 => go f (.i32Eqz :: acc)
      | 0x46 => go f (.i32Rel .eq :: acc)
      | 0x47 => go f (.i32Rel .ne :: acc)
      | 0x48 => go f (.i32Rel .ltS :: acc)
      | 0x49 => go f (.i32Rel .ltU :: acc)
      | 0x4A => go f (.i32Rel .gtS :: acc)
      | 0x4B => go f (.i32Rel .gtU :: acc)
      | 0x4C => go f (.i32Rel .leS :: acc)
      | 0x4D => go f (.i32Rel .leU :: acc)
      | 0x4E => go f (.i32Rel .geS :: acc)
      | 0x4F => go f (.i32Rel .geU :: acc)
      | 0x50 => go f (.i64Eqz :: acc)
      | 0x51 => go f (.i64Rel .eq :: acc)
      | 0x52 => go f (.i64Rel .ne :: acc)
      | 0x53 => go f (.i64Rel .ltS :: acc)
      | 0x54 => go f (.i64Rel .ltU :: acc)
      | 0x55 => go f (.i64Rel .gtS :: acc)
      | 0x56 => go f (.i64Rel .gtU :: acc)
      | 0x57 => go f (.i64Rel .leS :: acc)
      | 0x58 => go f (.i64Rel .leU :: acc)
      | 0x59 => go f (.i64Rel .geS :: acc)
      | 0x5A => go f (.i64Rel .geU :: acc)
      | 0x67 => go f (.i32Un .clz :: acc)
      | 0x68 => go f (.i32Un .ctz :: acc)
      | 0x69 => go f (.i32Un .popcnt :: acc)
      | 0x6A => go f (.i32Bin .add :: acc)
      | 0x6B => go f (.i32Bin .sub :: acc)
      | 0x6C => go f (.i32Bin .mul :: acc)
      | 0x6D => go f (.i32Bin .divS :: acc)
      | 0x6E => go f (.i32Bin .divU :: acc)
      | 0x6F => go f (.i32Bin .remS :: acc)
      | 0x70 => go f (.i32Bin .remU :: acc)
      | 0x71 => go f (.i32Bin .and :: acc)
      | 0x72 => go f (.i32Bin .or :: acc)
      | 0x73 => go f (.i32Bin .xor :: acc)
      | 0x74 => go f (.i32Bin .shl :: acc)
      | 0x75 => go f (.i32Bin .shrS :: acc)
      | 0x76 => go f (.i32Bin .shrU :: acc)
      | 0x77 => go f (.i32Bin .rotl :: acc)
      | 0x78 => go f (.i32Bin .rotr :: acc)
      | 0x79 => go f (.i64Un .clz :: acc)
      | 0x7A => go f (.i64Un .ctz :: acc)
      | 0x7B => go f (.i64Un .popcnt :: acc)
      | 0x7C => go f (.i64Bin .add :: acc)
      | 0x7D => go f (.i64Bin .sub :: acc)
      | 0x7E => go f (.i64Bin .mul :: acc)
      | 0x7F => go f (.i64Bin .divS :: acc)
      | 0x80 => go f (.i64Bin .divU :: acc)
      | 0x81 => go f (.i64Bin .remS :: acc)
      | 0x82 => go f (.i64Bin .remU :: acc)
      | 0x83 => go f (.i64Bin .and :: acc)
      | 0x84 => go f (.i64Bin .or :: acc)
      | 0x85 => go f (.i64Bin .xor :: acc)
      | 0x86 => go f (.i64Bin .shl :: acc)
      | 0x87 => go f (.i64Bin .shrS :: acc)
      | 0x88 => go f (.i64Bin .shrU :: acc)
      | 0x89 => go f (.i64Bin .rotl :: acc)
      | 0x8A => go f (.i64Bin .rotr :: acc)
      | 0x8B => go f (.floatBit .f32Abs :: acc)
      | 0x8C => go f (.floatBit .f32Neg :: acc)
      | 0x98 => go f (.floatBit .f32Copysign :: acc)
      | 0x99 => go f (.floatBit .f64Abs :: acc)
      | 0x9A => go f (.floatBit .f64Neg :: acc)
      | 0xA6 => go f (.floatBit .f64Copysign :: acc)
      | 0xA7 => go f (.i32WrapI64 :: acc)
      | 0xAC => go f (.i64ExtendI32S :: acc)
      | 0xAD => go f (.i64ExtendI32U :: acc)
      | 0xBC => go f (.i32ReinterpretF32 :: acc)
      | 0xBD => go f (.i64ReinterpretF64 :: acc)
      | 0xBE => go f (.f32ReinterpretI32 :: acc)
      | 0xBF => go f (.f64ReinterpretI64 :: acc)
      | 0xC0 => go f (.i32Un .extend8S :: acc)
      | 0xC1 => go f (.i32Un .extend16S :: acc)
      | 0xC2 => go f (.i64Un .extend8S :: acc)
      | 0xC3 => go f (.i64Un .extend16S :: acc)
      | 0xC4 => go f (.i64Un .extend32S :: acc)
      | 0xD0 | 0xD1 | 0xD2 | 0xD3 | 0xD4 | 0xD5 | 0xD6 =>
        failUnsupported "reference-types opcode"
      | 0xFB => failUnsupported "GC prefix opcode (0xFB)"
      | 0xFC => failUnsupported "bulk-memory / saturating-trunc prefix opcode (0xFC)"
      | 0xFD => failUnsupported "SIMD prefix opcode (0xFD)"
      | 0xFE => failUnsupported "threads/atomics prefix opcode (0xFE)"
      | _ =>
        match decodeFloatOp op with
        | some instr => go f (instr :: acc)
        | none => failMalformed s!"illegal opcode: 0x{String.ofList (Nat.toDigits 16 op.toNat)}"

def readImport : DecodeM Import := do
  let modName ← readName
  let name ← readName
  let kind ← readByte
  let desc ←
    match kind.toNat with
    | 0x00 => do let idx ← readU32; pure (.func idx)
    | 0x01 => do let lim ← readTableType; pure (.table lim)
    | 0x02 => do let lim ← readLimits; pure (.mem lim)
    | 0x03 => do let gt ← readGlobalType; pure (.global gt)
    | 0x04 => failUnsupported "exception tag import"
    | _ => failMalformed s!"invalid import kind: {kind.toNat}"
  pure { modName, name, desc }

def readExport : DecodeM Export := do
  let name ← readName
  let kind ← readByte
  let idx ← readU32
  let desc ←
    match kind.toNat with
    | 0x00 => pure (.func idx)
    | 0x01 => pure (.table idx)
    | 0x02 => pure (.mem idx)
    | 0x03 => pure (.global idx)
    | 0x04 => failUnsupported "exception tag export"
    | _ => failMalformed s!"invalid export kind: {kind.toNat}"
  pure { name, desc }

def readGlobalDef (fuel : Nat) : DecodeM GlobalDef := do
  let gt ← readGlobalType
  let (init, _) ← readExpr fuel false
  pure { gt, init }

def readElemSeg (fuel : Nat) : DecodeM ElemSeg := do
  let flag ← readU32
  if flag == 0 then
    let (offset, _) ← readExpr fuel false
    let funcIdxs ← readVec readU32
    pure { tableIdx := 0, offset, funcIdxs }
  else if flag <= 7 then
    failUnsupported s!"post-MVP element segment mode {flag} (bulk-memory/reference-types)"
  else
    failMalformed s!"invalid element segment flag: {flag}"

def readDataSeg (fuel : Nat) : DecodeM DataSeg := do
  let flag ← readU32
  if flag == 0 then
    let (offset, _) ← readExpr fuel false
    let len ← readU32
    let bytes ← readBytes len
    pure { memIdx := 0, offset, bytes }
  else if flag <= 2 then
    failUnsupported s!"post-MVP data segment mode {flag} (bulk-memory/multi-memory)"
  else
    failMalformed s!"invalid data segment flag: {flag}"

def readCodeBody : DecodeM (List ValType × List Instr) := do
  let bodySize ← readU32
  let startPos ← getPos
  let rem ← remaining
  if bodySize > rem then
    failMalformed "unexpected end of function body"
  else
    fun c =>
      let bodyCursor : Cursor := { bytes := c.bytes, pos := startPos, limit := startPos + bodySize }
      let runBody : DecodeM (List ValType × List Instr) := do
        let localDecls ← readVec (do
          let cnt ← readU32
          let vt ← readValType
          pure (cnt, vt))
        let totalLocals := localDecls.foldl (fun acc (cnt, _) => acc + cnt) 0
        if totalLocals > 0xFFFFFFFF then
          failMalformed "too many locals"
        else
          let locals := localDecls.foldl (fun acc (cnt, vt) => acc ++ List.replicate cnt vt) []
          let (body, _) ← readExpr (bodySize + 1) false
          let left ← remaining
          if left != 0 then
            failMalformed "section size mismatch: trailing bytes in function body"
          else
            pure (locals, body)
      match runBody bodyCursor with
      | .error e => .error e
      | .ok (res, _) => .ok (res, { c with pos := startPos + bodySize })

/-- Run a section parser over an exact sub-slice of length `secSize`, verifying all bytes are consumed. -/
def withSectionSlice {α : Type} (secSize : Nat) (p : DecodeM α) : DecodeM α :=
  fun c =>
    if c.pos + secSize > c.limit then
      .error (.malformed "unexpected end of section")
    else
      let sub : Cursor := { bytes := c.bytes, pos := c.pos, limit := c.pos + secSize }
      match p sub with
      | .error e => .error e
      | .ok (a, sub') =>
        if sub'.pos != sub.limit then
          .error (.malformed "section size mismatch")
        else
          .ok (a, { c with pos := c.pos + secSize })

/-- Decode a binary WebAssembly module from raw bytes. -/
def decodeModule (bytes : ByteArray) : Except DecodeError Module :=
  let initCursor : Cursor := { bytes, pos := 0, limit := bytes.size }
  match run initCursor with
  | .error e => .error e
  | .ok (m, _) => .ok m
where
  run : DecodeM Module := do
    let header ← readBytes 8
    if header.get! 0 != 0x00 || header.get! 1 != 0x61 || header.get! 2 != 0x73 || header.get! 3 != 0x6D then
      failMalformed "magic header not detected"
    else if header.get! 4 != 0x01 || header.get! 5 != 0x00 || header.get! 6 != 0x00 || header.get! 7 != 0x00 then
      failMalformed "unknown binary version"
    else
      readSections (bytes.size + 1) 0 {} [] none

  readSections (fuel : Nat) (lastSec : Nat) (m : Module)
      (funcTypes : List Nat) (codeBodies : Option (List (List ValType × List Instr))) : DecodeM Module := do
    match fuel with
    | 0 => failMalformed "too many sections"
    | f + 1 =>
      let p ← peekByte
      match p with
      | none =>
        -- End of module: verify function section and code section counts match
        let bodies := codeBodies.getD []
        if funcTypes.length != bodies.length then
          failMalformed "function and code section have inconsistent lengths"
        else
          let funcs := (funcTypes.zip bodies).map fun (ti, (locs, body)) =>
            { typeIdx := ti, locals := locs, body := body : FuncDef }
          pure { m with funcs }
      | some secByte =>
        let _ ← readByte
        let secId := secByte.toNat
        let secSize ← readU32
        if secId == 0 then
          -- Custom section: allowed anywhere, must have valid UTF-8 name
          let _ ← withSectionSlice secSize (do
            let _ ← readName
            let left ← remaining
            let _ ← readBytes left
            pure ())
          readSections f lastSec m funcTypes codeBodies
        else if secId == 12 then
          failUnsupported "data count section (bulk-memory proposal)"
        else if secId == 13 then
          failUnsupported "tag section (exception-handling proposal)"
        else if secId > 11 then
          failMalformed s!"malformed section id: {secId}"
        else if secId <= lastSec then
          failMalformed "unexpected content after last section"
        else
          match secId with
          | 1 => do
            let types ← withSectionSlice secSize (readVec readFuncType)
            readSections f secId { m with types } funcTypes codeBodies
          | 2 => do
            let imports ← withSectionSlice secSize (readVec readImport)
            readSections f secId { m with imports } funcTypes codeBodies
          | 3 => do
            let fts ← withSectionSlice secSize (readVec readU32)
            readSections f secId m fts codeBodies
          | 4 => do
            let tables ← withSectionSlice secSize (readVec readTableType)
            readSections f secId { m with tables } funcTypes codeBodies
          | 5 => do
            let mems ← withSectionSlice secSize (readVec readLimits)
            readSections f secId { m with mems } funcTypes codeBodies
          | 6 => do
            let globals ← withSectionSlice secSize (readVec (readGlobalDef (secSize + 1)))
            readSections f secId { m with globals } funcTypes codeBodies
          | 7 => do
            let exports ← withSectionSlice secSize (readVec readExport)
            readSections f secId { m with exports } funcTypes codeBodies
          | 8 => do
            let startIdx ← withSectionSlice secSize readU32
            readSections f secId { m with start := some startIdx } funcTypes codeBodies
          | 9 => do
            let elems ← withSectionSlice secSize (readVec (readElemSeg (secSize + 1)))
            readSections f secId { m with elems } funcTypes codeBodies
          | 10 => do
            let bodies ← withSectionSlice secSize (readVec readCodeBody)
            readSections f secId m funcTypes (some bodies)
          | 11 => do
            let datas ← withSectionSlice secSize (readVec (readDataSeg (secSize + 1)))
            readSections f secId { m with datas } funcTypes codeBodies
          | _ => failMalformed s!"malformed section id: {secId}"

end Wasm
