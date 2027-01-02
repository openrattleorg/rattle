-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import Wasm.State

public section

namespace Wasm

/-! Single-threaded small-step operational semantics for core wasm32.

Every instruction transitions `Config → StepResult` deterministically and
totally (no `partial` definitions). Fuel-bounded `run` iterates `step` by
structural recursion on `Nat`. -/

-- Bit-counting helpers (total, exact for 32-bit and 64-bit BitVecs)

def clzAux (w : Nat) (x : Nat) : Nat :=
  go w 0
where
  go : Nat → Nat → Nat
    | 0, acc => acc
    | rem + 1, acc =>
      if ((x >>> rem) &&& 1) == 1 then acc else go rem (acc + 1)

def ctzAux (w : Nat) (x : Nat) : Nat :=
  go w 0 0
where
  go : Nat → Nat → Nat → Nat
    | 0, _, acc => acc
    | rem + 1, i, acc =>
      if ((x >>> i) &&& 1) == 1 then acc else go rem (i + 1) (acc + 1)

def popcntAux (w : Nat) (x : Nat) : Nat :=
  go w 0 0
where
  go : Nat → Nat → Nat → Nat
    | 0, _, acc => acc
    | rem + 1, i, acc =>
      go rem (i + 1) (acc + ((x >>> i) &&& 1))

def evalI32UnOp (op : I32UnOp) (a : BitVec 32) : BitVec 32 :=
  match op with
  | .clz => BitVec.ofNat 32 (clzAux 32 a.toNat)
  | .ctz => BitVec.ofNat 32 (ctzAux 32 a.toNat)
  | .popcnt => BitVec.ofNat 32 (popcntAux 32 a.toNat)
  | .extend8S => (a.truncate 8).signExtend 32
  | .extend16S => (a.truncate 16).signExtend 32

def evalI64UnOp (op : I64UnOp) (a : BitVec 64) : BitVec 64 :=
  match op with
  | .clz => BitVec.ofNat 64 (clzAux 64 a.toNat)
  | .ctz => BitVec.ofNat 64 (ctzAux 64 a.toNat)
  | .popcnt => BitVec.ofNat 64 (popcntAux 64 a.toNat)
  | .extend8S => (a.truncate 8).signExtend 64
  | .extend16S => (a.truncate 16).signExtend 64
  | .extend32S => (a.truncate 32).signExtend 64

def evalI32BinOp (op : I32BinOp) (a b : BitVec 32) : Except String (BitVec 32) :=
  match op with
  | .add => .ok (a + b)
  | .sub => .ok (a - b)
  | .mul => .ok (a * b)
  | .divS =>
    if b == 0 then .error "integer divide by zero"
    else if a == BitVec.ofNat 32 0x80000000 && b == BitVec.ofNat 32 0xFFFFFFFF then
      .error "integer overflow"
    else
      .ok (BitVec.ofInt 32 (Int.tdiv a.toInt b.toInt))
  | .divU =>
    if b == 0 then .error "integer divide by zero"
    else .ok (BitVec.ofNat 32 (a.toNat / b.toNat))
  | .remS =>
    if b == 0 then .error "integer divide by zero"
    else if a == BitVec.ofNat 32 0x80000000 && b == BitVec.ofNat 32 0xFFFFFFFF then
      .ok 0
    else
      .ok (BitVec.ofInt 32 (Int.tmod a.toInt b.toInt))
  | .remU =>
    if b == 0 then .error "integer divide by zero"
    else .ok (BitVec.ofNat 32 (a.toNat % b.toNat))
  | .and => .ok (a &&& b)
  | .or => .ok (a ||| b)
  | .xor => .ok (a ^^^ b)
  | .shl => .ok (a <<< (b.toNat % 32))
  | .shrS => .ok (BitVec.sshiftRight a (b.toNat % 32))
  | .shrU => .ok (a >>> (b.toNat % 32))
  | .rotl =>
    let k := b.toNat % 32
    if k == 0 then .ok a else .ok ((a <<< k) ||| (a >>> (32 - k)))
  | .rotr =>
    let k := b.toNat % 32
    if k == 0 then .ok a else .ok ((a >>> k) ||| (a <<< (32 - k)))

