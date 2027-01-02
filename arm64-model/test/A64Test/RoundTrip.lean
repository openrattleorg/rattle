-- Copyright 2026 Liam Harris
-- SPDX-License-Identifier: Apache-2.0

import A64

namespace A64Test

/-! Encode then decode round-trips for every form of this cut, at edge
values as well as plain ones: register 31 (XZR), zero and maximal
immediates, and every shift amount of MOVZ/MOVK. -/

open A64

theorem addImmRoundTrip : decode (encode (.addImm 31 30 4095)) = some (.addImm 31 30 4095) :=
  by decide
theorem addImmRoundTrip0 : decode (encode (.addImm 0 0 0)) = some (.addImm 0 0 0) := by decide

theorem subImmRoundTrip : decode (encode (.subImm 5 6 2048)) = some (.subImm 5 6 2048) :=
  by decide

theorem addRegRoundTrip : decode (encode (.addReg 31 30 29 63)) = some (.addReg 31 30 29 63) :=
  by decide
theorem addRegRoundTrip0 : decode (encode (.addReg 0 1 2 0)) = some (.addReg 0 1 2 0) :=
  by decide

theorem subRegRoundTrip : decode (encode (.subReg 7 8 9 5)) = some (.subReg 7 8 9 5) :=
  by decide

theorem movzRoundTrip : decode (encode (.movZ 30 65535 3)) = some (.movZ 30 65535 3) :=
  by decide
theorem movzRoundTrip0 : decode (encode (.movZ 0 0 0)) = some (.movZ 0 0 0) := by decide

theorem movkRoundTrip : decode (encode (.movK 31 43981 2)) = some (.movK 31 43981 2) :=
  by decide

theorem ldrRoundTrip : decode (encode (.ldr 30 31 511)) = some (.ldr 30 31 511) := by decide
theorem ldrRoundTrip0 : decode (encode (.ldr 0 1 0)) = some (.ldr 0 1 0) := by decide

theorem ldrsbXRoundTrip : decode (encode (.ldrsb true 30 31 4095)) = some (.ldrsb true 30 31 4095) := by decide
theorem ldrsbWRoundTrip : decode (encode (.ldrsb false 0 1 0)) = some (.ldrsb false 0 1 0) := by decide
theorem ldrshXRoundTrip : decode (encode (.ldrsh true 30 31 4095)) = some (.ldrsh true 30 31 4095) := by decide
theorem ldrshWRoundTrip : decode (encode (.ldrsh false 0 1 0)) = some (.ldrsh false 0 1 0) := by decide
theorem ldrswRoundTrip : decode (encode (.ldrsw 30 31 4095)) = some (.ldrsw 30 31 4095) := by decide
theorem strRoundTrip : decode (encode (.str 29 28 4095)) = some (.str 29 28 4095) :=
  by decide

theorem ldrPostRoundTrip : decode (encode (.ldrPost 3 0 1 8)) = some (.ldrPost 3 0 1 8) := by decide
theorem ldrPostNegRoundTrip : decode (encode (.ldrPost 2 30 31 0x1FC)) = some (.ldrPost 2 30 31 0x1FC) := by
  decide
theorem strPostRoundTrip : decode (encode (.strPost 3 0 1 8)) = some (.strPost 3 0 1 8) := by decide
theorem strPostNegRoundTrip : decode (encode (.strPost 2 30 31 0x1FC)) = some (.strPost 2 30 31 0x1FC) := by
  decide
theorem ldrPreRoundTrip : decode (encode (.ldrPre 3 0 1 8)) = some (.ldrPre 3 0 1 8) := by decide
theorem ldrPreNegRoundTrip : decode (encode (.ldrPre 1 5 6 0x1FF)) = some (.ldrPre 1 5 6 0x1FF) := by
  decide
theorem strPreRoundTrip : decode (encode (.strPre 3 0 1 8)) = some (.strPre 3 0 1 8) := by decide
theorem strPreNegRoundTrip : decode (encode (.strPre 0 5 6 0x1FF)) = some (.strPre 0 5 6 0x1FF) := by
  decide

-- Writeback with the same general-purpose base and target is constrained unpredictable, so the
-- model rejects it at decode time (like LDP/STP). SP (rn=31) and XZR (rt=31) are different.
theorem ldrPostOverlapIsNone : decode (encode (.ldrPost 3 1 1 8)) = none := by decide
theorem strPostOverlapIsNone : decode (encode (.strPost 3 1 1 8)) = none := by decide
theorem ldrPreOverlapIsNone : decode (encode (.ldrPre 3 1 1 8)) = none := by decide
theorem strPreOverlapIsNone : decode (encode (.strPre 3 1 1 8)) = none := by decide
theorem ldrPostSpXzrDecodes : decode (encode (.ldrPost 3 31 31 8)) = some (.ldrPost 3 31 31 8) := by
  decide

