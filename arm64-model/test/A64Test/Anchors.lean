-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0

import A64

namespace A64Test

/-! The ten anchor words of issue #7, public Armv8-A values: each must
encode to the given word and decode back to the instruction built here.
These were also checked against instructions assembled with llvm-mc. -/

open A64

theorem addImmAnchor : encode (.addImm 0 1 1) = 0x91000420 := by decide
theorem addImmDecodes : decode 0x91000420 = some (.addImm 0 1 1) := by decide

theorem subImmAnchor : encode (.subImm 0 1 1) = 0xD1000420 := by decide
theorem subImmDecodes : decode 0xD1000420 = some (.subImm 0 1 1) := by decide

theorem addRegAnchor : encode (.addReg 0 1 2 0) = 0x8B020020 := by decide
theorem addRegDecodes : decode 0x8B020020 = some (.addReg 0 1 2 0) := by decide

theorem movzAnchor : encode (.movZ 0 1 0) = 0xD2800020 := by decide
theorem movzDecodes : decode 0xD2800020 = some (.movZ 0 1 0) := by decide

theorem movkAnchor : encode (.movK 0 1 1) = 0xF2A00020 := by decide
theorem movkDecodes : decode 0xF2A00020 = some (.movK 0 1 1) := by decide

theorem ldrAnchor : encode (.ldr 0 1 0) = 0xF9400020 := by decide
theorem ldrDecodes : decode 0xF9400020 = some (.ldr 0 1 0) := by decide

theorem ldrPostAnchor : encode (.ldrPost 3 0 1 8) = 0xF8408420 := by decide
theorem ldrPostDecodes : decode 0xF8408420 = some (.ldrPost 3 0 1 8) := by decide
theorem ldrPreAnchor : encode (.ldrPre 3 0 1 8) = 0xF8408C20 := by decide
theorem ldrPreDecodes : decode 0xF8408C20 = some (.ldrPre 3 0 1 8) := by decide

theorem ldrsbXAnchor : encode (.ldrsb true 0 1 0) = 0x39800020 := by decide
theorem ldrsbXDecodes : decode 0x39800020 = some (.ldrsb true 0 1 0) := by decide
theorem ldrsbWAnchor : encode (.ldrsb false 0 1 0) = 0x39C00020 := by decide
theorem ldrsbWDecodes : decode 0x39C00020 = some (.ldrsb false 0 1 0) := by decide
theorem ldrshXAnchor : encode (.ldrsh true 0 1 0) = 0x79800020 := by decide
theorem ldrshXDecodes : decode 0x79800020 = some (.ldrsh true 0 1 0) := by decide
theorem ldrshWAnchor : encode (.ldrsh false 0 1 0) = 0x79C00020 := by decide
theorem ldrshWDecodes : decode 0x79C00020 = some (.ldrsh false 0 1 0) := by decide
theorem ldrswAnchor : encode (.ldrsw 0 1 0) = 0xB9800020 := by decide
theorem ldrswDecodes : decode 0xB9800020 = some (.ldrsw 0 1 0) := by decide
theorem strAnchor : encode (.str 0 1 0) = 0xF9000020 := by decide
theorem strDecodes : decode 0xF9000020 = some (.str 0 1 0) := by decide

theorem strPostAnchor : encode (.strPost 3 0 1 8) = 0xF8008420 := by decide
theorem strPostDecodes : decode 0xF8008420 = some (.strPost 3 0 1 8) := by decide
theorem strPreAnchor : encode (.strPre 3 0 1 8) = 0xF8008C20 := by decide
theorem strPreDecodes : decode 0xF8008C20 = some (.strPre 3 0 1 8) := by decide

theorem bAnchor : encode (.b 0) = 0x14000000 := by decide
theorem bDecodes : decode 0x14000000 = some (.b 0) := by decide

theorem blAnchor : encode (.bl 0) = 0x94000000 := by decide
theorem blDecodes : decode 0x94000000 = some (.bl 0) := by decide

theorem retAnchor : encode (.ret 30) = 0xD65F03C0 := by decide
theorem retDecodes : decode 0xD65F03C0 = some (.ret 30) := by decide

