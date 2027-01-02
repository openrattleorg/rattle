-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0

import Wasm

namespace WasmTest

open Wasm

/-! Kernel-checked validation tests (`by decide`) covering type checking,
polymorphic stack typing, alignment bounds, immutable globals, duplicate
exports, and start function signatures. -/

def isValid (m : Module) : Bool :=
  match validateModule m with
  | .ok () => true
  | .error _ => false

-- Valid: `(i32, i32) -> i32 { local.get 0; local.get 1; i32.add }`
def addMod : Module := {
  types := [{ params := [.i32, .i32], results := [.i32] }]
  funcs := [{ typeIdx := 0, locals := [], body := [.localGet 0, .localGet 1, .i32Bin .add] }]
  exports := [{ name := "add", desc := .func 0 }]
}

theorem validAddMod : isValid addMod = true := by decide

-- Invalid: stack underflow (`i32.add` with only 1 operand)
def underflowMod : Module := {
  types := [{ params := [.i32], results := [.i32] }]
  funcs := [{ typeIdx := 0, locals := [], body := [.localGet 0, .i32Bin .add] }]
}

theorem invalidUnderflow : isValid underflowMod = false := by decide

-- Invalid: return type mismatch (`i64.const` for `i32` result)
def mismatchMod : Module := {
  types := [{ params := [], results := [.i32] }]
  funcs := [{ typeIdx := 0, locals := [], body := [.i64Const 1] }]
}

theorem invalidMismatch : isValid mismatchMod = false := by decide

-- Valid: polymorphic stack after `unreachable` satisfies any return type
def polyUnreachableMod : Module := {
  types := [{ params := [], results := [.i32] }]
  funcs := [{ typeIdx := 0, locals := [], body := [.unreachable, .i32Bin .add] }]
}

theorem validPolyUnreachable : isValid polyUnreachableMod = true := by decide

-- Invalid: memory alignment larger than natural alignment (`i32.load align=3`)
def badAlignMod : Module := {
  types := [{ params := [], results := [.i32] }]
  mems := [{ min := 1, max := none }]
  funcs := [{ typeIdx := 0, locals := [], body := [.i32Const 0, .i32Load { align := 3, offset := 0 }] }]
}

theorem invalidBadAlign : isValid badAlignMod = false := by decide

-- Invalid: `global.set` on an immutable global
def immutableGlobalSetMod : Module := {
  types := [{ params := [], results := [] }]
  globals := [{ gt := { valType := .i32, mutable := false }, init := [.i32Const 7] }]
  funcs := [{ typeIdx := 0, locals := [], body := [.i32Const 9, .globalSet 0] }]
}

theorem invalidImmutableGlobalSet : isValid immutableGlobalSetMod = false := by decide

-- Invalid: duplicate export names
def dupExportMod : Module := {
  types := [{ params := [], results := [] }]
  funcs := [{ typeIdx := 0, locals := [], body := [] }]
  exports := [
    { name := "f", desc := .func 0 },
    { name := "f", desc := .func 0 }
  ]
}

theorem invalidDupExport : isValid dupExportMod = false := by decide

-- Invalid: start function with non-empty result
def badStartMod : Module := {
  types := [{ params := [], results := [.i32] }]
  funcs := [{ typeIdx := 0, locals := [], body := [.i32Const 0] }]
  start := some 0
}

theorem invalidBadStart : isValid badStartMod = false := by decide

-- Invalid: `if` returning `i32` with empty `else` branch
def badIfNoElseMod : Module := {
  types := [{ params := [.i32], results := [.i32] }]
  funcs := [{
    typeIdx := 0
    locals := []
    body := [.localGet 0, .if_ (.val .i32) [.i32Const 1] []]
  }]
}

theorem invalidIfNoElse : isValid badIfNoElseMod = false := by decide

-- Invalid: `br_table` targeting labels with different arities
def badBrTableMod : Module := {
  types := [{ params := [.i32], results := [.i32] }]
  funcs := [{
    typeIdx := 0
    locals := []
    body := [
      .block .empty [
        .localGet 0,
        .brTable [0] 1
      ],
      .i32Const 0
    ]
  }]
}

theorem invalidBrTableArity : isValid badBrTableMod = false := by decide

end WasmTest
