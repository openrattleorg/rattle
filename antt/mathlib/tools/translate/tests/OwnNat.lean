-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
prelude
/-! A project with nothing of Lean's library. It has all the names that every dump takes. Most are Lean's own, but `Nat.add` isn't. -/
universe u v
-- What Lean would add to each type needs more of its library.
set_option genCtorIdx false
set_option genSizeOf false
set_option genInjectivity false
-- Its compiler asks for these.
unsafe axiom lcErased : Type
unsafe axiom lcAny : Type
unsafe axiom lcProof : {α : Prop} → α

inductive True : Prop where
  | intro : True
inductive False : Prop
def Not (a : Prop) : Prop := a → False
structure And (a b : Prop) : Prop where
  intro ::
  left : a
  right : b
inductive Or (a b : Prop) : Prop where
  | inl (h : a) : Or a b
  | inr (h : b) : Or a b
structure Iff (a b : Prop) : Prop where
  intro ::
  mp : a → b
  mpr : b → a
inductive Exists {α : Sort u} (p : α → Prop) : Prop where
  | intro (w : α) (h : p w) : Exists p
inductive Nonempty (α : Sort u) : Prop where
  | intro (val : α) : Nonempty α
inductive Acc {α : Sort u} (r : α → α → Prop) : α → Prop where
  | intro (x : α) (h : (y : α) → r y x → Acc r y) : Acc r x
inductive WellFounded {α : Sort u} (r : α → α → Prop) : Prop where
  | intro (h : ∀ a, Acc r a) : WellFounded r
inductive Decidable (p : Prop) where
  | isFalse (h : Not p) : Decidable p
  | isTrue (h : p) : Decidable p
def eagerReduce {α : Sort u} (a : α) : α := a

inductive Bool : Type where
  | false : Bool
  | true : Bool
inductive Nat where
  | zero : Nat
  | succ (n : Nat) : Nat
inductive List (α : Type u) where
  | nil : List α
  | cons (head : α) (tail : List α) : List α
inductive Char where
  | one : Char
inductive String where
  | one : String

noncomputable section
def Char.ofNat (_ : Nat) : Char := Char.one
def String.ofList (_ : List Char) : String := String.one
def Nat.add (a _ : Nat) : Nat := a
def Nat.sub (a _ : Nat) : Nat := a
def Nat.mul (a _ : Nat) : Nat := a
def Nat.div (a _ : Nat) : Nat := a
def Nat.mod (a _ : Nat) : Nat := a
def Nat.gcd (a _ : Nat) : Nat := a
def Nat.beq (_ _ : Nat) : Bool := Bool.true
def Nat.ble (_ _ : Nat) : Bool := Bool.true
def Nat.land (a _ : Nat) : Nat := a
def Nat.lor (a _ : Nat) : Nat := a
def Nat.xor (a _ : Nat) : Nat := a
def Nat.shiftLeft (a _ : Nat) : Nat := a
def Nat.shiftRight (a _ : Nat) : Nat := a
def Nat.pow (a _ : Nat) : Nat := a
def Nat.log2 (a : Nat) : Nat := a
def Nat.pred (a : Nat) : Nat := a
end

inductive Eq {α : Sort u} : α → α → Prop where
  | refl (a : α) : Eq a a
init_quot
axiom Quot.sound {α : Sort u} {r : α → α → Prop} {a b : α} : r a b → Eq (Quot.mk r a) (Quot.mk r b)
axiom propext {a b : Prop} : Iff a b → Eq a b
axiom Classical.choice {α : Sort u} : Nonempty α → α

theorem gives_first (a b : Nat) : Eq (Nat.add a b) a := Eq.refl a

-- Once these are there, Lean makes more for each type.
set_option bootstrap.inductiveCheckResultingUniverse false in
inductive PUnit : Sort u where
  | unit : PUnit
structure PProd (α : Sort u) (β : Sort v) : Sort (max 1 u v) where
  fst : α
  snd : β
inductive HEq : {α : Sort u} → α → {β : Sort u} → β → Prop where
  | refl (a : α) : HEq a a
