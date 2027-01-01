-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedGroup

/-!
Every order in which a launch with barriers may run, for theorems. `EmittedGroup.run` runs a launch in the few orders
that its settings give; here any thread that can go on may be next. What an instruction does to a thread is `step` of
`EmittedGroup.lean` in both, and which accesses race is `ctaConflicts` of `Barrier.lean`.

Loads and stores of 4 bytes are here, and atomic operations on 4 bytes of global memory. Any other access counts as a
fault.
-/

@[expose] public section

namespace PTXModel.EmittedGroup

structure Grid where
  code : List Instr
  env : Env
  blocks : Nat
  /-- The bytes of shared memory that each block has. -/
  shared : Nat
  /-- The addresses of the 32-bit cells of global memory that the kernel may touch. -/
  holds : Nat → Prop

structure World where
  threads : Nat → Nat → Thread
  memory : Nat → UInt32
  /-- By block and offset. A cell that no thread has written has no value. -/
  shared : Nat → Nat → Option UInt32
  /-- How many barriers each block has passed. -/
  phases : Nat → Nat
  trace : List CtaAccessEvent

def World.start (memory : Nat → UInt32) : World :=
  { threads := fun block index => { block, index }, memory, shared := fun _ _ => none, phases := fun _ => 0,
    trace := [] }

def put {α : Type} (f : Nat → Nat → α) (b i : Nat) (v : α) : Nat → Nat → α :=
  fun b' i' => if b' = b ∧ i' = i then v else f b' i'

def World.event (c : World) (b i : Nat) (space : MemSpace) (at_ : Nat) (kind : CtaAccessKind) : CtaAccessEvent :=
  { threadIdx := UInt32.ofNat i, space, address := UInt32.ofNat at_, kind, phase := c.phases b,
    cta := UInt32.ofNat b, width := 4 }

/-- Where an address of 4 bytes leads, if the kernel may touch it. -/
inductive Grid.Leads (G : Grid) : Wide → MemSpace → Nat → Prop
  | global (x : BitVec 64) (aligned : x.toNat % 4 = 0) (low : x.toNat < 2 ^ 32) (held : G.holds x.toNat) :
    G.Leads (.num x) .global x.toNat
  | shared (x : BitVec 64) (aligned : x.toNat % 4 = 0) (inside : x.toNat + 4 ≤ G.shared) :
    G.Leads (.shared x) .shared x.toNat

/-- The next instruction of thread `i` of block `b`. -/
inductive Grid.Turn (G : Grid) (c : World) (b i : Nat) : World → Prop
  | next {instr t} (at_ : G.code[(c.threads b i).pc]? = some instr)
      (does : step G.env (c.threads b i) instr = some (.next t)) :
    G.Turn c b i { c with threads := put c.threads b i t }
  | loadGlobal {instr addr k a} (at_ : G.code[(c.threads b i).pc]? = some instr)
      (does : step G.env (c.threads b i) instr = some (.load 4 addr k)) (leads : G.Leads addr .global a) :
    G.Turn c b i { c with
      threads := put c.threads b i (k (c.memory a).toUInt64), trace := c.event b i .global a .read :: c.trace }
  | loadShared {instr addr k a v} (at_ : G.code[(c.threads b i).pc]? = some instr)
      (does : step G.env (c.threads b i) instr = some (.load 4 addr k)) (leads : G.Leads addr .shared a)
      (written : c.shared b a = some v) :
    G.Turn c b i { c with
      threads := put c.threads b i (k v.toUInt64), trace := c.event b i .shared a .read :: c.trace }
  | storeGlobal {instr addr v t a} (at_ : G.code[(c.threads b i).pc]? = some instr)
      (does : step G.env (c.threads b i) instr = some (.store 4 addr v t)) (leads : G.Leads addr .global a) :
    G.Turn c b i { c with
      threads := put c.threads b i t, memory := fun x => if x = a then v.toUInt32 else c.memory x,
      trace := c.event b i .global a .write :: c.trace }
  | storeShared {instr addr v t a} (at_ : G.code[(c.threads b i).pc]? = some instr)
      (does : step G.env (c.threads b i) instr = some (.store 4 addr v t)) (leads : G.Leads addr .shared a) :
    G.Turn c b i { c with
      threads := put c.threads b i t, shared := put c.shared b a (some v.toUInt32),
      trace := c.event b i .shared a .write :: c.trace }
  /-- Without a scope in its name, an atomic operation of PTX has the scope `.gpu`. -/
  | atomGlobal {instr addr change k a} (at_ : G.code[(c.threads b i).pc]? = some instr)
      (does : step G.env (c.threads b i) instr = some (.atom 4 addr change k)) (leads : G.Leads addr .global a) :
    G.Turn c b i { c with
      threads := put c.threads b i (k (c.memory a).toUInt64),
      memory := fun x => if x = a then (change (c.memory a).toUInt64).toUInt32 else c.memory x,
      trace := c.event b i .global a (.atomicReadWrite .gpu) :: c.trace }

def Thread.CanGo (t : Thread) : Prop :=
  t.done = false ∧ t.waits = none

/-- A thread that neither waits nor has returned does its next instruction, or a block whose threads all wait at one
barrier goes on. -/
inductive Grid.Step (G : Grid) (c : World) : World → Prop
  | turn {b i c'} (block : b < G.blocks) (index : i < G.env.threads) (can : (c.threads b i).CanGo)
      (does : G.Turn c b i c') : G.Step c c'
  | release {b n} (block : b < G.blocks)
      (all : ∀ i, i < G.env.threads → (c.threads b i).done = false ∧ (c.threads b i).waits = some n) :
    G.Step c { c with
      threads := fun b' i => if b' = b then { c.threads b i with waits := none } else c.threads b' i,
      phases := fun b' => if b' = b then c.phases b + 1 else c.phases b' }

/-- `n` steps lead from one state to another, in any order that the barriers allow. -/
inductive Grid.Steps (G : Grid) : Nat → World → World → Prop
  | none (c : World) : G.Steps 0 c c
  | more {n c c' c''} (before : G.Steps n c c') (last : G.Step c' c'') : G.Steps (n + 1) c c''

theorem Grid.Steps.append {G : Grid} {n k : Nat} {c mid final : World}
    (first : G.Steps n c mid) (rest : G.Steps k mid final) : G.Steps (n + k) c final := by
  revert first
  induction rest with
  | none => intro first; exact first
  | more _ last ih =>
    intro first
    exact .more (ih first) last

end PTXModel.EmittedGroup
