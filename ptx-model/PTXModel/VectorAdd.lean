-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Interp

@[expose] public section

namespace PTXModel

/-- Initial registers for one thread. The three vectors are contiguous in global memory. -/
def initialRegs (count index : UInt32) : Regs :=
  [ (.aPtr, .u32 0)
  , (.bPtr, .u32 (count * 4))
  , (.outPtr, .u32 (count * 8))
  , (.index, .u32 index)
  , (.count, .u32 count)
  , (.offset, .u32 0)
  , (.aAddr, .u32 0)
  , (.bAddr, .u32 0)
  , (.outAddr, .u32 0)
  , (.aValue, .f32 0)
  , (.bValue, .f32 0)
  , (.sum, .f32 0)
  , (.p, .boolean false) ]

/-- A bounds-checked, straight-line body with one conditional branch around it. -/
def vectorAddCode : List Instr :=
  [ .mulU32Imm .offset .index 4
  , .addU32 .aAddr .aPtr .offset
  , .addU32 .bAddr .bPtr .offset
  , .addU32 .outAddr .outPtr .offset
  , .setpGeU32 .p .index .count
  , .braIf .p 10
  , .ldGlobalF32 .aValue .aAddr
  , .ldGlobalF32 .bValue .bAddr
  , .addF32 .sum .aValue .bValue
  , .stGlobalF32 .outAddr .sum
  , .ret ]

/-- Run one thread with fresh registers and the supplied shared memory. -/
def runThread (code : List Instr) (count index : UInt32) (mem : Memory) (fuel : Nat) : Option Memory :=
  let state : State :=
    { regs := initialRegs count index
      mem := mem
      pc := 0
      halted := false }
  runMemory code state fuel

/-- Compose threads sequentially, threading their shared global memory through the run. -/
def runThreads (code : List Instr) (indices : List UInt32) (count : UInt32)
    (mem : Memory) (fuel : Nat) : Option Memory :=
  match indices with
  | [] => some mem
  | index :: rest => do
      let next ← runThread code count index mem fuel
      runThreads code rest count next fuel

/-- Run the minimal vector-add kernel over the requested thread indices. -/
def runVectorAdd (indices : List UInt32) (count : UInt32) (mem : Memory) (fuel : Nat) : Option Memory :=
  runThreads vectorAddCode indices count mem fuel

end PTXModel
