-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import SPIRVModel.GroupEmit

/-! Kernels that `cosim/run.py` runs in the model and on a driver. None of their results depends on the order of the
invocations, so both must give the same. For `n` invocations `a` and `b` have `n` words and `output` has `2 * n + 1`. -/

namespace SPIRVModel.Group

/-- All invocations apply `op` to word 0, each with its word of `a`. Not for exchange, where the last one wins. -/
def together (op : AtomicOp) : Kernel :=
  ⟨0, .load 0 .a .globalX (.atomic 1 op .output (.const 0) (.reg 0) .done)⟩

/-- Each invocation has two words of its own: it puts its word of `a` into the first, changes that with `change` and
keeps what it got back in the second. Its word of `b` is in register 1. -/
private def alone (change : Value → Code → Code) : Kernel :=
  let own := Value.binary .imul (.const 2) .globalX
  ⟨0, .load 0 .a .globalX (.load 1 .b .globalX (.store .output own (.reg 0) (change own
    (.store .output (.binary .iadd own (.const 1)) (.reg 2) .done))))⟩

def each (op : AtomicOp) : Kernel := alone fun own next => .atomic 2 op .output own (.reg 1) next

/-- Stores the invocation's number where the two inputs are equal. -/
def eachCompare : Kernel := alone fun own next => .compareExchange 2 .output own (.reg 1) .globalX next

/-- Word 0 counts the invocations, and each marks the word of the number that it got. Starts with zeros. -/
def tickets : Kernel :=
  ⟨0, .atomic 0 .add .output (.const 0) (.const 1)
    (.store .output (.binary .iadd (.const 1) (.reg 0)) (.const 1) .done)⟩

/-- One invocation finds 0 in word 0 and stores 1. Word 1 counts the others. Starts with zeros. -/
def claim : Kernel :=
  ⟨0, .compareExchange 0 .output (.const 0) (.const 0) (.const 1)
    (.atomic 1 .add .output (.const 1) (.reg 0) .done)⟩

/-- Each invocation puts a word of `a` into `place` and, after a barrier, takes the one of its neighbour. -/
def rotate (place : Place) : Kernel :=
  let at' := if place = .shared then Value.localX else .globalX
  ⟨if place = .shared then localSize else 0,
    .load 0 .a .globalX (.store place at' (.reg 0) (.barrier 0
      (.whenBelow .localX (.const 31) (.load 0 place (.binary .iadd at' (.const 1)) .done)
        (.barrier 1 (.store .output .globalX (.reg 0) .done)))))⟩

/-- Each workgroup passes its words of `a` through one shared word with exchange. Whatever the order, each value and
the 7 from before comes out once, the last one after the barrier. Word `workgroup` of `output` adds them up. -/
def passOn : Kernel :=
  ⟨1, .whenBelow .localX (.const 1) (.store .shared (.const 0) (.const 7) (.store .output .workgroup (.const 0) .done))
    (.barrier 0 (.load 0 .a .globalX (.atomic 1 .exchange .shared (.const 0) (.reg 0)
      (.atomic 2 .add .output .workgroup (.reg 1) (.barrier 1
        (.whenBelow .localX (.const 1) (.load 3 .shared (.const 0)
          (.atomic 2 .add .output .workgroup (.reg 3) .done)) .done))))))⟩

def kernels : List (String × Kernel) :=
  let named := [("add", AtomicOp.add), ("min", .min), ("max", .max), ("and", .and), ("or", .or), ("xor", .xor)]
  [0, 1, 33, 96].map (fun count => (s!"sum-{count}", groupSum count)) ++
  named.map (fun (name, op) => (s!"together-{name}", together op)) ++
  (named ++ [("exchange", AtomicOp.exchange)]).map (fun (name, op) => (s!"each-{name}", each op)) ++
  [("each-compare", eachCompare), ("tickets", tickets), ("claim", claim), ("rotate-shared", rotate .shared),
   ("rotate-output", rotate .output), ("pass-on", passOn)]

#guard kernels.all fun (_, kernel) => (assembly kernel).isOk

-- The results are the same in the opposite order of the invocations.
#guard kernels.all fun (_, kernel) =>
  let a := (Array.range 96).map fun i => (i * 2654435761 + 11).toUInt32
  let b := a.mapIdx fun i word => if i % 3 = 0 then word else word * 7
  let zeros := Array.replicate 193 0
  match check kernel a b zeros 3, check kernel a b zeros 3 (List.finRange localSize).reverse with
  | .ok forwards, .ok backwards => forwards.output == backwards.output
  | _, _ => false

end SPIRVModel.Group
