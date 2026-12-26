-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Lean.Data.Json
import SPIRVModel.Emit

open Lean SPIRVModel

private def toWord (n : Nat) : Except String UInt32 :=
  if n < UInt32.size then .ok n.toUInt32 else .error "expected u32 inputs"

private def runCase (body : Expr) (inputs : Array Nat × Array Nat) : Except String (Array Nat) := do
  let (a, b) := inputs
  if a.size != b.size then throw "input lengths differ"
  let some out := dispatch body (← a.mapM toWord) (← b.mapM toWord) a.size
    | throw "invalid dispatch"
  return out.map UInt32.toNat

def main (args : List String) : IO Unit := do
  let usage := IO.userError "usage: spirv-cosim (emit|run) (add|sub|mul)"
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
