-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import SPIRVModel.FirstPair
import SPIRVModel.Kernel

/-! Kernels whose invocations work together: memory shared by a workgroup, barriers and atomics.

Invocations run one after another from one barrier to the next. That is one of the orders a device may take.
`check` refuses a dispatch in which this order has a data race. What an atomic gives back depends on the order. If that
decides about a branch or an index, another order can have accesses, and so a race, that this one doesn't have. -/

namespace SPIRVModel.Group

/-- `a` and `b` are read-only storage buffers, `output` is one that can be written, and `shared` is the
Workgroup storage class: each workgroup has its own. -/
inductive Place where
  | a | b | output | shared
deriving Repr, BEq, Hashable, DecidableEq

/-- OpAtomicIAdd, UMin, UMax, And, Or, Xor and Exchange, with Device scope and no memory semantics: an atomic orders
no other access. -/
inductive AtomicOp where
  | add | min | max | and | or | xor | exchange
deriving Repr, BEq, DecidableEq

def AtomicOp.apply : AtomicOp → UInt32 → UInt32 → UInt32
  | .add, old, value => old + value
  | .min, old, value => if value < old then value else old
  | .max, old, value => if old < value then value else old
  | .and, old, value => old &&& value
  | .or, old, value => old ||| value
  | .xor, old, value => old ^^^ value
  | .exchange, _, value => value

/-- What an invocation computes without touching memory. -/
inductive Value where
  | const (value : UInt32)
  | reg (index : Nat)
  | localX | workgroup | globalX
  | binary (op : IntOp) (lhs rhs : Value)
deriving Repr

/-- What an invocation does, in order. A result goes into a register. -/
inductive Code where
  | done
  | load (to : Nat) (place : Place) (index : Value) (next : Code)
  | store (place : Place) (index value : Value) (next : Code)
  /-- The register gets the word's value from before. -/
  | atomic (to : Nat) (op : AtomicOp) (place : Place) (index value : Value) (next : Code)
  /-- Stores `value` only over `expected`. The register gets the word's value from before. -/
  | compareExchange (to : Nat) (place : Place) (index expected value : Value) (next : Code)
  /-- OpControlBarrier for the workgroup, which also orders its accesses to both kinds of memory. -/
  | barrier (name : Nat) (next : Code)
  /-- Runs `body` if `lhs < rhs`, both without a sign, and then `next`. -/
  | whenBelow (lhs rhs : Value) (body next : Code)
deriving Repr

namespace Code

def append : Code → Code → Code
  | done, last => last
  | load to place index next, last => load to place index (next.append last)
  | store place index value next, last => store place index value (next.append last)
  | atomic to op place index value next, last => atomic to op place index value (next.append last)
  | compareExchange to place index expected value next, last =>
    compareExchange to place index expected value (next.append last)
  | barrier name next, last => barrier name (next.append last)
  | whenBelow lhs rhs body next, last => whenBelow lhs rhs body (next.append last)

def size : Code → Nat
  | done => 0
  | load _ _ _ next | store _ _ _ next | atomic _ _ _ _ _ next | compareExchange _ _ _ _ _ next
  | barrier _ next => next.size + 1
  | whenBelow _ _ body next => body.size + next.size + 1

theorem size_append (first last : Code) : (first.append last).size = first.size + last.size := by
  induction first <;> simp_all [append, size] <;> omega

/-- The names of all barriers, in the order in which they are written. -/
def barriers : Code → List Nat
  | done => []
  | load _ _ _ next | store _ _ _ next | atomic _ _ _ _ _ next | compareExchange _ _ _ _ _ next => next.barriers
  | barrier name next => name :: next.barriers
  | whenBelow _ _ body next => body.barriers ++ next.barriers

end Code

structure Invocation where
  workgroup : Nat
  localIndex : Nat
deriving Repr, BEq

inductive AccessKind where
  | read | write | atomic
deriving Repr, BEq

/-- `phase` counts the barriers that the invocation has passed. -/
structure Access where
  invocation : Invocation
  phase : Nat
  place : Place
  word : Nat
  kind : AccessKind
deriving Repr, BEq

structure Conflict where
  earlier : Access
  later : Access
deriving Repr, BEq

