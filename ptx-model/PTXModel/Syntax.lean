-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import Init.Data.Float.Float32

@[expose] public section

namespace PTXModel

/-- Registers used by the small vector-add kernel. -/
inductive Reg
  | aPtr | bPtr | outPtr | index | count | offset
  | aAddr | bAddr | outAddr
  | aValue | bValue | sum | p
deriving DecidableEq

/-- Values stored in the minimal register file. -/
inductive Value
  | u32 (n : UInt32)
  | f32 (x : Float32)
  | boolean (b : Bool)
deriving DecidableEq

/-- An association list keeps the register file small and executable. -/
abbrev Regs := List (Reg × Value)

def getReg (regs : Regs) (r : Reg) : Value :=
  match regs with
  | [] => .u32 0
  | (r', v) :: rest =>
    if r = r' then v else getReg rest r

def setReg (r : Reg) (v : Value) (regs : Regs) : Regs :=
  match regs with
  | [] => [(r, v)]
  | (r', old) :: rest =>
    if r = r' then (r, v) :: rest
    else (r', old) :: setReg r v rest

def getU32 (regs : Regs) (r : Reg) : Option UInt32 :=
  match getReg regs r with
  | .u32 n => some n
  | _ => none

def getF32 (regs : Regs) (r : Reg) : Option Float32 :=
  match getReg regs r with
  | .f32 x => some x
  | _ => none

def getBool (regs : Regs) (r : Reg) : Option Bool :=
  match getReg regs r with
  | .boolean b => some b
  | _ => none

/-- Instructions in the deliberately small PTX subset. -/
inductive Instr
  | ldGlobalF32 (dst addr : Reg)
  | stGlobalF32 (addr src : Reg)
  | addF32 (dst lhs rhs : Reg)
  | addU32 (dst lhs rhs : Reg)
  | mulU32Imm (dst src : Reg) (imm : UInt32)
  | setpGeU32 (dst lhs rhs : Reg)
  | braIf (cond : Reg) (target : Nat)
  | ret
deriving DecidableEq

end PTXModel
