-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0

import A64
import A64Test.Execute

namespace A64Test

/-! Execution tests for NZCV, the logical forms and the conditional
branches. Expected values were worked out by hand from the semantics in
`A64/Exec.lean`, as in `Execute.lean`, and the flag results were also
checked on Apple silicon (see the PR). -/

open A64

/-- Set a register before the program runs. -/
def withReg (r : Fin 32) (w : Word) (s : State) : State := writeReg s r w

def flagsAre (s : State) (n z c v : Bool) : Bool :=
  s.flags.n == n && s.flags.z == z && s.flags.c == c && s.flags.v == v

-- CMP X1, #5 with X1 = 3: 3 - 5 borrows and is negative, so N = 1, C = 0.
theorem cmpLess :
    check (runN 1 ((initSt 0) |> withReg 1 3 |> withCode 0 (encode (.subsImm 31 1 5))))
      (fun s => flagsAre s true false false false && s.pc == 4) = true := by decide

-- CMP X1, #5 with X1 = 5: equal, so Z = 1 and C = 1 (no borrow).
theorem cmpEqual :
    check (runN 1 ((initSt 0) |> withReg 1 5 |> withCode 0 (encode (.subsImm 31 1 5))))
      (fun s => flagsAre s false true true false) = true := by decide

-- ADDS X0, X1, X2 with X1 = 2^63 - 1, X2 = 1: signed overflow, V = 1, N = 1.
theorem addsOverflow :
    check (runN 1 ((initSt 0) |> withReg 1 0x7FFFFFFFFFFFFFFF |> withReg 2 1
        |> withCode 0 (encode (.addsReg 0 1 2 0))))
      (fun s => readReg s 0 == 0x8000000000000000 && flagsAre s true false false true) = true :=
  by decide

-- ADDS X0, X1, X2 with X1 = 2^64 - 1, X2 = 1: wraps to 0, Z = 1, C = 1.
theorem addsCarry :
    check (runN 1 ((initSt 0) |> withReg 1 0xFFFFFFFFFFFFFFFF |> withReg 2 1
        |> withCode 0 (encode (.addsReg 0 1 2 0))))
      (fun s => readReg s 0 == 0 && flagsAre s false true true false) = true := by decide

-- SUBS X0, X1, X2 with X1 = -2^63, X2 = 1: signed overflow, V = 1, C = 1.
theorem subsOverflow :
    check (runN 1 ((initSt 0) |> withReg 1 0x8000000000000000 |> withReg 2 1
        |> withCode 0 (encode (.subsReg 0 1 2 0))))
      (fun s => readReg s 0 == 0x7FFFFFFFFFFFFFFF && flagsAre s false false true true) = true :=
  by decide

-- CMN X1, #1 with X1 = 2^64 - 1, i.e. compare with -1: equal, Z = 1, C = 1.
theorem cmnEqual :
    check (runN 1 ((initSt 0) |> withReg 1 0xFFFFFFFFFFFFFFFF
        |> withCode 0 (encode (.addsImm 31 1 1))))
      (fun s => flagsAre s false true true false && readReg s 31 == 0) = true := by decide

-- X1 = 0b1100, X2 = 0b1010.
def logic (i : Instr) : Option State :=
  runN 1 ((initSt 0) |> withReg 1 0b1100 |> withReg 2 0b1010 |> withCode 0 (encode i))

theorem andTest : check (logic (.andReg 0 1 2 0)) (fun s => readReg s 0 == 0b1000) = true := by
  decide
theorem orrTest : check (logic (.orrReg 0 1 2 0)) (fun s => readReg s 0 == 0b1110) = true := by
  decide
theorem eorTest : check (logic (.eorReg 0 1 2 0)) (fun s => readReg s 0 == 0b0110) = true := by
  decide
-- ORR X0, X1, X2, LSL #1: 0b1100 | 0b10100 = 0b11100.
theorem orrLslTest : check (logic (.orrReg 0 1 2 1)) (fun s => readReg s 0 == 0b11100) = true :=
  by decide
-- MOV X0, X2 is ORR X0, XZR, X2.
theorem movTest : check (logic (.orrReg 0 31 2 0)) (fun s => readReg s 0 == 0b1010) = true := by
  decide
