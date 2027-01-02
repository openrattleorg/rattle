-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

@[expose] public section
namespace SPIRVModel

/-- Storage buffers at bindings 0 and 1. Binding 2 is the output. -/
inductive Input where
  | a | b
deriving Repr, DecidableEq

inductive IntOp where
  | iadd | isub | imul
deriving Repr, DecidableEq

def IntOp.apply : IntOp → UInt32 → UInt32 → UInt32
  | .iadd, l, r => l + r
  | .isub, l, r => l - r
  | .imul, l, r => l * r

/-- A tree of SPIR-V scalar instructions. A load combines OpAccessChain
on the single array member with OpLoad. Indices count words, not bytes. -/
inductive Expr where
  | globalX
  | load (buffer : Input) (index : Expr)
  | binary (op : IntOp) (lhs rhs : Expr)
deriving Repr

def Expr.eval (a b : Array UInt32) (x : UInt32) : Expr → Option UInt32
  | .globalX => some x
  | .load buffer index => do
    let i ← eval a b x index
    (match buffer with | .a => a | .b => b)[i.toNat]?
  | .binary op lhs rhs => do
    let l ← eval a b x lhs
    let r ← eval a b x rhs
    return op.apply l r

def elementwise (op : IntOp) : Expr := .binary op (.load .a .globalX) (.load .b .globalX)

def vectorAdd := elementwise .iadd

abbrev localSize := 32

inductive Effect where
  | skip
  | invalidLoad
  | store (index : Nat) (value : UInt32)
deriving Repr, DecidableEq

/-- One-dimensional dispatch. The shader branches on OpArrayLength of the
output before evaluating the body. No invocation can read the output. -/
def invoke (body : Expr) (a b : Array UInt32) (count group : Nat)
    (lane : Fin localSize) : Effect :=
  let x := group * localSize + lane.val
  if x < count then
    match body.eval a b x.toUInt32 with
    | some value => .store x value
    | none => .invalidLoad
  else .skip

/-- One group may be partial. Reject sizes that would wrap the shader's
32-bit array length. Hardware dispatch limits are outside this model. -/
def dispatch (body : Expr) (a b : Array UInt32) (count : Nat) : Option (Array UInt32) := do
  guard (count < UInt32.size)
  let mut out := Array.replicate count (0 : UInt32)
  for group in [:(count + localSize - 1) / localSize] do
    for lane in List.finRange localSize do
      match invoke body a b count group lane with
      | .skip => continue
      | .invalidLoad => failure
      | .store i v => out := out.set! i v
  return out

/-- Every output word has a producing invocation, including the final
partial group. Addition in UInt32 wraps modulo 2^32. -/
theorem vectorAdd_at (a b : Array UInt32) (n i : Nat) (hn : n < UInt32.size)
    (hi : i < n) (ha : i < a.size) (hb : i < b.size) :
    i / localSize < (n + localSize - 1) / localSize ∧
    invoke vectorAdd a b n (i / localSize) ⟨i % localSize, Nat.mod_lt _ (by decide)⟩ =
      .store i (a[i] + b[i]) := by
  have hx : i / localSize * localSize + i % localSize = i := by
    rw [Nat.mul_comm, Nat.div_add_mod]
  have hw : i.toUInt32.toNat = i := by
    change i % 2^32 = i
    exact Nat.mod_eq_of_lt (Nat.lt_trans hi hn)
  constructor
  · unfold localSize
    omega
  · simp [invoke, hx, hi, vectorAdd, elementwise, Expr.eval, IntOp.apply, hw, ha, hb]

theorem skip_padding (body : Expr) (a b : Array UInt32) (n group : Nat)
    (lane : Fin localSize) (h : n ≤ group * localSize + lane.val) :
    invoke body a b n group lane = .skip := by
  simp [invoke, Nat.not_lt.mpr h]

/-- Two invocations writing the same output word are the same invocation. -/
theorem unique_writer (body : Expr) (a b : Array UInt32) (n g g' : Nat)
    (l l' : Fin localSize) (i : Nat) (v v' : UInt32)
    (h : invoke body a b n g l = .store i v)
    (h' : invoke body a b n g' l' = .store i v') : g = g' ∧ l = l' := by
  have index (group : Nat) (lane : Fin localSize) (value : UInt32)
      (w : invoke body a b n group lane = .store i value) :
      group * localSize + lane.val = i := by
    simp only [invoke] at w
    split at w <;> try contradiction
    split at w <;> cases w <;> rfl
  have x := index g l v h
  have y := index g' l' v' h'
  unfold localSize at *
  omega

end SPIRVModel