inductive Refusal where
  /-- More invocations than a 32-bit index can count. -/
  | tooManyInvocations
  /-- The order leaves out an invocation of the workgroup or has one twice. -/
  | invalidOrder
  | outOfBounds (invocation : Invocation) (place : Place) (word : Nat)
  | readOnly (invocation : Invocation) (place : Place)
  /-- Workgroup memory holds nothing defined until something is stored. -/
  | unwritten (invocation : Invocation) (word : Nat)
  | unsetRegister (invocation : Invocation) (index : Nat)
  /-- Two barriers with one name can't be told apart. -/
  | repeatedBarrier (name : Nat)
  /-- The two don't wait at the same barrier. `none` has ended. -/
  | barrierMismatch (first second : Invocation) (firstAt secondAt : Option Nat)
  | race (conflict : Conflict)
  /-- Never happens: each phase takes at least one instruction from each invocation. -/
  | unfinished
deriving Repr, BEq

/-- At least one of the two writes, and they aren't both atomic. An atomic counts as a write, also a
compare-and-exchange that stores nothing. A barrier orders two accesses of one workgroup.
Nothing orders those of different workgroups. -/
def conflicts (earlier later : Access) : Bool :=
  let sameGroup := earlier.invocation.workgroup == later.invocation.workgroup
  earlier.invocation != later.invocation && earlier.place == later.place && earlier.word == later.word &&
    (earlier.place != .shared || sameGroup) && !(sameGroup && earlier.phase != later.phase) &&
    (earlier.kind != .read || later.kind != .read) && !(earlier.kind == .atomic && later.kind == .atomic)

def firstConflict (accesses : Array Access) : Option Conflict :=
  (firstPair (fun access => (access.place, access.word)) conflicts accesses).map fun (earlier, later) =>
    ⟨earlier, later⟩

abbrev Registers := Nat → Option UInt32

def Registers.set (registers : Registers) (index : Nat) (value : UInt32) : Registers :=
  fun i => if i = index then some value else registers i

structure Memory where
  a : Array UInt32
  b : Array UInt32
  output : Array UInt32
  shared : Array (Option UInt32)
  accesses : Array Access

def Value.eval (who : Invocation) (registers : Registers) : Value → Except Refusal UInt32
  | .const value => .ok value
  | .reg index => match registers index with
    | some value => .ok value
    | none => .error (.unsetRegister who index)
  | .localX => .ok who.localIndex.toUInt32
  | .workgroup => .ok who.workgroup.toUInt32
  | .globalX => .ok (who.workgroup * localSize + who.localIndex).toUInt32
  | .binary op lhs rhs => do
    let l ← lhs.eval who registers
    let r ← rhs.eval who registers
    return op.apply l r

namespace Memory

def read (memory : Memory) (who : Invocation) (place : Place) (word : Nat) : Except Refusal UInt32 :=
  let buffer (words : Array UInt32) := match words[word]? with
    | some value => .ok value
    | none => .error (.outOfBounds who place word)
  match place with
  | .a => buffer memory.a
  | .b => buffer memory.b
  | .output => buffer memory.output
  | .shared => match memory.shared[word]? with
    | some (some value) => .ok value
    | some none => .error (.unwritten who word)
    | none => .error (.outOfBounds who place word)

def write (memory : Memory) (who : Invocation) (place : Place) (word : Nat) (value : UInt32) : Except Refusal Memory :=
  match place with
  | .a | .b => .error (.readOnly who place)
  | .output =>
    if word < memory.output.size then .ok { memory with output := memory.output.set! word value }
    else .error (.outOfBounds who place word)
  | .shared =>
    if word < memory.shared.size then .ok { memory with shared := memory.shared.set! word (some value) }
    else .error (.outOfBounds who place word)

def log (memory : Memory) (access : Access) : Memory := { memory with accesses := memory.accesses.push access }

end Memory

/-- An invocation that waits at a barrier. -/
structure Waiting where
  barrier : Nat
  registers : Registers
  next : Code

