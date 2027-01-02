-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0
module

public section

namespace Wasm

/-! Core WebAssembly 32-bit abstract syntax.

Covers the core wasm32 single-threaded subset (numeric `i32`/`i64` arithmetic
and conversions, bit-exact `f32`/`f64` storage and bitwise ops, structured
control flow, locals, globals, linear memory, tables, calls, imports, exports,
element/data segments, and start functions), plus multi-value block types and
integer sign-extension operators. -/

/-- Value types in core WebAssembly 1.0. -/
inductive ValType where
  | i32
  | i64
  | f32
  | f64
  deriving DecidableEq, Repr, Inhabited

/-- Function signature: parameter types and result types. -/
structure FuncType where
  params : List ValType
  results : List ValType
  deriving DecidableEq, Repr, Inhabited

/-- Limits for linear memories and tables. -/
structure Limits where
  min : Nat
  max : Option Nat := none
  deriving DecidableEq, Repr, Inhabited

/-- Global variable type (value type and mutability). -/
structure GlobalType where
  valType : ValType
  mutable : Bool
  deriving DecidableEq, Repr, Inhabited

/-- Structured block type: empty, single value type, or type section index. -/
inductive BlockType where
  | empty
  | val (t : ValType)
  | typeIdx (idx : Nat)
  deriving DecidableEq, Repr, Inhabited

/-- Memory load/store immediate: log2 alignment and byte offset. -/
structure MemArg where
  align : Nat
  offset : Nat
  deriving DecidableEq, Repr, Inhabited

/-- Unary `i32` operators. -/
inductive I32UnOp where
  | clz
  | ctz
  | popcnt
  | extend8S
  | extend16S
  deriving DecidableEq, Repr

/-- Binary `i32` operators. -/
inductive I32BinOp where
  | add
  | sub
  | mul
  | divS
  | divU
  | remS
  | remU
  | and
  | or
  | xor
  | shl
  | shrS
  | shrU
  | rotl
  | rotr
  deriving DecidableEq, Repr

/-- Relational `i32` operators. -/
inductive I32RelOp where
  | eq
  | ne
  | ltS
  | ltU
  | gtS
  | gtU
  | leS
  | leU
  | geS
  | geU
  deriving DecidableEq, Repr

/-- Unary `i64` operators. -/
inductive I64UnOp where
  | clz
  | ctz
  | popcnt
  | extend8S
  | extend16S
  | extend32S
  deriving DecidableEq, Repr

/-- Binary `i64` operators. -/
inductive I64BinOp where
  | add
  | sub
  | mul
  | divS
  | divU
  | remS
  | remU
  | and
  | or
  | xor
  | shl
  | shrS
  | shrU
  | rotl
  | rotr
  deriving DecidableEq, Repr

/-- Relational `i64` operators. -/
inductive I64RelOp where
  | eq
  | ne
  | ltS
  | ltU
  | gtS
  | gtU
  | leS
  | leU
  | geS
  | geU
  deriving DecidableEq, Repr

/-- Bit-exact floating-point unary/binary operations (no rounding). -/
inductive FloatBitOp where
  | f32Abs
  | f32Neg
  | f32Copysign
  | f64Abs
  | f64Neg
  | f64Copysign
  deriving DecidableEq, Repr