-- The plain logical forms leave NZCV alone.
theorem andKeepsFlags :
    check (runN 1 ({ initSt 0 with flags := { n := true, c := true } } |> withReg 1 0
        |> withCode 0 (encode (.andReg 0 1 1 0))))
      (fun s => flagsAre s true false true false) = true := by decide
-- TST X1, X2 with X1 = 0b0101, X2 = 0b1010: no common bit, Z = 1; C and
-- V are cleared even when they were set.
theorem tstZero :
    check (runN 1 ({ initSt 0 with flags := { c := true, v := true } } |> withReg 1 0b0101
        |> withReg 2 0b1010 |> withCode 0 (encode (.andsReg 31 1 2 0))))
      (fun s => flagsAre s false true false false) = true := by decide
-- ANDS with the top bit set: N = 1.
theorem andsNegative :
    check (runN 1 ((initSt 0) |> withReg 1 0x8000000000000001
        |> withCode 0 (encode (.andsReg 0 1 1 0))))
      (fun s => readReg s 0 == 0x8000000000000001 && flagsAre s true false false false) = true :=
  by decide

-- Shifting 3 left by one clears bits 1 and 2 of 15, leaving bits 0 and 3.
theorem bicShiftsBeforeInverting :
    check (runN 1 ({ initSt 0 with flags := { n := true, c := true } } |> withReg 1 15
        |> withReg 2 3 |> withCode 0 (encode (.bicReg 0 1 2 1))))
      (fun s => readReg s 0 == 9 && flagsAre s true false true false) = true := by decide
-- Only the top bit survives the shift. Invert, then toggle bit 0.
theorem eonMaxShift :
    check (runN 1 ({ initSt 0 with flags := { z := true, v := true } } |> withReg 1 1
        |> withReg 2 3 |> withCode 0 (encode (.eonReg 0 1 2 63))))
      (fun s => readReg s 0 == 0x7FFFFFFFFFFFFFFE && flagsAre s false true false true) = true :=
  by decide
-- Clearing bit 1 leaves the sign bit and bit 0. C and V are cleared.
theorem bicsNegative :
    check (runN 1 ({ initSt 0 with flags := { c := true, v := true } }
        |> withReg 1 0x8000000000000003 |> withReg 2 1 |> withCode 0 (encode (.bicsReg 0 1 2 1))))
      (fun s => readReg s 0 == 0x8000000000000001 && flagsAre s true false false false) = true :=
  by decide
-- X2 has its top bit set, so the three right shifts differ. LSR fills with zeros.
-- ORR X0, XZR, X2, LSR #4.
theorem lsrFillsZeros :
    check (runN 1 ((initSt 0) |> withReg 2 0x8000000000000008 |> withCode 0 (encode (.orrRegLsr 0 31 2 4))))
      (fun s => readReg s 0 == 0x0800000000000000) = true := by decide
-- ORR X0, XZR, X2, ASR #4: copies of the sign bit come in.
theorem asrCopiesSign :
    check (runN 1 ((initSt 0) |> withReg 2 0x8000000000000008 |> withCode 0 (encode (.orrRegAsr 0 31 2 4))))
      (fun s => readReg s 0 == 0xF800000000000000) = true := by decide
-- ORR X0, XZR, X2, ROR #4: the low four bits (8) come back at the top.
theorem rorWrapsBits :
    check (runN 1 ((initSt 0) |> withReg 2 0x8000000000000008 |> withCode 0 (encode (.orrRegRor 0 31 2 4))))
      (fun s => readReg s 0 == 0x8800000000000000) = true := by decide
-- SUBS X0, XZR, X2, ASR #63 subtracts -1 from 0: 1, with a borrow (C = 0).
theorem subsAsrFlags :
    check (runN 1 ((initSt 0) |> withReg 2 0x8000000000000008 |> withCode 0 (encode (.subsRegAsr 0 31 2 63))))
      (fun s => readReg s 0 == 1 && flagsAre s false false false false) = true := by decide
