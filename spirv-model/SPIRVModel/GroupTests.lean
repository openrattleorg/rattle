-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import SPIRVModel.Group

open SPIRVModel SPIRVModel.Group

private def zeros (n : Nat) : Array UInt32 := Array.replicate n 0
private def backwards : List (Fin localSize) := (List.finRange localSize).reverse

private def outputOf (run : Except Refusal Run) : Option (Array UInt32) := (run.toOption).map Run.output

private def refusal (run : Except Refusal Run) : Option Refusal := match run with
  | .ok _ => none
  | .error refusal => some refusal

/-- `code` in each of `groups` workgroups that share `sharedWords` words, over an output of `words` zeros. -/
private def tried (code : Code) (groups sharedWords words : Nat) (order := List.finRange localSize) :
    Except Refusal Run :=
  check ⟨sharedWords, code⟩ #[] #[] (zeros words) groups order

/-! The sum of each workgroup: full ones, a partial one, one with nothing in it, and a sum that wraps. -/

private def numbers (n : Nat) : Array UInt32 := (Array.range n).map fun i => (i * i + 3).toUInt32

private def slowSums (a : Array UInt32) (groups : Nat) : Array UInt32 :=
  (Array.range groups).map fun g => (a.extract (g * localSize) ((g + 1) * localSize)).foldl (· + ·) 0

#guard [0, 1, 31, 32, 33, 64, 70].all fun n =>
  let a := numbers n
  [List.finRange localSize, backwards].all fun order =>
    outputOf (check (groupSum n.toUInt32) a #[] (zeros 3) 3 order) == some (slowSums a 3)
#guard outputOf (check (groupSum 32) (Array.replicate 32 0x10000001) #[] (zeros 1) 1) == some #[32]

/-! A barrier orders what one invocation stores and another loads. -/

private def neighbour (between : Code → Code) : Code :=
  .store .shared .localX .globalX (between
    (.whenBelow .localX (.const 31) (.load 0 .shared (.binary .iadd .localX (.const 1))
      (.store .output .localX (.reg 0) .done)) .done))

#guard outputOf (tried (neighbour (.barrier 0)) 1 32 32) ==
  some ((Array.range 32).map fun i => if i < 31 then (i + 1).toUInt32 else 0)
-- Without it the load comes before the store, or after it in another order.
#guard refusal (tried (neighbour id) 1 32 32) == some (.unwritten ⟨0, 0⟩ 1)
#guard refusal (tried (neighbour id) 1 32 32 backwards) ==
  some (.race ⟨⟨⟨0, 31⟩, 0, .shared, 31, .write⟩, ⟨⟨0, 30⟩, 0, .shared, 31, .read⟩⟩)

-- Not those of another workgroup: both store to word 0, on two sides of a barrier.
private def firstThenSecond : Code :=
  .whenBelow .globalX (.const 1) (.store .output (.const 0) (.const 7) .done)
    (.barrier 0 (.whenBelow (.const 31) .globalX (.whenBelow .globalX (.const 33)
      (.store .output (.const 0) (.const 8) .done) .done) .done))
#guard refusal (tried firstThenSecond 2 0 1) ==
  some (.race ⟨⟨⟨0, 0⟩, 0, .output, 0, .write⟩, ⟨⟨1, 0⟩, 1, .output, 0, .write⟩⟩)
#guard outputOf (tried firstThenSecond 1 0 1) == some #[7]
-- In one workgroup the barrier is enough.
#guard outputOf (tried (.whenBelow .localX (.const 1) (.store .output (.const 0) (.const 7) .done)
  (.barrier 0 (.whenBelow (.const 30) .localX (.store .output (.const 0) (.const 8) .done) .done))) 1 0 1) == some #[8]

-- Each workgroup has shared memory of its own, and it starts undefined in each.
#guard outputOf (tried (.whenBelow .localX (.const 1) (.store .shared (.const 0) .workgroup
  (.load 0 .shared (.const 0) (.store .output .workgroup (.reg 0) .done))) .done) 3 1 3) == some #[0, 1, 2]
#guard refusal (tried (.whenBelow .localX (.const 1) (.whenBelow .workgroup (.const 1)
  (.store .shared (.const 0) (.const 5) .done) (.load 0 .shared (.const 0) .done)) .done) 2 1 0) ==
    some (.unwritten ⟨1, 0⟩ 0)

