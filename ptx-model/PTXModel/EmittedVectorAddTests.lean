-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedVectorAddProof
meta import PTXModel.EmittedVectorAddProof

/-! A launch of `vector_add` that runs in the model, so that its definitions say something. -/

@[expose] public section

namespace PTXModel.Emitted.VectorAdd

/-- Three numbers, in two blocks of two threads, so one thread finds nothing to do. -/
def small : Launch :=
  { a := 0, b := 0x100, out := 0x200, n := 3, blocks := 2, threads := 2 }

/-- `1, 2, 3` at `a`, `10, 20, 30` at `b`, and `-1` everywhere else. -/
def smallMemory : Mem := fun x =>
  if x = 0 then 1 else if x = 4 then 2 else if x = 8 then 3 else
  if x = 0x100 then 10 else if x = 0x104 then 20 else if x = 0x108 then 30 else -1

/-- The threads take turns, one instruction each. -/
def roundRobin : List (Nat × Nat) :=
  (List.replicate 45 [(0, 0), (0, 1), (1, 0), (1, 1)]).flatten

/-- The four cells from `out` after the run, as bits, with 1 for each thread that returned. -/
def smallResult : Option (List UInt32 × List Bool) :=
  (Config.run small (fun _ => true) roundRobin (Config.start smallMemory)).map fun c =>
    ([0x200, 0x204, 0x208, 0x20c].map fun x => (c.mem x).toBits,
     [(0, 0), (0, 1), (1, 0), (1, 1)].map fun p => (c.threads p.1 p.2).done)

#guard smallResult =
  some ([(11 : Float32).toBits, (22 : Float32).toBits, (33 : Float32).toBits, (-1 : Float32).toBits],
    [true, true, true, true])

end PTXModel.Emitted.VectorAdd
