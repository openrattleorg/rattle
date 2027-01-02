-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import Wasm.Syntax

public section

namespace Wasm

/-! WebAssembly 1.0 module and instruction validation.

Implements the official WebAssembly validation algorithm (including the
polymorphic value stack after `unreachable`, `br`, `br_table`, and `return`),
limits checks, constant-expression checks, alignment bounds, and single-memory
/ single-table core wasm32 rules. -/

/-- Validation error. -/
inductive ValidateError where
  | invalid (msg : String)
  | unsupported (msg : String)
  deriving DecidableEq, Repr

/-- Value type on the validation stack (`unknown` represents a polymorphic bottom type). -/
inductive VType where
  | known (t : ValType)
  | unknown
  deriving DecidableEq, Repr

/-- Control frame maintained during instruction validation. -/
structure CtrlFrame where
  startTypes : List ValType
  endTypes : List ValType
  labelTypes : List ValType
  height : Nat
  unreachable : Bool
  deriving Repr

/-- Validation context derived from a module. -/
structure ValCtx where
  types : Array FuncType
  funcs : Array FuncType
  tables : Array Limits
  mems : Array Limits
  globals : Array GlobalType
  importGlobalCount : Nat
  locals : Array ValType
  returnTypes : List ValType

/-- Mutable validation state (value stack + control stack). -/
structure ValState where
  vals : List VType
  ctrls : List CtrlFrame

def validateLimits (maxBound : Nat) (lim : Limits) : Except ValidateError Unit := do
  if lim.min > maxBound then
    throw (.invalid "limits minimum exceeds bound")
  match lim.max with
  | none => pure ()
  | some mx =>
    if mx > maxBound then
      throw (.invalid "limits maximum exceeds bound")
    if lim.min > mx then
      throw (.invalid "size minimum must not be greater than maximum")

def resolveBlockType (ctx : ValCtx) (bt : BlockType) : Except ValidateError FuncType :=
  match bt with
  | .empty => pure { params := [], results := [] }
  | .val t => pure { params := [], results := [t] }
  | .typeIdx idx =>
    match ctx.types[idx]? with
    | some ft => pure ft
    | none => throw (.invalid s!"unknown type {idx}")

def pushVal (st : ValState) (t : VType) : ValState :=
  { st with vals := t :: st.vals }

def pushVals (st : ValState) (ts : List VType) : ValState :=
  ts.foldl pushVal st

def pushKnown (st : ValState) (ts : List ValType) : ValState :=
  ts.foldl (fun s t => pushVal s (.known t)) st

def popVal (st : ValState) : Except ValidateError (VType × ValState) :=
  match st.ctrls with
  | [] => throw (.invalid "empty control stack")
  | ctrl :: _ =>
    if st.vals.length == ctrl.height then
      if ctrl.unreachable then
        pure (.unknown, st)
      else
        throw (.invalid "type mismatch: stack underflow")
    else
      match st.vals with
      | [] => throw (.invalid "type mismatch: stack underflow")
      | v :: rest => pure (v, { st with vals := rest })

