-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

import PTXModel.EmittedLaunch
meta import PTXModel.EmittedLaunch

namespace PTXModel.EmittedLaunch

private def saved := include_str "../emitted/vector_add.ptx"

private def vector (blocks threads : Nat) (a b out : Array Float32) : Config :=
  { blocks, threads, steps := 500
    args := #[.u64 256, .u64 512, .u64 768, .u32 (BitVec.ofNat 32 a.size)]
    buffers := #[⟨256, a⟩, ⟨512, b⟩, ⟨768, out⟩] }

private def errorIs (result : Except String Result) (message : String) : Bool :=
  match result with
  | .error actual => actual == message
  | .ok _ => false

private def errorStarts (result : Except String Result) (start : String) : Bool :=
  match result with
  | .error actual => actual.startsWith start
  | .ok _ => false

private def sums (cfg : Config) (expected : Array Float32) : Bool :=
  match run saved "vector_add" cfg, cfg.buffers[0]? with
  | .ok r, some input =>
    r.buffers[2]? == some expected &&
    r.trace.filter (·.write) == (Array.range input.cells.size).map (fun i =>
      { block := i / cfg.threads, thread := i % cfg.threads, address := 768 + 4 * i, write := true }) &&
    r.trace.size == 3 * input.cells.size
  | _, _ => false

#guard sums (vector 1 1 #[2] #[3] #[0]) #[5]
#guard sums (vector 1 4 #[1, 2, 3, 4] #[10, 20, 30, 40] #[0, 0, 0, 0]) #[11, 22, 33, 44]
#guard sums (vector 2 4 #[1, 2, 3, 4, 5] #[10, 20, 30, 40, 50] #[0, 0, 0, 0, 0, -1]) #[11, 22, 33, 44, 55, -1]
#guard sums (vector 1 4 #[] #[] #[-1]) #[-1]

private def renamed := saved.replace "vector_add" "vector_param_add"
private def renameCase := vector 2 2 #[1, 2, 3] #[10, 20, 30] #[0, 0, 0]

private def keepsLaunch (entry : String) : Bool :=
  match run saved "vector_add" renameCase, run (saved.replace "vector_add" entry) entry renameCase with
  | .ok plain, .ok named => plain.buffers == named.buffers && plain.trace == named.trace
  | _, _ => false

#guard keepsLaunch "vector_param_add"
#guard keepsLaunch "vector_param"

-- Check both the declarations and the load operands against the entry ABI.
#guard errorStarts (run (renamed.replace "vector_param_add_param_0" "other_param_0")
  "vector_param_add" renameCase) "wrong parameters: expected the declared entry ABI"
#guard (["other_param_0", "_param_0", "vector_param_add_param_1_0", "vector_param_add_param_00",
    "vector_param_add_param_", "vector_param_add_param_4"].all fun name =>
  errorStarts (run (renamed.replace "[vector_param_add_param_0]" s!"[{name}]") "vector_param_add"
    renameCase) "wrong parameters")
#guard (["x_param_", "x_param_1_0", "x_param_00", "x_param_+1", "x_param_-1", "0"].all
  fun name => (PTXModel.Emitted.parameter name).isNone)
#guard PTXModel.Emitted.parameter "vector_param_add_param_10" == some 10
#guard PTXModel.Emitted.parameter "vector_param_param_10" == some 10
-- The suffix reader gives the index. The launch reader checks the full ABI name.
#guard PTXModel.Emitted.parameter "_param_0" == some 0

private def sameStore := saved.replace "st.f32 [%rd22], %f2;" "st.f32 [%rd18], %f2;"

#guard errorIs (run sameStore "vector_add" (vector 2 1 #[2, 2] #[3, 3] #[0]))
  "race at address 768: thread (0,0) write and thread (1,0) write"
#guard errorIs (run sameStore "vector_add" (vector 1 2 #[2, 2] #[3, 3] #[0]))
  "race at address 768: thread (0,0) write and thread (0,1) write"

private def probe (body : String) : String :=
  ".version 8.0\n.target sm_70\n.address_size 64\n.visible .entry probe(\n.param .u64 probe_param_0\n)\n{\n" ++
  ".reg .u64 %rd<1>;\n.reg .f32 %f<1>;\n.reg .u32 %r<2>;\n.reg .pred %p<1>;\n" ++
  "ld.param.u64 %rd0, [probe_param_0];\n" ++ body ++ "\nret;\n}\n"

private def sample : Config :=
  { blocks := 1, threads := 2, steps := 50, args := #[.u64 0x100000100], buffers := #[⟨0x100000100, #[7]⟩] }

private def load := "ld.f32 %f0, [%rd0];"
private def store := "st.f32 [%rd0], %f0;"

private def branchOnTid (zero positive : String) : String :=
  "mov.u32 %r0, %ctaid.x;\nmov.u32 %r1, %tid.x;\nsetp.lt.u32 %p0, %r0, %r1;\n@!%p0 bra L0;\n" ++
  positive ++ "\nbra L1;\nL0:\n" ++ zero ++ "\nL1:"

#guard errorIs (run (probe (branchOnTid load store)) "probe" sample)
  "race at address 4294967552: thread (0,1) write and thread (0,0) read"
#guard errorIs (run (probe (branchOnTid store load)) "probe" sample)
  "race at address 4294967552: thread (0,0) write and thread (0,1) read"
#guard (match run (probe load) "probe" sample with
  | .ok r => r.buffers == #[#[7]] && r.trace == #[
      ⟨0, 0, 0x100000100, false⟩, ⟨0, 1, 0x100000100, false⟩]
  | .error _ => false)
