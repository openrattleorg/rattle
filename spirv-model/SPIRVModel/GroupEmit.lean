-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import SPIRVModel.Emit
import SPIRVModel.Group

/-! The kernels of `Group.lean` as SPIR-V assembly for Vulkan 1.1.

The shader checks nothing. What the model refuses (a race, an index outside its memory, a load of something never
stored) is undefined in the shader, so `check` has to accept a dispatch before a driver runs it. -/

namespace SPIRVModel.Group

private structure Body where
  lines : Array String := #[]
  /-- One more than the highest register. -/
  registers : Nat := 0
  /-- Every number that the code needs as an OpConstant. -/
  constants : List UInt32 := []
  labels : Nat := 0

private abbrev Emitter := StateT Body (Except String)

private def line (text : String) : Emitter Unit := modify fun body => { body with lines := body.lines.push text }

private def result (instruction : String) : Emitter String := do
  let id := s!"%v{(← get).lines.size}"
  line s!"{id} = {instruction}"
  return id

private def register (index : Nat) : Emitter String := do
  modify fun body => { body with registers := max body.registers (index + 1) }
  return s!"%r{index}"

private def constant (value : UInt32) : Emitter String := do
  modify fun body => if value ∈ body.constants then body else { body with constants := value :: body.constants }
  return s!"%c{value}"

private def emitValue : Value → Emitter String
  | .const value => constant value
  | .reg index => do result s!"OpLoad %uint {← register index}"
  | .localX => pure "%local"
  | .workgroup => pure "%group"
  | .globalX => pure "%global"
  | .binary op lhs rhs => do
    let l ← emitValue lhs
    let r ← emitValue rhs
    result s!"{op.instruction} %uint {l} {r}"

private def pointer (sharedWords : Nat) (place : Place) (index : Value) : Emitter String := do
  let word ← emitValue index
  match place with
  | .a => result s!"OpAccessChain %wordPtr %a {← constant 0} {word}"
  | .b => result s!"OpAccessChain %wordPtr %b {← constant 0} {word}"
  | .output => result s!"OpAccessChain %wordPtr %out {← constant 0} {word}"
  | .shared =>
    if sharedWords = 0 then throw "the kernel has no shared memory"
    result s!"OpAccessChain %sharedWordPtr %shared {word}"

private def writable : Place → Emitter Unit
  | .a | .b => throw "the input buffers are read-only"
  | .output | .shared => pure ()

private def AtomicOp.instruction : AtomicOp → String
  | .add => "OpAtomicIAdd"
  | .min => "OpAtomicUMin"
  | .max => "OpAtomicUMax"
  | .and => "OpAtomicAnd"
  | .or => "OpAtomicOr"
  | .xor => "OpAtomicXor"
  | .exchange => "OpAtomicExchange"

/-- Scopes: 1 is Device, 2 is Workgroup. Memory semantics: 0 is none, 0x148 is AcquireRelease (8) for storage buffers
(0x40) and for shared memory (0x100). -/
private def emitCode (sharedWords : Nat) : Code → Emitter Unit
  | .done => pure ()
  | .load to place index next => do
    let value ← result s!"OpLoad %uint {← pointer sharedWords place index}"
    line s!"OpStore {← register to} {value}"
    emitCode sharedWords next
  | .store place index value next => do
    writable place
    let word ← pointer sharedWords place index
    line s!"OpStore {word} {← emitValue value}"
    emitCode sharedWords next
  | .atomic to op place index value next => do
    writable place
    let word ← pointer sharedWords place index
    let operand ← emitValue value
    let old ← result s!"{op.instruction} %uint {word} {← constant 1} {← constant 0} {operand}"
    line s!"OpStore {← register to} {old}"
    emitCode sharedWords next
  | .compareExchange to place index expected value next => do
    writable place
    let word ← pointer sharedWords place index
    let comparator ← emitValue expected
    let new ← emitValue value
    let none ← constant 0
    let old ← result s!"OpAtomicCompareExchange %uint {word} {← constant 1} {none} {none} {new} {comparator}"
    line s!"OpStore {← register to} {old}"
    emitCode sharedWords next
  | .barrier _ next => do
    let workgroup ← constant 2
    line s!"OpControlBarrier {workgroup} {workgroup} {← constant 0x148}"
    emitCode sharedWords next
  | .whenBelow lhs rhs body next => do
    let l ← emitValue lhs
    let r ← emitValue rhs
    let below ← result s!"OpULessThan %bool {l} {r}"
    let label := (← get).labels
    modify fun body => { body with labels := label + 1 }
    line s!"OpSelectionMerge %after{label} None"
    line s!"OpBranchConditional {below} %then{label} %after{label}"
    line s!"%then{label} = OpLabel"
    emitCode sharedWords body
    line s!"OpBranch %after{label}"
    line s!"%after{label} = OpLabel"
    emitCode sharedWords next

