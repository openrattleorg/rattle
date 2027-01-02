-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import Wasm.Syntax

public section

namespace Wasm

/-! Runtime state for the core wasm32 model: values, lazy linear memory,
tables, globals, function instances, module instances, store, and small-step
execution configurations (frames and labels). -/

/-- Runtime values in core WebAssembly 1.0. -/
inductive Val where
  | i32 (v : BitVec 32)
  | i64 (v : BitVec 64)
  | f32 (bits : BitVec 32)
  | f64 (bits : BitVec 64)
  deriving DecidableEq, Repr

def Val.valType : Val → ValType
  | .i32 _ => .i32
  | .i64 _ => .i64
  | .f32 _ => .f32
  | .f64 _ => .f64

def Val.defaultOf : ValType → Val
  | .i32 => .i32 0
  | .i64 => .i64 0
  | .f32 => .f32 0
  | .f64 => .f64 0

/-- WebAssembly linear memory page size (64 KiB). -/
def pageSize : Nat := 65536

/-- Maximum pages in wasm32 (4 GiB = 65536 pages). -/
def maxMemPages : Nat := 65536

/-- Linear memory instance.

The logical size is `pageCount * 65536`. Bytes at offsets `>= data.size` and
`< pageCount * 65536` read as `0`, and writes extend `data` lazily only up to
the written range. This keeps small kernel proofs fast while preserving exact
64 KiB page semantics and bounds checks. -/
structure MemInst where
  minPages : Nat
  maxPages : Option Nat
  pageCount : Nat
  data : ByteArray
  deriving Inhabited

def MemInst.empty (lim : Limits) : MemInst :=
  { minPages := lim.min, maxPages := lim.max, pageCount := lim.min, data := ByteArray.empty }

def MemInst.byteSize (m : MemInst) : Nat :=
  m.pageCount * pageSize

def MemInst.getByte (m : MemInst) (addr : Nat) : UInt8 :=
  if h : addr < m.data.size then m.data.get addr h else 0

/-- Read `width` little-endian bytes starting at `addr` (with exact `Nat` bounds check). -/
def MemInst.readLE (m : MemInst) (addr width : Nat) : Option Nat :=
  if addr + width > m.byteSize then
    none
  else
    some (go width 0 0)
where
  go : Nat → Nat → Nat → Nat
    | 0, _, acc => acc
    | rem + 1, i, acc =>
      let b := (m.getByte (addr + i)).toNat
      go rem (i + 1) (acc ||| (b <<< (i * 8)))

/-- Extend `ba` with zeros up to `targetSize` if needed. -/
def ensureByteSize (ba : ByteArray) (targetSize : Nat) : ByteArray :=
  if ba.size >= targetSize then ba
  else
    let extra := targetSize - ba.size
    go extra ba
where
  go : Nat → ByteArray → ByteArray
    | 0, acc => acc
    | n + 1, acc => go n (acc.push 0)

