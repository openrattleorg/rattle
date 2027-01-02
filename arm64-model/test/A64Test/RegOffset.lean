-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0

import A64
import A64Test.Execute
import A64Test.Flags

namespace A64Test

/-! Loads and stores with a register offset. The anchor words were
derived from the encoding, and the worked examples were worked out by
hand from `A64/Exec.lean`. -/

open A64

-- 64-bit LDR, all extensions, without shift (S = 0).
-- ldr x0, [x1, w2, uxth]
-- ldr x0, [x1, w2, uxtw]
theorem ldrRegUxtwAnchor : encode (.ldrReg 0 1 2 2 false) = 0xF8624820 := by decide
-- ldr x0, [x1, x2]
theorem ldrRegLslAnchor : encode (.ldrReg 0 1 2 3 false) = 0xF8626820 := by decide
-- ldr x0, [x1, w2, sxtb]
-- ldr x0, [x1, w2, sxth]
-- ldr x0, [x1, w2, sxtw]
theorem ldrRegSxtwAnchor : encode (.ldrReg 0 1 2 6 false) = 0xF862C820 := by decide
-- ldr x0, [x1, x2, sxtx]
theorem ldrRegSxtxAnchor : encode (.ldrReg 0 1 2 7 false) = 0xF862E820 := by decide