/-- `%out` is Coherent because invocations may pass values to each other through it: without that, a store
isn't promised to be visible to the others after a barrier. Shared memory needs no such mark. -/
private def prelude : String := s!"OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main \"main\" %localId %groupId %globalId
OpExecutionMode %main LocalSize {localSize} 1 1
OpDecorate %localId BuiltIn LocalInvocationId
OpDecorate %groupId BuiltIn WorkgroupId
OpDecorate %globalId BuiltIn GlobalInvocationId
OpDecorate %words ArrayStride 4
OpMemberDecorate %block 0 Offset 0
OpDecorate %block Block
OpDecorate %a DescriptorSet 0
OpDecorate %a Binding 0
OpDecorate %a NonWritable
OpDecorate %b DescriptorSet 0
OpDecorate %b Binding 1
OpDecorate %b NonWritable
OpDecorate %out DescriptorSet 0
OpDecorate %out Binding 2
OpDecorate %out Coherent
%void = OpTypeVoid
%fn = OpTypeFunction %void
%bool = OpTypeBool
%uint = OpTypeInt 32 0
%uvec3 = OpTypeVector %uint 3
%inputPtr = OpTypePointer Input %uvec3
%localId = OpVariable %inputPtr Input
%groupId = OpVariable %inputPtr Input
%globalId = OpVariable %inputPtr Input
%words = OpTypeRuntimeArray %uint
%block = OpTypeStruct %words
%blockPtr = OpTypePointer StorageBuffer %block
%wordPtr = OpTypePointer StorageBuffer %uint
%registerPtr = OpTypePointer Function %uint
%a = OpVariable %blockPtr StorageBuffer
%b = OpVariable %blockPtr StorageBuffer
%out = OpVariable %blockPtr StorageBuffer"

def assembly (kernel : Kernel) : Except String String := do
  let ((), body) ← (emitCode kernel.sharedWords kernel.code).run {}
  let constants := body.constants.map fun value => s!"%c{value} = OpConstant %uint {value}"
  let shared := if kernel.sharedWords = 0 then [] else [
    s!"%sharedSize = OpConstant %uint {kernel.sharedWords}",
    "%sharedWords = OpTypeArray %uint %sharedSize",
    "%sharedPtr = OpTypePointer Workgroup %sharedWords",
    "%sharedWordPtr = OpTypePointer Workgroup %uint",
    "%shared = OpVariable %sharedPtr Workgroup"]
  let registers := (List.range body.registers).map fun index => s!"%r{index} = OpVariable %registerPtr Function"
  return String.intercalate "\n" ([prelude] ++ constants ++ shared ++
    ["%main = OpFunction %void None %fn", "%entry = OpLabel"] ++ registers ++
    ["%localAll = OpLoad %uvec3 %localId", "%local = OpCompositeExtract %uint %localAll 0",
     "%groupAll = OpLoad %uvec3 %groupId", "%group = OpCompositeExtract %uint %groupAll 0",
     "%globalAll = OpLoad %uvec3 %globalId", "%global = OpCompositeExtract %uint %globalAll 0"] ++
    body.lines.toList ++ ["OpReturn", "OpFunctionEnd"])

#guard (assembly (groupSum 32)).isOk
-- A driver on a processor gives the right results without the memory semantics or Coherent too, so this holds them.
#guard
  match assembly ⟨0, .barrier 0 .done⟩ with
  | .ok text =>
    let lines := text.splitOn "\n"
    ["OpDecorate %out Coherent", "OpControlBarrier %c2 %c2 %c328", "%c2 = OpConstant %uint 2",
      "%c328 = OpConstant %uint 328"].all lines.contains
  | .error _ => false
#guard !(assembly ⟨0, .load 0 .shared (.const 0) .done⟩).isOk
#guard !(assembly ⟨0, .store .a (.const 0) (.const 1) .done⟩).isOk
#guard !(assembly ⟨0, .atomic 0 .add .b (.const 0) (.const 1) .done⟩).isOk
#guard !(assembly ⟨0, .compareExchange 0 .a (.const 0) (.const 0) (.const 1) .done⟩).isOk

end SPIRVModel.Group
