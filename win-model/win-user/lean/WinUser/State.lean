-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Rows

/-! What the model keeps of a process, and the rules for a handle or a mapping that Windows gives.
What files, sockets and the console hold is not kept: a reply may have any bytes that fit its row. -/

namespace WinUser

structure Handle where
  value : Nat
  kind : Kind
  /-- Whether a child inherits it, if that is known. -/
  inherits : Option Bool
  /-- `HANDLE_FLAG_PROTECT_FROM_CLOSE`, if that is known. -/
  keeps : Option Bool
  /-- A call that closes it has started. The program may not use it any more, and Windows may give
  its number to another thread before that call returns. -/
  closing : Bool
  deriving DecidableEq, Repr

/-- A mapping of `VirtualAlloc`, in whole pages. -/
structure Region where
  base : Nat
  size : Nat
  /-- As `Handle.closing`. -/
  freeing : Bool
  deriving DecidableEq, Repr

/-- What is known of the number that `GetLastError` would give. -/
inductive Known
  | unknown
  /-- Some code of a failure. -/
  | failure
  | exactly (code : Nat)
  deriving DecidableEq, Repr

structure Pending where
  api : Api
  args : List Arg
  /-- The highest count of the clock that had been seen when the call started. -/
  ticks : Nat
  /-- The thread that this `CreateThread` makes has started. -/
  begun : Bool
  deriving DecidableEq, Repr

structure Thread where
  id : Nat
  error : Known
  socketError : Known
  pending : Option Pending
  deriving DecidableEq, Repr

structure State where
  handles : List Handle
  regions : List Region
  threads : List Thread
  /-- Threads whose `CreateThread` has returned and that have not started. -/
  unborn : Nat
  /-- Calls of `WSAStartup` that no `WSACleanup` has undone. -/
  winsock : Nat
  /-- Blocks to give back with `FreeEnvironmentStringsW`. -/
  loans : List Nat
  /-- Answers that stay the same, by `Effect.constant` or, for a standard stream, by its number. -/
  facts : List (Nat × Nat)
  /-- The program has closed a standard handle, so what `GetStdHandle` first gives from now on may
  be the number of a closed one, and gives no right to use it. -/
  standardClosed : Bool
  ticks : Nat
  /-- The codes of the calls that end the process. -/
  ending : List Nat
  deriving DecidableEq, Repr

/-- The first thread, before its first instruction. -/
def State.initial : State where
  handles := []
  regions := []
  threads := [{ id := 0, error := .unknown, socketError := .unknown, pending := none }]
  unborn := 0
  winsock := 0
  loans := []
  facts := []
  standardClosed := false
  ticks := 0
  ending := []

/-! ## Handles -/

/-- A number that can be a handle: a multiple of 4 that is a sign-extended 32-bit number, and
neither null nor all ones. -/
def isHandle (value : Nat) : Bool :=
  value % 4 == 0 && value != 0 && value < top64
    && (value < 0x80000000 || 0xFFFFFFFF80000000 ≤ value)

/-- The handle that the program may use under this number. -/
def open? (value : Nat) : List Handle → Option Handle
  | [] => none
  | h :: rest => if h.value == value && !h.closing then some h else open? value rest

def isOpen (value : Nat) (handles : List Handle) : Bool := (open? value handles).isSome

/-- Adds a handle, if Windows may give this number now. -/
def addHandle (h : Handle) (handles : List Handle) : Option (List Handle) :=
  if isHandle h.value && !isOpen h.value handles then some (h :: handles) else none

/-- Marks the open handle with this number as closing. -/
def startClosing (value : Nat) : List Handle → List Handle
  | [] => []
  | h :: rest =>
    if h.value == value && !h.closing then { h with closing := true } :: rest
    else h :: startClosing value rest

/-- Forgets one closing handle with this number. -/
def dropClosing (value : Nat) : List Handle → List Handle
  | [] => []
  | h :: rest => if h.value == value && h.closing then rest else h :: dropClosing value rest

/-- One closing handle with this number. -/
def closing? (value : Nat) : List Handle → Option Handle
  | [] => none
  | h :: rest => if h.value == value && h.closing then some h else closing? value rest