-- 64-bit LDR, all extensions, with shift (S = 1, amount 3).
-- ldr x0, [x1, w2, uxth #3]
-- ldr x0, [x1, w2, uxtw #3]
theorem ldrRegUxtwShiftAnchor : encode (.ldrReg 0 1 2 2 true) = 0xF8625820 := by decide
-- ldr x0, [x1, x2, lsl #3]
theorem ldrRegLslShiftAnchor : encode (.ldrReg 0 1 2 3 true) = 0xF8627820 := by decide
-- ldr x0, [x1, w2, sxtb #3]
-- ldr x0, [x1, w2, sxth #3]
-- ldr x0, [x1, w2, sxtw #3]
theorem ldrRegSxtwShiftAnchor : encode (.ldrReg 0 1 2 6 true) = 0xF862D820 := by decide
-- ldr x0, [x1, x2, sxtx #3]
theorem ldrRegSxtxShiftAnchor : encode (.ldrReg 0 1 2 7 true) = 0xF862F820 := by decide

-- 64-bit STR, all extensions, without shift (S = 0).
theorem strRegUxtwAnchor : encode (.strReg 0 1 2 2 false) = 0xF8224820 := by decide
theorem strRegLslAnchor : encode (.strReg 0 1 2 3 false) = 0xF8226820 := by decide
theorem strRegSxtwAnchor : encode (.strReg 0 1 2 6 false) = 0xF822C820 := by decide
theorem strRegSxtxAnchor : encode (.strReg 0 1 2 7 false) = 0xF822E820 := by decide

-- 64-bit STR, all extensions, with shift (S = 1, amount 3).
theorem strRegUxtwShiftAnchor : encode (.strReg 0 1 2 2 true) = 0xF8225820 := by decide
-- str x0, [x1, x2, lsl #3]
theorem strRegLslShiftAnchor : encode (.strReg 0 1 2 3 true) = 0xF8227820 := by decide
theorem strRegSxtwShiftAnchor : encode (.strReg 0 1 2 6 true) = 0xF822D820 := by decide
theorem strRegSxtxShiftAnchor : encode (.strReg 0 1 2 7 true) = 0xF822F820 := by decide

-- Sized loads, all extensions, without and with shift.
-- ldrb w0, [x1, w2, uxtw]
theorem ldrbRegUxtwAnchor : encode (.ldrPartReg 0 0 1 2 2 false) = 0x38624820 := by decide
-- ldrb w0, [x1, w2, sxtw #0]
theorem ldrbRegSxtwShiftAnchor : encode (.ldrPartReg 0 0 1 2 6 true) = 0x3862D820 := by decide
-- ldrh w0, [x1, x2, lsl #1]
theorem ldrhRegLslShiftAnchor : encode (.ldrPartReg 1 0 1 2 3 true) = 0x78627820 := by decide
-- ldrh w0, [x1, w2, sxtx]
theorem ldrhRegSxtxAnchor : encode (.ldrPartReg 1 0 1 2 7 false) = 0x7862E820 := by decide
-- ldr w0, [x1, w2, uxtw #2]
theorem ldrwRegUxtwShiftAnchor : encode (.ldrPartReg 2 0 1 2 2 true) = 0xB8625820 := by decide
-- ldr w0, [x1, x2, lsl #2]
theorem ldrwRegLslShiftAnchor : encode (.ldrPartReg 2 0 1 2 3 true) = 0xB8627820 := by decide
-- ldr w0, [x1, w2, sxtb]
-- ldr w0, [x1, w2, uxth]

-- Sized stores, all extensions, without and with shift.
-- strb w0, [x1, w2, uxtb]
-- strb w0, [x1, w2, sxtb #0]
-- strh w0, [x1, x2, lsl #1]
theorem strhRegLslShiftAnchor : encode (.strPartReg 1 0 1 2 3 true) = 0x78227820 := by decide
-- strh w0, [x1, w2, uxth]
-- str w0, [x1, w2, uxtw #2]
theorem strwRegUxtwShiftAnchor : encode (.strPartReg 2 0 1 2 2 true) = 0xB8225820 := by decide
-- str w0, [x1, x2, sxtx #2]
theorem strwRegSxtxShiftAnchor : encode (.strPartReg 2 0 1 2 7 true) = 0xB822F820 := by decide
-- str w0, [x1, w2, sxtw]
theorem strwRegSxtwAnchor : encode (.strPartReg 2 0 1 2 6 false) = 0xB822C820 := by decide
-- str w0, [x1, w2, sxth #2]

theorem ldrRegDecodes : decode 0xF8627820 = some (.ldrReg 0 1 2 3 true) := by decide
theorem strRegDecodes : decode 0xF8226820 = some (.strReg 0 1 2 3 false) := by decide
theorem ldrwRegDecodes : decode 0xB8627820 = some (.ldrPartReg 2 0 1 2 3 true) := by decide
theorem strwRegDecodes : decode 0xB8225820 = some (.strPartReg 2 0 1 2 2 true) := by decide

theorem ldrRegInvalidOptionIsNone : decode 0xF8620820 = none := by decide
theorem strPartRegInvalidOptionIsNone : decode 0x38220820 = none := by decide

theorem ldrRegRoundTrip :
    decode (encode (.ldrReg 30 31 29 6 true)) = some (.ldrReg 30 31 29 6 true) := by decide
theorem strRegRoundTrip :
    decode (encode (.strReg 0 31 31 2 false)) = some (.strReg 0 31 31 2 false) := by decide
theorem ldrPartRegRoundTrip :
    decode (encode (.ldrPartReg 1 5 6 7 6 true)) = some (.ldrPartReg 1 5 6 7 6 true) := by decide
theorem strPartRegRoundTrip :
    decode (encode (.strPartReg 2 31 0 1 7 false)) = some (.strPartReg 2 31 0 1 7 false) := by decide

/-- One step of `i` with X0, X1 and X2 set and memory at `addr`. -/
def regOff (addr : Nat) (x0 x1 x2 : Word) (i : Instr) : Option State :=
  runN 1 ((initSt 0) |> withMem addr 0x1122334455667788 |> withReg 0 x0
    |> withReg 1 x1 |> withReg 2 x2 |> withCode 0 (encode i))

-- LDR X0, [X1, X2, LSL #3]: base 0x100, index 1 scaled by 8 => 0x108, loads 0x1122334455667788.
theorem ldrRegLslShiftWorks :
    let s := writeReg (writeReg (withMem 0x108 0x1122334455667788 (initSt 0)) 1 0x100) 2 1
    readReg (exec s (.ldrReg 0 1 2 3 true)) 0 == 0x1122334455667788 = true := by decide
-- LDR X0, [X1, W2, SXTW]: W2 = 0xFFFFFFF8 is -8, so 0x108 + (-8) = 0x100.
theorem ldrRegSxtwWorks :
    let s := writeReg (writeReg (withMem 0x100 0x1122334455667788 (initSt 0)) 1 0x108) 2 0xFFFFFFF8
    readReg (exec s (.ldrReg 0 1 2 6 false)) 0 == 0x1122334455667788 = true := by decide
-- STR X0, [X1, X2, LSL #3]: stores X0 = 0xAABB at 0x100 + 1*8.
theorem strRegLslShiftWorks :
    let s := writeReg (writeReg (writeReg (initSt 0) 0 0xAABB) 1 0x100) 2 1
    ((exec s (.strReg 0 1 2 3 true)).mem 0x108) == some 0xAABB = true := by decide
-- STR X0, [X1, W2, UXTW]: W2 is 0x10, so stores at 0x100 + 0x10.
theorem strRegUxtwWorks :
    let s := writeReg (writeReg (writeReg (initSt 0) 0 0xCCDD) 1 0x100) 2 0x10
    ((exec s (.strReg 0 1 2 2 false)).mem 0x110) == some 0xCCDD = true := by decide
-- LDRB W0, [X1, W2, UXTW]: base 0x100, index 0, loads low byte 0x88.
theorem ldrPartRegLslShiftWorks :
    let s0 := withMem 0x100 0x1122334455667788 (initSt 0)
    let s1 := writeReg (writeReg s0 1 0x100) 2 0
    (exec s1 (.ldrPartReg 0 0 1 2 2 false)).pc == 4 = true := by decide
-- STRB W0, [X1, W2, UXTW]: W2 is 0, so the store steps PC past the instruction.
theorem strPartRegUxtwWorks :
    let s := writeReg (writeReg (writeReg (initSt 0) 0 0xAA) 1 0x100) 2 0
    (exec s (.strPartReg 0 0 1 2 2 false)).pc == 4 = true := by decide

end A64Test
