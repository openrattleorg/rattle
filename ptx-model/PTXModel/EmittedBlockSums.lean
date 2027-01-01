-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedGroup
public meta import PTXModel.EmittedGroup

/-! `block_sums` of `emitted/group.ptx`, as instructions. -/

@[expose] public section

namespace PTXModel.EmittedGroup.BlockSums

def code : List Instr :=
  [ .ldParam64 0 0, .ldParam64 1 1, .movSpecial 0 .tid, .movShared 2, .cvtaShared 2 2,
    .movSpecial 1 .ctaid, .movSpecial 2 .ntid, .mulLo32 3 1 2, .movSpecial 4 .tid, .add32 5 3 (.reg 4),
    .cvtU64U32 3 5, .mulLo64Imm 4 3 4, .add64 5 0 (.reg 4), .ld32 6 5,
    .cvtU64U32 6 0, .mulLo64Imm 7 6 4, .add64 8 2 (.reg 7), .st32 8 6,
    .movSpecial 7 .ntid, .div32Imm 8 7 2,
    -- 20: the head of the loop
    .setp .gt 0 8 (.imm 0), .braUnless 0 23, .bra 24, .bra 43,
    .barSync 0, .setp .lt 1 0 (.reg 8), .braUnless 1 41,
    .cvtU64U32 9 0, .mulLo64Imm 11 9 4, .add64 12 2 (.reg 11), .mov64 10 (.reg 12),
    .mulLo64Imm 13 9 4, .add64 14 2 (.reg 13), .ld32 9 14,
    .add32 10 0 (.reg 8), .cvtU64U32 15 10, .mulLo64Imm 16 15 4, .add64 17 2 (.reg 16), .ld32 11 17,
    .add32 12 9 (.reg 11), .st32 10 12,
    .div32Imm 8 8 2, .bra 20,
    -- 43: after the loop
    .setp .eq 2 0 (.imm 0), .braUnless 2 51,
    .ld32 13 2, .movSpecial 14 .ctaid, .cvtU64U32 18 14, .mulLo64Imm 19 18 4, .add64 20 1 (.reg 19), .st32 20 13,
    .ret ]

-- The theorem is about the file: the build fails if `code` is not what it says.
#guard match read (include_str "../emitted/group.ptx") "block_sums" [.u64 0, .u64 0] with
  | .ok instrs => instrs == code.toArray
  | .error _ => false

end PTXModel.EmittedGroup.BlockSums

namespace PTXModel.EmittedGroup

/-- The algebra of a reduction. The interpreter carries `BitVec 32` values in `UInt32` registers. -/
structure ReductionAlgebra (α : Type) where
  identity : α
  combine : α → α → α
  assoc : ∀ a b c, combine (combine a b) c = combine a (combine b c)
  comm : ∀ a b, combine a b = combine b a
  rightIdentity : ∀ a, combine a identity = a

def ReductionAlgebra.onBits (op : ReductionAlgebra UInt32) : ReductionAlgebra (BitVec 32) where
  identity := op.identity.toBitVec
  combine a b := (op.combine (UInt32.ofBitVec a) (UInt32.ofBitVec b)).toBitVec
  assoc a b c := congrArg UInt32.toBitVec (op.assoc (.ofBitVec a) (.ofBitVec b) (.ofBitVec c))
  comm a b := congrArg UInt32.toBitVec (op.comm (.ofBitVec a) (.ofBitVec b))
  rightIdentity a := congrArg UInt32.toBitVec (op.rightIdentity (.ofBitVec a))

/-- The predicate used by the emitted compare-and-branch sequence. -/
structure Select32 where
  prefersRight : UInt32 → UInt32 → Bool
  compare : Instr
  executes (env : Env) (t : Thread) :
    step env t compare = some (.next { t with
      pc := t.pc + 1
      p := set t.p 3 (prefersRight (t.r 10) (t.r 12)) })

inductive Join32 where
  | add
  | select (s : Select32)

def Join32.combine : Join32 → UInt32 → UInt32 → UInt32
  | .add, a, b => a + b
  | .select s, a, b => if s.prefersRight a b then b else a

def Join32.extra : Join32 → Nat
  | .add => 0
  | .select _ => 4

def Join32.outputPred : Join32 → Nat
  | .add => 3
  | .select _ => 4

def Join32.instructions : Join32 → List Instr
  | .add => [.add32 13 10 (.reg 12)]
  | .select s => [s.compare, .braUnless 3 48, .mov32 13 (.reg 12), .bra 49, .mov32 13 (.reg 10)]

