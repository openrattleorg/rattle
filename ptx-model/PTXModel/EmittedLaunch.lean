-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Emitted
import Std.Data.HashMap

public section

namespace PTXModel.EmittedLaunch

open PTXModel.Emitted

inductive Argument where
  | u64 (value : BitVec 64)
  | u32 (value : BitVec 32)
  | f32 (value : Float32)

structure Buffer where
  base : Nat
  cells : Array Float32

structure Config where
  blocks : Nat
  threads : Nat
  steps : Nat
  args : Array Argument
  buffers : Array Buffer

structure Access where
  block : Nat
  thread : Nat
  address : Nat
  write : Bool
deriving BEq, Repr

structure Result where
  buffers : Array (Array Float32)
  trace : Array Access

private def Argument.ptxType : Argument → String
  | .u64 _ => "u64"
  | .u32 _ => "u32"
  | .f32 _ => "f32"

private def identifier (s : String) : Bool :=
  match s.toList with
  | [] => false
  | c :: cs => (c.isAlpha || c == '_' || c == '$') &&
    cs.all (fun c => c.isAlphanum || c == '_' || c == '$')

/-- `labelsOf`, when each line that ends in a colon is one valid name and no name comes twice. -/
def checkedLabels (lines : List String) : Except String (List (String × Nat)) := do
  let labels := labelsOf lines 0
  let names := labels.map Prod.fst
  unless names.all identifier && names.eraseDups.length == names.length do throw "invalid or duplicate label"
  return labels

private def registerClasses : List (String × String) :=
  [(".pred", "%p"), (".u32", "%r"), (".u64", "%rd"), (".f32", "%f")]

private def declaration (line : String) : Option (String × Nat) := do
  let [head, suffix] := line.splitOn "<" | none
  let [".reg", ty, cls] := head.splitOn " " | none
  if registerClasses.lookup ty != some cls || !suffix.endsWith ">;" then none else
    let n ← (suffix.dropEnd 2).toString.toNat?
    if n > 0 && line == s!".reg {ty} {cls}<{n}>;" then some (cls, n) else none

private def registered (regs : List (String × Nat)) (word : String) : Bool :=
  let w := if word.startsWith "@!" then (word.drop 2).toString else word
  !w.startsWith "%" || (special w).isSome ||
    regs.any (fun (cls, count) =>
      match register cls w with
      | some n => n < count && w == s!"{cls}{n}"
      | none => false)

-- Emitted.words drops punctuation. Require the emitter's operand syntax before using its decoder.
private def spelling : List String → String
  | [] => ""
  | [guard, "bra", label] => s!"{guard} bra {label};"
  | op :: operands =>
    let operands := match operands with
      | [d, a] =>
        if ["ld.param.u64", "ld.param.u32", "ld.param.f32", "ld.u64", "ld.f32"].contains op then
          [d, s!"[{a}]"]
        else if ["st.u64", "st.f32"].contains op then [s!"[{d}]", a] else operands
      | _ => operands
    let suffix := if operands.isEmpty then "" else " " ++ String.intercalate ", " operands
    op ++ suffix ++ ";"

private def decode (params : List (String × String)) (regs : List (String × Nat))
    (labels : List (String × Nat)) (size bytes : Nat) (line : String) : Except String Instr := do
  let ws := words line
  let unsupported := s!"unsupported instruction: {line}"
  unless spelling ws == line && ws.all (registered regs) do throw unsupported
  if let [op, _, name] := ws then
    if ["ld.param.u64", "ld.param.u32", "ld.param.f32"].contains op && !params.contains (op, name) then
      throw s!"wrong parameters: {line}"
  let some instr := instruction labels ws | throw unsupported
  let valid : Bool := match instr with
    | .bra target | .braUnless _ target => target < size
    | .movValues _ => bytes > 0
    | .add64Imm _ _ imm | .mulLo64Imm _ _ imm => imm < 2^64 && ws.getLast? == some (toString imm)
    | _ => true
  if valid then pure instr else throw unsupported

private def readEntry (text entry : String) (args : Array Argument) : Except String (Nat × Array Instr) := do
  let lines := (text.splitOn "\n").map (fun l => l.trimAscii.toString)
    |>.filter (fun l => l != "" && !l.startsWith "//")
  let ".version 8.0" :: ".target sm_70" :: ".address_size 64" :: rest := lines
    | throw "unsupported module directives"
  let header :: rest := rest | throw "wrong entry"
  unless identifier entry && header == s!".visible .entry {entry}(" do throw "wrong entry"
  let params := args.toList.zipIdx |>.map fun (arg, i) => (arg.ptxType, s!"{entry}_param_{i}")
  let declared := rest.takeWhile (· != ")")
  let expected := params.zipIdx |>.map fun ((ty, name), i) =>
    s!".param .{ty} {name}" ++ (if i + 1 == params.length then "" else ",")
  unless declared == expected do throw "wrong parameters: expected the declared entry ABI"
  let ")" :: "{" :: body := rest.drop declared.length | throw "invalid entry body"
  let "}" :: revBody := body.reverse | throw "invalid entry body"
  let body := revBody.reverse
  let localPrefix := ".local .align 8 .b8 values["
  let (bytes, body) ← match body with
    | line :: more =>
      if line.startsWith ".local" then do
        let some n := ((line.drop localPrefix.length).dropEnd 2).toString.toNat?
          | throw "unsupported local declaration"
        unless line == s!"{localPrefix}{n}];" && n > 0 do throw "unsupported local declaration"
        pure (n, more)
      else pure (0, body)
    | [] => pure (0, [])
  let decls := body.takeWhile (·.startsWith ".reg")
  let some regs := decls.mapM declaration | throw "unsupported register declaration"
  unless (regs.map Prod.fst).eraseDups.length == regs.length do throw "duplicate register declaration"
  let body := body.drop decls.length
  let labels ← checkedLabels body
  let code := body.filter (!·.endsWith ":")
  if code.isEmpty then throw "empty entry body"
  let loads := params.map fun (ty, name) => (s!"ld.param.{ty}", name)
  return (bytes, (← code.mapM (decode loads regs labels code.length bytes)).toArray)