def evalI64BinOp (op : I64BinOp) (a b : BitVec 64) : Except String (BitVec 64) :=
  match op with
  | .add => .ok (a + b)
  | .sub => .ok (a - b)
  | .mul => .ok (a * b)
  | .divS =>
    if b == 0 then .error "integer divide by zero"
    else if a == BitVec.ofNat 64 0x8000000000000000 && b == BitVec.ofNat 64 0xFFFFFFFFFFFFFFFF then
      .error "integer overflow"
    else
      .ok (BitVec.ofInt 64 (Int.tdiv a.toInt b.toInt))
  | .divU =>
    if b == 0 then .error "integer divide by zero"
    else .ok (BitVec.ofNat 64 (a.toNat / b.toNat))
  | .remS =>
    if b == 0 then .error "integer divide by zero"
    else if a == BitVec.ofNat 64 0x8000000000000000 && b == BitVec.ofNat 64 0xFFFFFFFFFFFFFFFF then
      .ok 0
    else
      .ok (BitVec.ofInt 64 (Int.tmod a.toInt b.toInt))
  | .remU =>
    if b == 0 then .error "integer divide by zero"
    else .ok (BitVec.ofNat 64 (a.toNat % b.toNat))
  | .and => .ok (a &&& b)
  | .or => .ok (a ||| b)
  | .xor => .ok (a ^^^ b)
  | .shl => .ok (a <<< (b.toNat % 64))
  | .shrS => .ok (BitVec.sshiftRight a (b.toNat % 64))
  | .shrU => .ok (a >>> (b.toNat % 64))
  | .rotl =>
    let k := b.toNat % 64
    if k == 0 then .ok a else .ok ((a <<< k) ||| (a >>> (64 - k)))
  | .rotr =>
    let k := b.toNat % 64
    if k == 0 then .ok a else .ok ((a >>> k) ||| (a <<< (64 - k)))

def boolToI32 (b : Bool) : BitVec 32 :=
  if b then 1 else 0

def evalI32RelOp (op : I32RelOp) (a b : BitVec 32) : BitVec 32 :=
  boolToI32 <| match op with
  | .eq => a == b
  | .ne => a != b
  | .ltS => a.toInt < b.toInt
  | .ltU => a.toNat < b.toNat
  | .gtS => a.toInt > b.toInt
  | .gtU => a.toNat > b.toNat
  | .leS => a.toInt <= b.toInt
  | .leU => a.toNat <= b.toNat
  | .geS => a.toInt >= b.toInt
  | .geU => a.toNat >= b.toNat

def evalI64RelOp (op : I64RelOp) (a b : BitVec 64) : BitVec 32 :=
  boolToI32 <| match op with
  | .eq => a == b
  | .ne => a != b
  | .ltS => a.toInt < b.toInt
  | .ltU => a.toNat < b.toNat
  | .gtS => a.toInt > b.toInt
  | .gtU => a.toNat > b.toNat
  | .leS => a.toInt <= b.toInt
  | .leU => a.toNat <= b.toNat
  | .geS => a.toInt >= b.toInt
  | .geU => a.toNat >= b.toNat

/-- Resolve a `BlockType` in a `ModuleInst` to `(paramArity, resultArity)`. -/
def blockArities (mi : ModuleInst) (bt : BlockType) : Option (Nat × Nat) :=
  match bt with
  | .empty => some (0, 0)
  | .val _ => some (0, 1)
  | .typeIdx idx =>
    match mi.types[idx]? with
    | some ft => some (ft.params.length, ft.results.length)
    | none => none

/-- Pop `n` values from the head of a value stack; returns `(poppedInPushOrder, remaining)`. -/
def popN (n : Nat) (vals : List Val) : Option (List Val × List Val) :=
  if vals.length < n then none
  else some ((vals.take n).reverse, vals.drop n)

