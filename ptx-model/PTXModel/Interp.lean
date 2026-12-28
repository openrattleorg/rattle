-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Memory

@[expose] public section

namespace PTXModel

/-- A thread has private registers and program counter, plus shared global memory. -/
structure State where
  regs : Regs
  mem : Memory
  pc : Nat
  halted : Bool

/-- Look up an instruction without relying on a partial list operation. -/
def instructionAt : Nat → List Instr → Option Instr
  | 0, instr :: _ => some instr
  | n + 1, _ :: rest => instructionAt n rest
  | _, [] => none

/-- Execute one instruction. Invalid addresses and program counters fail with none.
`getReg` returns `.u32 0` for an absent register; a typed register access fails
only when the resulting value has the wrong type. -/
def step (code : List Instr) (s : State) : Option State := do
  let instr ← instructionAt s.pc code
  match instr with
  | .ret =>
      pure { s with halted := true }
  | .ldGlobalF32 dst addr =>
      let address ← getU32 s.regs addr
      let value ← loadF32 s.mem address
      pure { s with
        regs := setReg dst (.f32 value) s.regs
        pc := s.pc + 1 }
  | .stGlobalF32 addr src =>
      let address ← getU32 s.regs addr
      let value ← getF32 s.regs src
      let mem ← storeF32 s.mem address value
      pure { s with mem := mem, pc := s.pc + 1 }
  | .addF32 dst lhs rhs =>
      let left ← getF32 s.regs lhs
      let right ← getF32 s.regs rhs
      pure { s with
        regs := setReg dst (.f32 (left + right)) s.regs
        pc := s.pc + 1 }
  | .addU32 dst lhs rhs =>
      let left ← getU32 s.regs lhs
      let right ← getU32 s.regs rhs
      pure { s with
        regs := setReg dst (.u32 (left + right)) s.regs
        pc := s.pc + 1 }
  | .mulU32Imm dst src imm =>
      let value ← getU32 s.regs src
      pure { s with
        regs := setReg dst (.u32 (value * imm)) s.regs
        pc := s.pc + 1 }
  | .setpGeU32 dst lhs rhs =>
      let left ← getU32 s.regs lhs
      let right ← getU32 s.regs rhs
      pure { s with
        regs := setReg dst (.boolean (left >= right)) s.regs
        pc := s.pc + 1 }
  | .braIf cond target =>
      let take ← getBool s.regs cond
      if take then
        pure { s with pc := target }
      else
        pure { s with pc := s.pc + 1 }

/-- Run with a fuel bound. None means a fault or exhaustion; some means a normal `ret`. -/
def run (code : List Instr) (s : State) : Nat → Option State
  | 0 => none
  | fuel + 1 =>
    if s.halted then some s
    else do
      let next ← step code s
      run code next fuel

/-- The observable result of a run is its global memory. -/
def runMemory (code : List Instr) (s : State) (fuel : Nat) : Option Memory :=
  (run code s fuel).map fun state => state.mem

end PTXModel