def popExpect (st : ValState) (expected : VType) : Except ValidateError (VType × ValState) := do
  let (actual, st') ← popVal st
  match actual, expected with
  | .unknown, e => pure (e, st')
  | a, .unknown => pure (a, st')
  | .known t1, .known t2 =>
    if t1 == t2 then pure (.known t1, st')
    else throw (.invalid "type mismatch")

def popVals (st : ValState) (ts : List ValType) : Except ValidateError ValState :=
  ts.reverse.foldlM (fun s t => do let (_, s') ← popExpect s (.known t); pure s') st

def setUnreachable (st : ValState) : Except ValidateError ValState :=
  match st.ctrls with
  | [] => throw (.invalid "empty control stack")
  | ctrl :: rest =>
    let dropCount := st.vals.length - ctrl.height
    pure {
      vals := st.vals.drop dropCount
      ctrls := { ctrl with unreachable := true } :: rest
    }

def pushCtrl (st : ValState) (startTypes endTypes labelTypes : List ValType) : ValState :=
  let frame : CtrlFrame := {
    startTypes
    endTypes
    labelTypes
    height := st.vals.length
    unreachable := false
  }
  pushKnown { st with ctrls := frame :: st.ctrls } startTypes

def popCtrl (st : ValState) : Except ValidateError (List ValType × ValState) :=
  match st.ctrls with
  | [] => throw (.invalid "empty control stack")
  | ctrl :: rest => do
    let st' ← popVals st ctrl.endTypes
    if st'.vals.length != ctrl.height then
      throw (.invalid "type mismatch: extra values on stack")
    pure (ctrl.endTypes, { st' with ctrls := rest })

def checkMemOp (ctx : ValCtx) (arg : MemArg) (maxAlign : Nat) : Except ValidateError Unit := do
  if ctx.mems.size == 0 then
    throw (.invalid "unknown memory 0")
  if arg.align > maxAlign then
    throw (.invalid "alignment must not be larger than natural")

def checkUnOp (st : ValState) (t : ValType) : Except ValidateError ValState := do
  let st ← popVals st [t]
  pure (pushKnown st [t])

def checkBinOp (st : ValState) (t : ValType) : Except ValidateError ValState := do
  let st ← popVals st [t, t]
  pure (pushKnown st [t])

def checkRelOp (st : ValState) (t : ValType) : Except ValidateError ValState := do
  let st ← popVals st [t, t]
  pure (pushKnown st [.i32])

def checkFuncSig (st : ValState) (params results : List ValType) : Except ValidateError ValState := do
  let st ← popVals st params
  pure (pushKnown st results)

mutual
  def validateInstr (ctx : ValCtx) (st : ValState) (instr : Instr) : Except ValidateError ValState :=
    match instr with
    | .unreachable => setUnreachable st
    | .nop => pure st
    | .block bt body => do
      let ft ← resolveBlockType ctx bt
      let st ← popVals st ft.params
      let st := pushCtrl st ft.params ft.results ft.results
      let st ← validateInstrs ctx st body
      let (res, st) ← popCtrl st
      pure (pushKnown st res)
    | .loop bt body => do
      let ft ← resolveBlockType ctx bt
      let st ← popVals st ft.params
      let st := pushCtrl st ft.params ft.results ft.params
      let st ← validateInstrs ctx st body
      let (res, st) ← popCtrl st
      pure (pushKnown st res)
    | .if_ bt thenBody elseBody => do
      let ft ← resolveBlockType ctx bt
      let st ← popVals st (ft.params ++ [.i32])
      -- Validate then branch
      let stThen := pushCtrl st ft.params ft.results ft.results
      let stThen ← validateInstrs ctx stThen thenBody
      let (_, _) ← popCtrl stThen
      -- Validate else branch (if empty, checks startTypes == endTypes via popCtrl!)
      let stElse := pushCtrl st ft.params ft.results ft.results
      let stElse ← validateInstrs ctx stElse elseBody
      let (res, stDone) ← popCtrl stElse
      pure (pushKnown stDone res)
    | .br l => do
      match st.ctrls[l]? with
      | none => throw (.invalid s!"unknown label {l}")
      | some ctrl =>
        let st ← popVals st ctrl.labelTypes
        setUnreachable st
    | .brIf l => do
      match st.ctrls[l]? with
      | none => throw (.invalid s!"unknown label {l}")
      | some ctrl =>
        let st ← popVals st [.i32]
        let st ← popVals st ctrl.labelTypes
        pure (pushKnown st ctrl.labelTypes)
    | .brTable labels default => do
      match st.ctrls[default]? with
      | none => throw (.invalid s!"unknown label {default}")
      | some defCtrl =>
        let arity := defCtrl.labelTypes.length
        let st ← popVals st [.i32]
        -- Check every target label is in bounds, has the same arity, and matches the operand stack
        let _ ← labels.foldlM (fun (_ : ValState) l => do
          match st.ctrls[l]? with
          | none => throw (.invalid s!"unknown label {l}")
          | some c =>
            if c.labelTypes.length != arity then
              throw (.invalid "type mismatch in br_table")
            let _ ← popVals st c.labelTypes
            pure st) st
        let st ← popVals st defCtrl.labelTypes
        setUnreachable st
    | .return_ => do
      let st ← popVals st ctx.returnTypes
      setUnreachable st
    | .call x => do
      match ctx.funcs[x]? with
      | none => throw (.invalid s!"unknown function {x}")
      | some ft => checkFuncSig st ft.params ft.results
    | .callIndirect typeIdx tableIdx => do
      if tableIdx >= ctx.tables.size then
        throw (.invalid s!"unknown table {tableIdx}")
      match ctx.types[typeIdx]? with
      | none => throw (.invalid s!"unknown type {typeIdx}")
      | some ft => checkFuncSig st (ft.params ++ [.i32]) ft.results
    | .drop => do
      let (_, st) ← popVal st
      pure st
    | .select => do
      let st ← popVals st [.i32]
      let (t1, st) ← popVal st
      let (t2, st) ← popExpect st t1
      pure (pushVal st t2)
    | .localGet x => do
      match ctx.locals[x]? with
      | none => throw (.invalid s!"unknown local {x}")
      | some t => pure (pushKnown st [t])
    | .localSet x => do
      match ctx.locals[x]? with
      | none => throw (.invalid s!"unknown local {x}")
      | some t => popVals st [t]
    | .localTee x => do
      match ctx.locals[x]? with
      | none => throw (.invalid s!"unknown local {x}")
      | some t => checkFuncSig st [t] [t]
    | .globalGet x => do
      match ctx.globals[x]? with
      | none => throw (.invalid s!"unknown global {x}")
      | some g => pure (pushKnown st [g.valType])
    | .globalSet x => do
      match ctx.globals[x]? with
      | none => throw (.invalid s!"unknown global {x}")
      | some g =>
        if !g.mutable then throw (.invalid "global is immutable")
        else popVals st [g.valType]
    | .i32Load a => do checkMemOp ctx a 2; checkFuncSig st [.i32] [.i32]
    | .i64Load a => do checkMemOp ctx a 3; checkFuncSig st [.i32] [.i64]
    | .f32Load a => do checkMemOp ctx a 2; checkFuncSig st [.i32] [.f32]
    | .f64Load a => do checkMemOp ctx a 3; checkFuncSig st [.i32] [.f64]
    | .i32Load8S a | .i32Load8U a => do checkMemOp ctx a 0; checkFuncSig st [.i32] [.i32]
    | .i32Load16S a | .i32Load16U a => do checkMemOp ctx a 1; checkFuncSig st [.i32] [.i32]
    | .i64Load8S a | .i64Load8U a => do checkMemOp ctx a 0; checkFuncSig st [.i32] [.i64]
    | .i64Load16S a | .i64Load16U a => do checkMemOp ctx a 1; checkFuncSig st [.i32] [.i64]
    | .i64Load32S a | .i64Load32U a => do checkMemOp ctx a 2; checkFuncSig st [.i32] [.i64]
    | .i32Store a => do checkMemOp ctx a 2; popVals st [.i32, .i32]
    | .i64Store a => do checkMemOp ctx a 3; popVals st [.i32, .i64]
    | .f32Store a => do checkMemOp ctx a 2; popVals st [.i32, .f32]
    | .f64Store a => do checkMemOp ctx a 3; popVals st [.i32, .f64]
    | .i32Store8 a => do checkMemOp ctx a 0; popVals st [.i32, .i32]
    | .i32Store16 a => do checkMemOp ctx a 1; popVals st [.i32, .i32]
    | .i64Store8 a => do checkMemOp ctx a 0; popVals st [.i32, .i64]
    | .i64Store16 a => do checkMemOp ctx a 1; popVals st [.i32, .i64]
    | .i64Store32 a => do checkMemOp ctx a 2; popVals st [.i32, .i64]
    | .memorySize m => do
      if m >= ctx.mems.size then throw (.invalid s!"unknown memory {m}")
      pure (pushKnown st [.i32])
    | .memoryGrow m => do
      if m >= ctx.mems.size then throw (.invalid s!"unknown memory {m}")
      checkFuncSig st [.i32] [.i32]
    | .i32Const _ => pure (pushKnown st [.i32])
    | .i64Const _ => pure (pushKnown st [.i64])
    | .f32Const _ => pure (pushKnown st [.f32])
    | .f64Const _ => pure (pushKnown st [.f64])
    | .i32Eqz => checkFuncSig st [.i32] [.i32]
    | .i32Rel _ => checkRelOp st .i32
    | .i64Eqz => checkFuncSig st [.i64] [.i32]
    | .i64Rel _ => checkRelOp st .i64
    | .i32Un _ => checkUnOp st .i32
    | .i32Bin _ => checkBinOp st .i32
    | .i64Un _ => checkUnOp st .i64
    | .i64Bin _ => checkBinOp st .i64
    | .i32WrapI64 => checkFuncSig st [.i64] [.i32]
    | .i64ExtendI32S | .i64ExtendI32U => checkFuncSig st [.i32] [.i64]
    | .i32ReinterpretF32 => checkFuncSig st [.f32] [.i32]
    | .i64ReinterpretF64 => checkFuncSig st [.f64] [.i64]
    | .f32ReinterpretI32 => checkFuncSig st [.i32] [.f32]
    | .f64ReinterpretI64 => checkFuncSig st [.i64] [.f64]
    | .floatBit .f32Abs | .floatBit .f32Neg => checkUnOp st .f32
    | .floatBit .f32Copysign => checkBinOp st .f32
    | .floatBit .f64Abs | .floatBit .f64Neg => checkUnOp st .f64
    | .floatBit .f64Copysign => checkBinOp st .f64
    | .unsupportedFloat _ params results => checkFuncSig st params results

  def validateInstrs (ctx : ValCtx) (st : ValState) (instrs : List Instr) : Except ValidateError ValState :=
    match instrs with
    | [] => pure st
    | i :: rest => do
      let st' ← validateInstr ctx st i
      validateInstrs ctx st' rest
end

/-- Whether an instruction is allowed in an extended-const expression. -/
def isExtendedConstInstr : Instr → Bool
  | .i32Const _ | .i64Const _ | .f32Const _ | .f64Const _ | .globalGet _ => true
  | .i32Bin .add | .i32Bin .sub | .i32Bin .mul => true
  | .i64Bin .add | .i64Bin .sub | .i64Bin .mul => true
  | _ => false

/-- Validate a constant expression (global initializer, elem/data offset). -/
def validateConstExpr (ctx : ValCtx) (expr : List Instr) (expected : ValType) : Except ValidateError Unit := do
  -- Core MVP constant expressions: single const or global.get of an imported immutable global
  match expr with
  | [.i32Const _] =>
    if expected == .i32 then pure () else throw (.invalid "type mismatch in constant expression")
  | [.i64Const _] =>
    if expected == .i64 then pure () else throw (.invalid "type mismatch in constant expression")
  | [.f32Const _] =>
    if expected == .f32 then pure () else throw (.invalid "type mismatch in constant expression")
  | [.f64Const _] =>
    if expected == .f64 then pure () else throw (.invalid "type mismatch in constant expression")
  | [.globalGet idx] =>
    match ctx.globals[idx]? with
    | none => throw (.invalid s!"unknown global {idx}")
    | some g =>
      if g.mutable then
        throw (.invalid "constant expression required: global must be immutable")
      else if g.valType != expected then
        throw (.invalid "type mismatch in constant expression")
      else if idx >= ctx.importGlobalCount then
        throw (.unsupported "constant expression: non-imported global.get (extended-const proposal)")
      else pure ()
  | _ =>
    -- Multi-instruction extended-const expressions are a post-MVP proposal
    if expr.length > 1 && expr.all isExtendedConstInstr then
      throw (.unsupported "extended-const constant expression (extended-const proposal)")
    else
      throw (.invalid "constant expression required")

/-- Check whether a list of export names contains duplicates. -/
def hasDuplicateNames (names : List String) : Bool :=
  go names []
where
  go : List String → List String → Bool
    | [], _ => false
    | n :: rest, seen =>
      if seen.contains n then true else go rest (n :: seen)

/-- Validate a decoded core WebAssembly module. -/
def validateModule (m : Module) : Except ValidateError Unit := do
  let types := m.types.toArray

  -- Collect imported entities and validate import descriptors
  let mut impFuncs : Array FuncType := #[]
  let mut impTables : Array Limits := #[]
  let mut impMems : Array Limits := #[]
  let mut impGlobals : Array GlobalType := #[]

  for imp in m.imports do
    match imp.desc with
    | .func ti =>
      match types[ti]? with
      | none => throw (.invalid s!"unknown type {ti}")
      | some ft => impFuncs := impFuncs.push ft
    | .table lim =>
      validateLimits 0xFFFFFFFF lim
      impTables := impTables.push lim
    | .mem lim =>
      validateLimits 65536 lim
      impMems := impMems.push lim
    | .global gt =>
      impGlobals := impGlobals.push gt

  -- Collect defined functions, tables, memories, globals
  let mut funcs := impFuncs
  for f in m.funcs do
    match types[f.typeIdx]? with
    | none => throw (.invalid s!"unknown type {f.typeIdx}")
    | some ft => funcs := funcs.push ft

  let mut tables := impTables
  for lim in m.tables do
    validateLimits 0xFFFFFFFF lim
    tables := tables.push lim

  let mut mems := impMems
  for lim in m.mems do
    validateLimits 65536 lim
    mems := mems.push lim

  -- Core wasm32 MVP: at most 1 table and 1 memory
  if tables.size > 1 then
    throw (.unsupported "multiple tables")
  if mems.size > 1 then
    throw (.unsupported "multiple memories")

  let importGlobalCount := impGlobals.size
  let mut globals := impGlobals
  let initCtx : ValCtx := {
    types
    funcs
    tables
    mems
    globals := impGlobals
    importGlobalCount
    locals := #[]
    returnTypes := []
  }

  for g in m.globals do
    validateConstExpr { initCtx with globals } g.init g.gt.valType
    globals := globals.push g.gt

  let fullCtx : ValCtx := { initCtx with globals }

  -- Validate exports (unique names + valid indices)
  if hasDuplicateNames (m.exports.map (·.name)) then
    throw (.invalid "duplicate export name")
  for exp in m.exports do
    match exp.desc with
    | .func idx => if idx >= funcs.size then throw (.invalid s!"unknown function {idx}")
    | .table idx => if idx >= tables.size then throw (.invalid s!"unknown table {idx}")
    | .mem idx => if idx >= mems.size then throw (.invalid s!"unknown memory {idx}")
    | .global idx => if idx >= globals.size then throw (.invalid s!"unknown global {idx}")

  -- Validate start function
  match m.start with
  | none => pure ()
  | some sIdx =>
    match funcs[sIdx]? with
    | none => throw (.invalid s!"unknown start function {sIdx}")
    | some ft =>
      if !ft.params.isEmpty || !ft.results.isEmpty then
        throw (.invalid "start function must have type [] -> []")

  -- Validate element segments
  for elem in m.elems do
    if elem.tableIdx >= tables.size then
      throw (.invalid s!"unknown table {elem.tableIdx}")
    validateConstExpr fullCtx elem.offset .i32
    for fIdx in elem.funcIdxs do
      if fIdx >= funcs.size then
        throw (.invalid s!"unknown function {fIdx}")

  -- Validate data segments
  for seg in m.datas do
    if seg.memIdx >= mems.size then
      throw (.invalid s!"unknown memory {seg.memIdx}")
    validateConstExpr fullCtx seg.offset .i32

  -- Validate each defined function body
  for f in m.funcs do
    match types[f.typeIdx]? with
    | none => throw (.invalid s!"unknown type {f.typeIdx}")
    | some ft =>
      let fnCtx : ValCtx := {
        fullCtx with
        locals := (ft.params ++ f.locals).toArray
        returnTypes := ft.results
      }
      let initState : ValState := {
        vals := []
        ctrls := [{
          startTypes := []
          endTypes := ft.results
          labelTypes := ft.results
          height := 0
          unreachable := false
        }]
      }
      let st' ← validateInstrs fnCtx initState f.body
      let _ ← popCtrl st'
      pure ()

end Wasm
