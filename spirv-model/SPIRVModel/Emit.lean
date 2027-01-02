-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import SPIRVModel.Kernel

namespace SPIRVModel

def IntOp.instruction : IntOp → String
  | .iadd => "OpIAdd"
  | .isub => "OpISub"
  | .imul => "OpIMul"

private abbrev Emitter := StateT (Array String) (Except String)

/-- Each instruction defines one fresh SSA result in the guarded block. -/
private def emit (instruction : String) : Emitter String := do
  let id := s!"%v{(← get).size}"
  modify (·.push (id ++ " = " ++ instruction))
  return id

private def emitExpr : Expr → Emitter String
  | .globalX => pure "%x"
  | .load buffer .globalX => do
    let src := match buffer with | .a => "%a" | .b => "%b"
    let ptr ← emit s!"OpAccessChain %wordPtr {src} %zero %x"
    emit s!"OpLoad %uint {ptr}"
  | .load .. => throw "shader loads require GlobalInvocationId.x as the index"
  | .binary op lhs rhs => do
    let l ← emitExpr lhs
    let r ← emitExpr rhs
    emit s!"{op.instruction} %uint {l} {r}"

/-- The output length guards only the invocation index. Each input used by
the shader must have at least as many words as the output. -/
def assembly (body : Expr) : Except String String := do
  let (value, instructions) ← (emitExpr body).run #[]
  let code := String.intercalate "\n" instructions.toList
  return s!"OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main \"main\" %gid
OpExecutionMode %main LocalSize {localSize} 1 1
OpDecorate %gid BuiltIn GlobalInvocationId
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
%void = OpTypeVoid
%fn = OpTypeFunction %void
%bool = OpTypeBool
%uint = OpTypeInt 32 0
%zero = OpConstant %uint 0
%uvec3 = OpTypeVector %uint 3
%inputPtr = OpTypePointer Input %uvec3
%gid = OpVariable %inputPtr Input
%words = OpTypeRuntimeArray %uint
%block = OpTypeStruct %words
%blockPtr = OpTypePointer StorageBuffer %block
%wordPtr = OpTypePointer StorageBuffer %uint
%a = OpVariable %blockPtr StorageBuffer
%b = OpVariable %blockPtr StorageBuffer
%out = OpVariable %blockPtr StorageBuffer
%main = OpFunction %void None %fn
%entry = OpLabel
%id = OpLoad %uvec3 %gid
%x = OpCompositeExtract %uint %id 0
%n = OpArrayLength %uint %out 0
%active = OpULessThan %bool %x %n
OpSelectionMerge %end None
OpBranchConditional %active %work %end
%work = OpLabel
{code}
%dst = OpAccessChain %wordPtr %out %zero %x
OpStore %dst {value}
OpBranch %end
%end = OpLabel
OpReturn
OpFunctionEnd"

end SPIRVModel
