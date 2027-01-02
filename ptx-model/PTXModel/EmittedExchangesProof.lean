-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedExchanges
public import PTXModel.EmittedBlockSumsProof

/-!
What `exchanges_u32` of `emitted/group.ptx` does, for every launch and every order of its threads' instructions.

Its loop ends in every order, without asking for a fair one. A thread's first try takes the counter to be 0 and may fail
for that alone. A later one fails only if the counter isn't what the thread saw last, so another thread has counted
since. Each thread counts once, which bounds the tries of all.
-/

@[expose] public section

namespace PTXModel.EmittedGroup.Exchanges

open BlockSums (small_toNat small_lt toNat_add_mul count count_le count_const)

/-- What a host passes, and the shape of the grid. -/
structure Launch where
  counter : BitVec 64
  last : BitVec 64
  before : BitVec 64
  n : UInt32
  blocks : Nat
  threads : Nat

/-- How many threads the launch has. -/
def Launch.all (l : Launch) : Nat := l.blocks * l.threads

/-- How many threads have a number below `n`. The others return at once. -/
def Launch.active (l : Launch) : Nat := min l.n.toNat l.all

def Launch.grid (l : Launch) : Grid :=
  { code, blocks := l.blocks, shared := 0,
    env := { args := #[.u64 l.counter, .u64 l.last, .u64 l.before, .u32 l.n], threads := l.threads },
    holds := fun a => a = l.counter.toNat ∨ a = l.last.toNat ∨ ∃ x, x < l.active ∧ a = l.before.toNat + x * 4 }

/-- A block has a thread, the threads have numbers of 32 bits, and the two cells and the array start at multiples of 4,
end below 4 GiB and are apart. -/
structure Launch.Fits (l : Launch) : Prop where
  threads : 0 < l.threads
  numbers : l.all ≤ 2 ^ 32
  counterAligned : l.counter.toNat % 4 = 0
  lastAligned : l.last.toNat % 4 = 0
  beforeAligned : l.before.toNat % 4 = 0
  counterLow : l.counter.toNat < 2 ^ 32
  lastLow : l.last.toNat < 2 ^ 32
  beforeLow : l.before.toNat + 4 * l.active ≤ 2 ^ 32
  cells : l.counter.toNat ≠ l.last.toNat
  counterApart : ∀ x, x < l.active → l.counter.toNat ≠ l.before.toNat + x * 4
  lastApart : ∀ x, x < l.active → l.last.toNat ≠ l.before.toNat + x * 4

/-! ## The chain of exchanges -/

/-- What `last` holds once the threads of the list have exchanged, the latest first. It held `start`. -/
def top (start : UInt32) : List Nat → UInt32
  | [] => start
  | x :: _ => UInt32.ofNat (x + 1)

/-- What thread `x` found in `last`: the number of the thread before it, or `start` if it was the first. -/
def found (start : UInt32) : List Nat → Nat → UInt32
  | [], _ => start
  | y :: rest, x => if x = y then top start rest else found start rest x

/-! ## One thread -/

section
variable (l : Launch) (b i : Nat)

/-- The thread's number in the launch. -/
def number : Nat := b * l.threads + i

def acts : Bool := decide (number l b i < l.n.toNat)

/-- Whether the thread has added one to the counter. -/
def counted (t : Thread) : Bool :=
  acts l b i && (t.pc == 14 && t.r 8 == t.r 6 || t.pc == 15 && t.p 1 || t.pc == 16 || decide (19 ≤ t.pc))

/-- Whether the thread has exchanged its number. -/
def passed (t : Thread) : Bool := acts l b i && decide (22 ≤ t.pc)

/-- What a thread that has not counted takes the counter to be. -/
def seen (t : Thread) : UInt32 :=
  if t.pc ≤ 11 then 0 else if t.pc ≤ 13 then t.r 6 else t.r 8

/-- What the registers hold that the instruction at `t.pc` and those after it use. -/
def Here (t : Thread) : Prop :=
  let small (r n : Nat) := t.r r = UInt32.ofNat n
  let acting (rest : Prop) := number l b i < l.n.toNat ∧ rest
  let x := number l b i
  match t.pc with
  | 0 | 1 | 2 | 3 | 4 | 9 | 26 => True
  | 5 => small 1 b
  | 6 => small 1 b ∧ small 2 l.threads
  | 7 => small 3 (b * l.threads)
  | 8 => small 3 (b * l.threads) ∧ small 4 i
  | 10 => t.p 0 = decide (x < l.n.toNat)
  | 11 | 12 | 14 | 17 | 19 | 22 => acting True
  | 13 => acting (t.r 7 = t.r 6 + 1)
  | 15 => acting (t.p 1 = (t.r 8 == t.r 6))
  | 16 => acting True
  | 18 => acting (t.r 6 = t.r 8)
  | 20 => acting (small 9 (x + 1))
  | 21 => acting (small 10 (x + 1))
  | 23 => acting (t.rd 3 = .num (BitVec.ofNat 64 x))
  | 24 => acting (t.rd 4 = .num (BitVec.ofNat 64 (x * 4)))
  | 25 => acting (t.rd 5 = .num (l.before + BitVec.ofNat 64 (x * 4)))
  | _ => False

structure Local (t : Thread) : Prop where
  block : t.block = b
  index : t.index = i
  counter : 1 ≤ t.pc → t.rd 0 = .num l.counter
  last : 2 ≤ t.pc → t.rd 1 = .num l.last
  before : 3 ≤ t.pc → t.rd 2 = .num l.before
  n : 4 ≤ t.pc → t.r 0 = l.n
  x : 9 ≤ t.pc → t.r 5 = UInt32.ofNat (number l b i)
  waits : t.waits = none
  done : t.done = true → t.pc = 26
  here : Here l b i t

/-- It falls with each step if the counter holds `v` and keeps it. One that hasn't counted has a try ahead, or two if
the counter isn't what it saw last, and 8 for each thread of the launch that may count before it. -/
def rank (v : UInt32) (t : Thread) : Nat :=
  if t.done then 0
  else if counted l b i t || t.pc == 26 then (if t.pc ≤ 16 then 25 - t.pc else 27 - t.pc)
  else 8 * l.all + 12 + (if t.pc ≤ 13 then 13 - t.pc else if t.pc ≤ 15 then 19 - t.pc else 20 - t.pc) +
    (if seen t = v then 0 else 8)

/-- What an instruction without an access does to its thread. -/
structure Moves (t t' : Thread) : Prop where
  good : Local l b i t'
  counts : counted l b i t' = counted l b i t
  passes : passed l b i t' = passed l b i t
  kept : passed l b i t = true → (t'.pc = 26 ↔ t.pc = 26) ∧ t'.r 11 = t.r 11
  less : ∀ v, rank l b i v t' < rank l b i v t

/-- What the next instruction may ask for. -/
def Fine (t : Thread) : Act → Prop
  | .next t' => Moves l b i t t'
  | .load .. => False
  | .atom width addr change k => width = 4 ∧ acts l b i = true ∧ passed l b i t = false ∧ t.done = false ∧
    ((addr = .num l.counter ∧ counted l b i t = false ∧ t.pc = 13 ∧
        ∀ v : UInt32, (change v.toUInt64).toUInt32 = (if v = seen t then v + 1 else v) ∧
          Local l b i (k v.toUInt64) ∧ (k v.toUInt64).pc = 14 ∧ (k v.toUInt64).done = false ∧
          counted l b i (k v.toUInt64) = decide (v = seen t) ∧ seen (k v.toUInt64) = v) ∨
      (addr = .num l.last ∧ t.pc = 21 ∧
        ∀ v : UInt32, (change v.toUInt64).toUInt32 = UInt32.ofNat (number l b i + 1) ∧
          Local l b i (k v.toUInt64) ∧ (k v.toUInt64).pc = 22 ∧ (k v.toUInt64).done = false ∧
          (k v.toUInt64).r 11 = v))
  | .store width addr v t' => width = 4 ∧ acts l b i = true ∧ t.done = false ∧ t.pc = 25 ∧
    addr = .num (l.before + BitVec.ofNat 64 (number l b i * 4)) ∧ v.toUInt32 = t.r 11 ∧
    Local l b i t' ∧ t'.pc = 26 ∧ t'.done = false

/-- The next instruction of a thread is there, is no fault and asks only for what `Fine` allows. -/
def Goes (t : Thread) : Prop :=
  match code[t.pc]? with
  | some instr => match step l.grid.env t instr with
    | some act => Fine l b i t act
    | none => False
  | none => False

end

theorem index_lt (l : Launch) (b i : Nat) (hb : b < l.blocks) (hi : i < l.threads) : number l b i < l.all := by
  have h := Nat.mul_le_mul_right l.threads (show b + 1 ≤ l.blocks from hb)
  rw [Nat.add_mul] at h
  simp only [number, Launch.all]
  omega

theorem number_inj (l : Launch) (b i b' i' : Nat) (hi : i < l.threads) (hi' : i' < l.threads) :
    number l b i = number l b' i' ↔ b' = b ∧ i' = i := by
  constructor
  · intro h
    simp only [number] at h
    have hd := congrArg (· / l.threads) h
    have hm := congrArg (· % l.threads) h
    simp only [Nat.mul_comm _ l.threads, Nat.mul_add_mod, Nat.mod_eq_of_lt hi, Nat.mod_eq_of_lt hi'] at hm
    simp only [Nat.mul_comm _ l.threads, Nat.mul_add_div (show 0 < l.threads by omega), Nat.div_eq_of_lt hi,
      Nat.div_eq_of_lt hi'] at hd
    omega
  · rintro ⟨rfl, rfl⟩; rfl

theorem local_iff (l : Launch) (b i : Nat) (t : Thread) :
    Local l b i t ↔ t.block = b ∧ t.index = i ∧ (1 ≤ t.pc → t.rd 0 = .num l.counter) ∧
      (2 ≤ t.pc → t.rd 1 = .num l.last) ∧ (3 ≤ t.pc → t.rd 2 = .num l.before) ∧ (4 ≤ t.pc → t.r 0 = l.n) ∧
      (9 ≤ t.pc → t.r 5 = UInt32.ofNat (number l b i)) ∧ t.waits = none ∧ (t.done = true → t.pc = 26) ∧
      Here l b i t :=
  ⟨fun h => ⟨h.1, h.2, h.3, h.4, h.5, h.6, h.7, h.8, h.9, h.10⟩,
    fun ⟨h1, h2, h3, h4, h5, h6, h7, h8, h9, h10⟩ => ⟨h1, h2, h3, h4, h5, h6, h7, h8, h9, h10⟩⟩

theorem moves_iff (l : Launch) (b i : Nat) (t t' : Thread) :
    Moves l b i t t' ↔ Local l b i t' ∧ counted l b i t' = counted l b i t ∧ passed l b i t' = passed l b i t ∧
      (passed l b i t = true → (t'.pc = 26 ↔ t.pc = 26) ∧ t'.r 11 = t.r 11) ∧
      ∀ v, rank l b i v t' < rank l b i v t :=
  ⟨fun h => ⟨h.1, h.2, h.3, h.4, h.5⟩, fun ⟨h1, h2, h3, h4, h5⟩ => ⟨h1, h2, h3, h4, h5⟩⟩

set_option maxHeartbeats 8000000 in
theorem goes (l : Launch) (fits : l.Fits) (b i : Nat) (hb : b < l.blocks) (hi : i < l.threads)
    (t : Thread) (h : Local l b i t) (hdone : t.done = false) : Goes l b i t := by
  obtain ⟨hblock, hindex, hcounter, hlast, hbefore, hn, hx, hwaits, -, hhere⟩ := h
  obtain ⟨block, index, pc, done, waits, p, r, rd⟩ := t
  simp only at hblock hindex hcounter hlast hbefore hn hx hwaits hdone
  subst hblock hindex hdone hwaits
  have hall := index_lt l block index hb hi
  have hle := fits.numbers
  have hnlt := l.n.toNat_lt
  have hnumber : UInt32.ofNat block * UInt32.ofNat l.threads + UInt32.ofNat index =
      UInt32.ofNat (number l block index) := by
    rw [number, UInt32.ofNat_add, UInt32.ofNat_mul]
  have hless : (UInt32.ofNat (number l block index) < l.n) ↔ number l block index < l.n.toNat := by
    rw [UInt32.lt_iff_toNat_lt, small_toNat _ (by omega)]
  have hsmall : number l block index % 4294967296 = number l block index := Nat.mod_eq_of_lt (by omega)
  have hpc : pc < 27 := by
    apply Nat.lt_of_not_le
    intro hge
    obtain ⟨n, rfl⟩ := Nat.exists_eq_add_of_le hge
    simp [Here, Nat.add_comm 27 n] at hhere
  obtain rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
      rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl :
      pc = 0 ∨ pc = 1 ∨ pc = 2 ∨ pc = 3 ∨ pc = 4 ∨ pc = 5 ∨ pc = 6 ∨ pc = 7 ∨ pc = 8 ∨ pc = 9 ∨ pc = 10 ∨ pc = 11 ∨ pc
      = 12 ∨ pc = 13 ∨ pc = 14 ∨ pc = 15 ∨ pc = 16 ∨ pc = 17 ∨ pc = 18 ∨ pc = 19 ∨ pc = 20 ∨ pc = 21 ∨ pc = 22 ∨ pc =
      23 ∨ pc = 24 ∨ pc = 25 ∨ pc = 26 := by omega
  all_goals simp [Here] at hhere hcounter hlast hbefore hn hx
  -- The two branches: 10 and 15.
  rotate_left 10
  by_cases hc : number l block index < l.n.toNat
  rotate_left 6
  by_cases hc : r 8 = r 6
  all_goals simp [Goes, code, step, plus, Thread.value, Thread.gets32, Launch.grid, Fine, *]
  all_goals try simp [moves_iff, local_iff, Here, counted, passed, acts, seen, rank, set, atomCas, AtomOp.apply,
    BitVec.ofNat_mul, UInt32.ofNat_add, UInt32.ofNat_mul, *]
  -- What is left: a thread without work, the try, and the look at what it found.
  · intro v; split <;> omega
  · intro v
    by_cases hv : v = r 6 <;> simp [hv]
  · intro v
    by_cases hv : r 8 = r 6 <;> simp only [hv, if_true, if_false] <;> omega

/-! ## Numbers of all threads -/

theorem count_shift (n : Nat) (f g : Nat → Nat) (s d j : Nat) (hj : j < n) (h : ∀ i, i < n → f i ≤ g i + s)
    (at_ : f j + d ≤ g j + s) : count n f + d ≤ count n g + s * n := by
  induction n with
  | zero => omega
  | succ n ih =>
    have hn := h n (by omega)
    rw [count, count, Nat.mul_succ]
    by_cases hjn : j = n
    · subst hjn
      have : count j f ≤ count j g + s * j := by
        clear ih at_ hn hj
        induction j with
        | zero => simp [count]
        | succ j ih =>
          have := ih fun i hi => h i (by omega)
          have := h j (by omega)
          rw [count, count, Nat.mul_succ]
          omega
      omega
    · have := ih (by omega) fun i hi => h i (by omega)
      omega

theorem count_congr (n : Nat) (f g : Nat → Nat) (h : ∀ i, i < n → f i = g i) : count n f = count n g :=
  Nat.le_antisymm (count_le n f g fun i hi => Nat.le_of_eq (h i hi))
    (count_le n g f fun i hi => Nat.le_of_eq (h i hi).symm)

theorem count_one (n : Nat) (f g : Nat → Nat) (d j : Nat) (hj : j < n) (h : ∀ i, i < n → i ≠ j → f i = g i)
    (at_ : f j = g j + d) : count n f = count n g + d := by
  induction n with
  | zero => omega
  | succ n ih =>
    rw [count, count]
    by_cases hjn : j = n
    · subst hjn
      rw [count_congr j f g fun i hi => h i (by omega) (by omega), at_]
      omega
    · rw [ih (by omega) fun i hi => h i (by omega), h n (by omega) (by omega)]
      omega

theorem count_below (n a k : Nat) : count k (fun i => if a + i < n then 1 else 0) = min (n - a) k := by
  induction k with
  | zero => simp [count]
  | succ k ih =>
    rw [count, ih]
    split <;> omega

/-- The sum of a number of each thread. -/
def over (l : Launch) (f : Nat → Nat → Thread → Nat) (threads : Nat → Nat → Thread) : Nat :=
  count l.blocks fun b => count l.threads fun i => f b i (threads b i)

theorem over_put (l : Launch) (f : Nat → Nat → Thread → Nat) (threads : Nat → Nat → Thread) (b i : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (t : Thread) (d : Nat) (h : f b i t = f b i (threads b i) + d) :
    over l f (put threads b i t) = over l f threads + d := by
  refine count_one _ _ _ d b hb (fun b' _ hne => ?_) ?_
  · simp [put, hne]
  · refine count_one _ _ _ d i hi (fun i' _ hne => ?_) ?_
    · simp [put, hne]
    · simpa [put] using h

/-- If each number grows by at most `s` and one falls by more than all could grow, the sum falls. -/
theorem over_less (l : Launch) (f f' : Nat → Nat → Thread → Nat) (threads : Nat → Nat → Thread) (b i : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (t : Thread) (s : Nat)
    (h : ∀ b' i', f' b' i' (threads b' i') ≤ f b' i' (threads b' i') + s)
    (at_ : f' b i t + s * l.all < f b i (threads b i) + s) :
    over l f' (put threads b i t) < over l f threads := by
  have inner := count_shift l.threads (fun i' => f' b i' (put threads b i t b i')) (fun i' => f b i' (threads b i')) s
    (s * l.all + 1) i hi (fun i' _ => ?_) (by simp [put]; omega)
  · have outer := count_shift l.blocks (fun b' => count l.threads fun i' => f' b' i' (put threads b i t b' i'))
      (fun b' => count l.threads fun i' => f b' i' (threads b' i')) (s * l.threads) (s * l.all + 1) b hb
      (fun b' _ => ?_) inner
    · have : s * l.threads * l.blocks = s * l.all := by
        rw [Launch.all, Nat.mul_assoc, Nat.mul_comm l.threads]
      simp only [over]
      omega
    · by_cases hbb : b' = b
      · subst hbb; omega
      · have := count_shift l.threads (fun i' => f' b' i' (put threads b i t b' i')) (fun i' => f b' i' (threads b' i'))
          s 0 i hi (fun i' _ => by simpa [put, hbb] using h b' i') (by simpa [put, hbb] using h b' i)
        omega
  · by_cases hii : i' = i
    · subst hii; simp [put]; have : s ≤ s * l.all := Nat.le_mul_of_pos_right s (by
        have := index_lt l b i' hb hi; omega)
      omega
    · simpa [put, hii] using h b i'

/-! ## The launch -/

/-- How many threads have counted. -/
def counts (l : Launch) (threads : Nat → Nat → Thread) : Nat :=
  over l (fun b i t => if counted l b i t then 1 else 0) threads

/-- An upper bound for the steps that are left. -/
def left (l : Launch) (c : World) : Nat :=
  over l (fun b i t => rank l b i (c.memory l.counter.toNat) t) c.threads

/-- The accesses that the kernel makes. -/
def Allowed (l : Launch) (e : CtaAccessEvent) : Prop :=
  e.width = 4 ∧ e.device = 0 ∧ e.space = .global ∧ ∃ b i, b < l.blocks ∧ i < l.threads ∧ e.cta = UInt32.ofNat b ∧
    e.threadIdx = UInt32.ofNat i ∧
    ((e.kind = .atomicReadWrite .gpu ∧ e.address.toNat = l.counter.toNat) ∨
      (e.kind = .atomicReadWrite .gpu ∧ e.address.toNat = l.last.toNat) ∨
      (e.kind = .write ∧ number l b i < l.active ∧ e.address.toNat = l.before.toNat + number l b i * 4))

/-- The threads that have exchanged, the latest first, and what each of them found. -/
structure Chain (l : Launch) (m : Nat → UInt32) (c : World) (order : List Nat) : Prop where
  once : order.Nodup
  who : ∀ x, x ∈ order ↔ ∃ b i, b < l.blocks ∧ i < l.threads ∧ x = number l b i ∧ passed l b i (c.threads b i) = true
  last : c.memory l.last.toNat = top (m l.last.toNat) order
  holds : ∀ b i, b < l.blocks → i < l.threads → passed l b i (c.threads b i) = true → (c.threads b i).pc ≠ 26 →
    (c.threads b i).r 11 = found (m l.last.toNat) order (number l b i)
  stored : ∀ b i, b < l.blocks → i < l.threads → passed l b i (c.threads b i) = true → (c.threads b i).pc = 26 →
    c.memory (l.before.toNat + number l b i * 4) = found (m l.last.toNat) order (number l b i)

/-- What holds in every state of a launch. -/
structure Inv (l : Launch) (m : Nat → UInt32) (c : World) : Prop where
  thread : ∀ b i, b < l.blocks → i < l.threads → Local l b i (c.threads b i)
  counter : c.memory l.counter.toNat = m l.counter.toNat + UInt32.ofNat (counts l c.threads)
  chain : ∃ order, Chain l m c order
  others : ∀ a, a ≠ l.counter.toNat → a ≠ l.last.toNat → (∀ x, x < l.active → a ≠ l.before.toNat + x * 4) →
    c.memory a = m a
  trace : ∀ e ∈ c.trace, Allowed l e

theorem inv_start (l : Launch) (m : Nat → UInt32) : Inv l m (World.start m) := by
  have hzero : counts l (World.start m).threads = 0 := by
    simp [counts, over, World.start, counted, count_const]
  refine ⟨?_, ?_, ⟨[], ?_⟩, ?_, ?_⟩
  · simp [World.start, local_iff, Here]
  · rw [hzero]; simp [World.start]
  · constructor <;> simp [World.start, passed, top]
  · simp [World.start]
  · simp [World.start]

theorem acts_active (l : Launch) (b i : Nat) (hb : b < l.blocks) (hi : i < l.threads) (h : acts l b i = true) :
    number l b i < l.active := by
  have := index_lt l b i hb hi
  simp only [acts, decide_eq_true_eq] at h
  simp only [Launch.active]
  omega

theorem passed_active (l : Launch) (b i : Nat) (hb : b < l.blocks) (hi : i < l.threads) (t : Thread)
    (h : passed l b i t = true) : number l b i < l.active := by
  simp only [passed, Bool.and_eq_true] at h
  exact acts_active l b i hb hi h.1

/-- The chain doesn't look at a thread that hasn't exchanged. -/
theorem Chain.keep {l : Launch} {m : Nat → UInt32} {c : World} {order : List Nat} (h : Chain l m c order)
    (b i : Nat) (t : Thread) (memory : Nat → UInt32) (trace : List CtaAccessEvent)
    (same : passed l b i t = passed l b i (c.threads b i))
    (kept : passed l b i (c.threads b i) = true → (t.pc = 26 ↔ (c.threads b i).pc = 26) ∧ t.r 11 = (c.threads b i).r 11)
    (hlast : memory l.last.toNat = c.memory l.last.toNat)
    (hbefore : ∀ x, x < l.active → memory (l.before.toNat + x * 4) = c.memory (l.before.toNat + x * 4)) :
    Chain l m { c with threads := put c.threads b i t, memory, trace } order := by
  have hpassed : ∀ b' i', passed l b' i' (put c.threads b i t b' i') = passed l b' i' (c.threads b' i') := by
    intro b' i'
    by_cases h' : b' = b ∧ i' = i
    · obtain ⟨rfl, rfl⟩ := h'; simpa [put] using same
    · simp [put, h']
  have hkept : ∀ b' i', passed l b' i' (c.threads b' i') = true →
      ((put c.threads b i t b' i').pc = 26 ↔ (c.threads b' i').pc = 26) ∧
        (put c.threads b i t b' i').r 11 = (c.threads b' i').r 11 := by
    intro b' i' hp
    by_cases h' : b' = b ∧ i' = i
    · obtain ⟨rfl, rfl⟩ := h'; simpa [put] using kept hp
    · simp [put, h']
  refine ⟨h.once, ?_, hlast.trans h.last, ?_, ?_⟩
  · simpa only [hpassed] using h.who
  · intro b' i' hb hi hp hpc
    simp only [hpassed] at hp
    have hk := hkept b' i' hp
    exact hk.2.trans (h.holds b' i' hb hi hp fun e => hpc (hk.1.mpr e))
  · intro b' i' hb hi hp hpc
    simp only [hpassed] at hp
    exact (hbefore _ (passed_active l b' i' hb hi _ hp)).trans (h.stored b' i' hb hi hp ((hkept b' i' hp).1.mp hpc))

theorem rank_near (l : Launch) (b i : Nat) (v v' : UInt32) (t : Thread) : rank l b i v' t ≤ rank l b i v t + 8 := by
  simp only [rank]
  repeat' split
  all_goals omega

theorem rank_le (l : Launch) (b i : Nat) (v : UInt32) (t : Thread) : rank l b i v t ≤ 8 * l.all + 33 := by
  simp only [rank]
  repeat' split
  all_goals omega

theorem Goes.fine {l : Launch} {b i : Nat} {t : Thread} (h : Goes l b i t) {instr : Instr} {act : Act}
    (at_ : l.grid.code[t.pc]? = some instr) (does : step l.grid.env t instr = some act) : Fine l b i t act := by
  have at' : code[t.pc]? = some instr := at_
  simpa [Goes, at', does] using h

theorem turn_inv (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (c c' : World) (inv : Inv l m c) (b i : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (can : (c.threads b i).CanGo) (turn : l.grid.Turn c b i c') :
    Inv l m c' ∧ left l c' < left l c := by
  have hgoes := goes l fits b i hb hi _ (inv.thread b i hb hi) can.1
  have hall := index_lt l b i hb hi
  have hlow := fits.beforeLow
  have hcells := fits.cells
  obtain ⟨order, chain⟩ := inv.chain
  have threads : ∀ t, Local l b i t → ∀ b' i', b' < l.blocks → i' < l.threads →
      Local l b' i' (put c.threads b i t b' i') := by
    intro t good b' i' hb' hi'
    by_cases h : b' = b ∧ i' = i
    · obtain ⟨rfl, rfl⟩ := h; simpa [put] using good
    · simpa [put, h] using inv.thread b' i' hb' hi'
  have allow : ∀ e, Allowed l e → ∀ e' ∈ e :: c.trace, Allowed l e' := fun e he e' h => by
    rcases List.mem_cons.mp h with rfl | h
    · exact he
    · exact inv.trace e' h
  -- A turn that leaves the counter alone and changes the number of no other thread.
  have falls : ∀ t, rank l b i (c.memory l.counter.toNat) t < rank l b i (c.memory l.counter.toNat) (c.threads b i) →
      over l (fun b i t => rank l b i (c.memory l.counter.toNat) t) (put c.threads b i t) < left l c := fun t h =>
    over_less l _ _ c.threads b i hb hi t 0 (fun _ _ => Nat.le_refl _) (by simpa using h)
  cases turn with
  | @next instr t at_ does =>
    have moves := hgoes.fine at_ does
    refine ⟨⟨threads t moves.good, ?_, ⟨order, chain.keep b i t _ _ moves.passes moves.kept rfl fun _ _ => rfl⟩,
      inv.others, inv.trace⟩, falls t (moves.less _)⟩
    show c.memory _ = m _ + UInt32.ofNat (counts l (put c.threads b i t))
    rw [counts, over_put l _ c.threads b i hb hi t 0 (by simp [moves.counts])]
    exact inv.counter
  | loadGlobal at_ does => exact (hgoes.fine at_ does).elim
  | loadShared at_ does => exact (hgoes.fine at_ does).elim
  | storeShared at_ does leads =>
    obtain ⟨-, -, -, -, haddr, -⟩ := hgoes.fine at_ does
    subst haddr; cases leads
  | @storeGlobal instr addr v t a at_ does leads =>
    obtain ⟨-, hacts, hdone, hpc, haddr, hv, good, hpc', hdone'⟩ := hgoes.fine at_ does
    subst haddr
    cases leads
    have hx := acts_active l b i hb hi hacts
    rw [toNat_add_mul l.before _ _ hlow hx]
    have hpass : passed l b i (c.threads b i) = true := by simp [passed, hacts, hpc]
    have hpass' : passed l b i t = true := by simp [passed, hacts, hpc']
    have h1 := fits.counterApart _ hx
    have h2 := fits.lastApart _ hx
    refine ⟨⟨threads t good, ?_, ⟨order, chain.once, ?_, ?_, ?_, ?_⟩, ?_, allow _ ?_⟩, ?_⟩
    · simp only [h1, if_false]
      rw [counts, over_put l _ c.threads b i hb hi t 0 (by simp [counted, hacts, hpc, hpc'])]
      exact inv.counter
    · intro x
      rw [chain.who]
      refine exists_congr fun b' => exists_congr fun i' => ?_
      by_cases h : b' = b ∧ i' = i
      · obtain ⟨rfl, rfl⟩ := h; simp [put, hpass, hpass']
      · simp [put, h]
    · simp only [h2, if_false]; exact chain.last
    · intro b' i' hb' hi' hp hne
      by_cases h : b' = b ∧ i' = i
      · obtain ⟨rfl, rfl⟩ := h; simp [put, hpc'] at hne
      · simp only [put, h, if_false] at hp hne ⊢
        exact chain.holds b' i' hb' hi' hp hne
    · intro b' i' hb' hi' hp he
      by_cases h : b' = b ∧ i' = i
      · obtain ⟨rfl, rfl⟩ := h
        simp only [if_true, hv]
        exact chain.holds b' i' hb hi hpass (by omega)
      · have hne := mt (number_inj l b i b' i' hi hi').mp h
        have : ¬ l.before.toNat + number l b' i' * 4 = l.before.toNat + number l b i * 4 := by omega
        simp only [put, h, if_false, this] at hp he ⊢
        exact chain.stored b' i' hb' hi' hp he
    · intro a ha1 ha2 ha3
      simp only [ha3 _ hx, if_false]
      exact inv.others a ha1 ha2 ha3
    · exact ⟨rfl, rfl, rfl, b, i, hb, hi, rfl, rfl, Or.inr (Or.inr ⟨rfl, hx, small_toNat _ (by omega)⟩)⟩
    · simp only [left, h1, if_false]
      refine falls t ?_
      simp [rank, hdone, hdone', hpc, hpc', counted, hacts]
  | @atomGlobal instr addr change f a at_ does leads =>
    obtain ⟨-, hacts, hpass, hdone, ⟨haddr, hcount, hpc, htry⟩ | ⟨haddr, hpc, hex⟩⟩ := hgoes.fine at_ does
    · subst haddr
      cases leads
      obtain ⟨hchange, good, hpc', hdone', hcount', hseen'⟩ := htry (c.memory l.counter.toNat)
      have hpass' : passed l b i (f (c.memory l.counter.toNat).toUInt64) = passed l b i (c.threads b i) := by
        simp [passed, hpc, hpc']
      refine ⟨⟨threads _ good, ?_, ⟨order, chain.keep b i _ _ _ hpass' (fun h => ?_) ?_ ?_⟩, ?_, allow _ ?_⟩, ?_⟩
      · simp only [if_true, hchange]
        by_cases hv : c.memory l.counter.toNat = seen (c.threads b i)
        · have hone : counted l b i (f (c.memory l.counter.toNat).toUInt64) = true := by
            rw [hcount']; exact decide_eq_true hv
          rw [if_pos hv, counts, over_put l _ c.threads b i hb hi _ 1 (by simp [hcount, hone]), inv.counter,
            UInt32.ofNat_add, ← UInt32.add_assoc]
          rfl
        · rw [if_neg hv, counts, over_put l _ c.threads b i hb hi _ 0 (by simp [hcount, hcount', hv])]
          exact inv.counter
      · rw [hpass] at h; cases h
      · simp only [Ne.symm hcells, if_false]
      · intro x hx
        simp only [Ne.symm (fits.counterApart x hx), if_false]
      · intro a h1 h2 h3
        simp only [h1, if_false]
        exact inv.others a h1 h2 h3
      · exact ⟨rfl, rfl, rfl, b, i, hb, hi, rfl, rfl, Or.inl ⟨rfl, small_toNat _ fits.counterLow⟩⟩
      · simp only [left, if_true, hchange]
        by_cases hv : c.memory l.counter.toNat = seen (c.threads b i)
        · refine over_less l _ _ c.threads b i hb hi _ 8 (fun _ _ => rank_near l _ _ _ _ _) ?_
          simp [rank, hdone, hdone', hpc, hpc', hcount, hcount', ← hv]
          omega
        · simp only [hv, if_false]
          refine falls _ ?_
          simp [rank, hdone, hdone', hpc, hpc', hcount, hcount', hseen', hv, Ne.symm hv]
    · subst haddr
      cases leads
      obtain ⟨hchange, good, hpc', hdone', hfound⟩ := hex (c.memory l.last.toNat)
      have hx := acts_active l b i hb hi hacts
      have hpass' : passed l b i (f (c.memory l.last.toNat).toUInt64) = true := by simp [passed, hacts, hpc']
      have hnew : number l b i ∉ order := by
        rw [chain.who]
        rintro ⟨b', i', hb', hi', he, hp⟩
        obtain ⟨rfl, rfl⟩ := (number_inj l b i b' i' hi hi').mp he
        rw [hpass] at hp; cases hp
      have hother : ∀ b' i', i' < l.threads → ¬ (b' = b ∧ i' = i) →
          found (m l.last.toNat) (number l b i :: order) (number l b' i') =
            found (m l.last.toNat) order (number l b' i') := by
        intro b' i' hi' h
        simp only [found, Ne.symm (mt (number_inj l b i b' i' hi hi').mp h), if_false]
      refine ⟨⟨threads _ good, ?_, ⟨number l b i :: order, List.nodup_cons.mpr ⟨hnew, chain.once⟩, ?_, ?_, ?_, ?_⟩,
        ?_, allow _ ?_⟩, ?_⟩
      · simp only [hcells, if_false]
        rw [counts, over_put l _ c.threads b i hb hi _ 0 (by simp [counted, hacts, hpc, hpc'])]
        exact inv.counter
      · intro x
        rw [List.mem_cons, chain.who]
        constructor
        · rintro (rfl | ⟨b', i', hb', hi', rfl, hp⟩)
          · exact ⟨b, i, hb, hi, rfl, by simpa [put] using hpass'⟩
          · refine ⟨b', i', hb', hi', rfl, ?_⟩
            by_cases h : b' = b ∧ i' = i
            · obtain ⟨rfl, rfl⟩ := h; simpa [put] using hpass'
            · simpa [put, h] using hp
        · rintro ⟨b', i', hb', hi', rfl, hp⟩
          by_cases h : b' = b ∧ i' = i
          · obtain ⟨rfl, rfl⟩ := h; exact Or.inl rfl
          · exact Or.inr ⟨b', i', hb', hi', rfl, by simpa [put, h] using hp⟩
      · simp only [if_true, hchange, top]
      · intro b' i' hb' hi' hp hne
        by_cases h : b' = b ∧ i' = i
        · obtain ⟨rfl, rfl⟩ := h
          simp only [put, and_self, if_true, hfound, found]
          exact chain.last
        · simp only [put, h, if_false] at hp hne ⊢
          rw [hother b' i' hi' h]
          exact chain.holds b' i' hb' hi' hp hne
      · intro b' i' hb' hi' hp he
        by_cases h : b' = b ∧ i' = i
        · obtain ⟨rfl, rfl⟩ := h; simp [put, hpc'] at he
        · simp only [put, h, if_false] at hp he
          have := fits.lastApart _ (passed_active l b' i' hb' hi' _ hp)
          simp only [Ne.symm this, if_false]
          rw [hother b' i' hi' h]
          exact chain.stored b' i' hb' hi' hp he
      · intro a h1 h2 h3
        simp only [h2, if_false]
        exact inv.others a h1 h2 h3
      · exact ⟨rfl, rfl, rfl, b, i, hb, hi, rfl, rfl, Or.inr (Or.inl ⟨rfl, small_toNat _ fits.lastLow⟩)⟩
      · simp only [left, hcells, if_false]
        refine falls _ ?_
        simp [rank, hdone, hdone', hpc, hpc', counted, hacts]

theorem step_inv (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (c c' : World) (inv : Inv l m c)
    (step : l.grid.Step c c') : Inv l m c' ∧ left l c' < left l c := by
  cases step with
  | turn hb hi can does => exact turn_inv l m fits c c' inv _ _ hb hi can does
  | @release b n hb all =>
    have h1 := (all 0 fits.threads).2
    have h2 := (inv.thread b 0 hb fits.threads).waits
    rw [h2] at h1; cases h1

theorem steps_inv (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (n : Nat) (c c' : World) (inv : Inv l m c)
    (steps : l.grid.Steps n c c') : Inv l m c' ∧ n + left l c' ≤ left l c := by
  induction steps with
  | none => exact ⟨inv, by omega⟩
  | more before last ih =>
    obtain ⟨inv', hn⟩ := ih inv
    obtain ⟨inv'', hlast⟩ := step_inv l m fits _ _ inv' last
    exact ⟨inv'', by omega⟩

theorem can_turn (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (c : World) (inv : Inv l m c) (b i : Nat)
    (hb : b < l.blocks) (hi : i < l.threads) (busy : (c.threads b i).done = false) : ∃ c', l.grid.Turn c b i c' := by
  have hgoes := goes l fits b i hb hi _ (inv.thread b i hb hi) busy
  have hlow := fits.beforeLow
  have haligned := fits.beforeAligned
  unfold Goes at hgoes
  split at hgoes
  case h_2 => exact hgoes.elim
  rename_i instr at_
  split at hgoes
  case h_2 => exact hgoes.elim
  rename_i act does
  cases act with
  | next t => exact ⟨_, .next at_ does⟩
  | load => exact hgoes.elim
  | store width addr v t =>
    obtain ⟨rfl, hacts, -, -, rfl, -⟩ := hgoes
    have hx := acts_active l b i hb hi hacts
    have ha := toNat_add_mul l.before _ _ hlow hx
    exact ⟨_, .storeGlobal at_ does (.global _ (by omega) (by omega) (Or.inr (Or.inr ⟨_, hx, ha⟩)))⟩
  | atom width addr change f =>
    obtain ⟨rfl, -, -, -, ⟨rfl, -⟩ | ⟨rfl, -⟩⟩ := hgoes
    · exact ⟨_, .atomGlobal at_ does (.global _ fits.counterAligned fits.counterLow (Or.inl rfl))⟩
    · exact ⟨_, .atomGlobal at_ does (.global _ fits.lastAligned fits.lastLow (Or.inr (Or.inl rfl)))⟩

theorem no_race (l : Launch) (fits : l.Fits) (x y : CtaAccessEvent) (hx : Allowed l x) (hy : Allowed l y) :
    ctaConflicts x y = false := by
  obtain ⟨xw, xd, xs, b, i, hb, hi, xc, xt, hx⟩ := hx
  obtain ⟨yw, yd, ys, b', i', hb', hi', yc, yt, hy⟩ := hy
  have hpos := fits.threads
  have hnumbers := fits.numbers
  have hblocks : l.blocks ≤ l.all := Nat.le_mul_of_pos_right _ hpos
  have hthreads : l.threads ≤ l.all := Nat.le_mul_of_pos_left _ (by omega)
  have h1 := fits.counterAligned
  have h2 := fits.lastAligned
  have h3 := fits.beforeAligned
  have hcells := fits.cells
  rw [Bool.eq_false_iff]
  intro h
  simp only [ctaConflicts, Bool.and_eq_true] at h
  obtain ⟨⟨near, over⟩, kinds⟩ := h
  simp only [CtaAccessEvent.overlaps, Bool.and_eq_true, decide_eq_true_eq, xw, yw] at over
  have other : ¬ (b' = b ∧ i' = i) := by
    rintro ⟨rfl, rfl⟩
    simp [ctaConcurrent, CtaAccessEvent.sameCta, xd, yd, xc, yc, xt, yt] at near
  have fit : x.kind = .atomicReadWrite .gpu → y.kind = .atomicReadWrite .gpu → x.address.toNat = y.address.toNat →
      False := by
    intro kx ky ha
    have ha := UInt32.toNat_inj.mp ha
    simp [CtaAccessEvent.sameBytes, atomicsFit, AtomScope.includes, kx, ky, ha, xw, yw, xd, yd] at kinds
  rcases hx with ⟨kx, ax⟩ | ⟨kx, ax⟩ | ⟨kx, nx, ax⟩ <;> rcases hy with ⟨ky, ay⟩ | ⟨ky, ay⟩ | ⟨ky, ny, ay⟩
  · exact fit kx ky (by omega)
  · omega
  · have := fits.counterApart _ ny; omega
  · omega
  · exact fit kx ky (by omega)
  · have := fits.lastApart _ ny; omega
  · have := fits.counterApart _ nx; omega
  · have := fits.lastApart _ nx; omega
  · have := mt (number_inj l b i b' i' hi hi').mp other
    omega

/-- How many threads are below `n`, counted block by block. -/
theorem count_active (l : Launch) :
    (count l.blocks fun b => count l.threads fun i => if acts l b i then 1 else 0) = l.active := by
  have inner : ∀ b, (count l.threads fun i => if acts l b i then 1 else 0) =
      min (l.n.toNat - b * l.threads) l.threads :=
    fun b => (count_congr _ _ _ fun i _ => by
      by_cases h : b * l.threads + i < l.n.toNat <;> simp [acts, number, h]).trans
        (count_below l.n.toNat (b * l.threads) l.threads)
  simp only [inner, Launch.active, Launch.all]
  generalize l.blocks = blocks
  induction blocks with
  | zero => simp [count]
  | succ blocks ih =>
    rw [count, ih, Nat.succ_mul]
    omega

/-- **What `exchanges_u32` does.** For every memory, every launch that fits, and every state `c` that it can reach, in
any order of the threads' instructions:

1. a thread that hasn't returned can do its next instruction;
2. the launch ends in every order: no run is longer than the number given;
3. no two accesses so far are a data race;
4. once every thread has returned, the counter is higher by the number of threads below `n`, wrapping; there is an
   order of these threads in which each has kept the number, from 1, of the one before it, the first has kept what
   `last` held, and `last` holds the number of the final one; and no other cell has changed. -/
theorem exchanges (l : Launch) (m : Nat → UInt32) (fits : l.Fits) (n : Nat) (c : World)
    (steps : l.grid.Steps n (World.start m) c) :
    (∀ b i, b < l.blocks → i < l.threads → (c.threads b i).done = false →
      (c.threads b i).CanGo ∧ ∃ c', l.grid.Turn c b i c') ∧
    n ≤ l.all * (8 * l.all + 33) ∧
    (∀ x ∈ c.trace, ∀ y ∈ c.trace, ctaConflicts x y = false) ∧
    ((∀ b i, b < l.blocks → i < l.threads → (c.threads b i).done = true) →
      c.memory l.counter.toNat = m l.counter.toNat + UInt32.ofNat l.active ∧
      (∃ order : List Nat, order.Nodup ∧ (∀ x, x ∈ order ↔ x < l.active) ∧
        c.memory l.last.toNat = top (m l.last.toNat) order ∧
        ∀ x, x < l.active → c.memory (l.before.toNat + x * 4) = found (m l.last.toNat) order x) ∧
      ∀ a, a ≠ l.counter.toNat → a ≠ l.last.toNat → (∀ x, x < l.active → a ≠ l.before.toNat + x * 4) →
        c.memory a = m a) := by
  obtain ⟨inv, hn⟩ := steps_inv l m fits n _ _ (inv_start l m) steps
  refine ⟨fun b i hb hi busy => ⟨⟨busy, (inv.thread b i hb hi).waits⟩, can_turn l m fits c inv b i hb hi busy⟩, ?_,
    fun x hx y hy => no_race l fits x y (inv.trace x hx) (inv.trace y hy), fun hdone => ?_⟩
  · have hstart : left l (World.start m) ≤ l.all * (8 * l.all + 33) := by
      rw [Launch.all, Nat.mul_assoc, ← count_const, ← count_const]
      refine count_le _ _ _ fun b _ => count_le _ _ _ fun i _ => ?_
      exact rank_le l b i _ _
    omega
  · have hpc := fun b i hb hi => (inv.thread b i hb hi).done (hdone b i hb hi)
    obtain ⟨order, chain⟩ := inv.chain
    have hthread : ∀ x, x < l.active → ∃ b i, b < l.blocks ∧ i < l.threads ∧ x = number l b i ∧
        passed l b i (c.threads b i) = true := by
      intro x hx
      simp only [Launch.active, Launch.all] at hx
      have hi := Nat.mod_lt x fits.threads
      have hb : x / l.threads < l.blocks := Nat.div_lt_of_lt_mul (by rw [Nat.mul_comm]; omega)
      have hnumber : x = number l (x / l.threads) (x % l.threads) := by
        rw [number, Nat.mul_comm]; exact (Nat.div_add_mod x l.threads).symm
      refine ⟨_, _, hb, hi, hnumber, ?_⟩
      simp only [passed, acts, ← hnumber, hpc _ _ hb hi]
      simp
      omega
    refine ⟨?_, ⟨order, chain.once, fun x => ⟨fun h => ?_, fun h => (chain.who x).mpr (hthread x h)⟩, chain.last,
      fun x hx => ?_⟩, inv.others⟩
    · rw [inv.counter, ← count_active l]
      congr 2
      refine count_congr _ _ _ fun b hb => count_congr _ _ _ fun i hi => ?_
      simp [counted, hpc b i hb hi]
    · obtain ⟨b, i, hb, hi, rfl, hp⟩ := (chain.who x).mp h
      exact passed_active l b i hb hi _ hp
    · obtain ⟨b, i, hb, hi, rfl, hp⟩ := hthread x hx
      exact chain.stored b i hb hi hp (hpc b i hb hi)

/-- The hypotheses can be met: up to 2²⁸ threads, with the counter and the last number below the array. -/
theorem one_after_the_other (n : UInt32) (blocks threads : Nat) (hb : blocks ≤ 2 ^ 18) (ht : threads ≤ 2 ^ 10)
    (pos : 0 < threads) : Launch.Fits { counter := 0, last := 4, before := 0x100, n := n, blocks, threads } := by
  have := Nat.mul_le_mul hb ht
  constructor <;> simp [Launch.all, Launch.active] <;> omega

#print axioms exchanges

end PTXModel.EmittedGroup.Exchanges