/-! Anchors for the flag-setting, logical and conditional-branch forms.
Each word was assembled with clang (`-arch arm64`) on Apple silicon and
read back with `otool -tV`; the comment gives the assembly. -/

theorem addsImmAnchor : encode (.addsImm 0 1 1) = 0xB1000420 := by decide -- adds x0, x1, #1
theorem addsImmDecodes : decode 0xB1000420 = some (.addsImm 0 1 1) := by decide
theorem subsImmAnchor : encode (.subsImm 0 1 1) = 0xF1000420 := by decide -- subs x0, x1, #1
theorem subsImmDecodes : decode 0xF1000420 = some (.subsImm 0 1 1) := by decide
theorem cmpImmAnchor : encode (.subsImm 31 1 5) = 0xF100143F := by decide -- cmp x1, #5
theorem cmpImmDecodes : decode 0xF100143F = some (.subsImm 31 1 5) := by decide
theorem cmnImmAnchor : encode (.addsImm 31 1 5) = 0xB100143F := by decide -- cmn x1, #5
theorem cmnImmDecodes : decode 0xB100143F = some (.addsImm 31 1 5) := by decide

theorem addsRegAnchor : encode (.addsReg 0 1 2 0) = 0xAB020020 := by decide -- adds x0, x1, x2
theorem addsRegDecodes : decode 0xAB020020 = some (.addsReg 0 1 2 0) := by decide
theorem subsRegAnchor : encode (.subsReg 0 1 2 0) = 0xEB020020 := by decide -- subs x0, x1, x2
theorem subsRegDecodes : decode 0xEB020020 = some (.subsReg 0 1 2 0) := by decide
theorem cmpRegAnchor : encode (.subsReg 31 1 2 0) = 0xEB02003F := by decide -- cmp x1, x2
theorem cmpRegDecodes : decode 0xEB02003F = some (.subsReg 31 1 2 0) := by decide

theorem andRegAnchor : encode (.andReg 0 1 2 0) = 0x8A020020 := by decide -- and x0, x1, x2
theorem andRegDecodes : decode 0x8A020020 = some (.andReg 0 1 2 0) := by decide
theorem orrRegAnchor : encode (.orrReg 0 1 2 0) = 0xAA020020 := by decide -- orr x0, x1, x2
theorem orrRegDecodes : decode 0xAA020020 = some (.orrReg 0 1 2 0) := by decide
theorem eorRegAnchor : encode (.eorReg 0 1 2 0) = 0xCA020020 := by decide -- eor x0, x1, x2
theorem eorRegDecodes : decode 0xCA020020 = some (.eorReg 0 1 2 0) := by decide
theorem andsRegAnchor : encode (.andsReg 0 1 2 0) = 0xEA020020 := by decide -- ands x0, x1, x2
theorem andsRegDecodes : decode 0xEA020020 = some (.andsReg 0 1 2 0) := by decide
theorem tstAnchor : encode (.andsReg 31 1 2 0) = 0xEA02003F := by decide -- tst x1, x2
theorem tstDecodes : decode 0xEA02003F = some (.andsReg 31 1 2 0) := by decide
theorem movRegAnchor : encode (.orrReg 0 31 2 0) = 0xAA0203E0 := by decide -- mov x0, x2
theorem movRegDecodes : decode 0xAA0203E0 = some (.orrReg 0 31 2 0) := by decide
theorem orrLslAnchor : encode (.orrReg 0 1 2 3) = 0xAA020C20 := by decide -- orr x0, x1, x2, lsl #3
theorem orrLslDecodes : decode 0xAA020C20 = some (.orrReg 0 1 2 3) := by decide

-- bic x0, x1, x2
theorem bicRegAnchor : encode (.bicReg 0 1 2 0) = 0x8A220020 := by decide
theorem bicRegDecodes : decode 0x8A220020 = some (.bicReg 0 1 2 0) := by decide
-- eon x3, x4, x5, lsl #63
theorem eonRegAnchor : encode (.eonReg 3 4 5 63) = 0xCA25FC83 := by decide
theorem eonRegDecodes : decode 0xCA25FC83 = some (.eonReg 3 4 5 63) := by decide
-- bics x6, x7, x8, lsl #3
theorem bicsRegAnchor : encode (.bicsReg 6 7 8 3) = 0xEA280CE6 := by decide
theorem bicsRegDecodes : decode 0xEA280CE6 = some (.bicsReg 6 7 8 3) := by decide

