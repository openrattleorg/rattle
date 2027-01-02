-- Copyright 2026 Open Rattle Contributors
-- SPDX-License-Identifier: Apache-2.0

import Wasm

namespace WasmTest

open Wasm

/-! Kernel-checked small-step execution tests (`by decide`) with hand-computed
results covering integer arithmetic, traps, structured control flow, loops,
recursion, indirect calls, linear memory, globals, and call stack exhaustion.

The stores and module instances are constructed directly so the kernel does not
have to reduce `validateModule`/`instantiate` loops for each theorem. -/

def runExport (store : Store) (mi : ModuleInst) (name : String) (args : List Val)
    (fuel : Nat := 200) (maxDepth : Nat := 64) : Option (List Val) :=
  match invokeExport store mi name args fuel maxDepth with
  | .ok _ res => some res
  | _ => none

def trapsOnExport (store : Store) (mi : ModuleInst) (name : String) (args : List Val)
    (expectedMsg : String) (fuel : Nat := 200) (maxDepth : Nat := 64) : Bool :=
  match invokeExport store mi name args fuel maxDepth with
  | .trap _ msg => msg == expectedMsg
  | _ => false

def ftII : FuncType := { params := [.i32, .i32], results := [.i32] }
def ftI : FuncType := { params := [.i32], results := [.i32] }
def ftVoid : FuncType := { params := [], results := [] }
def ftToI32 : FuncType := { params := [], results := [.i32] }

-- Arithmetic module: div_s, rem_s, rotl, clz, ctz, popcnt, extend8_s
def arithModInst : ModuleInst := {
  types := #[ftII, ftI]
  funcAddrs := #[0, 1, 2, 3, 4, 5, 6]
  exports := [
    { name := "div_s", val := .func 0 },
    { name := "rem_s", val := .func 1 },
    { name := "rotl", val := .func 2 },
    { name := "clz", val := .func 3 },
    { name := "ctz", val := .func 4 },
    { name := "popcnt", val := .func 5 },
    { name := "ext8s", val := .func 6 }
  ]
}

def arithStore : Store := {
  funcs := #[
    .wasm ftII arithModInst [] [.localGet 0, .localGet 1, .i32Bin .divS],
    .wasm ftII arithModInst [] [.localGet 0, .localGet 1, .i32Bin .remS],
    .wasm ftII arithModInst [] [.localGet 0, .localGet 1, .i32Bin .rotl],
    .wasm ftI arithModInst [] [.localGet 0, .i32Un .clz],
    .wasm ftI arithModInst [] [.localGet 0, .i32Un .ctz],
    .wasm ftI arithModInst [] [.localGet 0, .i32Un .popcnt],
    .wasm ftI arithModInst [] [.localGet 0, .i32Un .extend8S]
  ]
}

-- -7 / 2 = -3 (truncation toward zero), -7 % 2 = -1
theorem execDivSNeg :
    runExport arithStore arithModInst "div_s" [.i32 (BitVec.ofInt 32 (-7)), .i32 2] =
      some [.i32 (BitVec.ofInt 32 (-3))] := by decide

theorem execRemSNeg :
    runExport arithStore arithModInst "rem_s" [.i32 (BitVec.ofInt 32 (-7)), .i32 2] =
      some [.i32 (BitVec.ofInt 32 (-1))] := by decide

-- INT_MIN / -1 traps, while INT_MIN % -1 = 0
theorem execDivSOverflowTrap :
    trapsOnExport arithStore arithModInst "div_s" [.i32 0x80000000, .i32 0xFFFFFFFF] "integer overflow" = true := by decide

theorem execRemSMinNegOne :
    runExport arithStore arithModInst "rem_s" [.i32 0x80000000, .i32 0xFFFFFFFF] = some [.i32 0] := by decide

theorem execDivZeroTrap :
    trapsOnExport arithStore arithModInst "div_s" [.i32 10, .i32 0] "integer divide by zero" = true := by decide

-- rotl(0x80000001, 1) = 0x00000003
theorem execRotl :
    runExport arithStore arithModInst "rotl" [.i32 0x80000001, .i32 1] = some [.i32 0x00000003] := by decide

-- clz(0) = 32, ctz(0x10) = 4, popcnt(0xF0F) = 8, extend8_s(0x80) = -128
theorem execBitOps :
    (runExport arithStore arithModInst "clz" [.i32 0] == some [.i32 32]) &&
    (runExport arithStore arithModInst "ctz" [.i32 0x10] == some [.i32 4]) &&
    (runExport arithStore arithModInst "popcnt" [.i32 0xF0F] == some [.i32 8]) &&
    (runExport arithStore arithModInst "ext8s" [.i32 0x80] ==
      some [.i32 (BitVec.ofInt 32 (-128))]) = true := by
  decide

-- Recursive factorial: fac(5) = 120
def facModInst : ModuleInst := {
  types := #[ftI]
  funcAddrs := #[0]
  exports := [{ name := "fac", val := .func 0 }]
}