/-- Write `width` little-endian bytes of `val` starting at `addr`. -/
def MemInst.writeLE (m : MemInst) (addr width val : Nat) : Option MemInst :=
  if addr + width > m.byteSize then
    none
  else
    let ba := ensureByteSize m.data (addr + width)
    let ba' := go width 0 ba
    some { m with data := ba' }
where
  go : Nat → Nat → ByteArray → ByteArray
    | 0, _, acc => acc
    | rem + 1, i, acc =>
      let byte : UInt8 := UInt8.ofNat ((val >>> (i * 8)) &&& 0xFF)
      go rem (i + 1) (acc.set! (addr + i) byte)

/-- Copy a raw `ByteArray` into memory at `addr` (used by data segment initialization). -/
def MemInst.writeBytes (m : MemInst) (addr : Nat) (src : ByteArray) : Option MemInst :=
  if addr + src.size > m.byteSize then
    none
  else if src.size == 0 then
    some m
  else
    let ba := ensureByteSize m.data (addr + src.size)
    let ba' := go src.size 0 ba
    some { m with data := ba' }
where
  go : Nat → Nat → ByteArray → ByteArray
    | 0, _, acc => acc
    | rem + 1, i, acc =>
      let b := if h : i < src.size then src.get i h else 0
      go rem (i + 1) (acc.set! (addr + i) b)

/-- Grow linear memory by `delta` pages. Returns `(oldPages, updatedMem)` or `none` on failure. -/
def MemInst.grow (m : MemInst) (delta : Nat) : Option (Nat × MemInst) :=
  let newPages := m.pageCount + delta
  let limit := match m.maxPages with
    | some mx => Nat.min mx maxMemPages
    | none => maxMemPages
  if newPages > limit then
    none
  else
    some (m.pageCount, { m with pageCount := newPages })

/-- Function table instance (`funcref` entries). -/
structure TableInst where
  limits : Limits
  elem : Array (Option Nat)
  deriving Inhabited

def TableInst.empty (lim : Limits) : TableInst :=
  { limits := lim, elem := Array.replicate lim.min none }

/-- Global variable instance. -/
structure GlobalInst where
  gt : GlobalType
  val : Val
  deriving Repr

/-- External value (store address tagged by kind). -/
inductive ExternVal where
  | func (addr : Nat)
  | table (addr : Nat)
  | mem (addr : Nat)
  | global (addr : Nat)
  deriving DecidableEq, Repr

/-- Export instance. -/
structure ExportInst where
  name : String
  val : ExternVal
  deriving DecidableEq, Repr

/-- Module instance: maps module-local indices to store addresses. -/
structure ModuleInst where
  types : Array FuncType := #[]
  funcAddrs : Array Nat := #[]
  tableAddrs : Array Nat := #[]
  memAddrs : Array Nat := #[]
  globalAddrs : Array Nat := #[]
  exports : List ExportInst := []
  deriving Inhabited

def ModuleInst.findExport (mi : ModuleInst) (name : String) : Option ExternVal :=
  match mi.exports.find? (fun e => e.name == name) with
  | some e => some e.val
  | none => none

/-- Function instance in the store. -/
inductive FuncInst where
  | wasm (ft : FuncType) (modInst : ModuleInst) (locals : List ValType) (body : List Instr)
  | host (ft : FuncType) (name : String)

def FuncInst.funcType : FuncInst → FuncType
  | .wasm ft _ _ _ => ft
  | .host ft _ => ft

/-- Global WebAssembly store. -/
structure Store where
  funcs : Array FuncInst := #[]
  tables : Array TableInst := #[]
  mems : Array MemInst := #[]
  globals : Array GlobalInst := #[]
  deriving Inhabited

/-- Structured control label inside a call frame. -/
structure Label where
  /-- Number of values carried when branching to this label (`results` for block/if, `params` for loop). -/
  branchArity : Nat
  /-- Number of values produced when falling through the end of this label. -/
  endArity : Nat
  /-- Loop body to restart if `isLoop = true`; unused for blocks/ifs. -/
  loopBody : List Instr
  isLoop : Bool
  /-- Operand stack saved outside this block. -/
  outerStack : List Val
  /-- Remaining instructions after this block finishes. -/
  afterInstrs : List Instr

/-- Active call frame (activation). -/
structure Activation where
  modInst : ModuleInst
  locals : Array Val
  returnArity : Nat
  /-- Current instruction list being executed in the innermost label. -/
  instrs : List Instr
  /-- Current operand stack (top of stack is head of list). -/
  vals : List Val
  /-- Enclosing structured control labels (innermost is head of list). -/
  labels : List Label

/-- Small-step execution configuration. -/
structure Config where
  store : Store
  /-- Call stack (active frame is head of list). -/
  frames : List Activation
  /-- Maximum call depth before trapping with call stack exhaustion. -/
  maxCallDepth : Nat := 1024

/-- Result of one small step. -/
inductive StepResult where
  | stepped (cfg : Config)
  | halted (store : Store) (results : List Val)
  | trapped (store : Store) (msg : String)
  | unsupported (store : Store) (msg : String)

/-- Result of fuel-bounded execution. -/
inductive RunResult where
  | ok (store : Store) (results : List Val)
  | trap (store : Store) (msg : String)
  | unsupported (store : Store) (msg : String)
  | outOfFuel (store : Store)

end Wasm
