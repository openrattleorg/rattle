-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinCall.Before

/-! What the registers hold when the call returns. What is not named here may hold anything. -/

namespace WinCall
open X86 (Gpr UserRegs VReg)

/-- The registers that a function gives back as they were, but for `rsp`. -/
def isKept : Gpr → Bool
  | .rbx | .rbp | .rdi | .rsi | .r12 | .r13 | .r14 | .r15 => true
  | _ => false

structure After (returnTo : Nat) (u v : UserRegs) : Prop where
  returned : v.rip.toNat = returnTo
  /-- As at the call: the return address is off the stack. -/
  stack : gpr v .rsp = gpr u .rsp + 8
  kept : ∀ r, isKept r = true → v.gpr.get r = u.gpr.get r
  /-- XMM6 to XMM15, and nothing of the wider registers around them. -/
  vectors : ∀ r : VReg, 6 ≤ r.toNat → r.toNat ≤ 15 →
    (v.vec.get r).zext 128 = (u.vec.get r).zext 128
  direction : v.flags.df = false
  mxcsr : mxcsrControl v = mxcsrControl u
  x87 : x87Control v = x87Control u

/-- No page says this, and `Returns` does not claim it. Code that goes on after a call needs it: the
thread is still in 64-bit mode, with its segments, its system flags and its rights to pages. -/
structure KeepsMode (u v : UserRegs) : Prop where
  es : v.es = u.es
  cs : v.cs = u.cs
  ss : v.ss = u.ss
  ds : v.ds = u.ds
  fs : v.fs = u.fs
  gs : v.gs = u.gs
  systemFlags : v.systemFlags = u.systemFlags
  pkru : v.pkru = u.pkru

end WinCall
