-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Api
import WinUser.Bytes

/-! How a row of the table in `Rows` describes one function: what the program must pass, what
Windows may read and write, what it may answer, and what the call does to the process.

The claim: in a call that a row covers, Windows uses the caller's memory and returns only as the row
says. Parameters are numbered from 0. -/

namespace WinUser

/-- What the program passes for one parameter. A buffer is what the program lets Windows use: it
owns those bytes for the whole call. -/
inductive Arg
  /-- A number, a handle or an address. -/
  | num (value : Nat)
  | null
  /-- Bytes to read. -/
  | bytes (contents : List Nat)
  /-- Room to write, with nothing in it that Windows reads. -/
  | room (size : Nat)
  /-- Bytes to read and write. -/
  | cell (contents : List Nat)
  deriving DecidableEq, Repr

/-- The length of a buffer in bytes. -/
inductive Extent
  | fixed (bytes : Nat)
  /-- As many items as a number says. -/
  | items (param itemBytes : Nat)
  /-- As many bytes as the 32-bit number that a parameter points to. -/
  | pointed (param : Nat)
  deriving DecidableEq, Repr

/-- What a call that succeeds has written, from the start of the buffer. It may have written more,
up to the end. A call that fails may have written anything there. -/
inductive Fill
  /-- All of it. -/
  | whole
  /-- These bytes at least. -/
  | first (bytes : Nat)
  /-- As many items as the 32-bit number that it wrote for a parameter. -/
  | counted (param itemBytes : Nat)
  /-- As many bytes as the result. -/
  | result
  /-- If the result is less than this parameter, that many UTF-16 units, none zero, and a zero. -/
  | text (param : Nat)
  /-- A 32-bit number, at most this parameter. -/
  | atMost (param : Nat)
  /-- What a class of `GetFileInformationByHandleEx`, which this parameter names, always has. -/
  | info (param : Nat)
  /-- Nothing is promised. -/
  | perhaps
  deriving DecidableEq, Repr

/-- What the table of handles must say of one that is passed. -/
inductive Need
  /-- A file, pipe, console or standard stream. A call on no handle (0 or all ones) is covered too:
  it fails. -/
  | io
  /-- Anything but a socket. -/
  | kernel
  | timer
  /-- A timer or a thread. -/
  | waitable
  | socket
  | any
  deriving DecidableEq, Repr

inductive Param
  | below (limit : Nat)
  | oneOf (values : List Nat)
  /-- No bits but these. -/
  | flags (mask : Nat)
  /-- Only a null pointer is covered. -/
  | null
  /-- An address that Windows compares, reads or gives back, and not null. -/
  | address
  | handle (need : Need)
  /-- Null, or `SECURITY_ATTRIBUTES` with no descriptor: it says whether a child inherits. -/
  | security
  /-- UTF-16 with its zero. -/
  | text
  | reads (size : Extent) (optional : Bool)
  | writes (size : Extent) (fill : Fill) (optional : Bool)
  | updates (size : Extent) (fill : Fill) (optional : Bool)
  /-- The entries of `WSAPoll`: as many as a parameter says. Windows writes only `revents`. -/
  | polled (param : Nat)
  deriving DecidableEq, Repr

/-- The answer, a number at its own width: the rest of `rax` means nothing. -/
inductive Returns
  | nothing
  | never
  /-- Any number below this. The call does not fail. -/
  | any (limit : Nat)
  /-- Not zero. The call does not fail. -/
  | nonzero (limit : Nat)
  /-- `bad` for a failure, else any other number below `limit`. -/
  | unless (limit bad : Nat)
  /-- `bad` for a failure, else one of these. -/
  | among (values : List Nat) (bad : Nat)
  /-- `bad` for a failure, else a count that is at most this parameter. -/
  | count (param bad : Nat)
  /-- Zero, or else an error code, which `GetLastError` need not know. -/
  | code
  /-- `WAIT_OBJECT_0`, `WAIT_TIMEOUT` if this parameter is not `INFINITE`, or `WAIT_FAILED`. -/
  | wait (param : Nat)
  deriving DecidableEq, Repr

inductive Kind
  | file | pipe | timer | thread
  /-- What `GetStdHandle` gave. -/
  | standard
  | socket
  deriving DecidableEq, Repr

/-- What the call does to the process. `State` says what is kept of it, and `Step` how. -/
inductive Effect
  | none
  /-- The result is a new handle. A child inherits it as the `security` parameter says. -/
  | opens (kind : Kind) (security : Nat)
  /-- As `opens` for a thread, which also starts one. -/
  | startsThread
  /-- Parameters 0 and 1 get new handles. -/
  | opensPipe
  /-- Parameter 3 gets a new handle for what parameter 1 names. -/
  | copies
  | closes
  | closesSocket
  /-- `GetHandleInformation` and `SetHandleInformation`. -/
  | tellsFlags
  | setsFlags
  | opensSocket
  | accepts
  | startsWinsock
  | stopsWinsock
  | allocates
  | frees
  /-- The result is a block that the program gives back once. -/
  | lends
  | takesBack
  | standard
  /-- The result is the same at every call. -/
  | constant (key : Nat)
  /-- What is written for parameter 0 is the same at every call. -/
  | constantOut (key : Nat)
  | ticks
  | tellsError
  | setsError
  | tellsSocketError
  /-- The process ends with this parameter. -/
  | ends (param : Nat)
  | polls
  deriving DecidableEq, Repr

/-- What the program may read through a pointer that is the result. -/
inductive Behind
  | nothing | text | environment
  deriving DecidableEq, Repr

structure Row where
  dll : Dll
  params : List Param
  returns : Returns
  effect : Effect := .none
  behind : Behind := .nothing
  deriving DecidableEq, Repr

/-- What Windows gives back. -/
structure Reply where
  result : Nat := 0
  /-- For each parameter that was written, by its number, the bytes from the start of the buffer. -/
  outputs : List (Nat × List Nat) := []
  /-- What is behind a pointer that is the result (`Row.behind`). -/
  behind : List Nat := []
  deriving DecidableEq, Repr

end WinUser