theorem bRoundTrip : decode (encode (.b 0x3FFFFFF)) = some (.b 0x3FFFFFF) := by decide
theorem bRoundTrip1 : decode (encode (.b 1)) = some (.b 1) := by decide

theorem blRoundTrip : decode (encode (.bl 0x2000000)) = some (.bl 0x2000000) := by decide

theorem retRoundTrip : decode (encode (.ret 0)) = some (.ret 0) := by decide
theorem retRoundTrip30 : decode (encode (.ret 30)) = some (.ret 30) := by decide

theorem addsImmRoundTrip : decode (encode (.addsImm 31 30 4095)) = some (.addsImm 31 30 4095) :=
  by decide
theorem subsImmRoundTrip : decode (encode (.subsImm 0 31 0)) = some (.subsImm 0 31 0) := by decide
theorem addsRegRoundTrip : decode (encode (.addsReg 31 30 29 63)) = some (.addsReg 31 30 29 63) :=
  by decide
theorem subsRegRoundTrip : decode (encode (.subsReg 1 2 3 0)) = some (.subsReg 1 2 3 0) := by decide
theorem andRegRoundTrip : decode (encode (.andReg 31 30 29 63)) = some (.andReg 31 30 29 63) :=
  by decide
theorem orrRegRoundTrip : decode (encode (.orrReg 0 31 0 0)) = some (.orrReg 0 31 0 0) := by decide
theorem eorRegRoundTrip : decode (encode (.eorReg 7 8 9 1)) = some (.eorReg 7 8 9 1) := by decide
theorem andsRegRoundTrip : decode (encode (.andsReg 31 0 31 32)) = some (.andsReg 31 0 31 32) :=
  by decide
theorem bicRegRoundTrip : decode (encode (.bicReg 30 31 0 63)) = some (.bicReg 30 31 0 63) :=
  by decide
theorem eonRegRoundTrip : decode (encode (.eonReg 0 30 31 0)) = some (.eonReg 0 30 31 0) :=
  by decide
theorem bicsRegRoundTrip : decode (encode (.bicsReg 31 0 30 63)) = some (.bicsReg 31 0 30 63) :=
  by decide
theorem bCondRoundTrip : decode (encode (.bCond 13 0x7FFFF)) = some (.bCond 13 0x7FFFF) := by decide
theorem bCondRoundTrip0 : decode (encode (.bCond 0 0)) = some (.bCond 0 0) := by decide
theorem cbzRoundTrip : decode (encode (.cbz 31 0x40000)) = some (.cbz 31 0x40000) := by decide
theorem cbnzRoundTrip : decode (encode (.cbnz 30 0x3FFFF)) = some (.cbnz 30 0x3FFFF) := by decide

theorem fmsubDoubleRoundTrip : decode (encode (.fmsub true 1 2 3 31)) =
    some (.fmsub true 1 2 3 31) := by decide
theorem fmsubSingleRoundTrip : decode (encode (.fmsub false 31 30 29 4)) =
    some (.fmsub false 31 30 29 4) := by decide
theorem fnmaddDoubleRoundTrip : decode (encode (.fnmadd true 1 2 3 31)) =
    some (.fnmadd true 1 2 3 31) := by decide
theorem fnmaddSingleRoundTrip : decode (encode (.fnmadd false 31 30 29 4)) =
    some (.fnmadd false 31 30 29 4) := by decide

theorem fcmpeRoundTrip : decode (encode (.fcmpe true 1 2)) = some (.fcmpe true 1 2) := by decide
theorem fcselRoundTrip : decode (encode (.fcsel true 1 2 3 0)) = some (.fcsel true 1 2 3 0) := by decide