/-- A counted kernel's padding value and combination sequence, with their algebraic laws. -/
structure Reduction32 where
  padding : Nat
  join : Join32
  assoc : ∀ a b c, join.combine (join.combine a b) c = join.combine a (join.combine b c)
  comm : ∀ a b, join.combine a b = join.combine b a
  rightIdentity : ∀ a, join.combine a (UInt32.ofNat padding) = a

def Reduction32.algebra (op : Reduction32) : ReductionAlgebra UInt32 :=
  ⟨UInt32.ofNat op.padding, op.join.combine, op.assoc, op.comm, op.rightIdentity⟩

def Reduction32.sum : Reduction32 where
  padding := 0
  join := .add
  assoc := UInt32.add_assoc
  comm := UInt32.add_comm
  rightIdentity := UInt32.add_zero

/-- The common instruction layout of the counted 32-bit integer reductions. -/
def Reduction32.code (op : Reduction32) : List Instr :=
  let extra := op.join.extra
  [ .ldParam64 0 0, .ldParam64 1 1, .ldParam32 0 2, .movSpecial 1 .tid,
    .movShared 2, .cvtaShared 2 2, .movSpecial 2 .ctaid, .movSpecial 3 .ntid,
    .mulLo32 4 2 3, .movSpecial 5 .tid, .add32 6 4 (.reg 5),
    .setp .lt 0 6 (.reg 0), .braUnless 0 18,
    .cvtU64U32 3 6, .mulLo64Imm 4 3 4, .add64 5 0 (.reg 4), .ld32 7 5,
    .bra 19, .mov32 7 (.imm op.padding),
    .cvtU64U32 6 1, .mulLo64Imm 7 6 4, .add64 8 2 (.reg 7), .st32 8 7,
    .movSpecial 8 .ntid, .div32Imm 9 8 2,
    -- 25: the head of the loop
    .setp .gt 1 9 (.imm 0), .braUnless 1 28, .bra 29, .bra (48 + extra),
    .barSync 0, .setp .lt 2 1 (.reg 9), .braUnless 2 (46 + extra),
    .cvtU64U32 9 1, .mulLo64Imm 11 9 4, .add64 12 2 (.reg 11), .mov64 10 (.reg 12),
    .mulLo64Imm 13 9 4, .add64 14 2 (.reg 13), .ld32 10 14,
    .add32 11 1 (.reg 9), .cvtU64U32 15 11, .mulLo64Imm 16 15 4, .add64 17 2 (.reg 16), .ld32 12 17 ] ++
  op.join.instructions ++
  [ .st32 10 13,
    .div32Imm 9 9 2, .bra 25,
    .setp .eq op.join.outputPred 1 (.imm 0), .braUnless op.join.outputPred (56 + extra),
    .ld32 14 2, .movSpecial 15 .ctaid, .cvtU64U32 18 15, .mulLo64Imm 19 18 4, .add64 20 1 (.reg 19),
    .st32 20 14, .ret ]

/-- `sum_u32` of `emitted/reductions.ptx`, including the input bounds check. -/
def sumU32Code : List Instr := Reduction32.sum.code

/-- Check the instructions and entry ABI against the saved PTX. -/
def Reduction32.matchesEntry (op : Reduction32) (entry : String) : Bool :=
  match read (include_str "../emitted/reductions.ptx") entry [.u64 0, .u64 0, .u32 0] with
  | .ok instrs => instrs == op.code.toArray
  | .error _ => false

#guard Reduction32.sum.matchesEntry "sum_u32"