/-- Runs one invocation to its next barrier, or to its end (`none`). -/
def run (who : Invocation) (phase : Nat) (code : Code) (registers : Registers) (memory : Memory) :
    Except Refusal (Memory × Option Waiting) :=
  match code with
  | .done => .ok (memory, none)
  | .barrier name next => .ok (memory, some ⟨name, registers, next⟩)
  | .load to place index next => do
    let word := (← index.eval who registers).toNat
    let value ← memory.read who place word
    run who phase next (registers.set to value) (memory.log ⟨who, phase, place, word, .read⟩)
  | .store place index value next => do
    let word := (← index.eval who registers).toNat
    let memory ← memory.write who place word (← value.eval who registers)
    run who phase next registers (memory.log ⟨who, phase, place, word, .write⟩)
  | .atomic to op place index value next => do
    let word := (← index.eval who registers).toNat
    let old ← memory.read who place word
    let memory ← memory.write who place word (op.apply old (← value.eval who registers))
    run who phase next (registers.set to old) (memory.log ⟨who, phase, place, word, .atomic⟩)
  | .compareExchange to place index expected value next => do
    let word := (← index.eval who registers).toNat
    let old ← memory.read who place word
    let expected ← expected.eval who registers
    let value ← value.eval who registers
    let memory ← memory.write who place word (if old = expected then value else old)
    run who phase next (registers.set to old) (memory.log ⟨who, phase, place, word, .atomic⟩)
  | .whenBelow lhs rhs body next => do
    if (← lhs.eval who registers) < (← rhs.eval who registers) then run who phase (body.append next) registers memory
    else run who phase next registers memory
termination_by code.size
decreasing_by all_goals simp [Code.size, Code.size_append] <;> omega

structure Kernel where
  /-- Words of memory that each workgroup shares. -/
  sharedWords : Nat
  code : Code

/-- Runs one workgroup. `order` is the order in which its invocations take their turns in each phase. -/
def runGroup (kernel : Kernel) (workgroup : Nat) (memory : Memory)
    (order : List (Fin localSize) := List.finRange localSize) : Except Refusal Memory := do
  let mut memory := { memory with shared := Array.replicate kernel.sharedWords none }
  let mut turns := order.map fun lane => (Invocation.mk workgroup lane.val, (fun _ => none : Registers), kernel.code)
  for phase in [:kernel.code.size + 1] do
    let mut stopped : List (Invocation × Option Waiting) := []
    for (who, registers, code) in turns do
      let (after, waiting) ← run who phase code registers memory
      memory := after
      stopped := (who, waiting) :: stopped
    let some (first, firstAt) := stopped.getLast? | return memory
    for (second, secondAt) in stopped.reverse do
      if firstAt.map Waiting.barrier != secondAt.map Waiting.barrier then
        throw (.barrierMismatch first second (firstAt.map Waiting.barrier) (secondAt.map Waiting.barrier))
    turns := stopped.reverse.filterMap fun (who, waiting) => waiting.map fun w => (who, w.registers, w.next)
    if turns.isEmpty then return memory
  throw .unfinished

structure Run where
  output : Array UInt32
  accesses : Array Access
deriving Repr, BEq

/-- Runs `groups` workgroups one after another, without a look at races. `output` is what the buffer holds before. -/
def dispatch (kernel : Kernel) (a b output : Array UInt32) (groups : Nat)
    (order : List (Fin localSize) := List.finRange localSize) : Except Refusal Run := do
  if groups * localSize ≥ UInt32.size then throw .tooManyInvocations
  unless order.isPerm (List.finRange localSize) do throw .invalidOrder
  let names := kernel.code.barriers
  if let some name := names.find? (fun name => names.count name > 1) then throw (.repeatedBarrier name)
  let mut memory : Memory := ⟨a, b, output, #[], #[]⟩
  for workgroup in [:groups] do
    memory ← runGroup kernel workgroup memory order
  return ⟨memory.output, memory.accesses⟩

/-- The same, and refuses a data race. A pass speaks for this dispatch with these inputs in this order only. -/
def check (kernel : Kernel) (a b output : Array UInt32) (groups : Nat)
    (order : List (Fin localSize) := List.finRange localSize) : Except Refusal Run := do
  let run ← dispatch kernel a b output groups order
  if let some conflict := firstConflict run.accesses then throw (.race conflict)
  return run

/-- Each workgroup adds up its 32 words of `a` in shared memory, in halves, and stores the sum in its word of `output`.
An index from `count` on adds 0. -/
def groupSum (count : UInt32) : Kernel where
  sharedWords := localSize
  code :=
    let halves := [16, 8, 4, 2, 1].foldr (init := Code.whenBelow .localX (.const 1)
        (.load 0 .shared (.const 0) (.store .output .workgroup (.reg 0) .done)) .done) fun half rest =>
      .barrier half.toNat (.whenBelow .localX (.const half)
        (.load 0 .shared .localX (.load 1 .shared (.binary .iadd .localX (.const half))
          (.store .shared .localX (.binary .iadd (.reg 0) (.reg 1)) .done))) rest)
    .store .shared .localX (.const 0) (.whenBelow .globalX (.const count)
      (.load 0 .a .globalX (.store .shared .localX (.reg 0) .done)) halves)

end SPIRVModel.Group
