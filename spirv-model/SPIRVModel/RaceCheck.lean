-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import SPIRVModel.Kernel
import Std.Data.HashMap

namespace SPIRVModel.RaceCheck

/-- One invocation in the one-dimensional dispatch. -/
structure Invocation where
  workgroup : Nat
  localIndex : Nat
deriving Repr, BEq

/-- The three separate storage buffers of descriptor set zero. -/
inductive Binding where
  | inputA | inputB | output
deriving Repr, BEq, Hashable

inductive AccessKind where
  | read | write
deriving Repr, BEq

/-- Every payload access is a four-byte word aligned within its binding. -/
structure Access where
  invocation : Invocation
  binding : Binding
  word : Nat
  kind : AccessKind
deriving Repr, BEq

def Access.byteOffset (access : Access) : Nat := access.word * 4

structure Conflict where
  earlier : Access
  later : Access
deriving Repr, BEq

def conflicts (earlier later : Access) : Bool :=
  earlier.invocation != later.invocation && earlier.binding == later.binding &&
    earlier.word == later.word && (earlier.kind == .write || later.kind == .write)

/-- Only accesses to one binding and word can conflict. Keep the earlier
invocation with the access so a refusal reports both participants. -/
def firstConflict (accesses : Array Access) : Option Conflict := Id.run do
  let mut seen : Std.HashMap (Binding × Nat) (List Access) := {}
  for access in accesses do
    let key := (access.binding, access.word)
    let previous := (seen[key]?).getD []
    if let some earlier := previous.find? (fun prior => conflicts prior access) then
      return some ⟨earlier, access⟩
    seen := seen.insert key (access :: previous)
  return none

inductive StoreIndex where
  | globalX | localX

inductive Refusal where
  | invalidCount
  | invalidLoad (invocation : Invocation)
  | race (conflict : Conflict)
deriving Repr, BEq

structure Run where
  output : Array UInt32
  accesses : Array Access
deriving Repr, BEq

private def inputBinding : Input → Binding
  | .a => .inputA
  | .b => .inputB

/-- Visit the loads of a successful evaluation, including loads used to
compute an index. The kernel evaluator supplies the value of each index. -/
private def collectLoads (a b : Array UInt32) (x : UInt32) (point : Invocation) :
    Expr → Array Access → Option (Array Access)
  | .globalX, trace => some trace
  | .load buffer index, trace => do
    let before ← collectLoads a b x point index trace
    let word ← index.eval a b x
    return before.push ⟨point, inputBinding buffer, word.toNat, .read⟩
  | .binary _ lhs rhs, trace => do
    let left ← collectLoads a b x point lhs trace
    collectLoads a b x point rhs left

/-- Run the normal invocation model and log successful storage-buffer
accesses. `localX` changes only the store address for the planted fixture. -/
def traceDispatch (body : Expr) (a b : Array UInt32) (count : Nat)
    (storeIndex : StoreIndex := .globalX) : Except Refusal Run := do
  if count ≥ UInt32.size then throw .invalidCount
  let mut output := Array.replicate count (0 : UInt32)
  let mut accesses := #[]
  for group in [:(count + localSize - 1) / localSize] do
    for lane in List.finRange localSize do
      let point : Invocation := ⟨group, lane.val⟩
      match invoke body a b count group lane with
      | .skip => continue
      | .invalidLoad => throw (.invalidLoad point)
      | .store index value =>
        let some reads := collectLoads a b index.toUInt32 point body accesses
          | throw (.invalidLoad point)
        let word := match storeIndex with
          | .globalX => index
          | .localX => lane.val
        output := output.set! word value
        accesses := reads.push ⟨point, .output, word, .write⟩
  return ⟨output, accesses⟩

def checkDispatch (body : Expr) (a b : Array UInt32) (count : Nat)
    (storeIndex : StoreIndex := .globalX) : Except Refusal Run := do
  let run ← traceDispatch body a b count storeIndex
  if let some race := firstConflict run.accesses then
    throw (.race race)
  return run

end SPIRVModel.RaceCheck