-- XZR discards the zero result, but the flags still change and SP is untouched.
theorem bicsZeroToXzr :
    check (runN 1 ({ initSt 0 with sp := 16, flags := { n := true, c := true, v := true } }
        |> withReg 1 5 |> withCode 0 (encode (.bicsReg 31 1 1 0))))
      (fun s => s.sp == 16 && s.pc == 4 && flagsAre s false true false false) = true := by decide

/-! Condition codes: each test against a flag pattern. -/

theorem condEq : condHolds { z := true } 0 = true := by decide
theorem condNe : condHolds { z := true } 1 = false := by decide
theorem condCs : condHolds { c := true } 2 = true := by decide
theorem condCc : condHolds { c := true } 3 = false := by decide
theorem condMi : condHolds { n := true } 4 = true := by decide
theorem condPl : condHolds { n := true } 5 = false := by decide
theorem condVs : condHolds { v := true } 6 = true := by decide
theorem condVc : condHolds { v := true } 7 = false := by decide
theorem condHi : condHolds { c := true } 8 = true := by decide
theorem condHiNotOnZ : condHolds { c := true, z := true } 8 = false := by decide
theorem condLs : condHolds { c := true, z := true } 9 = true := by decide
theorem condGe : condHolds { n := true, v := true } 10 = true := by decide
theorem condLt : condHolds { n := true } 11 = true := by decide
theorem condGt : condHolds {} 12 = true := by decide
theorem condLe : condHolds { z := true } 13 = true := by decide
theorem condAl : condHolds {} 14 = true := by decide
theorem condNv : condHolds {} 15 = true := by decide

-- The flags of CMP 3, #5 (N = 1 only), taken or not for codes 0..14 as a
-- bit mask. On an Apple M5, a B.<cc> after `cmp x1, #5` with x1 = 3 was
-- taken for exactly the codes of 0x6A9A: NE CC MI VC LS LT LE AL.
theorem condMaskAfterCmpLess :
    ((List.range 15).filter (fun c =>
      if h : c < 16 then condHolds { n := true } ⟨c, h⟩ else false)).foldl
        (fun m c => m ||| (1 <<< c)) 0 = 0x6A9A := by decide

/-! Conditional branches. -/

-- A counted loop: X0 = 3, X1 = 0; loop: X1 += 2; SUBS X0, X0, #1;
-- B.NE loop. imm19 = 2^19 - 2 is -2, so the branch at 16 goes to 8.
-- Two set-up steps and three passes of three: 11 steps. X1 = 6, X0 = 0,
-- and the last B.NE falls through to 20.
def loop : State :=
  (initSt 0)
  |> withCode 0 (encode (.movZ 0 3 0))
  |> withCode 4 (encode (.movZ 1 0 0))
  |> withCode 8 (encode (.addImm 1 1 2))
  |> withCode 12 (encode (.subsImm 0 0 1))
  |> withCode 16 (encode (.bCond 1 0x7FFFE))

theorem countedLoop :
    check (runN 11 loop) (fun s => readReg s 1 == 6 && readReg s 0 == 0 && s.pc == 20) = true :=
  by decide

-- B.EQ with Z clear falls through.
theorem bCondNotTaken :
    check (runN 1 ((initSt 0) |> withCode 0 (encode (.bCond 0 5)))) (fun s => s.pc == 4) = true :=
  by decide

-- CBZ X3 taken when X3 = 0; CBNZ X3 not taken.
theorem cbzTaken :
    check (runN 1 ((initSt 0) |> withCode 0 (encode (.cbz 3 4)))) (fun s => s.pc == 16) = true :=
  by decide
theorem cbnzNotTaken :
    check (runN 1 ((initSt 0) |> withCode 0 (encode (.cbnz 3 4)))) (fun s => s.pc == 4) = true :=
  by decide
-- CBNZ X3 taken when X3 = 7, backwards: at PC 8, imm19 = 2^19 - 1 is -1.
theorem cbnzBackward :
    check (runN 1 ((initSt 8) |> withReg 3 7 |> withCode 8 (encode (.cbnz 3 0x7FFFF))))
      (fun s => s.pc == 4) = true := by decide

end A64Test