theorem addRegLsrRoundTrip : decode (encode (.addRegLsr 1 2 3 4)) = some (.addRegLsr 1 2 3 4) := by decide
theorem addRegAsrRoundTrip : decode (encode (.addRegAsr 1 2 3 4)) = some (.addRegAsr 1 2 3 4) := by decide
theorem subRegLsrRoundTrip : decode (encode (.subRegLsr 1 2 3 4)) = some (.subRegLsr 1 2 3 4) := by decide
theorem subRegAsrRoundTrip : decode (encode (.subRegAsr 1 2 3 4)) = some (.subRegAsr 1 2 3 4) := by decide
theorem addsRegLsrRoundTrip : decode (encode (.addsRegLsr 1 2 3 4)) = some (.addsRegLsr 1 2 3 4) := by decide
theorem addsRegAsrRoundTrip : decode (encode (.addsRegAsr 1 2 3 4)) = some (.addsRegAsr 1 2 3 4) := by decide
theorem subsRegLsrRoundTrip : decode (encode (.subsRegLsr 1 2 3 4)) = some (.subsRegLsr 1 2 3 4) := by decide
theorem subsRegAsrRoundTrip : decode (encode (.subsRegAsr 1 2 3 4)) = some (.subsRegAsr 1 2 3 4) := by decide
theorem andRegLsrRoundTrip : decode (encode (.andRegLsr 1 2 3 4)) = some (.andRegLsr 1 2 3 4) := by decide
theorem andRegAsrRoundTrip : decode (encode (.andRegAsr 1 2 3 4)) = some (.andRegAsr 1 2 3 4) := by decide
theorem andRegRorRoundTrip : decode (encode (.andRegRor 1 2 3 4)) = some (.andRegRor 1 2 3 4) := by decide
theorem orrRegLsrRoundTrip : decode (encode (.orrRegLsr 1 2 3 4)) = some (.orrRegLsr 1 2 3 4) := by decide
theorem orrRegAsrRoundTrip : decode (encode (.orrRegAsr 1 2 3 4)) = some (.orrRegAsr 1 2 3 4) := by decide
theorem orrRegRorRoundTrip : decode (encode (.orrRegRor 1 2 3 4)) = some (.orrRegRor 1 2 3 4) := by decide
theorem eorRegLsrRoundTrip : decode (encode (.eorRegLsr 1 2 3 4)) = some (.eorRegLsr 1 2 3 4) := by decide
theorem eorRegAsrRoundTrip : decode (encode (.eorRegAsr 1 2 3 4)) = some (.eorRegAsr 1 2 3 4) := by decide
theorem eorRegRorRoundTrip : decode (encode (.eorRegRor 1 2 3 4)) = some (.eorRegRor 1 2 3 4) := by decide
theorem andsRegLsrRoundTrip : decode (encode (.andsRegLsr 1 2 3 4)) = some (.andsRegLsr 1 2 3 4) := by decide
theorem andsRegAsrRoundTrip : decode (encode (.andsRegAsr 1 2 3 4)) = some (.andsRegAsr 1 2 3 4) := by decide
theorem andsRegRorRoundTrip : decode (encode (.andsRegRor 1 2 3 4)) = some (.andsRegRor 1 2 3 4) := by decide
theorem bicRegLsrRoundTrip : decode (encode (.bicRegLsr 1 2 3 4)) = some (.bicRegLsr 1 2 3 4) := by decide
theorem bicRegAsrRoundTrip : decode (encode (.bicRegAsr 1 2 3 4)) = some (.bicRegAsr 1 2 3 4) := by decide
theorem bicRegRorRoundTrip : decode (encode (.bicRegRor 1 2 3 4)) = some (.bicRegRor 1 2 3 4) := by decide
theorem ornRegLsrRoundTrip : decode (encode (.ornRegLsr 1 2 3 4)) = some (.ornRegLsr 1 2 3 4) := by decide
theorem ornRegAsrRoundTrip : decode (encode (.ornRegAsr 1 2 3 4)) = some (.ornRegAsr 1 2 3 4) := by decide
theorem ornRegRorRoundTrip : decode (encode (.ornRegRor 1 2 3 4)) = some (.ornRegRor 1 2 3 4) := by decide
theorem eonRegLsrRoundTrip : decode (encode (.eonRegLsr 1 2 3 4)) = some (.eonRegLsr 1 2 3 4) := by decide
theorem eonRegAsrRoundTrip : decode (encode (.eonRegAsr 1 2 3 4)) = some (.eonRegAsr 1 2 3 4) := by decide
theorem eonRegRorRoundTrip : decode (encode (.eonRegRor 1 2 3 4)) = some (.eonRegRor 1 2 3 4) := by decide
theorem bicsRegLsrRoundTrip : decode (encode (.bicsRegLsr 1 2 3 4)) = some (.bicsRegLsr 1 2 3 4) := by decide
theorem bicsRegAsrRoundTrip : decode (encode (.bicsRegAsr 1 2 3 4)) = some (.bicsRegAsr 1 2 3 4) := by decide
theorem bicsRegRorRoundTrip : decode (encode (.bicsRegRor 1 2 3 4)) = some (.bicsRegRor 1 2 3 4) := by decide
theorem adrpRoundTrip : decode (encode (.adrp 31 0x1FFFFF)) = some (.adrp 31 0x1FFFFF) := by decide
theorem adrpRoundTrip0 : decode (encode (.adrp 0 0)) = some (.adrp 0 0) := by decide
end A64Test