#guard (match run (probe (load ++ "\n" ++ store)) "probe" { sample with threads := 1 } with
  | .ok r => r.buffers == #[#[7]] && r.trace == #[
      ⟨0, 0, 0x100000100, false⟩, ⟨0, 0, 0x100000100, true⟩]
  | .error _ => false)

-- The upper halves of the addresses distinguish these two locations.
#guard (match run saved "vector_add"
    { vector 1 2 #[2, 2] #[3, 3] #[0, 0] with
      args := #[.u64 0x1000002fc, .u64 512, .u64 768, .u32 2]
      buffers := #[⟨0x1000002fc, #[2, 2]⟩, ⟨512, #[3, 3]⟩, ⟨768, #[0, 0]⟩] } with
  | .ok r => r.buffers[2]? == some #[5, 5]
  | .error _ => false)

-- An overlapping view shares the data and the final writes, with bit-exact initialization.
#guard (match run (probe store) "probe"
    { sample with threads := 1, buffers := #[⟨0x1000000fc, #[1, 7]⟩, ⟨0x100000100, #[7, 8]⟩] } with
  | .ok r => r.buffers == #[#[1, 0], #[0, 8]]
  | .error _ => false)
#guard errorStarts (run (probe load) "probe"
    { sample with buffers := #[⟨0x100000100, #[0]⟩, ⟨0x100000100, #[Float32.ofBits 0x80000000]⟩] })
  "overlapping buffers disagree"
#guard errorIs (run saved "vector_add"
    { vector 1 2 #[2, 2] #[3, 0] #[0, 0] with
      args := #[.u64 256, .u64 764, .u64 768, .u32 2]
      buffers := #[⟨256, #[2, 2]⟩, ⟨764, #[3, 0]⟩, ⟨768, #[0, 0]⟩] })
  "race at address 768: thread (0,0) write and thread (0,1) read"

#guard errorIs (run (probe "bar.sync 0;") "probe" sample) "unsupported instruction: bar.sync 0;"
#guard errorStarts (run (probe "ld.f32 %f0, %rd0;") "probe" sample) "unsupported instruction"
#guard errorStarts (run (probe "ld.f32 %f1, [%rd0];") "probe" sample) "unsupported instruction"
#guard errorStarts (run (probe "ld.f32 %f00, [%rd0];") "probe" sample) "unsupported instruction"
#guard errorStarts (run (probe "add.u64 %rd0, %rd0, 010;") "probe" sample) "unsupported instruction"
#guard errorStarts (run (probe ".shared .b8 s[8];") "probe" sample) "unsupported instruction"
#guard errorIs (run (probe load) "absent" sample) "wrong entry"
#guard errorStarts (run (probe load) "probe" { sample with args := #[.u32 0] }) "wrong parameters"
#guard errorStarts (run ((probe load).replace "[probe_param_0]" "[other_param_0]") "probe" sample) "wrong parameters"
#guard errorStarts (run (probe load) "probe" { sample with blocks := 0 }) "bad launch size"
#guard errorStarts (run (probe load) "probe" { sample with threads := 1025 }) "bad launch size"
#guard errorStarts (run (probe load) "probe" { sample with args := #[.u64 0x100000101] }) "unaligned global address"
#guard errorStarts (run (probe load) "probe" { sample with buffers := #[⟨0x100000101, #[7]⟩] }) "unaligned buffer base"
#guard errorStarts (run (probe store) "probe" { sample with args := #[.u64 0x100000104] }) "unmapped global address"
#guard errorStarts (run (probe load) "probe" { sample with buffers := #[⟨2^64 - 4, #[0, 0]⟩] })
  "buffer extends outside the 64-bit address space"
#guard errorIs (run (probe "L0:\nbra L0;") "probe" sample) "step budget exhausted"
#guard errorIs (run ((probe load).replace "ret;" "") "probe" sample) "thread fell off the entry without ret"
#guard errorIs (run (probe load) "probe" { sample with steps := 5 }) "step budget exhausted"
#guard (match run (probe load) "probe" { sample with steps := 6 } with
  | .ok r => r.trace.size == 2
  | .error _ => false)

private def saxpy := include_str "../emitted/saxpy.ptx"

#guard (match run saxpy "saxpy"
    { blocks := 1, threads := 2, steps := 100, args := #[.f32 2, .u64 256, .u64 256, .u32 2]
      buffers := #[⟨256, #[1, 3]⟩] } with
  | .ok r => r.buffers == #[#[3, 9]]
  | .error _ => false)

/-- Exercises the program's exit status and JSON through its normal command line. -/
public def cliTest : IO Bool := do
  let exe ← IO.appPath
  let invoke (source : String) (args : Array String) :=
    IO.FS.withTempFile fun file path => do
      file.putStr source
      file.flush
      IO.Process.output { cmd := exe.toString, args := #["--emitted", path.toString] ++ args }
  let good ← invoke saved #["vector_add", "1", "1", "50", "u64:256,u64:512,u64:768,u32:1",
    "256:40000000", "512:40400000", "768:0"]
  let race ← invoke sameStore #["vector_add", "2", "1", "100", "u64:256,u64:512,u64:768,u32:2",
    "256:40000000,40000000", "512:40400000,40400000", "768:0"]
  return good.exitCode == 0 &&
    good.stdout.trimAscii.toString ==
      "{\"ok\":true,\"verdict\":\"this launch of this kernel showed no race in the model\",\"events\":3,\"buffers\":[[\"40000000\"],[\"40400000\"],[\"40a00000\"]]}" &&
    race.exitCode != 0 && race.stdout.trimAscii.toString ==
      "{\"ok\":false,\"error\":\"race at address 768: thread (0,0) write and thread (1,0) write\"}"

end PTXModel.EmittedLaunch
