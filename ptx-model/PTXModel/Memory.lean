-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Syntax

@[expose] public section

namespace PTXModel

/-- A finite global memory of f32 cells. Addresses are byte addresses and must be 4-byte aligned. -/
abbrev Memory := List Float32

/-- Load one cell, returning none for an invalid index. -/
def loadCell : Nat → Memory → Option Float32
  | 0, x :: _ => some x
  | n + 1, _ :: rest => loadCell n rest
  | _, [] => none

/-- Store one cell without growing the memory. -/
def storeCell : Nat → Float32 → Memory → Option Memory
  | 0, value, _ :: rest => some (value :: rest)
  | 0, _, [] => none
  | n + 1, value, x :: rest => do
      let tail ← storeCell n value rest
      pure (x :: tail)
  | _, _, [] => none

/-- Convert an aligned byte address to a cell index. -/
def byteIndex (address : UInt32) : Option Nat :=
  let n := address.toNat
  if n % 4 = 0 then some (n / 4) else none

/-- `ld.global.f32`: aligned global load. -/
def loadF32 (mem : Memory) (address : UInt32) : Option Float32 := do
  let index ← byteIndex address
  loadCell index mem

/-- `st.global.f32`: aligned global store, with bounds checking. -/
def storeF32 (mem : Memory) (address : UInt32) (value : Float32) : Option Memory := do
  let index ← byteIndex address
  storeCell index value mem

end PTXModel
