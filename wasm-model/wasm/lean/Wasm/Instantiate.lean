-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import Wasm.Step

public section

namespace Wasm

/-! WebAssembly module instantiation.

Checks import matching against an `ImportEnv`, allocates module instances in
the store, evaluates constant initializers, applies active element and data
segments sequentially (persisting earlier writes when a later segment or the
`start` function traps), and runs the `start` function if present. -/

/-- Instantiation errors distinguishing linking errors from runtime traps. -/
inductive InstError where
  | link (msg : String)
  | trap (store : Store) (msg : String)
  | unsupported (msg : String)
  | outOfFuel (store : Store)
  | internal (msg : String)

/-- Import environment resolving `(moduleName, fieldName)` to an `ExternVal`. -/
abbrev ImportEnv := String → String → Option ExternVal

def emptyImportEnv : ImportEnv := fun _ _ => none

/-- Check limits subtyping: provided limits `actual` match required `required`. -/
def limitsMatch (actual required : Limits) : Bool :=
  actual.min >= required.min &&
  match required.max with
  | none => true
  | some reqMax =>
    match actual.max with
    | none => false
    | some actMax => actMax <= reqMax

/-- Evaluate a validated constant expression against the store and module global addresses. -/
def evalConstExpr (store : Store) (globalAddrs : Array Nat) (expr : List Instr) : Option Val :=
  match expr with
  | [.i32Const v] => some (.i32 v)
  | [.i64Const v] => some (.i64 v)
  | [.f32Const v] => some (.f32 v)
  | [.f64Const v] => some (.f64 v)
  | [.globalGet idx] =>
    match globalAddrs[idx]? with
    | some addr =>
      match store.globals[addr]? with
      | some g => some g.val
      | none => none
    | none => none
  | _ => none

