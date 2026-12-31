-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0

import A64
import A64Test.Execute
import A64Test.SP

namespace A64Test

/-! `LDR` and `STR` with writeback (pre-index and post-index). The imm9 is a signed byte offset.
When writeback would target the same general-purpose register as the data register, the model
rejects the encoding at decode time because the result is architecturally constrained unpredictable;
SP (`rn = 31`) is not XZR (`rt = 31`), so that combination is not an overlap. -/

open A64

-- Post-index loads from the old base, then moves the base: X1 = 0x100, mem[0x100] = 0xAA.
--   LDR X0, [X1], #8
-- gives X0 = 0xAA, X1 = 0x108.
def ldrPostProg : State :=
  initSt 0 |> withReg 1 0x100 |> withMem 0x100 0xAA
  |> withCode 0 (encode (.ldrPost 3 0 1 8))

theorem ldrPostUsesOldBase :
    check (runN 1 ldrPostProg) (fun s => readReg s 0 == 0xAA && readReg s 1 == 0x108) = true := by
  decide

-- Pre-index moves the base first, then loads from the updated base: X1 = 0x100, mem[0x108] = 0xCC.
--   LDR X0, [X1, #8]!
-- gives X0 = 0xCC, X1 = 0x108.
def ldrPreProg : State :=
  initSt 0 |> withReg 1 0x100 |> withMem 0x108 0xCC
  |> withCode 0 (encode (.ldrPre 3 0 1 8))

theorem ldrPreUsesUpdatedBase :
    check (runN 1 ldrPreProg) (fun s => readReg s 0 == 0xCC && readReg s 1 == 0x108) = true := by
  decide

-- Post-index stores to the old base, then moves the base: X0 = 0xBB, X1 = 0x100.
--   STR X0, [X1], #8
-- gives mem[0x100] = 0xBB, X1 = 0x108.
def strPostProg : State :=
  initSt 0 |> withReg 0 0xBB |> withReg 1 0x100
  |> withCode 0 (encode (.strPost 3 0 1 8))

theorem strPostUsesOldBase :
    check (runN 1 strPostProg) (fun s => s.mem 0x100 == some 0xBB && readReg s 1 == 0x108) = true := by
  decide

-- Pre-index moves the base first, then stores to the updated base: X0 = 0xDD, X1 = 0x100.
--   STR X0, [X1, #8]!
-- gives mem[0x108] = 0xDD, X1 = 0x108.
def strPreProg : State :=
  initSt 0 |> withReg 0 0xDD |> withReg 1 0x100
  |> withCode 0 (encode (.strPre 3 0 1 8))

theorem strPreUsesUpdatedBase :
    check (runN 1 strPreProg) (fun s => s.mem 0x108 == some 0xDD && readReg s 1 == 0x108) = true := by
  decide

-- A negative offset moves the base down: X1 = 0x100, mem[0x100] = 7.
--   LDR X0, [X1], #-16  (imm9 = 0x1F0)
-- gives X0 = 7, X1 = 0xF0.
theorem ldrPostNegativeOffset :
    check (runN 1 (initSt 0 |> withReg 1 0x100 |> withMem 0x100 7
        |> withCode 0 (encode (.ldrPost 3 0 1 0x1F0))))
      (fun s => readReg s 0 == 7 && readReg s 1 == 0xF0) = true := by decide

-- Pre-index writeback through SP is allowed (SP is rn=31, XZR is rt=31).
theorem strPreSpWriteback :
    check (runN 1 (spSt 0x100 |> withReg 0 0x55
        |> withCode 0 (encode (.strPre 3 0 31 16))))
      (fun s => s.sp == 0x110 && s.mem 0x110 == some 0x55) = true := by decide

-- A narrow store changes only its byte while the base still moves: X0 = 0xDD, X1 = 0x100,
-- mem[0x100] = 0x1122334455667788.
--   STRB W0, [X1], #1
-- gives mem[0x100] = 0x11223344556677DD, X1 = 0x101.
theorem strbPostNarrowsAndMovesBase :
    check (runN 1 (initSt 0 |> withReg 0 0xDD |> withReg 1 0x100
        |> withMem 0x100 0x1122334455667788
        |> withCode 0 (encode (.strPost 0 0 1 1))))
      (fun s => s.mem 0x100 == some 0x11223344556677DD && readReg s 1 == 0x101) = true := by
  decide

end A64Test