/-- Core WebAssembly instructions. -/
inductive Instr where
  -- Control
  | unreachable
  | nop
  | block (bt : BlockType) (body : List Instr)
  | loop (bt : BlockType) (body : List Instr)
  | if_ (bt : BlockType) (thenBody : List Instr) (elseBody : List Instr)
  | br (labelIdx : Nat)
  | brIf (labelIdx : Nat)
  | brTable (labels : List Nat) (default : Nat)
  | return_
  | call (funcIdx : Nat)
  | callIndirect (typeIdx : Nat) (tableIdx : Nat)
  -- Parametric
  | drop
  | select
  -- Variable
  | localGet (idx : Nat)
  | localSet (idx : Nat)
  | localTee (idx : Nat)
  | globalGet (idx : Nat)
  | globalSet (idx : Nat)
  -- Memory
  | i32Load (arg : MemArg)
  | i64Load (arg : MemArg)
  | f32Load (arg : MemArg)
  | f64Load (arg : MemArg)
  | i32Load8S (arg : MemArg)
  | i32Load8U (arg : MemArg)
  | i32Load16S (arg : MemArg)
  | i32Load16U (arg : MemArg)
  | i64Load8S (arg : MemArg)
  | i64Load8U (arg : MemArg)
  | i64Load16S (arg : MemArg)
  | i64Load16U (arg : MemArg)
  | i64Load32S (arg : MemArg)
  | i64Load32U (arg : MemArg)
  | i32Store (arg : MemArg)
  | i64Store (arg : MemArg)
  | f32Store (arg : MemArg)
  | f64Store (arg : MemArg)
  | i32Store8 (arg : MemArg)
  | i32Store16 (arg : MemArg)
  | i64Store8 (arg : MemArg)
  | i64Store16 (arg : MemArg)
  | i64Store32 (arg : MemArg)
  | memorySize (memIdx : Nat)
  | memoryGrow (memIdx : Nat)
  -- Constants
  | i32Const (v : BitVec 32)
  | i64Const (v : BitVec 64)
  | f32Const (bits : BitVec 32)
  | f64Const (bits : BitVec 64)
  -- Integer numeric
  | i32Eqz
  | i32Rel (op : I32RelOp)
  | i64Eqz
  | i64Rel (op : I64RelOp)
  | i32Un (op : I32UnOp)
  | i32Bin (op : I32BinOp)
  | i64Un (op : I64UnOp)
  | i64Bin (op : I64BinOp)
  -- Integer conversions & bit reinterpretation
  | i32WrapI64
  | i64ExtendI32S
  | i64ExtendI32U
  | i32ReinterpretF32
  | i64ReinterpretF64
  | f32ReinterpretI32
  | f64ReinterpretI64
  -- Bit-exact float ops (abs, neg, copysign)
  | floatBit (op : FloatBitOp)
  -- Core MVP float arithmetic/comparison/conversion opcodes:
  -- decoded and validated with exact spec types, unmodeled at runtime.
  | unsupportedFloat (opcode : UInt8) (params : List ValType) (results : List ValType)
  deriving BEq, Repr

/-- Import descriptor. -/
inductive ImportDesc where
  | func (typeIdx : Nat)
  | table (limits : Limits)
  | mem (limits : Limits)
  | global (gt : GlobalType)
  deriving DecidableEq, Repr

/-- Module import entry. -/
structure Import where
  modName : String
  name : String
  desc : ImportDesc
  deriving DecidableEq, Repr

/-- Export descriptor. -/
inductive ExportDesc where
  | func (idx : Nat)
  | table (idx : Nat)
  | mem (idx : Nat)
  | global (idx : Nat)
  deriving DecidableEq, Repr

/-- Module export entry. -/
structure Export where
  name : String
  desc : ExportDesc
  deriving DecidableEq, Repr

/-- Global variable definition. -/
structure GlobalDef where
  gt : GlobalType
  init : List Instr
  deriving BEq, Repr

/-- Defined function (type index, declared local types, body instructions). -/
structure FuncDef where
  typeIdx : Nat
  locals : List ValType
  body : List Instr
  deriving BEq, Repr

/-- Active element segment (MVP form: table 0, offset expr, function indices). -/
structure ElemSeg where
  tableIdx : Nat
  offset : List Instr
  funcIdxs : List Nat
  deriving BEq, Repr

/-- Active data segment (MVP form: memory 0, offset expr, bytes). -/
structure DataSeg where
  memIdx : Nat
  offset : List Instr
  bytes : ByteArray
  deriving Inhabited

/-- Decoded WebAssembly module. -/
structure Module where
  types : List FuncType := []
  imports : List Import := []
  funcs : List FuncDef := []
  tables : List Limits := []
  mems : List Limits := []
  globals : List GlobalDef := []
  exports : List Export := []
  start : Option Nat := none
  elems : List ElemSeg := []
  datas : List DataSeg := []
  deriving Inhabited

end Wasm