/-! All invocations of a workgroup wait at the same barrier. -/

#guard refusal (tried (.whenBelow .localX (.const 31) (.barrier 4 .done) .done) 1 0 0) ==
  some (.barrierMismatch ⟨0, 0⟩ ⟨0, 31⟩ (some 4) none)
#guard refusal (tried (.whenBelow .localX (.const 2) (.barrier 1 .done) (.barrier 2 .done)) 1 0 0) ==
  some (.barrierMismatch ⟨0, 0⟩ ⟨0, 2⟩ (some 1) (some 2))
#guard refusal (tried (.barrier 1 (.barrier 1 .done)) 1 0 0) == some (.repeatedBarrier 1)
#guard refusal (tried (.whenBelow .localX (.const 2) (.barrier 1 .done) (.barrier 1 .done)) 1 0 0) ==
  some (.repeatedBarrier 1)
-- Also behind each kind of instruction.
#guard [Code.load 0 .output (.const 0), .store .output .localX (.const 1), .atomic 0 .add .output (.const 0) (.const 1),
    .compareExchange 0 .output (.const 0) (.const 0) (.const 1)].all fun instruction =>
  refusal (tried (.barrier 1 (instruction (.barrier 1 .done))) 1 0 32) == some (.repeatedBarrier 1)
-- What is the same for the whole workgroup may decide about a barrier.
#guard (tried (.whenBelow .workgroup (.const 1) (.barrier 1 .done) (.barrier 2 .done)) 2 0 0).isOk

/-! Atomics: what they leave, what they give back, and what may stand beside them. -/

#guard AtomicOp.add.apply 0xffffffff 2 == 1
#guard AtomicOp.min.apply 5 0xffffffff == 5 && AtomicOp.min.apply 0xffffffff 5 == 5
#guard AtomicOp.max.apply 5 0xffffffff == 0xffffffff && AtomicOp.max.apply 0xffffffff 5 == 0xffffffff
#guard AtomicOp.and.apply 12 10 == 8 && AtomicOp.or.apply 12 10 == 14 && AtomicOp.xor.apply 12 10 == 6
#guard AtomicOp.exchange.apply 12 10 == 10

-- Invocation x works on word x and stores what it got back 32 words on.
private def once (op : AtomicOp) : Code :=
  .store .output .localX (.const 12) (.atomic 0 op .output .localX (.const 10)
    (.store .output (.binary .iadd .localX (.const 32)) (.reg 0) .done))
#guard [(AtomicOp.add, (22 : UInt32)), (.min, 10), (.max, 12), (.and, 8), (.or, 14), (.xor, 6), (.exchange, 10)].all
  fun (op, left) => outputOf (tried (once op) 1 0 64) == some (Array.replicate 32 left ++ Array.replicate 32 12)

-- Invocations of two workgroups count on one word. Each gets another number back.
private def tickets : Code :=
  .atomic 0 .add .output (.const 0) (.const 1)
    (.store .output (.binary .iadd (.const 1) (.reg 0)) (.const 1) .done)
#guard outputOf (tried tickets 2 0 65) == some (#[64] ++ Array.replicate 64 1)
#guard outputOf (tried tickets 2 0 65 backwards) == some (#[64] ++ Array.replicate 64 1)
-- A plain load or store on that word is a race, in the same workgroup and in another one.
#guard refusal (tried (.whenBelow .localX (.const 1) (.load 0 .output (.const 0) .done)
  (.atomic 0 .add .output (.const 0) (.const 1) .done)) 1 0 1) ==
    some (.race ⟨⟨⟨0, 0⟩, 0, .output, 0, .read⟩, ⟨⟨0, 1⟩, 0, .output, 0, .atomic⟩⟩)
#guard refusal (tried (.whenBelow .workgroup (.const 1) (.atomic 0 .add .output (.const 0) (.const 1) .done)
  (.whenBelow (.const 0) .workgroup (.store .output (.const 0) (.const 9) .done) .done)) 2 0 1) ==
    some (.race ⟨⟨⟨0, 31⟩, 0, .output, 0, .atomic⟩, ⟨⟨1, 0⟩, 0, .output, 0, .write⟩⟩)