/-- Branch to label depth `l` within the current activation (or return from the function if `l == labels.length`). -/
def doBranch (cfg : Config) (fr : Activation) (restFrames : List Activation) (l : Nat) : StepResult :=
  let store := cfg.store
  if l < fr.labels.length then
    -- Drop `l` inner labels and target label at index `l`
    match fr.labels.drop l with
    | [] => .trapped store "invalid branch target"
    | target :: outerLabels =>
      match popN target.branchArity fr.vals with
      | none => .trapped store "stack underflow on branch"
      | some (carried, _) =>
        if target.isLoop then
          -- Re-enter loop body with carried params, keeping the loop label on the stack
          let fr' : Activation := {
            fr with
            instrs := target.loopBody
            vals := carried.reverse
            labels := target :: outerLabels
          }
          .stepped { cfg with frames := fr' :: restFrames }
        else
          -- Exit block/if with carried results pushed onto `outerStack`
          let fr' : Activation := {
            fr with
            instrs := target.afterInstrs
            vals := carried.reverse ++ target.outerStack
            labels := outerLabels
          }
          .stepped { cfg with frames := fr' :: restFrames }
  else if l == fr.labels.length then
    -- Branch to function-level label == return
    match popN fr.returnArity fr.vals with
    | none => .trapped store "stack underflow on return"
    | some (results, _) =>
      match restFrames with
      | [] => .halted store results
      | caller :: more =>
        let caller' := { caller with vals := results.reverse ++ caller.vals }
        .stepped { cfg with frames := caller' :: more }
  else
    .trapped store "invalid branch target"

/-- Enter a function call at store address `funcAddr`. -/
def doCall (cfg : Config) (caller : Activation) (restFrames : List Activation)
    (funcAddr : Nat) : StepResult :=
  match cfg.store.funcs[funcAddr]? with
  | none => .trapped cfg.store "unknown function address"
  | some (.host ft _) =>
    match popN ft.params.length caller.vals with
    | none => .trapped cfg.store "stack underflow on host call"
    | some (_, vals') =>
      -- Standard spectest host functions (print*) return nothing
      if ft.results.isEmpty then
        let caller' := { caller with vals := vals' }
        .stepped { cfg with frames := caller' :: restFrames }
      else
        .unsupported cfg.store "non-void host function call"
  | some (.wasm ft calleeMod localTypes body) =>
    if cfg.frames.length >= cfg.maxCallDepth then
      .trapped cfg.store "call stack exhausted"
    else
      match popN ft.params.length caller.vals with
      | none => .trapped cfg.store "stack underflow on call"
      | some (args, vals') =>
        let initLocals := (args ++ localTypes.map Val.defaultOf).toArray
        let callee : Activation := {
          modInst := calleeMod
          locals := initLocals
          returnArity := ft.results.length
          instrs := body
          vals := []
          labels := []
        }
        let caller' := { caller with vals := vals' }
        .stepped { cfg with frames := callee :: caller' :: restFrames }

/-- Helper to perform a memory load of `width` bytes from memory 0. -/
def doMemLoad (cfg : Config) (fr : Activation) (restFrames : List Activation)
    (arg : MemArg) (width : Nat) (decode : Nat → Val) : StepResult :=
  match fr.vals with
  | .i32 base :: vals' =>
    match fr.modInst.memAddrs[0]? with
    | none => .trapped cfg.store "unknown memory 0"
    | some memAddr =>
      match cfg.store.mems[memAddr]? with
      | none => .trapped cfg.store "unknown memory address"
      | some mem =>
        -- Exact 64-bit Nat effective address (no 32-bit wrap-around!)
        let ea := base.toNat + arg.offset
        match mem.readLE ea width with
        | none => .trapped cfg.store "out of bounds memory access"
        | some raw =>
          let fr' := { fr with vals := decode raw :: vals' }
          .stepped { cfg with frames := fr' :: restFrames }
  | _ => .trapped cfg.store "type mismatch on memory load"

/-- Helper to perform a memory store of `width` bytes to memory 0. -/
def doMemStore (cfg : Config) (fr : Activation) (restFrames : List Activation)
    (arg : MemArg) (width : Nat) (valRaw : Nat) (base : BitVec 32) (vals' : List Val) : StepResult :=
  match fr.modInst.memAddrs[0]? with
  | none => .trapped cfg.store "unknown memory 0"
  | some memAddr =>
    match cfg.store.mems[memAddr]? with
    | none => .trapped cfg.store "unknown memory address"
    | some mem =>
      let ea := base.toNat + arg.offset
      match mem.writeLE ea width valRaw with
      | none => .trapped cfg.store "out of bounds memory access"
      | some mem' =>
        let store' := { cfg.store with mems := cfg.store.mems.set! memAddr mem' }
        let fr' := { fr with vals := vals' }
        .stepped { cfg with store := store', frames := fr' :: restFrames }

/-- Perform a single small step of WebAssembly execution. -/
def step (cfg : Config) : StepResult :=
  match cfg.frames with
  | [] => .trapped cfg.store "no active frame"
  | fr :: restFrames =>
    match fr.instrs with
    | [] =>
      -- End of current instruction list: exit innermost label or return from function
      match fr.labels with
      | lbl :: outerLabels =>
        match popN lbl.endArity fr.vals with
        | none => .trapped cfg.store "stack underflow exiting block"
        | some (results, _) =>
          let fr' : Activation := {
            fr with
            instrs := lbl.afterInstrs
            vals := results.reverse ++ lbl.outerStack
            labels := outerLabels
          }
          .stepped { cfg with frames := fr' :: restFrames }
      | [] =>
        match popN fr.returnArity fr.vals with
        | none => .trapped cfg.store "stack underflow returning from function"
        | some (results, _) =>
          match restFrames with
          | [] => .halted cfg.store results
          | caller :: more =>
            let caller' := { caller with vals := results.reverse ++ caller.vals }
            .stepped { cfg with frames := caller' :: more }
    | instr :: nextInstrs =>
      let frNext := { fr with instrs := nextInstrs }
      match instr with
      | .unreachable => .trapped cfg.store "unreachable"
      | .nop => .stepped { cfg with frames := frNext :: restFrames }
      | .block bt body =>
        match blockArities fr.modInst bt with
        | none => .trapped cfg.store "invalid block type"
        | some (pArity, rArity) =>
          match popN pArity fr.vals with
          | none => .trapped cfg.store "stack underflow entering block"
          | some (params, outerStack) =>
            let lbl : Label := {
              branchArity := rArity
              endArity := rArity
              loopBody := []
              isLoop := false
              outerStack
              afterInstrs := nextInstrs
            }
            let fr' : Activation := {
              fr with
              instrs := body
              vals := params.reverse
              labels := lbl :: fr.labels
            }
            .stepped { cfg with frames := fr' :: restFrames }
      | .loop bt body =>
        match blockArities fr.modInst bt with
        | none => .trapped cfg.store "invalid loop type"
        | some (pArity, rArity) =>
          match popN pArity fr.vals with
          | none => .trapped cfg.store "stack underflow entering loop"
          | some (params, outerStack) =>
            let lbl : Label := {
              branchArity := pArity
              endArity := rArity
              loopBody := body
              isLoop := true
              outerStack
              afterInstrs := nextInstrs
            }
            let fr' : Activation := {
              fr with
              instrs := body
              vals := params.reverse
              labels := lbl :: fr.labels
            }
            .stepped { cfg with frames := fr' :: restFrames }
      | .if_ bt thenBody elseBody =>
        match fr.vals with
        | .i32 cond :: valsAfterCond =>
          match blockArities fr.modInst bt with
          | none => .trapped cfg.store "invalid if block type"
          | some (pArity, rArity) =>
            match popN pArity valsAfterCond with
            | none => .trapped cfg.store "stack underflow entering if"
            | some (params, outerStack) =>
              let chosen := if cond != 0 then thenBody else elseBody
              let lbl : Label := {
                branchArity := rArity
                endArity := rArity
                loopBody := []
                isLoop := false
                outerStack
                afterInstrs := nextInstrs
              }
              let fr' : Activation := {
                fr with
                instrs := chosen
                vals := params.reverse
                labels := lbl :: fr.labels
              }
              .stepped { cfg with frames := fr' :: restFrames }
        | _ => .trapped cfg.store "type mismatch on if condition"
      | .br l => doBranch cfg frNext restFrames l
      | .brIf l =>
        match fr.vals with
        | .i32 cond :: vals' =>
          let fr' := { frNext with vals := vals' }
          if cond != 0 then doBranch cfg fr' restFrames l
          else .stepped { cfg with frames := fr' :: restFrames }
        | _ => .trapped cfg.store "type mismatch on br_if"
      | .brTable labels default =>
        match fr.vals with
        | .i32 idx :: vals' =>
          let fr' := { frNext with vals := vals' }
          let target := match labels[idx.toNat]? with
            | some l => l
            | none => default
          doBranch cfg fr' restFrames target
        | _ => .trapped cfg.store "type mismatch on br_table"
      | .return_ => doBranch cfg frNext restFrames fr.labels.length
      | .call x =>
        match fr.modInst.funcAddrs[x]? with
        | none => .trapped cfg.store "unknown function index"
        | some addr => doCall cfg frNext restFrames addr
      | .callIndirect typeIdx tableIdx =>
        match fr.vals with
        | .i32 elemIdx :: vals' =>
          let fr' := { frNext with vals := vals' }
          match fr.modInst.tableAddrs[tableIdx]? with
          | none => .trapped cfg.store "unknown table"
          | some tblAddr =>
            match cfg.store.tables[tblAddr]? with
            | none => .trapped cfg.store "unknown table address"
            | some tbl =>
              match tbl.elem[elemIdx.toNat]? with
              | none => .trapped cfg.store "undefined element"
              | some none => .trapped cfg.store "uninitialized element"
              | some (some funcAddr) =>
                match fr.modInst.types[typeIdx]?, cfg.store.funcs[funcAddr]? with
                | some expectedFt, some funcInst =>
                  if funcInst.funcType == expectedFt then
                    doCall cfg fr' restFrames funcAddr
                  else
                    .trapped cfg.store "indirect call type mismatch"
                | _, _ => .trapped cfg.store "invalid indirect call"
        | _ => .trapped cfg.store "type mismatch on call_indirect"
      | .drop =>
        match fr.vals with
        | _ :: vals' => .stepped { cfg with frames := { frNext with vals := vals' } :: restFrames }
        | [] => .trapped cfg.store "stack underflow on drop"
      | .select =>
        match fr.vals with
        | .i32 cond :: v2 :: v1 :: vals' =>
          let chosen := if cond != 0 then v1 else v2
          .stepped { cfg with frames := { frNext with vals := chosen :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on select"
      | .localGet x =>
        match fr.locals[x]? with
        | none => .trapped cfg.store "unknown local"
        | some v => .stepped { cfg with frames := { frNext with vals := v :: fr.vals } :: restFrames }
      | .localSet x =>
        match fr.vals with
        | v :: vals' =>
          if x < fr.locals.size then
            let fr' := { frNext with locals := fr.locals.set! x v, vals := vals' }
            .stepped { cfg with frames := fr' :: restFrames }
          else .trapped cfg.store "unknown local"
        | [] => .trapped cfg.store "stack underflow on local.set"
      | .localTee x =>
        match fr.vals with
        | v :: _ =>
          if x < fr.locals.size then
            let fr' := { frNext with locals := fr.locals.set! x v }
            .stepped { cfg with frames := fr' :: restFrames }
          else .trapped cfg.store "unknown local"
        | [] => .trapped cfg.store "stack underflow on local.tee"
      | .globalGet x =>
        match fr.modInst.globalAddrs[x]? with
        | none => .trapped cfg.store "unknown global"
        | some gAddr =>
          match cfg.store.globals[gAddr]? with
          | none => .trapped cfg.store "unknown global address"
          | some g => .stepped { cfg with frames := { frNext with vals := g.val :: fr.vals } :: restFrames }
      | .globalSet x =>
        match fr.vals with
        | v :: vals' =>
          match fr.modInst.globalAddrs[x]? with
          | none => .trapped cfg.store "unknown global"
          | some gAddr =>
            match cfg.store.globals[gAddr]? with
            | none => .trapped cfg.store "unknown global address"
            | some g =>
              let store' := { cfg.store with globals := cfg.store.globals.set! gAddr { g with val := v } }
              .stepped { cfg with store := store', frames := { frNext with vals := vals' } :: restFrames }
        | [] => .trapped cfg.store "stack underflow on global.set"
      | .i32Load a => doMemLoad cfg frNext restFrames a 4 (fun n => .i32 (BitVec.ofNat 32 n))
      | .i64Load a => doMemLoad cfg frNext restFrames a 8 (fun n => .i64 (BitVec.ofNat 64 n))
      | .f32Load a => doMemLoad cfg frNext restFrames a 4 (fun n => .f32 (BitVec.ofNat 32 n))
      | .f64Load a => doMemLoad cfg frNext restFrames a 8 (fun n => .f64 (BitVec.ofNat 64 n))
      | .i32Load8S a => doMemLoad cfg frNext restFrames a 1 (fun n => .i32 ((BitVec.ofNat 8 n).signExtend 32))
      | .i32Load8U a => doMemLoad cfg frNext restFrames a 1 (fun n => .i32 (BitVec.ofNat 32 n))
      | .i32Load16S a => doMemLoad cfg frNext restFrames a 2 (fun n => .i32 ((BitVec.ofNat 16 n).signExtend 32))
      | .i32Load16U a => doMemLoad cfg frNext restFrames a 2 (fun n => .i32 (BitVec.ofNat 32 n))
      | .i64Load8S a => doMemLoad cfg frNext restFrames a 1 (fun n => .i64 ((BitVec.ofNat 8 n).signExtend 64))
      | .i64Load8U a => doMemLoad cfg frNext restFrames a 1 (fun n => .i64 (BitVec.ofNat 64 n))
      | .i64Load16S a => doMemLoad cfg frNext restFrames a 2 (fun n => .i64 ((BitVec.ofNat 16 n).signExtend 64))
      | .i64Load16U a => doMemLoad cfg frNext restFrames a 2 (fun n => .i64 (BitVec.ofNat 64 n))
      | .i64Load32S a => doMemLoad cfg frNext restFrames a 4 (fun n => .i64 ((BitVec.ofNat 32 n).signExtend 64))
      | .i64Load32U a => doMemLoad cfg frNext restFrames a 4 (fun n => .i64 (BitVec.ofNat 64 n))
      | .i32Store a =>
        match fr.vals with
        | .i32 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 4 v.toNat base vals'
        | _ => .trapped cfg.store "type mismatch on i32.store"
      | .i64Store a =>
        match fr.vals with
        | .i64 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 8 v.toNat base vals'
        | _ => .trapped cfg.store "type mismatch on i64.store"
      | .f32Store a =>
        match fr.vals with
        | .f32 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 4 v.toNat base vals'
        | _ => .trapped cfg.store "type mismatch on f32.store"
      | .f64Store a =>
        match fr.vals with
        | .f64 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 8 v.toNat base vals'
        | _ => .trapped cfg.store "type mismatch on f64.store"
      | .i32Store8 a =>
        match fr.vals with
        | .i32 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 1 (v.toNat &&& 0xFF) base vals'
        | _ => .trapped cfg.store "type mismatch on i32.store8"
      | .i32Store16 a =>
        match fr.vals with
        | .i32 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 2 (v.toNat &&& 0xFFFF) base vals'
        | _ => .trapped cfg.store "type mismatch on i32.store16"
      | .i64Store8 a =>
        match fr.vals with
        | .i64 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 1 (v.toNat &&& 0xFF) base vals'
        | _ => .trapped cfg.store "type mismatch on i64.store8"
      | .i64Store16 a =>
        match fr.vals with
        | .i64 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 2 (v.toNat &&& 0xFFFF) base vals'
        | _ => .trapped cfg.store "type mismatch on i64.store16"
      | .i64Store32 a =>
        match fr.vals with
        | .i64 v :: .i32 base :: vals' => doMemStore cfg frNext restFrames a 4 (v.toNat &&& 0xFFFFFFFF) base vals'
        | _ => .trapped cfg.store "type mismatch on i64.store32"
      | .memorySize mIdx =>
        match fr.modInst.memAddrs[mIdx]? with
        | none => .trapped cfg.store "unknown memory"
        | some memAddr =>
          match cfg.store.mems[memAddr]? with
          | none => .trapped cfg.store "unknown memory address"
          | some mem =>
            let sz := Val.i32 (BitVec.ofNat 32 mem.pageCount)
            .stepped { cfg with frames := { frNext with vals := sz :: fr.vals } :: restFrames }
      | .memoryGrow mIdx =>
        match fr.vals with
        | .i32 delta :: vals' =>
          match fr.modInst.memAddrs[mIdx]? with
          | none => .trapped cfg.store "unknown memory"
          | some memAddr =>
            match cfg.store.mems[memAddr]? with
            | none => .trapped cfg.store "unknown memory address"
            | some mem =>
              match mem.grow delta.toNat with
              | none =>
                let res := Val.i32 (BitVec.ofNat 32 0xFFFFFFFF)
                .stepped { cfg with frames := { frNext with vals := res :: vals' } :: restFrames }
              | some (oldPages, mem') =>
                let store' := { cfg.store with mems := cfg.store.mems.set! memAddr mem' }
                let res := Val.i32 (BitVec.ofNat 32 oldPages)
                .stepped { cfg with store := store', frames := { frNext with vals := res :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on memory.grow"
      | .i32Const v => .stepped { cfg with frames := { frNext with vals := .i32 v :: fr.vals } :: restFrames }
      | .i64Const v => .stepped { cfg with frames := { frNext with vals := .i64 v :: fr.vals } :: restFrames }
      | .f32Const v => .stepped { cfg with frames := { frNext with vals := .f32 v :: fr.vals } :: restFrames }
      | .f64Const v => .stepped { cfg with frames := { frNext with vals := .f64 v :: fr.vals } :: restFrames }
      | .i32Eqz =>
        match fr.vals with
        | .i32 a :: vals' =>
          let r := Val.i32 (boolToI32 (a == 0))
          .stepped { cfg with frames := { frNext with vals := r :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i32.eqz"
      | .i32Rel op =>
        match fr.vals with
        | .i32 b :: .i32 a :: vals' =>
          let r := Val.i32 (evalI32RelOp op a b)
          .stepped { cfg with frames := { frNext with vals := r :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i32 relop"
      | .i64Eqz =>
        match fr.vals with
        | .i64 a :: vals' =>
          let r := Val.i32 (boolToI32 (a == 0))
          .stepped { cfg with frames := { frNext with vals := r :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i64.eqz"
      | .i64Rel op =>
        match fr.vals with
        | .i64 b :: .i64 a :: vals' =>
          let r := Val.i32 (evalI64RelOp op a b)
          .stepped { cfg with frames := { frNext with vals := r :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i64 relop"
      | .i32Un op =>
        match fr.vals with
        | .i32 a :: vals' =>
          let r := Val.i32 (evalI32UnOp op a)
          .stepped { cfg with frames := { frNext with vals := r :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i32 unop"
      | .i32Bin op =>
        match fr.vals with
        | .i32 b :: .i32 a :: vals' =>
          match evalI32BinOp op a b with
          | .ok r => .stepped { cfg with frames := { frNext with vals := .i32 r :: vals' } :: restFrames }
          | .error msg => .trapped cfg.store msg
        | _ => .trapped cfg.store "type mismatch on i32 binop"
      | .i64Un op =>
        match fr.vals with
        | .i64 a :: vals' =>
          let r := Val.i64 (evalI64UnOp op a)
          .stepped { cfg with frames := { frNext with vals := r :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i64 unop"
      | .i64Bin op =>
        match fr.vals with
        | .i64 b :: .i64 a :: vals' =>
          match evalI64BinOp op a b with
          | .ok r => .stepped { cfg with frames := { frNext with vals := .i64 r :: vals' } :: restFrames }
          | .error msg => .trapped cfg.store msg
        | _ => .trapped cfg.store "type mismatch on i64 binop"
      | .i32WrapI64 =>
        match fr.vals with
        | .i64 a :: vals' =>
          .stepped { cfg with frames := { frNext with vals := .i32 (a.truncate 32) :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i32.wrap_i64"
      | .i64ExtendI32S =>
        match fr.vals with
        | .i32 a :: vals' =>
          .stepped { cfg with frames := { frNext with vals := .i64 (a.signExtend 64) :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i64.extend_i32_s"
      | .i64ExtendI32U =>
        match fr.vals with
        | .i32 a :: vals' =>
          .stepped { cfg with frames := { frNext with vals := .i64 (a.zeroExtend 64) :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i64.extend_i32_u"
      | .i32ReinterpretF32 =>
        match fr.vals with
        | .f32 a :: vals' => .stepped { cfg with frames := { frNext with vals := .i32 a :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i32.reinterpret_f32"
      | .i64ReinterpretF64 =>
        match fr.vals with
        | .f64 a :: vals' => .stepped { cfg with frames := { frNext with vals := .i64 a :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on i64.reinterpret_f64"
      | .f32ReinterpretI32 =>
        match fr.vals with
        | .i32 a :: vals' => .stepped { cfg with frames := { frNext with vals := .f32 a :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on f32.reinterpret_i32"
      | .f64ReinterpretI64 =>
        match fr.vals with
        | .i64 a :: vals' => .stepped { cfg with frames := { frNext with vals := .f64 a :: vals' } :: restFrames }
        | _ => .trapped cfg.store "type mismatch on f64.reinterpret_i64"
      | .floatBit op =>
        match op, fr.vals with
        | .f32Abs, .f32 a :: vals' =>
          let r := a &&& BitVec.ofNat 32 0x7FFFFFFF
          .stepped { cfg with frames := { frNext with vals := .f32 r :: vals' } :: restFrames }
        | .f32Neg, .f32 a :: vals' =>
          let r := a ^^^ BitVec.ofNat 32 0x80000000
          .stepped { cfg with frames := { frNext with vals := .f32 r :: vals' } :: restFrames }
        | .f32Copysign, .f32 b :: .f32 a :: vals' =>
          let r := (a &&& BitVec.ofNat 32 0x7FFFFFFF) ||| (b &&& BitVec.ofNat 32 0x80000000)
          .stepped { cfg with frames := { frNext with vals := .f32 r :: vals' } :: restFrames }
        | .f64Abs, .f64 a :: vals' =>
          let r := a &&& BitVec.ofNat 64 0x7FFFFFFFFFFFFFFF
          .stepped { cfg with frames := { frNext with vals := .f64 r :: vals' } :: restFrames }
        | .f64Neg, .f64 a :: vals' =>
          let r := a ^^^ BitVec.ofNat 64 0x8000000000000000
          .stepped { cfg with frames := { frNext with vals := .f64 r :: vals' } :: restFrames }
        | .f64Copysign, .f64 b :: .f64 a :: vals' =>
          let r := (a &&& BitVec.ofNat 64 0x7FFFFFFFFFFFFFFF) ||| (b &&& BitVec.ofNat 64 0x8000000000000000)
          .stepped { cfg with frames := { frNext with vals := .f64 r :: vals' } :: restFrames }
        | _, _ => .trapped cfg.store "type mismatch on float bit op"
      | .unsupportedFloat _ _ _ =>
        .unsupported cfg.store "floating-point arithmetic/conversion is outside this cut"

/-- Execute up to `fuel` small steps. -/
def run (fuel : Nat) (cfg : Config) : RunResult :=
  match fuel with
  | 0 => .outOfFuel cfg.store
  | f + 1 =>
    match step cfg with
    | .stepped cfg' => run f cfg'
    | .halted store res => .ok store res
    | .trapped store msg => .trap store msg
    | .unsupported store msg => .unsupported store msg

/-- Invoke a function by store address with arguments `args`. -/
def invokeFuncAddr (store : Store) (funcAddr : Nat) (args : List Val)
    (fuel : Nat := 1000000) (maxCallDepth : Nat := 1024) : RunResult :=
  match store.funcs[funcAddr]? with
  | none => .trap store "unknown function address"
  | some (.host ft _) =>
    if args.length != ft.params.length then .trap store "argument count mismatch"
    else if ft.results.isEmpty then .ok store []
    else .unsupported store "non-void host function invocation"
  | some (.wasm ft modInst localTypes body) =>
    if args.length != ft.params.length then
      .trap store "argument count mismatch"
    else
      let initLocals := (args ++ localTypes.map Val.defaultOf).toArray
      let rootFrame : Activation := {
        modInst
        locals := initLocals
        returnArity := ft.results.length
        instrs := body
        vals := []
        labels := []
      }
      run fuel { store, frames := [rootFrame], maxCallDepth }

/-- Invoke an exported function by name. -/
def invokeExport (store : Store) (mi : ModuleInst) (name : String) (args : List Val)
    (fuel : Nat := 1000000) (maxCallDepth : Nat := 1024) : RunResult :=
  match mi.findExport name with
  | some (.func addr) => invokeFuncAddr store addr args fuel maxCallDepth
  | _ => .trap store s!"unknown exported function: {name}"

/-- Read an exported global by name. -/
def getExportGlobal (store : Store) (mi : ModuleInst) (name : String) : Option Val :=
  match mi.findExport name with
  | some (.global addr) =>
    match store.globals[addr]? with
    | some g => some g.val
    | none => none
  | _ => none

end Wasm
