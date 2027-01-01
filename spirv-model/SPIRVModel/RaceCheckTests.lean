-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import SPIRVModel.RaceCheck

open SPIRVModel SPIRVModel.RaceCheck

private def first : Invocation := ⟨0, 0⟩
private def secondGroup : Invocation := ⟨1, 0⟩
private def readAtZero : Access := ⟨first, .inputA, 0, .read⟩
private def writeAtZero : Access := ⟨secondGroup, .inputA, 0, .write⟩

-- Positive control for a checker that always reports no conflict.
#guard firstConflict #[readAtZero, writeAtZero] == some ⟨readAtZero, writeAtZero⟩
#guard firstConflict #[writeAtZero, readAtZero] == some ⟨writeAtZero, readAtZero⟩
#guard firstConflict #[readAtZero, { writeAtZero with kind := .read }] == none
#guard firstConflict #[readAtZero, { writeAtZero with invocation := first }] == none
#guard firstConflict #[readAtZero, { writeAtZero with binding := .inputB }] == none
#guard firstConflict #[readAtZero, { writeAtZero with word := 1 }] == none

private def inputA := (Array.range 33).map Nat.toUInt32
private def inputB := Array.replicate 33 (10 : UInt32)

-- A full group and one active lane in a partial group.
#guard
  match checkDispatch vectorAdd inputA inputB 33 with
  | .ok run =>
    some run.output == dispatch vectorAdd inputA inputB 33 &&
    run.output == (Array.range 33).map (fun i => (i + 10).toUInt32) &&
    run.accesses.size == 99 &&
    run.accesses[96]? == some ⟨secondGroup, .inputA, 32, .read⟩ &&
    run.accesses[97]? == some ⟨secondGroup, .inputB, 32, .read⟩ &&
    run.accesses[98]? == some ⟨secondGroup, .output, 32, .write⟩
  | .error _ => false

private def planted := checkDispatch vectorAdd inputA inputB 33 .localX

#guard
  match planted with
  | .error (.race race) =>
    race.earlier == ⟨first, .output, 0, .write⟩ && race.earlier.byteOffset == 0 &&
    race.later == ⟨secondGroup, .output, 0, .write⟩ && race.later.byteOffset == 0
  | _ => false

#guard (checkDispatch vectorAdd #[] #[] 0).toOption == some ⟨#[], #[]⟩
#guard
  match checkDispatch vectorAdd #[] #[] UInt32.size with
  | .error .invalidCount => true
  | _ => false
#guard
  match checkDispatch vectorAdd inputA (inputB.extract 0 32) 33 with
  | .error (.invalidLoad point) => point == secondGroup
  | _ => false

-- The index load precedes the payload load. All three touches name distinct
-- bindings even when they share the same byte offset.
#guard (checkDispatch (.load .a (.load .b .globalX)) #[7, 42] #[1] 1).toOption ==
  some ⟨#[42], #[⟨first, .inputB, 0, .read⟩, ⟨first, .inputA, 1, .read⟩,
    ⟨first, .output, 0, .write⟩]⟩
