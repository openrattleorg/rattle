-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Api
import WinUser.Bytes
import WinUser.Signature

/-! How many bits of a register or stack slot count. The rows of WinUser give values only, so this
file adds the widths of the types on Microsoft's pages. -/

namespace WinCall
open WinUser (Api Param Returns has top32)

/-- The width of a type with this many values. -/
def bitsFor (limit : Nat) : Nat :=
  if limit ≤ 0x100 then 8 else if limit ≤ 0x10000 then 16 else if limit ≤ top32 then 32 else 64

/-- The parameters with a list of values (`oneOf`) that have 32 bits. -/
def narrow : Api → List Nat
  | .GetStdHandle => [0]
  | .VirtualAlloc => [2, 3]
  | .VirtualFree => [2]
  | .CreateThread => [4]
  | .CompareStringOrdinal => [4]
  | .CreateWaitableTimerExW => [2]
  | .CreateFileW => [4]
  | .SetFilePointerEx => [3]
  | .GetFileInformationByHandleEx => [1]
  | .SetFileInformationByHandle => [1]
  | .LockFileEx => [2]
  | .UnlockFileEx => [1]
  | .MoveFileExW => [2]
  | .DeviceIoControl => [1, 3]
  | .DuplicateHandle => [5, 6]
  | .WSASocketW => [4]
  | .shutdown => [1]
  | .ioctlsocket => [1]
  | .WSAIoctl => [1, 5]
  | _ => []

/-- A parameter that is not listed counts with all 64 bits, which asks more of the program, not
less. -/
def listedBits (api : Api) (index : Nat) : Nat :=
  match api with
  | .WSAStartup => 16
  | api => if has index (narrow api) then 32 else 64

def paramBits (api : Api) (index : Nat) : Param → Nat
  | .below limit => bitsFor limit
  | .flags _ => 32
  | .oneOf _ => listedBits api index
  | _ => 64

def resultBits : Returns → Nat
  | .nothing | .never => 0
  | .any limit | .nonzero limit | .unless limit _ => bitsFor limit
  | .among _ bad => if bad < top32 then 32 else 64
  | .count _ _ | .code | .wait _ => 32

end WinCall