private abbrev Memory := Std.HashMap Nat Float32

private def mapBuffers (buffers : Array Buffer) : Except String Memory := do
  let mut memory : Memory := {}
  for buffer in buffers do
    if buffer.base % 4 != 0 then throw s!"unaligned buffer base {buffer.base}"
    if buffer.base ≥ 2^64 || buffer.base + 4 * buffer.cells.size > 2^64 then
      throw "buffer extends outside the 64-bit address space"
    for i in [:buffer.cells.size] do
      let address := buffer.base + 4 * i
      let value := buffer.cells[i]!
      if let some old := memory[address]? then
        if old.toBits != value.toBits then
          throw s!"overlapping buffers disagree at address {address}"
      memory := memory.insert address value
  return memory

private def readCell (memory : Memory) (address : Nat) : Except String Float32 := do
  if address % 4 != 0 then throw s!"unaligned global address {address}"
  let some value := memory[address]? | throw s!"unmapped global address {address}"
  return value

private def environment (cfg : Config) (block thread : Nat) : Env :=
  { ctaid := BitVec.ofNat 32 block, ntid := BitVec.ofNat 32 cfg.threads, tid := BitVec.ofNat 32 thread
    param64 := fun i => match cfg.args[i]? with | some (.u64 v) => v | _ => 0
    param32 := fun i => match cfg.args[i]? with | some (.u32 v) => v | _ => 0
    paramF32 := fun i => match cfg.args[i]? with | some (.f32 v) => v | _ => 0 }

private structure State where
  memory : Memory
  trace : Array Access := #[]
  fuel : Nat

private def runThread (code : Array Instr) (bytes : Nat) (env : Env) (block thread : Nat)
    (t : Thread) (state : State) (fuel : Nat) : Except String State := do
  if t.done then return { state with fuel }
  match fuel with
  | 0 => throw "step budget exhausted"
  | fuel + 1 =>
    let some instr := code[t.pc]? | throw "thread fell off the entry without ret"
    let some act := exec bytes env t instr
      | throw s!"unsupported address operand or invalid local access in thread ({block},{thread}) at pc {t.pc}"
    match act with
    | .next next => runThread code bytes env block thread next state fuel
    | .load addr next =>
      let address := addr.toNat
      let value ← readCell state.memory address
      let access : Access := { block, thread, address, write := false }
      runThread code bytes env block thread (next value) { state with trace := state.trace.push access } fuel
    | .store addr value next =>
      let address := addr.toNat
      let _ ← readCell state.memory address
      let access : Access := { block, thread, address, write := true }
      runThread code bytes env block thread next
        { state with memory := state.memory.insert address value, trace := state.trace.push access } fuel

private def checkTrace (trace : Array Access) : Except String Unit := do
  let mut writers : Std.HashMap Nat Access := {}
  for access in trace do
    if access.write && !writers.contains access.address then
      writers := writers.insert access.address access
  -- If any writer has a conflict, the first writer also has one with some different thread.
  for access in trace do
    if let some writer := writers[access.address]? then
      if access.block != writer.block || access.thread != writer.thread then
        let kind := if access.write then "write" else "read"
        throw s!"race at address {access.address}: thread ({writer.block},{writer.thread}) write and thread ({access.block},{access.thread}) {kind}"

/-- Executes the selected entry to completion, then checks the global access trace. -/
def run (source entry : String) (cfg : Config) : Except String Result := do
  if cfg.blocks == 0 || cfg.threads == 0 || cfg.threads > 1024 || cfg.blocks * cfg.threads > 4096 then
    throw "bad launch size: positive dimensions, at most 1024 threads per block and 4096 total"
  if cfg.steps > 100000 then throw "step budget exceeds 100000"
  let (bytes, code) ← readEntry source entry cfg.args
  let memory ← mapBuffers cfg.buffers
  let mut state : State := { memory, fuel := cfg.steps }
  for block in [:cfg.blocks] do
    for thread in [:cfg.threads] do
      state ← runThread code bytes (environment cfg block thread) block thread Thread.start state state.fuel
  checkTrace state.trace
  let buffers ← cfg.buffers.mapM fun buffer =>
    buffer.cells.mapIdxM fun i _ => readCell state.memory (buffer.base + 4 * i)
  return { buffers, trace := state.trace }

end PTXModel.EmittedLaunch