-- and x0, x1, x2, lsr #3
theorem andLsrAnchor : encode (.andRegLsr 0 1 2 3) = 0x8A420C20 := by decide
theorem andLsrDecodes : decode 0x8A420C20 = some (.andRegLsr 0 1 2 3) := by decide
-- bic x0, x1, x2, lsr #3
theorem bicLsrAnchor : encode (.bicRegLsr 0 1 2 3) = 0x8A620C20 := by decide
theorem bicLsrDecodes : decode 0x8A620C20 = some (.bicRegLsr 0 1 2 3) := by decide
-- eon x0, x1, x2, asr #4
theorem eonAsrAnchor : encode (.eonRegAsr 0 1 2 4) = 0xCAA21020 := by decide
theorem eonAsrDecodes : decode 0xCAA21020 = some (.eonRegAsr 0 1 2 4) := by decide
-- bics x0, x1, x2, ror #5
theorem bicsRorAnchor : encode (.bicsRegRor 0 1 2 5) = 0xEAE21420 := by decide
theorem bicsRorDecodes : decode 0xEAE21420 = some (.bicsRegRor 0 1 2 5) := by decide
-- subs x0, x1, x2, asr #1
theorem subsAsrAnchor : encode (.subsRegAsr 0 1 2 1) = 0xEB820420 := by decide
theorem subsAsrDecodes : decode 0xEB820420 = some (.subsRegAsr 0 1 2 1) := by decide
-- add x0, x1, x2, lsr #3
theorem addLsrAnchor : encode (.addRegLsr 0 1 2 3) = 0x8B420C20 := by decide
theorem addLsrDecodes : decode 0x8B420C20 = some (.addRegLsr 0 1 2 3) := by decide
-- orn x0, x1, x2, lsr #3
theorem ornLsrAnchor : encode (.ornRegLsr 0 1 2 3) = 0xAA620C20 := by decide
theorem ornLsrDecodes : decode 0xAA620C20 = some (.ornRegLsr 0 1 2 3) := by decide

theorem bEqAnchor : encode (.bCond 0 0) = 0x54000000 := by decide -- b.eq .
theorem bEqDecodes : decode 0x54000000 = some (.bCond 0 0) := by decide
theorem bNeAnchor : encode (.bCond 1 2) = 0x54000041 := by decide -- b.ne .+8
theorem bNeDecodes : decode 0x54000041 = some (.bCond 1 2) := by decide
theorem bAlAnchor : encode (.bCond 14 0) = 0x5400000E := by decide -- b.al .
theorem bNvAnchor : encode (.bCond 15 0) = 0x5400000F := by decide -- b.nv .
theorem bNvDecodes : decode 0x5400000F = some (.bCond 15 0) := by decide

theorem cbzAnchor : encode (.cbz 0 0) = 0xB4000000 := by decide -- cbz x0, .
theorem cbzDecodes : decode 0xB4000000 = some (.cbz 0 0) := by decide
theorem cbnzAnchor : encode (.cbnz 0 0) = 0xB5000000 := by decide -- cbnz x0, .
theorem cbnzDecodes : decode 0xB5000000 = some (.cbnz 0 0) := by decide
theorem cbzBackAnchor : encode (.cbz 5 0x7FFFF) = 0xB4FFFFE5 := by decide -- cbz x5, .-4
theorem cbzBackDecodes : decode 0xB4FFFFE5 = some (.cbz 5 0x7FFFF) := by decide

-- fcmpe d1, d2
theorem fcmpeAnchor : encode (.fcmpe true 1 2) = 0x1E622030 := by decide
theorem fcmpeDecodes : decode 0x1E622030 = some (.fcmpe true 1 2) := by decide
-- fcsel d1, d2, d3, eq
theorem fcselAnchor : encode (.fcsel true 1 2 3 0) = 0x1E630C41 := by decide
theorem fcselDecodes : decode 0x1E630C41 = some (.fcsel true 1 2 3 0) := by decide

end A64Test