/-- Instantiate a validated module in `store` with imports from `env`. -/
def instantiate (store : Store) (m : Module) (env : ImportEnv)
    (startFuel : Nat := 1000000) : Except InstError (Store × ModuleInst) := do
  let types := m.types.toArray
  let mut funcAddrs : Array Nat := #[]
  let mut tableAddrs : Array Nat := #[]
  let mut memAddrs : Array Nat := #[]
  let mut globalAddrs : Array Nat := #[]

  -- 1. Resolve and type-check imports
  for imp in m.imports do
    match env imp.modName imp.name with
    | none => throw (.link s!"unknown import {imp.modName}.{imp.name}")
    | some ext =>
      match imp.desc, ext with
      | .func ti, .func addr =>
        match types[ti]?, store.funcs[addr]? with
        | some reqFt, some fi =>
          if fi.funcType == reqFt then funcAddrs := funcAddrs.push addr
          else throw (.link "incompatible import type (function)")
        | _, _ => throw (.link "incompatible import type (function)")
      | .table reqLim, .table addr =>
        match store.tables[addr]? with
        | some tbl =>
          let actualLim : Limits := { min := tbl.elem.size, max := tbl.limits.max }
          if limitsMatch actualLim reqLim then tableAddrs := tableAddrs.push addr
          else throw (.link "incompatible import type (table)")
        | none => throw (.link "incompatible import type (table)")
      | .mem reqLim, .mem addr =>
        match store.mems[addr]? with
        | some mem =>
          let actualLim : Limits := { min := mem.pageCount, max := mem.maxPages }
          if limitsMatch actualLim reqLim then memAddrs := memAddrs.push addr
          else throw (.link "incompatible import type (memory)")
        | none => throw (.link "incompatible import type (memory)")
      | .global reqGt, .global addr =>
        match store.globals[addr]? with
        | some g =>
          if g.gt == reqGt then globalAddrs := globalAddrs.push addr
          else throw (.link "incompatible import type (global)")
        | none => throw (.link "incompatible import type (global)")
      | _, _ => throw (.link "incompatible import kind")

  -- 2. Compute addresses for defined functions, tables, memories, globals
  let baseFuncAddr := store.funcs.size
  for i in List.range m.funcs.length do
    funcAddrs := funcAddrs.push (baseFuncAddr + i)

  let mut st := store

  for lim in m.tables do
    tableAddrs := tableAddrs.push st.tables.size
    st := { st with tables := st.tables.push (TableInst.empty lim) }

  for lim in m.mems do
    memAddrs := memAddrs.push st.mems.size
    st := { st with mems := st.mems.push (MemInst.empty lim) }

  -- Evaluate global initializers using only imported globals
  let impGlobalAddrs := globalAddrs
  for g in m.globals do
    match evalConstExpr st impGlobalAddrs g.init with
    | none => throw (.internal "invalid global initializer")
    | some v =>
      globalAddrs := globalAddrs.push st.globals.size
      st := { st with globals := st.globals.push { gt := g.gt, val := v } }

  -- Build exports list
  let mut exports : List ExportInst := []
  for exp in m.exports do
    let ev? : Option ExternVal :=
      match exp.desc with
      | .func idx => funcAddrs[idx]?.map .func
      | .table idx => tableAddrs[idx]?.map .table
      | .mem idx => memAddrs[idx]?.map .mem
      | .global idx => globalAddrs[idx]?.map .global
    match ev? with
    | none => throw (.internal "invalid export index")
    | some ev => exports := exports ++ [{ name := exp.name, val := ev }]

  let modInst : ModuleInst := {
    types
    funcAddrs
    tableAddrs
    memAddrs
    globalAddrs
    exports
  }

  -- Allocate defined functions with a reference to `modInst`
  for f in m.funcs do
    match types[f.typeIdx]? with
    | none => throw (.internal "invalid function type index")
    | some ft =>
      st := { st with funcs := st.funcs.push (.wasm ft modInst f.locals f.body) }

  -- 3. Apply active element segments sequentially, writing each immediately
  for seg in m.elems do
    match evalConstExpr st globalAddrs seg.offset with
    | some (.i32 off) =>
      match tableAddrs[seg.tableIdx]? with
      | none => throw (.internal "unknown table in element segment")
      | some tblAddr =>
        match st.tables[tblAddr]? with
        | none => throw (.internal "unknown table address")
        | some tbl =>
          if off.toNat + seg.funcIdxs.length > tbl.elem.size then
            throw (.trap st "out of bounds table access")
          let resolved ← seg.funcIdxs.mapM fun fi =>
            match funcAddrs[fi]? with
            | some fa => pure fa
            | none => throw (.internal "unknown function in element segment")
          let mut elemArr := tbl.elem
          let mut i := 0
          for fa in resolved do
            elemArr := elemArr.set! (off.toNat + i) (some fa)
            i := i + 1
          st := { st with tables := st.tables.set! tblAddr { tbl with elem := elemArr } }
    | _ => throw (.internal "invalid element offset")

  -- 4. Apply active data segments sequentially, writing each immediately
  for seg in m.datas do
    match evalConstExpr st globalAddrs seg.offset with
    | some (.i32 off) =>
      match memAddrs[seg.memIdx]? with
      | none => throw (.internal "unknown memory in data segment")
      | some memAddr =>
        match st.mems[memAddr]? with
        | none => throw (.internal "unknown memory address")
        | some mem =>
          match mem.writeBytes off.toNat seg.bytes with
          | none => throw (.trap st "out of bounds memory access")
          | some mem' => st := { st with mems := st.mems.set! memAddr mem' }
    | _ => throw (.internal "invalid data offset")

  -- 5. Execute start function if present
  match m.start with
  | none => pure (st, modInst)
  | some sIdx =>
    match funcAddrs[sIdx]? with
    | none => throw (.internal "unknown start function")
    | some addr =>
      match invokeFuncAddr st addr [] startFuel with
      | .ok st' _ => pure (st', modInst)
      | .trap st' msg => throw (.trap st' msg)
      | .unsupported _ msg => throw (.unsupported msg)
      | .outOfFuel st' => throw (.outOfFuel st')

end Wasm
