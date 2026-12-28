-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedSaxpyProof
meta import PTXModel.EmittedSaxpyProof

/-! Launches of `saxpy` that run in the model, so that its definitions and the theorem's hypotheses say something. -/

@[expose] public section

namespace PTXModel.Emitted.Saxpy

/-- Three numbers in two blocks of two threads, so one thread finds nothing to do. -/
def small : Launch :=
  { a := 2, x := 0, y := 0x100, n := 3, blocks := 2, threads := 2 }

/-- `1, 2, 3` at `x`, `10, 20, 30` at `y`, and `-1` everywhere else. -/
def smallMemory : Global := fun c =>
  if c = 0 then 1 else if c = 4 then 2 else if c = 8 then 3 else
  if c = 0x100 then 10 else if c = 0x104 then 20 else if c = 0x108 then 30 else -1

/-- The threads take turns, one instruction each, and one is scheduled that the grid doesn't have. -/
def roundRobin : List (Nat × Nat) :=
  (List.replicate 50 [(0, 0), (0, 1), (1, 0), (1, 1), (7, 0)]).flatten

/-- The four cells from `y` after the run, as bits, and which threads have returned. -/
def result (l : Launch) : Option (List UInt32 × List Bool) :=
  ((kernel l).run (fun _ => true) roundRobin (Elementwise.Config.start smallMemory)).map fun c =>
    ([0x100, 0x104, 0x108, 0x10c].map fun x => (c.mem x).toBits,
     [(0, 0), (0, 1), (1, 0), (1, 1), (7, 0)].map fun p => (c.threads p.1 p.2).done)

#guard result small =
  some ([(12 : Float32).toBits, (24 : Float32).toBits, (36 : Float32).toBits, (-1 : Float32).toBits],
    [true, true, true, true, false])

-- With `x` and `y` the same array, `y` becomes `a * y + y`.
#guard result { small with x := 0x100 } =
  some ([(30 : Float32).toBits, (60 : Float32).toBits, (90 : Float32).toBits, (-1 : Float32).toBits],
    [true, true, true, true, false])

end PTXModel.Emitted.Saxpy
