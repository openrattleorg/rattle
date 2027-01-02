-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Lean.Data.Json
import SPIRVModel.Emit
import SPIRVModel.GroupKernels

open Lean SPIRVModel

private def toWord (n : Nat) : Except String UInt32 :=
  if n < UInt32.size then .ok n.toUInt32 else .error "expected u32 inputs"

private def runCase (body : Expr) (inputs : Array Nat × Array Nat) : Except String (Array Nat) := do
  let (a, b) := inputs
  if a.size != b.size then throw "input lengths differ"
  let some out := dispatch body (← a.mapM toWord) (← b.mapM toWord) a.size
    | throw "invalid dispatch"
  return out.map UInt32.toNat

private structure GroupCase where
  a : Array Nat
  b : Array Nat
  output : Array Nat
  groups : Nat
deriving FromJson

private def runGroups (kernel : Group.Kernel) (case : GroupCase) : Except String (Array Nat) := do
  match Group.check kernel (← case.a.mapM toWord) (← case.b.mapM toWord) (← case.output.mapM toWord) case.groups with
  | .ok run => return run.output.map UInt32.toNat
  | .error refusal => throw s!"refused: {repr refusal}"

private def groupMain (command name : String) : IO Unit := do
  let some (_, kernel) := Group.kernels.find? (·.1 == name) | throw (IO.userError s!"no kernel {name}")
  match command with
  | "emit" => IO.println (← IO.ofExcept (Group.assembly kernel))
  | "run" =>
    let json ← IO.ofExcept (Json.parse (← (← IO.getStdin).readToEnd))
    let cases ← IO.ofExcept (fromJson? (α := Array GroupCase) json)
    IO.println (toJson (← IO.ofExcept (cases.mapM (runGroups kernel)))).compress
  | _ => throw (IO.userError "usage: spirv-cosim group (emit|run) KERNEL")

def main (args : List String) : IO Unit := do
  let usage := IO.userError "usage: spirv-cosim [group] (emit|run) KERNEL, or spirv-cosim group list"
  match args with
  | ["group", "list"] => for (name, _) in Group.kernels do IO.println name
  | ["group", command, name] => groupMain command name
  | _ =>
    let [command, op] := args | throw usage
    let body ← match op with
      | "add" => pure vectorAdd
      | "sub" => pure (elementwise .isub)
      | "mul" => pure (elementwise .imul)
      | _ => throw usage
    match command with
    | "emit" => IO.println (← IO.ofExcept (assembly body))
    | "run" =>
      let json ← IO.ofExcept (Json.parse (← (← IO.getStdin).readToEnd))
      let cases ← IO.ofExcept (fromJson? (α := Array (Array Nat × Array Nat)) json)
      let results ← IO.ofExcept (cases.mapM (runCase body))
      IO.println (toJson results).compress
    | _ => throw usage