def facStore : Store := {
  funcs := #[
    .wasm ftI facModInst [] [
      .localGet 0,
      .i32Eqz,
      .if_ (.val .i32)
        [.i32Const 1]
        [.localGet 0, .localGet 0, .i32Const 1, .i32Bin .sub, .call 0, .i32Bin .mul]
    ]
  ]
}

theorem execFac5 : runExport facStore facModInst "fac" [.i32 5] = some [.i32 120] := by decide

-- Loop sum: sum(1..n) using `block` + `loop` + `br_if`
def loopSumModInst : ModuleInst := {
  types := #[ftI]
  funcAddrs := #[0]
  exports := [{ name := "sum", val := .func 0 }]
}

def loopSumStore : Store := {
  funcs := #[
    .wasm ftI loopSumModInst [.i32] [
      .block .empty [
        .loop .empty [
          .localGet 0, .i32Eqz, .brIf 1,
          .localGet 1, .localGet 0, .i32Bin .add, .localSet 1,
          .localGet 0, .i32Const 1, .i32Bin .sub, .localSet 0,
          .br 0
        ]
      ],
      .localGet 1
    ]
  ]
}

theorem execLoopSum10 : runExport loopSumStore loopSumModInst "sum" [.i32 10] = some [.i32 55] := by decide

-- Linear memory: little-endian store/load, sign-extending load8_s, memory.size, OOB trap
def memModInst : ModuleInst := {
  types := #[ftToI32, ftI]
  funcAddrs := #[0, 1, 2]
  memAddrs := #[0]
  exports := [
    { name := "le_sign", val := .func 0 },
    { name := "load", val := .func 1 },
    { name := "grow_fail", val := .func 2 }
  ]
}

def memStore : Store := {
  mems := #[{ minPages := 1, maxPages := some 2, pageCount := 1, data := ByteArray.empty }]
  funcs := #[
    -- store 0x12345680 at offset 8, then read byte at offset 8 as signed i32 -> -128
    .wasm ftToI32 memModInst [] [
      .i32Const 8, .i32Const 0x12345680, .i32Store { align := 2, offset := 0 },
      .i32Const 8, .i32Load8S { align := 0, offset := 0 }
    ],
    -- load from arbitrary address
    .wasm ftI memModInst [] [.localGet 0, .i32Load { align := 2, offset := 0 }],
    -- grow by 1 page (returns old size 1), then grow by 2 more (returns -1)
    .wasm ftToI32 memModInst [] [
      .i32Const 1, .memoryGrow 0, .drop, .i32Const 2, .memoryGrow 0
    ]
  ]
}

theorem execMemLESign :
    runExport memStore memModInst "le_sign" [] = some [.i32 (BitVec.ofInt 32 (-128))] := by decide

-- Out-of-bounds memory access (65536 - 2 + 4 > 65536) must trap
theorem execMemOOBTrap :
    trapsOnExport memStore memModInst "load" [.i32 65534] "out of bounds memory access" = true := by decide

theorem execMemGrowLimit :
    runExport memStore memModInst "grow_fail" [] = some [.i32 0xFFFFFFFF] := by decide

-- Indirect call through table + type mismatch trap + uninitialized slot trap
def indirectModInst : ModuleInst := {
  types := #[ftI, ftToI32]
  funcAddrs := #[0, 1, 2]
  tableAddrs := #[0]
  exports := [{ name := "dispatch", val := .func 2 }]
}

def indirectStore : Store := {
  tables := #[{ limits := { min := 3, max := some 3 }, elem := #[some 0, some 1, none] }]
  funcs := #[
    .wasm ftI indirectModInst [] [.localGet 0, .i32Const 10, .i32Bin .add],
    .wasm ftToI32 indirectModInst [] [.i32Const 99],
    .wasm ftI indirectModInst [] [.i32Const 5, .localGet 0, .callIndirect 0 0]
  ]
}

theorem execCallIndirectOk :
    runExport indirectStore indirectModInst "dispatch" [.i32 0] = some [.i32 15] := by decide

theorem execCallIndirectTypeMismatch :
    trapsOnExport indirectStore indirectModInst "dispatch" [.i32 1] "indirect call type mismatch" = true := by decide

theorem execCallIndirectUninit :
    trapsOnExport indirectStore indirectModInst "dispatch" [.i32 2] "uninitialized element" = true := by decide

-- Infinite recursion hits call stack exhaustion trap
def recurseModInst : ModuleInst := {
  types := #[ftVoid]
  funcAddrs := #[0]
  exports := [{ name := "boom", val := .func 0 }]
}

def recurseStore : Store := {
  funcs := #[.wasm ftVoid recurseModInst [] [.call 0]]
}

theorem execStackExhaustion :
    trapsOnExport recurseStore recurseModInst "boom" [] "call stack exhausted" 200 8 = true := by decide

-- A branch keeps the call depth limit of the configuration
def branchThenRecurseStore : Store := {
  funcs := #[.wasm ftVoid recurseModInst [] [.block .empty [.br 0], .call 0]]
}

theorem execBranchKeepsCallDepth :
    trapsOnExport branchThenRecurseStore recurseModInst "boom" [] "call stack exhausted" 40 1 = true := by decide

end WasmTest
