-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Step

/-! What stays true of a process at every step. `Proofs` shows it. -/

namespace WinUser

/-- Each open handle has a number that Windows gives, and no two have the same. -/
def soundHandles : List Handle → Bool
  | [] => true
  | h :: rest => (h.closing || (isHandle h.value && !isOpen h.value rest)) && soundHandles rest

/-- Each mapping is one that Windows gives, and no two that are in use overlap. -/
def soundRegions : List Region → Bool
  | [] => true
  | r :: rest => (r.freeing || (isRegion r && apartFromAll r rest)) && soundRegions rest

def soundLoans : List Nat → Bool
  | [] => true
  | x :: rest => !has x rest && soundLoans rest

/-- No two threads have the same number. -/
def soundThreads : List Thread → Bool
  | [] => true
  | t :: rest => (thread? t.id rest).isNone && soundThreads rest

/-- Each handle in the list is open, or stands for no handle. -/
def allOpen (handles : List Handle) : List Nat → Bool
  | [] => true
  | v :: rest => (isNoHandle v || isOpen v handles) && allOpen handles rest

/-- What the call uses is open, unless it is the one that closes it. -/
def Pending.served (handles : List Handle) (p : Pending) : Bool :=
  (row p.api).effect.isClose || allOpen handles (handlesIn (row p.api).params p.args)

def allServed (handles : List Handle) : List Thread → Bool
  | [] => true
  | t :: rest =>
    (match t.pending with | some p => p.served handles | none => true) && allServed handles rest

structure State.Sound (s : State) : Prop where
  handles : soundHandles s.handles = true
  regions : soundRegions s.regions = true
  loans : soundLoans s.loans = true
  threads : soundThreads s.threads = true
  /-- No handle is closed while a call uses it. -/
  served : allServed s.handles s.threads = true

end WinUser