/-- Choosing the lesser of two injective integer keys gives an associative and commutative join. -/
def selectionReduction (s : Select32) (padding : Nat) (key : UInt32 → Int)
    (same : ∀ a b, key a = key b → a = b)
    (prefers : ∀ a b, s.prefersRight a b = decide (key b < key a))
    (upper : ∀ a, key a ≤ key (UInt32.ofNat padding)) : Reduction32 where
  padding := padding
  join := .select s
  assoc a b c := by
    by_cases hab : key b < key a <;> by_cases hbc : key c < key b <;>
      simp only [Join32.combine, prefers, decide_eq_true_eq, hab, hbc, if_true, if_false] <;>
      (repeat' split) <;> first | rfl | omega | (apply same; omega)
  comm a b := by
    simp only [Join32.combine, prefers, decide_eq_true_eq]
    (repeat' split) <;> first | rfl | omega | (apply same; omega)
  rightIdentity a := by
    have h := upper a
    have no : ¬ key (UInt32.ofNat padding) < key a := by omega
    simp [Join32.combine, prefers, no]

def unsignedKey (a : UInt32) : Int := a.toNat

theorem unsignedKey_inj (a b : UInt32) (h : unsignedKey a = unsignedKey b) : a = b := by
  apply UInt32.toNat_inj.mp
  unfold unsignedKey at h
  omega

theorem unsignedKey_lt (a b : UInt32) : a < b ↔ unsignedKey a < unsignedKey b := by
  rw [UInt32.lt_iff_toNat_lt]
  unfold unsignedKey
  omega

/-- Unsigned minimum, padded with the greatest `u32`. -/
def leastU32 : Reduction32 :=
  selectionReduction ⟨fun a b => decide (b < a), .setp .lt 3 12 (.reg 10), fun _ _ => rfl⟩
    0xFFFFFFFF unsignedKey unsignedKey_inj (fun a b => by
      change decide (b < a) = _
      simp only [unsignedKey_lt b a]) (fun a => by
      have bound : a.toNat < 2 ^ 32 := a.toBitVec.toFin.isLt
      have top : unsignedKey (UInt32.ofNat 0xFFFFFFFF) = 4294967295 := by decide
      rw [top]
      unfold unsignedKey
      omega)

#guard leastU32.matchesEntry "least_u32"

/-- Unsigned maximum, padded with zero. -/
def greatestU32 : Reduction32 :=
  selectionReduction ⟨fun a b => decide (a < b), .setp .gt 3 12 (.reg 10), fun _ _ => rfl⟩
    0 (fun a => -unsignedKey a) (fun a b h => unsignedKey_inj a b (by omega))
    (fun a b => by
      change decide (a < b) = _
      have h : a < b ↔ -unsignedKey b < -unsignedKey a := by rw [unsignedKey_lt]; omega
      simp only [h]) (fun a => by
      change -unsignedKey a ≤ 0
      unfold unsignedKey
      omega)

#guard greatestU32.matchesEntry "greatest_u32"

def signedKey (a : UInt32) : Int := a.toInt32.toInt

theorem signedKey_inj (a b : UInt32) (h : signedKey a = signedKey b) : a = b := by
  have same : a.toInt32 = b.toInt32 := Int32.toInt_inj.mp h
  simpa using congrArg Int32.toUInt32 same

theorem signedKey_lt (a b : UInt32) : a.toInt32 < b.toInt32 ↔ signedKey a < signedKey b := by
  simp only [Int32.lt_iff_toInt_lt, signedKey]

theorem signedKey_bounds (a : UInt32) : -2147483648 ≤ signedKey a ∧ signedKey a ≤ 2147483647 := by
  have bound : a.toBitVec.toNat < 2 ^ 32 := a.toBitVec.toFin.isLt
  change -2147483648 ≤ a.toBitVec.toInt ∧ a.toBitVec.toInt ≤ 2147483647
  unfold BitVec.toInt
  split <;> omega

/-- Signed minimum, padded with the greatest `i32`. -/
def leastI32 : Reduction32 :=
  selectionReduction ⟨fun a b => decide (b.toInt32 < a.toInt32), .setpS32 .lt 3 12 10, fun _ _ => rfl⟩
    0x7FFFFFFF signedKey signedKey_inj (fun a b => by
      change decide (b.toInt32 < a.toInt32) = _
      simp only [signedKey_lt b a]) (fun a => by
      have top : signedKey (UInt32.ofNat 0x7FFFFFFF) = 2147483647 := by decide
      rw [top]
      exact (signedKey_bounds a).2)

#guard leastI32.matchesEntry "least_i32"

/-- Signed maximum, padded with the least `i32`. -/
def greatestI32 : Reduction32 :=
  selectionReduction ⟨fun a b => decide (a.toInt32 < b.toInt32), .setpS32 .gt 3 12 10, fun _ _ => rfl⟩
    0x80000000 (fun a => -signedKey a) (fun a b h => signedKey_inj a b (by omega))
    (fun a b => by
      change decide (a.toInt32 < b.toInt32) = _
      have h : a.toInt32 < b.toInt32 ↔ -signedKey b < -signedKey a := by rw [signedKey_lt]; omega
      simp only [h]) (fun a => by
      change -signedKey a ≤ -signedKey (UInt32.ofNat 0x80000000)
      have bottom : signedKey (UInt32.ofNat 0x80000000) = -2147483648 := by decide
      have lower := (signedKey_bounds a).1
      rw [bottom]
      omega)

#guard greatestI32.matchesEntry "greatest_i32"

/-- The tests and the repeated-launch theorem use the same launch dimensions, even for an empty input. -/
def reductionBlocks (threads length : Nat) : Nat :=
  max 1 ((length + threads - 1) / threads)

end PTXModel.EmittedGroup
