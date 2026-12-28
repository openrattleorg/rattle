-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0

/-! Numbers, bytes and lists. Everything is a natural number, so that the antt version can say the
same: a byte is below 256, and a negative `int` is its two's complement at its width. -/

namespace WinUser

def top32 : Nat := 0x100000000
def top64 : Nat := 0x10000000000000000

/-- `INVALID_HANDLE_VALUE`, `INVALID_SOCKET` and the pseudo handle of the process: all ones. -/
def ones64 : Nat := 0xFFFFFFFFFFFFFFFF
/-- `SOCKET_ERROR`, `INVALID_FILE_ATTRIBUTES`, `WAIT_FAILED` and `INFINITE`: all ones in 32 bits. -/
def ones32 : Nat := 0xFFFFFFFF

/-- The number that bytes hold, least first. -/
def number : List Nat → Nat
  | [] => 0
  | b :: rest => b + 256 * number rest

def areBytes : List Nat → Bool
  | [] => true
  | b :: rest => b < 256 && areBytes rest

/-- How many UTF-16 units come before the first zero one, or none if no unit is zero. -/
def textLength : List Nat → Option Nat
  | low :: high :: rest =>
    if low + 256 * high == 0 then some 0 else (textLength rest).map (· + 1)
  | _ => none

/-- These bytes are a UTF-16 text with its zero, and no more. -/
def isText (bytes : List Nat) : Bool :=
  match textLength bytes with
  | some n => bytes.length == 2 * n + 2
  | none => false

/-- `A=1`, `B=2` and so on, each with its zero, then one more zero. There may be nothing before
that. -/
def isEnvironment (fuel : Nat) (bytes : List Nat) : Bool :=
  match fuel with
  | 0 => false
  | fuel + 1 =>
    match textLength bytes with
    | none => false
    | some 0 => bytes.length == 2 || bytes.length == 4
    | some (n + 1) => isEnvironment fuel (bytes.drop (2 * n + 4))

/-- No bits of `value` but those of `mask`, looking at `fuel` bits. -/
def within (fuel value mask : Nat) : Bool :=
  match fuel with
  | 0 => value == 0
  | fuel + 1 => value % 2 ≤ mask % 2 && within fuel (value / 2) (mask / 2)

def at? {α : Type} : List α → Nat → Option α
  | [], _ => none
  | x :: _, 0 => some x
  | _ :: rest, n + 1 => at? rest n

/-- The value kept under a number. -/
def find {α : Type} (key : Nat) : List (Nat × α) → Option α
  | [] => none
  | (k, x) :: rest => if k == key then some x else find key rest

def has (x : Nat) : List Nat → Bool
  | [] => false
  | y :: rest => y == x || has x rest

def roundUp (unit n : Nat) : Nat := (n + (unit - 1)) / unit * unit

end WinUser