/-- Changes the two flags of the open handle with this number. -/
def setFlags (value : Nat) (inherits keeps : Option Bool) : List Handle → List Handle
  | [] => []
  | h :: rest =>
    if h.value == value && !h.closing then { h with inherits, keeps } :: rest
    else h :: setFlags value inherits keeps rest

def noSockets : List Handle → Bool
  | [] => true
  | h :: rest => h.kind != .socket && noSockets rest

/-! ## Mappings -/

def pageBytes : Nat := 4096
/-- `dwAllocationGranularity`. -/
def granularity : Nat := 65536
/-- The end of the addresses that a program can have. -/
def topAddress : Nat := 0x7FFFFFFF0000

def apart (a b : Region) : Bool := a.base + a.size ≤ b.base || b.base + b.size ≤ a.base

/-- Apart from each mapping that is not being freed. -/
def apartFromAll (r : Region) : List Region → Bool
  | [] => true
  | other :: rest => (other.freeing || apart r other) && apartFromAll r rest

def isRegion (r : Region) : Bool :=
  r.base % granularity == 0 && granularity ≤ r.base && 0 < r.size && r.base + r.size ≤ topAddress

def addRegion (r : Region) (regions : List Region) : Option (List Region) :=
  if isRegion r && apartFromAll r regions then some (r :: regions) else none

/-- The mapping, not being freed, that has this address. -/
def regionOf (address : Nat) : List Region → Option Region
  | [] => none
  | r :: rest =>
    if !r.freeing && r.base ≤ address && address < r.base + r.size then some r
    else regionOf address rest

def startFreeing (base : Nat) : List Region → List Region
  | [] => []
  | r :: rest =>
    if r.base == base && !r.freeing then { r with freeing := true } :: rest
    else r :: startFreeing base rest

def dropFreeing (base : Nat) : List Region → List Region
  | [] => []
  | r :: rest => if r.base == base && r.freeing then rest else r :: dropFreeing base rest

def isFreeing (base : Nat) : List Region → Bool
  | [] => false
  | r :: rest => (r.base == base && r.freeing) || isFreeing base rest

/-! ## Threads -/

def thread? (id : Nat) : List Thread → Option Thread
  | [] => none
  | t :: rest => if t.id == id then some t else thread? id rest

/-- Puts `new` in the place of the thread with its number. -/
def setThread (new : Thread) : List Thread → List Thread
  | [] => []
  | t :: rest => if t.id == new.id then new :: rest else t :: setThread new rest

def dropThread (id : Nat) : List Thread → List Thread
  | [] => []
  | t :: rest => if t.id == id then rest else t :: dropThread id rest

/-- The handles that a call names as parameters, those in the list of `WSAPoll` included. -/
def handlesIn : List Param → List Arg → List Nat
  | .handle _ :: params, .num v :: args => v :: handlesIn params args
  | .polled _ :: params, .cell bytes :: args => sockets bytes.length bytes ++ handlesIn params args
  | _ :: params, _ :: args => handlesIn params args
  | _, _ => []
where
  /-- The sockets of the entries, but not the numbers that `WSAPoll` skips (as `int`, negative). -/
  sockets : Nat → List Nat → List Nat
    | 0, _ => []
    | fuel + 1, bytes =>
      if bytes.length < 16 then [] else
      let s := number (bytes.take 8)
      if s == ones64 then sockets fuel (bytes.drop 16) else s :: sockets fuel (bytes.drop 16)

def Effect.isClose : Effect → Bool
  | .closes | .closesSocket => true
  | _ => false

/-- A call that closes a handle does not use its number any more: Windows may have given the
number to another thread, which may close it in turn before the first close returns. -/
def Pending.uses (p : Pending) (value : Nat) : Bool :=
  !(row p.api).effect.isClose && has value (handlesIn (row p.api).params p.args)

/-- A call that has not returned uses this handle. -/
def inUse (value : Nat) : List Thread → Bool
  | [] => false
  | t :: rest => (match t.pending with | some p => p.uses value | none => false) || inUse value rest

/-- A call of Winsock has not returned. -/
def inWinsock : List Thread → Bool
  | [] => false
  | t :: rest =>
    (match t.pending with | some p => (row p.api).dll == .ws2_32 | none => false) || inWinsock rest

end WinUser