-- One of the 32 finds 0 and stores its number. The others get that number back and store nothing.
private def claim : Code :=
  .compareExchange 0 .output (.const 0) (.const 0) (.binary .iadd .localX (.const 1))
    (.store .output (.binary .iadd .localX (.const 1)) (.reg 0) .done)
#guard outputOf (tried claim 1 0 33) == some (#[1, 0] ++ Array.replicate 31 1)
#guard outputOf (tried claim 1 0 33 backwards) == some (#[32] ++ Array.replicate 31 32 ++ #[0])

/-! Which two accesses conflict, without a dispatch around them. -/

private def written : Access := ⟨⟨0, 0⟩, 0, .output, 5, .write⟩
private def readElsewhere : Access := ⟨⟨1, 0⟩, 0, .output, 5, .read⟩
#guard conflicts written readElsewhere && conflicts readElsewhere written
#guard !conflicts written { readElsewhere with word := 6 }
#guard !conflicts written { readElsewhere with place := .a }
#guard !conflicts { written with kind := .read } readElsewhere

/-! What no dispatch may do. -/

#guard refusal (tried (.store .output .localX (.const 1) .done) 1 0 31) == some (.outOfBounds ⟨0, 31⟩ .output 31)
#guard refusal (tried (.store .shared .localX (.const 1) .done) 1 31 0) == some (.outOfBounds ⟨0, 31⟩ .shared 31)
#guard refusal (tried (.load 0 .a (.const 2) .done) 1 0 0) == some (.outOfBounds ⟨0, 0⟩ .a 2)
#guard refusal (tried (.load 0 .shared (.const 2) .done) 1 2 0) == some (.outOfBounds ⟨0, 0⟩ .shared 2)
#guard refusal (check ⟨0, .store .b (.const 0) (.const 1) .done⟩ #[0] #[0] #[] 1) == some (.readOnly ⟨0, 0⟩ .b)
#guard refusal (tried (.atomic 0 .add .shared (.const 0) (.const 1) .done) 1 1 0) == some (.unwritten ⟨0, 0⟩ 0)
#guard refusal (tried (.store .output (.const 0) (.reg 3) .done) 1 0 1) == some (.unsetRegister ⟨0, 0⟩ 3)
#guard refusal (tried .done (UInt32.size / localSize) 0 0) == some .tooManyInvocations
#guard (tried .done 0 0 0).isOk

-- An order has each invocation once.
#guard refusal (check (groupSum 1) #[7] #[] #[0] 1 []) == some .invalidOrder
#guard refusal (tried .done 1 0 0 (backwards.drop 1)) == some .invalidOrder
#guard refusal (tried .done 1 0 0 (0 :: backwards.drop 1 |>.map fun lane => if lane = 0 then 1 else lane)) ==
  some .invalidOrder

-- What an atomic gives back can decide whether there is a race: here only if invocation 1 comes before invocation 0.
private def raceInOneOrder : Code :=
  .whenBelow .localX (.const 2) (.atomic 0 .add .output (.const 0) (.const 1)
    (.whenBelow .localX (.const 1)
      (.whenBelow (.const 0) (.reg 0) (.store .output (.const 1) (.const 7) .done) .done)
      (.whenBelow (.const 0) .localX (.store .output (.const 1) (.const 8) .done) .done))) .done
#guard outputOf (tried raceInOneOrder 1 0 2) == some #[2, 8]
#guard refusal (tried raceInOneOrder 1 0 2 backwards) ==
  some (.race ⟨⟨⟨0, 1⟩, 0, .output, 1, .write⟩, ⟨⟨0, 0⟩, 0, .output, 1, .write⟩⟩)

-- `dispatch` runs a kernel with a race, and only `check` refuses it.
#guard outputOf (dispatch ⟨0, .store .output (.const 0) .localX .done⟩ #[] #[] #[9] 1) == some #[31]
#guard refusal (tried (.store .output (.const 0) .localX .done) 1 0 1) ==
  some (.race ⟨⟨⟨0, 0⟩, 0, .output, 0, .write⟩, ⟨⟨0, 1⟩, 0, .output, 0, .write⟩⟩)
