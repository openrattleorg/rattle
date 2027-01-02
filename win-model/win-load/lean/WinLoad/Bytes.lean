-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0

/-! Files, numbers in them, and answers with a reason. A byte is a number below 256. -/

namespace WinLoad

structure File where
  size : Nat
  byte : Nat → Nat

/-- A run of bytes at a place in a file. -/
structure Piece where
  start : Nat
  bytes : List Nat

def nth : List Nat → Nat → Nat
  | [], _ => 0
  | x :: _, 0 => x
  | _ :: rest, n + 1 => nth rest n

def inPieces : List Piece → Nat → Nat
  | [], _ => 0
  | p :: rest, i =>
    if i < p.start then inPieces rest i
    else if i < p.start + p.bytes.length then nth p.bytes (i - p.start)
    else inPieces rest i

/-- A file that is zero but for these runs. The first run that has a place counts. -/
def fileOf (size : Nat) (pieces : List Piece) : File := { size, byte := inPieces pieces }

/-- The little-endian number in `width` bytes from `start`. -/
def uint (byte : Nat → Nat) (width start : Nat) : Nat :=
  match width with
  | 0 => 0
  | width + 1 => byte start + 256 * uint byte width (start + 1)

/-- Byte `k` of a number, least first. -/
def byteOf (n : Nat) : (k : Nat) → Nat
  | 0 => n % 256
  | k + 1 => byteOf (n / 256) k

def roundUp (unit n : Nat) : Nat := (n + (unit - 1)) / unit * unit

def every {α : Type} (test : α → Bool) : List α → Bool
  | [] => true
  | x :: rest => test x && every test rest

end WinLoad
