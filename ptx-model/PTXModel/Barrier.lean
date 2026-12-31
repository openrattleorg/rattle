-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Memory

@[expose] public section

namespace PTXModel

/-- PTX memory address space modeled at CTA granularity. -/
inductive MemSpace
  | global
  | shared
deriving DecidableEq, Repr, Hashable

/-- PTX memory ordering scope for scoped atomic operations. -/
inductive AtomScope
  | cta
  | gpu
  | sys
deriving DecidableEq, Repr, Hashable

/-- Registers used by the CTA-level barrier, shared-memory, and atomic model. -/
inductive CtaReg
  | tid
  | ctaid
  | stride
  | idx
  | count
  | sAddr
  | gAddr
  | tmp0
  | tmp1
  | acc
  | p
  | old
deriving DecidableEq, Repr

/-- Values stored in CTA thread registers. -/
inductive CtaValue
  | u32 (n : UInt32)
  | f32 (x : Float32)
  | boolean (b : Bool)
deriving DecidableEq

/-- Association-list register file for one CTA thread. -/
abbrev CtaRegs := List (CtaReg × CtaValue)

/-- Look up a register; absent registers default to `.u32 0`, matching `Syntax.getReg`. -/
def getCtaReg (regs : CtaRegs) (r : CtaReg) : CtaValue :=
  match regs with
  | [] => .u32 0
  | (r', v) :: rest =>
    if r = r' then v else getCtaReg rest r

/-- Update or insert a register binding. -/
def setCtaReg (r : CtaReg) (v : CtaValue) (regs : CtaRegs) : CtaRegs :=
  match regs with
  | [] => [(r, v)]
  | (r', oldVal) :: rest =>
    if r = r' then (r, v) :: rest
    else (r', oldVal) :: setCtaReg r v rest

def getCtaU32 (regs : CtaRegs) (r : CtaReg) : Option UInt32 :=
  match getCtaReg regs r with
  | .u32 n => some n
  | _ => none

def getCtaF32 (regs : CtaRegs) (r : CtaReg) : Option Float32 :=
  match getCtaReg regs r with
  | .f32 x => some x
  | _ => none

def getCtaBool (regs : CtaRegs) (r : CtaReg) : Option Bool :=
  match getCtaReg regs r with
  | .boolean b => some b
  | _ => none

/-- Separate finite memory of 32-bit unsigned integer cells for exact atomic counters,
kept alongside `Memory` (`List Float32`) so binary32 representation stays exact. -/
abbrev AtomMem := List UInt32

def loadAtomCell : Nat → AtomMem → Option UInt32
  | 0, x :: _ => some x
  | n + 1, _ :: rest => loadAtomCell n rest
  | _, [] => none

def storeAtomCell : Nat → UInt32 → AtomMem → Option AtomMem
  | 0, value, _ :: rest => some (value :: rest)
  | 0, _, [] => none
  | n + 1, value, x :: rest => do
      let tail ← storeAtomCell n value rest
      pure (x :: tail)
  | _, _, [] => none

/-- Aligned 4-byte atomic cell load. -/
def loadAtomU32 (mem : AtomMem) (address : UInt32) : Option UInt32 := do
  let index ← byteIndex address
  loadAtomCell index mem

/-- Aligned 4-byte atomic cell store without growing `mem`. -/
def storeAtomU32 (mem : AtomMem) (address : UInt32) (value : UInt32) : Option AtomMem := do
  let index ← byteIndex address
  storeAtomCell index value mem

/-- What an atomic operation does with a cell, besides compare-and-exchange. The types are those of PTX: `add`,
`minU` and `maxU` are `.u32` or `.u64`, `minS` and `maxS` are `.s32` or `.s64`, and the others are `.b32` or `.b64`. -/
inductive AtomOp
  | add
  | exch
  | minU
  | maxU
  | minS
  | maxS
  | and
  | or
  | xor
deriving DecidableEq, Repr

/-- What the cell holds after the operation, when it held `old` and the thread gave `src`. -/
def AtomOp.apply (op : AtomOp) (old src : UInt32) : UInt32 :=
  match op with
  | .add => old + src
  | .exch => src
  | .minU => if old ≤ src then old else src
  | .maxU => if old ≤ src then src else old
  | .minS => if old.toInt32 ≤ src.toInt32 then old else src
  | .maxS => if old.toInt32 ≤ src.toInt32 then src else old
  | .and => old &&& src
  | .or => old ||| src
  | .xor => old ^^^ src

/-- `AtomOp.apply` for a cell of 64 bits. -/
def AtomOp.apply64 (op : AtomOp) (old src : UInt64) : UInt64 :=
  match op with
  | .add => old + src
  | .exch => src
  | .minU => if old ≤ src then old else src
  | .maxU => if old ≤ src then src else old
  | .minS => if old.toInt64 ≤ src.toInt64 then old else src
  | .maxS => if old.toInt64 ≤ src.toInt64 then src else old
  | .and => old &&& src
  | .or => old ||| src
  | .xor => old ^^^ src

/-- What the cell holds after `atom.cas.b32` or `atom.cas.b64`. -/
def atomCas {α : Type} [BEq α] (old expected new : α) : α :=
  if old == expected then new else old

/-- The order of two threads does not change what they leave in a cell, for every operation but
`exch`. What each thread gets back, the value before its own operation, does depend on the order. -/
theorem AtomOp.apply_right_comm (op : AtomOp) (h : op ≠ .exch) (old a b : UInt32) :
    op.apply (op.apply old a) b = op.apply (op.apply old b) a := by
  cases op with
  | exch => exact absurd rfl h
  | add => simp only [AtomOp.apply]; rw [UInt32.add_assoc, UInt32.add_comm a, ← UInt32.add_assoc]
  | and => simp only [AtomOp.apply]; rw [UInt32.and_assoc, UInt32.and_comm a, ← UInt32.and_assoc]
  | or => simp only [AtomOp.apply]; rw [UInt32.or_assoc, UInt32.or_comm a, ← UInt32.or_assoc]
  | xor => simp only [AtomOp.apply]; rw [UInt32.xor_assoc, UInt32.xor_comm a, ← UInt32.xor_assoc]
  | minU | maxU =>
    simp only [AtomOp.apply, UInt32.le_iff_toNat_le]
    (repeat' split) <;> first | rfl | omega | (apply UInt32.toNat_inj.mp; omega)
  | minS | maxS =>
    have same (x y : UInt32) (h : x.toInt32 = y.toInt32) : x = y := by
      simpa using congrArg Int32.toUInt32 h
    simp only [AtomOp.apply, Int32.le_iff_toInt_le]
    (repeat' split) <;> first
      | rfl
      | omega
      | (apply same; apply Int32.toInt_inj.mp; omega)

/-- `AtomOp.apply_right_comm` for a cell of 64 bits. -/
theorem AtomOp.apply64_right_comm (op : AtomOp) (h : op ≠ .exch) (old a b : UInt64) :
    op.apply64 (op.apply64 old a) b = op.apply64 (op.apply64 old b) a := by
  cases op with
  | exch => exact absurd rfl h
  | add => simp only [AtomOp.apply64]; rw [UInt64.add_assoc, UInt64.add_comm a, ← UInt64.add_assoc]
  | and => simp only [AtomOp.apply64]; rw [UInt64.and_assoc, UInt64.and_comm a, ← UInt64.and_assoc]
  | or => simp only [AtomOp.apply64]; rw [UInt64.or_assoc, UInt64.or_comm a, ← UInt64.or_assoc]
  | xor => simp only [AtomOp.apply64]; rw [UInt64.xor_assoc, UInt64.xor_comm a, ← UInt64.xor_assoc]
  | minU | maxU =>
    simp only [AtomOp.apply64, UInt64.le_iff_toNat_le]
    (repeat' split) <;> first | rfl | omega | (apply UInt64.toNat_inj.mp; omega)
  | minS | maxS =>
    have same (x y : UInt64) (h : x.toInt64 = y.toInt64) : x = y := by
      simpa using congrArg Int64.toUInt64 h
    simp only [AtomOp.apply64, Int64.le_iff_toInt_le]
    (repeat' split) <;> first
      | rfl
      | omega
      | (apply same; apply Int64.toInt_inj.mp; omega)

/-- `exch` leaves the value of the thread that came last. -/
theorem AtomOp.exch_order : AtomOp.exch.apply (AtomOp.exch.apply 0 1) 2 ≠
    AtomOp.exch.apply (AtomOp.exch.apply 0 2) 1 := by decide

inductive VoteMode
  | all
  | any
deriving DecidableEq, Repr

inductive ShflMode
  | up
  | down
  | bfly
  | idx
deriving DecidableEq, Repr

/-- CTA instructions include shared memory, barriers, scoped atomics and
full-mask warp operations. Shuffle operands b and c are immediates. -/
inductive CtaInstr
  | movU32 (dst : CtaReg) (imm : UInt32)
  | addU32 (dst lhs rhs : CtaReg)
  | mulU32Imm (dst src : CtaReg) (imm : UInt32)
  | shrU32Imm (dst src : CtaReg) (shift : UInt32)
  | setpLtU32 (dst lhs rhs : CtaReg)
  | setpGeU32 (dst lhs rhs : CtaReg)
  | braIf (cond : CtaReg) (target : Nat)
  | addF32 (dst lhs rhs : CtaReg)
  | ldGlobalF32 (dst addr : CtaReg)
  | stGlobalF32 (addr src : CtaReg)
  | ldSharedF32 (dst addr : CtaReg)
  | stSharedF32 (addr src : CtaReg)
  | vote (mode : VoteMode) (dst src : CtaReg)
  | shfl (mode : ShflMode) (dst src : CtaReg) (b c : UInt32)
  | barSync (barrierId : UInt32)
  | atomU32 (op : AtomOp) (scope : AtomScope) (space : MemSpace) (dst addr src : CtaReg)
  | atomCasU32 (scope : AtomScope) (space : MemSpace) (dst addr expected new : CtaReg)
  | ret
deriving DecidableEq, Repr

/-- `atom.add.u32`. -/
@[match_pattern]
abbrev CtaInstr.atomAddU32 (scope : AtomScope) (space : MemSpace) (dst addr src : CtaReg) : CtaInstr :=
  .atomU32 .add scope space dst addr src

/-- Access classification recorded in CTA phase-scoped traces. -/
inductive CtaAccessKind
  | read
  | write
  | atomicReadWrite (scope : AtomScope)
deriving DecidableEq, Repr, Hashable

def CtaAccessKind.isRead : CtaAccessKind → Bool
  | .read => true
  | _ => false

def CtaAccessKind.isAtomic : CtaAccessKind → Bool
  | .atomicReadWrite _ => true
  | _ => false

/-- One memory access event tagged with its address space and barrier phase.
`cta` and `device` say where its thread ran: a launch of a single CTA leaves both at 0. `width` is its size
in bytes. -/
structure CtaAccessEvent where
  threadIdx : UInt32
  space : MemSpace
  address : UInt32
  kind : CtaAccessKind
  phase : Nat
  cta : UInt32 := 0
  device : Nat := 0
  width : Nat := 4
deriving DecidableEq, Repr, Hashable

/-- Errors raised by phase-locked CTA execution. -/
inductive CtaError
  | divergentBarrier (phase : Nat)
  | outOfFuel
  | trap (threadIdx : UInt32)
  /-- The kernel has atomics on `.global` and on `.shared` memory. `AtomMem` is one memory for both. -/
  | mixedAtomics
deriving DecidableEq, Repr

/-- Per-thread execution state inside a CTA. -/
structure CtaThreadState where
  threadIdx : UInt32
  regs : CtaRegs
  pc : Nat
  halted : Bool
  waitingBarrier : Option UInt32

/-- Final state returned when a CTA finishes all phases with uniform barriers. -/
structure CtaResult where
  globalMem : Memory
  sharedMem : Memory
  atomMem : AtomMem
  trace : List CtaAccessEvent
  phases : Nat

/-- Look up a CTA instruction without relying on partial indexing. -/
def ctaInstructionAt : Nat → List CtaInstr → Option CtaInstr
  | 0, instr :: _ => some instr
  | n + 1, _ :: rest => ctaInstructionAt n rest
  | _, [] => none

/-- Initial register file for thread `tid` inside a CTA. -/
def initialCtaRegs (tid : UInt32) : CtaRegs :=
  [(.tid, .u32 tid)]

def mkCtaThreads (remaining nextTid : Nat) : List CtaThreadState :=
  match remaining with
  | 0 => []
  | r + 1 =>
    let tid := UInt32.ofNat nextTid
    { threadIdx := tid
      regs := initialCtaRegs tid
      pc := 0
      halted := false
      waitingBarrier := none } :: mkCtaThreads r (nextTid + 1)

/-- Execute a single-thread instruction. Collectives wait for their peers. -/
def stepCta (code : List CtaInstr) (phase : Nat)
    (ts : CtaThreadState) (gmem smem : Memory) (amem : AtomMem) :
    Option (CtaThreadState × Memory × Memory × AtomMem × Option CtaAccessEvent) := do
  let instr ← ctaInstructionAt ts.pc code
  match instr with
  | .movU32 dst imm =>
      pure ({ ts with regs := setCtaReg dst (.u32 imm) ts.regs, pc := ts.pc + 1 }, gmem, smem, amem, none)
  | .addU32 dst lhs rhs =>
      let left ← getCtaU32 ts.regs lhs
      let right ← getCtaU32 ts.regs rhs
      pure ({ ts with regs := setCtaReg dst (.u32 (left + right)) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem, none)
  | .mulU32Imm dst src imm =>
      let value ← getCtaU32 ts.regs src
      pure ({ ts with regs := setCtaReg dst (.u32 (value * imm)) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem, none)
  | .shrU32Imm dst src shift =>
      let value ← getCtaU32 ts.regs src
      -- Match PTX `shr.u32`: shifts >= 32 produce 0 instead of masking modulo 32.
      let shifted := if shift >= 32 then 0 else value >>> shift
      pure ({ ts with regs := setCtaReg dst (.u32 shifted) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem, none)
  | .setpLtU32 dst lhs rhs =>
      let left ← getCtaU32 ts.regs lhs
      let right ← getCtaU32 ts.regs rhs
      pure ({ ts with regs := setCtaReg dst (.boolean (left < right)) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem, none)
  | .setpGeU32 dst lhs rhs =>
      let left ← getCtaU32 ts.regs lhs
      let right ← getCtaU32 ts.regs rhs
      pure ({ ts with regs := setCtaReg dst (.boolean (left >= right)) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem, none)
  | .braIf cond target =>
      let take ← getCtaBool ts.regs cond
      let nextPc := if take then target else ts.pc + 1
      pure ({ ts with pc := nextPc }, gmem, smem, amem, none)
  | .addF32 dst lhs rhs =>
      let left ← getCtaF32 ts.regs lhs
      let right ← getCtaF32 ts.regs rhs
      pure ({ ts with regs := setCtaReg dst (.f32 (left + right)) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem, none)
  | .ldGlobalF32 dst addr =>
      let address ← getCtaU32 ts.regs addr
      let value ← loadF32 gmem address
      let ev : CtaAccessEvent := { threadIdx := ts.threadIdx, space := .global, address, kind := .read, phase }
      pure ({ ts with regs := setCtaReg dst (.f32 value) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem, some ev)
  | .stGlobalF32 addr src =>
      let address ← getCtaU32 ts.regs addr
      let value ← getCtaF32 ts.regs src
      let gmem' ← storeF32 gmem address value
      let ev : CtaAccessEvent := { threadIdx := ts.threadIdx, space := .global, address, kind := .write, phase }
      pure ({ ts with pc := ts.pc + 1 }, gmem', smem, amem, some ev)
  | .ldSharedF32 dst addr =>
      let address ← getCtaU32 ts.regs addr
      let value ← loadF32 smem address
      let ev : CtaAccessEvent := { threadIdx := ts.threadIdx, space := .shared, address, kind := .read, phase }
      pure ({ ts with regs := setCtaReg dst (.f32 value) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem, some ev)
  | .stSharedF32 addr src =>
      let address ← getCtaU32 ts.regs addr
      let value ← getCtaF32 ts.regs src
      let smem' ← storeF32 smem address value
      let ev : CtaAccessEvent := { threadIdx := ts.threadIdx, space := .shared, address, kind := .write, phase }
      pure ({ ts with pc := ts.pc + 1 }, gmem, smem', amem, some ev)
  | .atomU32 op scope space dst addr src =>
      let address ← getCtaU32 ts.regs addr
      let value ← getCtaU32 ts.regs src
      let oldVal ← loadAtomU32 amem address
      let amem' ← storeAtomU32 amem address (op.apply oldVal value)
      let ev : CtaAccessEvent :=
        { threadIdx := ts.threadIdx, space, address, kind := .atomicReadWrite scope, phase }
      pure ({ ts with regs := setCtaReg dst (.u32 oldVal) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem', some ev)
  | .atomCasU32 scope space dst addr expected new =>
      let address ← getCtaU32 ts.regs addr
      let expectedVal ← getCtaU32 ts.regs expected
      let newVal ← getCtaU32 ts.regs new
      let oldVal ← loadAtomU32 amem address
      let amem' ← storeAtomU32 amem address (atomCas oldVal expectedVal newVal)
      -- Also when the cell keeps its value: it is one atomic operation either way.
      let ev : CtaAccessEvent :=
        { threadIdx := ts.threadIdx, space, address, kind := .atomicReadWrite scope, phase }
      pure ({ ts with regs := setCtaReg dst (.u32 oldVal) ts.regs, pc := ts.pc + 1 },
        gmem, smem, amem', some ev)
  | .barSync _ | .ret | .vote .. | .shfl .. => none

/-- Run one thread until a collective or return. Fuel bounds this segment. -/
def runThreadPhase (code : List CtaInstr) (phase : Nat)
    (ts : CtaThreadState) (gmem smem : Memory) (amem : AtomMem)
    (revTrace : List CtaAccessEvent) :
    Nat → Except CtaError (CtaThreadState × Memory × Memory × AtomMem × List CtaAccessEvent)
  | 0 => .error .outOfFuel
  | fuel + 1 =>
    if ts.halted || ts.waitingBarrier.isSome then .ok (ts, gmem, smem, amem, revTrace)
    else
      match ctaInstructionAt ts.pc code with
      | none => .error (.trap ts.threadIdx)
      | some .ret =>
          .ok ({ ts with halted := true, waitingBarrier := none }, gmem, smem, amem, revTrace)
      | some (.barSync barrierId) =>
          .ok ({ ts with waitingBarrier := some barrierId }, gmem, smem, amem, revTrace)
      | some (.vote ..) | some (.shfl ..) =>
          .ok (ts, gmem, smem, amem, revTrace)
      | some _ =>
          match stepCta code phase ts gmem smem amem with
          | none => .error (.trap ts.threadIdx)
          | some (ts', gmem', smem', amem', evOpt) =>
              let revTrace' :=
                match evOpt with
                | some ev => ev :: revTrace
                | none => revTrace
              runThreadPhase code phase ts' gmem' smem' amem' revTrace' fuel

/-- Run every thread in the CTA sequentially within the current barrier phase. -/
def runThreadsPhase (code : List CtaInstr) (phase : Nat) (phaseFuel : Nat)
    (threads : List CtaThreadState) (gmem smem : Memory) (amem : AtomMem)
    (revTrace : List CtaAccessEvent) :
    Except CtaError (List CtaThreadState × Memory × Memory × AtomMem × List CtaAccessEvent) :=
  match threads with
  | [] => .ok ([], gmem, smem, amem, revTrace)
  | ts :: rest => do
      let (ts', gmem', smem', amem', revTrace') ←
        runThreadPhase code phase ts gmem smem amem revTrace phaseFuel
      let (rest', gmem'', smem'', amem'', revTrace'') ←
        runThreadsPhase code phase phaseFuel rest gmem' smem' amem' revTrace'
      .ok (ts' :: rest', gmem'', smem'', amem'', revTrace'')

/-- PTX shfl.sync.b32. Crossing the segment bound selects the caller's own lane. -/
def shflSource (mode : ShflMode) (lane b c : UInt32) : UInt32 :=
  let offset := b &&& 31
  let mask := (c >>> 8) &&& 31
  let base := lane &&& mask
  let bound := base ||| (c &&& 31 &&& ~~~mask)
  let src := match mode with
    | .up => lane - offset
    | .down => lane + offset
    | .bfly => lane ^^^ offset
    | .idx => base ||| (offset &&& ~~~mask)
  let valid : Bool := match mode with
    | .up => offset <= lane && src >= bound
    | _ => src <= bound
  if valid then src else lane

/-- A thread that stopped in runThreadPhase without returning or reaching bar.sync
is waiting at a warp instruction. -/
def CtaThreadState.atWarpOp (t : CtaThreadState) : Bool :=
  !t.halted && t.waitingBarrier.isNone

/-- All live lanes must reach the same instruction. Keep exited lanes in their
original slots for shuffle addressing, but exclude them from both votes. -/
def resumeWarp (code : List CtaInstr) (warp : List CtaThreadState) :
    Except CtaError (List CtaThreadState) := do
  let some first := warp.find? CtaThreadState.atWarpOp | return warp
  if let some other := warp.find? (fun t => !t.halted && t.pc != first.pc) then
    throw (.trap other.threadIdx)
  let write (t : CtaThreadState) (dst : CtaReg) (v : CtaValue) :=
    { t with regs := setCtaReg dst v t.regs, pc := t.pc + 1 }
  match ctaInstructionAt first.pc code with
  | some (.vote mode dst src) =>
      let mut result := mode == .all
      for t in warp do
        if t.halted then continue
        let some p := getCtaBool t.regs src | throw (.trap t.threadIdx)
        result := match mode with
          | .all => result && p
          | .any => result || p
      return warp.map fun t => if t.halted then t else write t dst (.boolean result)
  | some (.shfl mode dst src b c) =>
      -- Read every source from the pre-instruction state, even when dst = src.
      warp.mapM fun t => do
        if t.halted then return t
        let lane := shflSource mode (t.threadIdx % 32) b c
        let some peer := warp[lane.toNat]? | throw (.trap t.threadIdx)
        if peer.halted then throw (.trap t.threadIdx)
        match getCtaReg peer.regs src with
        | .boolean _ => throw (.trap peer.threadIdx)
        | v => return write t dst v
  | _ => throw (.trap first.threadIdx)

/-- Classification of thread exit states at the end of a CTA phase. -/
inductive PhaseOutcome
  | allHalted
  | barrier (id : UInt32)
  | divergent
deriving DecidableEq, Repr

def allThreadsHalted : List CtaThreadState → Bool
  | [] => true
  | ts :: rest => ts.halted && allThreadsHalted rest

def allThreadsAtBarrier (bid : UInt32) : List CtaThreadState → Bool
  | [] => true
  | ts :: rest => !ts.halted && ts.waitingBarrier == some bid && allThreadsAtBarrier bid rest

/-- Enforce barrier uniformity: all threads must either hit `.ret` together
or hit `.barSync id` with the exact same `id`. -/
def classifyPhaseThreads (threads : List CtaThreadState) : PhaseOutcome :=
  match threads with
  | [] => .allHalted
  | ts :: rest =>
    if ts.halted then
      if allThreadsHalted rest then .allHalted else .divergent
    else
      match ts.waitingBarrier with
      | some bid =>
        if allThreadsAtBarrier bid rest then .barrier bid else .divergent
      | none => .divergent

/-- Advance every thread past the synchronized `bar.sync`. -/
def releaseBarrier (threads : List CtaThreadState) : List CtaThreadState :=
  threads.map fun ts => { ts with pc := ts.pc + 1, waitingBarrier := none }

def runCtaPhasesLoop (code : List CtaInstr) (phaseFuel : Nat)
    (phase : Nat) (threads : List CtaThreadState)
    (gmem smem : Memory) (amem : AtomMem)
    (revTrace : List CtaAccessEvent) :
    Nat → Except CtaError CtaResult
  | 0 => .error .outOfFuel
  | remPhases + 1 => do
      let (threads', gmem', smem', amem', revTrace') ←
        runThreadsPhase code phase phaseFuel threads gmem smem amem revTrace
      -- Warp operations do not order memory or start a new CTA barrier phase.
      if threads'.any CtaThreadState.atWarpOp then
        let warps := threads'.splitBy fun a b => a.threadIdx / 32 == b.threadIdx / 32
        let resumed ← warps.flatMapM (resumeWarp code)
        return ← runCtaPhasesLoop code phaseFuel phase resumed
          gmem' smem' amem' revTrace' remPhases
      match classifyPhaseThreads threads' with
      | .allHalted =>
          .ok { globalMem := gmem'
                sharedMem := smem'
                atomMem := amem'
                trace := revTrace'.reverse
                phases := phase + 1 }
      | .barrier _ =>
          runCtaPhasesLoop code phaseFuel (phase + 1) (releaseBarrier threads')
            gmem' smem' amem' revTrace' remPhases
      | .divergent =>
          .error (.divergentBarrier phase)

def CtaInstr.isSharedAtomic : CtaInstr → Bool
  | .atomU32 _ _ .shared .. => true
  | .atomCasU32 _ .shared .. => true
  | _ => false

def CtaInstr.isGlobalAtomic : CtaInstr → Bool
  | .atomU32 _ _ .global .. => true
  | .atomCasU32 _ .global .. => true
  | _ => false

/-- Whether the kernel has atomics on both memory spaces, which `AtomMem` can't keep apart. -/
def mixesAtomics (code : List CtaInstr) : Bool :=
  code.any (·.isSharedAtomic) && code.any (·.isGlobalAtomic)

/-- Phase-locked CTA execution starting all `blockDimX` threads at `pc = 0`, `phase = 0`.
Rejects `blockDimX == 0` with `.trap 0` and atomics on both memory spaces with `.mixedAtomics`, and checks barrier uniformity at every phase boundary.
Both `phaseFuel` and `maxPhases` are recursion budgets for interpretability, not threat-model
assumptions or hardware guarantees. -/
def runCtaPhased (code : List CtaInstr) (blockDimX : UInt32)
    (globalMem sharedMem : Memory) (atomMem : AtomMem)
    (phaseFuel : Nat := 64) (maxPhases : Nat := 64) : Except CtaError CtaResult :=
  if blockDimX == 0 then .error (.trap 0)
  else if mixesAtomics code then .error .mixedAtomics
  else
    let threads := mkCtaThreads blockDimX.toNat 0
    runCtaPhasesLoop code phaseFuel 0 threads globalMem sharedMem atomMem [] maxPhases

/-- Whether the threads of two events belong to the same CTA. -/
def CtaAccessEvent.sameCta (e1 e2 : CtaAccessEvent) : Bool :=
  e1.device == e2.device && e1.cta == e2.cta

/-- Whether `scope`, on an operation of the thread of `self`, includes the thread of `other`. -/
def AtomScope.includes (scope : AtomScope) (self other : CtaAccessEvent) : Bool :=
  match scope with
  | .cta => self.sameCta other
  | .gpu => self.device == other.device
  | .sys => true

/-- Two atomic operations fit when the scope of each includes the thread of the other. PTX calls
such operations on one cell "morally strong", and they are no data race. -/
def atomicsFit (e1 e2 : CtaAccessEvent) : Bool :=
  match e1.kind, e2.kind with
  | .atomicReadWrite s1, .atomicReadWrite s2 => s1.includes e1 e2 && s2.includes e2 e1
  | _, _ => false

/-- Whether nothing separates two events of different threads. Inside one CTA these are the
events of one barrier phase and one address space. `bar.sync` does not order two CTAs, so between
CTAs the phases say nothing, and `.global` is the only space that they share. -/
def ctaConcurrent (e1 e2 : CtaAccessEvent) : Bool :=
  if e1.sameCta e2 then
    e1.phase == e2.phase && e1.space == e2.space && e1.threadIdx != e2.threadIdx
  else
    e1.space == .global && e2.space == .global

/-- Whether the two events have a byte in common, by their addresses alone. -/
def CtaAccessEvent.overlaps (e1 e2 : CtaAccessEvent) : Bool :=
  e1.address.toNat < e2.address.toNat + e2.width && e2.address.toNat < e1.address.toNat + e1.width

/-- Whether the two events have all bytes in common. -/
def CtaAccessEvent.sameBytes (e1 e2 : CtaAccessEvent) : Bool :=
  e1.address == e2.address && e1.width == e2.width

/-- Two CTA memory access events conflict (form a data race) iff nothing separates them
(`ctaConcurrent`), they have a byte in common, and they are neither both non-atomic reads nor two
atomic operations on the same bytes whose scopes fit (`atomicsFit`). PTX calls two atomic operations
"morally strong" only when they overlap completely: one of 32 bits and one of 64 bits race. -/
def ctaConflicts (e1 e2 : CtaAccessEvent) : Bool :=
  ctaConcurrent e1 e2 &&
  e1.overlaps e2 &&
  !((e1.kind.isRead && e2.kind.isRead) || (e1.sameBytes e2 && atomicsFit e1 e2))

def findCtaConflictWith (e : CtaAccessEvent) : List CtaAccessEvent → Option CtaAccessEvent
  | [] => none
  | other :: rest =>
    if ctaConflicts e other then some other else findCtaConflictWith e rest

/-- Return the first conflicting pair of events in a phase-tagged CTA trace, if any. -/
def findPhaseDataRace : List CtaAccessEvent → Option (CtaAccessEvent × CtaAccessEvent)
  | [] => none
  | e :: rest =>
    match findCtaConflictWith e rest with
    | some other => some (e, other)
    | none => findPhaseDataRace rest

/-- True iff no pair of events in `trace` forms a phase-scoped data race. -/
def checkPhaseRaceFree (trace : List CtaAccessEvent) : Bool :=
  (findPhaseDataRace trace).isNone

theorem CtaAccessEvent.sameCta_comm (e1 e2 : CtaAccessEvent) :
    e1.sameCta e2 = e2.sameCta e1 := by
  simp only [CtaAccessEvent.sameCta]
  rw [BEq.comm (a := e1.device), BEq.comm (a := e1.cta)]

theorem atomicsFit_comm (e1 e2 : CtaAccessEvent) : atomicsFit e1 e2 = atomicsFit e2 e1 := by
  unfold atomicsFit
  cases e1.kind <;> cases e2.kind <;> simp [Bool.and_comm]

theorem ctaConcurrent_comm (e1 e2 : CtaAccessEvent) :
    ctaConcurrent e1 e2 = ctaConcurrent e2 e1 := by
  unfold ctaConcurrent
  rw [e1.sameCta_comm e2, BEq.comm (a := e1.phase), BEq.comm (a := e1.space) (b := e2.space),
    bne_comm (a := e1.threadIdx), Bool.and_comm (e1.space == .global)]

theorem CtaAccessEvent.overlaps_comm (e1 e2 : CtaAccessEvent) :
    e1.overlaps e2 = e2.overlaps e1 := by
  simp only [CtaAccessEvent.overlaps, Bool.and_comm]

theorem CtaAccessEvent.sameBytes_comm (e1 e2 : CtaAccessEvent) :
    e1.sameBytes e2 = e2.sameBytes e1 := by
  simp only [CtaAccessEvent.sameBytes]
  rw [BEq.comm (a := e1.address), BEq.comm (a := e1.width)]

/-- Aligned accesses of one width have a byte in common iff they have the same address. -/
theorem CtaAccessEvent.overlaps_aligned (e1 e2 : CtaAccessEvent) (w : Nat) (size : w = 4 ∨ w = 8)
    (w1 : e1.width = w) (w2 : e2.width = w)
    (a1 : e1.address.toNat % w = 0) (a2 : e2.address.toNat % w = 0) :
    e1.overlaps e2 = (e1.address == e2.address) := by
  rw [Bool.eq_iff_iff]
  simp only [CtaAccessEvent.overlaps, Bool.and_eq_true, decide_eq_true_eq, beq_iff_eq, w1, w2,
    ← UInt32.toNat_inj]
  rcases size with rfl | rfl <;> omega

/-- The conflict relation is symmetric. -/
theorem ctaConflicts_symm (e1 e2 : CtaAccessEvent) :
    ctaConflicts e1 e2 = ctaConflicts e2 e1 := by
  unfold ctaConflicts
  rw [ctaConcurrent_comm e1 e2, atomicsFit_comm e1 e2, e1.overlaps_comm e2, e1.sameBytes_comm e2,
    Bool.and_comm e1.kind.isRead]

/-- A single CTA access event never conflicts with itself. -/
theorem ctaConflicts_irrefl (e : CtaAccessEvent) : ctaConflicts e e = false := by
  simp [ctaConflicts, ctaConcurrent, CtaAccessEvent.sameCta]

/-- Inside one CTA every scope includes both threads. So scopes change nothing there: two events
conflict iff they are in the same phase and space, have a byte in common, are of distinct threads, and
are neither both non-atomic reads nor both atomic operations on the same bytes. -/
theorem ctaConflicts_same_cta (e1 e2 : CtaAccessEvent) (h : e1.sameCta e2 = true) :
    ctaConflicts e1 e2 =
      (e1.phase == e2.phase && e1.space == e2.space && e1.threadIdx != e2.threadIdx &&
        e1.overlaps e2 &&
        !((e1.kind.isRead && e2.kind.isRead) ||
          (e1.sameBytes e2 && (e1.kind.isAtomic && e2.kind.isAtomic)))) := by
  have back : e2.sameCta e1 = true := by rw [e2.sameCta_comm e1]; exact h
  have device : e1.device = e2.device := by
    simp only [CtaAccessEvent.sameCta, Bool.and_eq_true, beq_iff_eq] at h; exact h.1
  have fit : atomicsFit e1 e2 = (e1.kind.isAtomic && e2.kind.isAtomic) := by
    unfold atomicsFit
    cases e1.kind with
    | read => rfl
    | write => rfl
    | atomicReadWrite s1 =>
      cases e2.kind with
      | read => rfl
      | write => rfl
      | atomicReadWrite s2 =>
        cases s1 <;> cases s2 <;>
          simp [AtomScope.includes, CtaAccessKind.isAtomic, h, back, device]
  simp only [ctaConflicts, ctaConcurrent, h, fit, if_true]

/-- Between two CTAs of one device, two atomic operations on one global cell are a race iff at
least one of them has `cta` scope. -/
theorem ctaConflicts_atomics_across_ctas (e1 e2 : CtaAccessEvent) (s1 s2 : AtomScope)
    (k1 : e1.kind = .atomicReadWrite s1) (k2 : e2.kind = .atomicReadWrite s2)
    (g1 : e1.space = .global) (g2 : e2.space = .global) (cell : e1.address = e2.address)
    (width : e1.width = e2.width) (bytes : 0 < e2.width)
    (device : e1.device = e2.device) (apart : e1.cta ≠ e2.cta) :
    ctaConflicts e1 e2 = (s1 == .cta || s2 == .cta) := by
  have ne : e1.sameCta e2 = false := by simp [CtaAccessEvent.sameCta, apart]
  have back : e2.sameCta e1 = false := by rw [e2.sameCta_comm e1]; exact ne
  cases s1 <;> cases s2 <;>
    simp [ctaConflicts, ctaConcurrent, atomicsFit, AtomScope.includes, CtaAccessKind.isRead,
      CtaAccessEvent.overlaps, CtaAccessEvent.sameBytes, k1, k2, g1, g2, cell, width, bytes, device, ne, back]

/-- Errors of a launch of several CTAs. -/
inductive CtaLaunchError
  /-- The launch has no CTA. -/
  | noCta
  /-- The kernel has an atomic on `.shared` memory. `AtomMem` is one memory for the whole launch,
  so it can't hold a counter that each CTA has for itself. -/
  | sharedAtomic
  /-- A CTA stopped with an error. -/
  | inCta (ctaId : UInt32) (error : CtaError)
deriving DecidableEq, Repr

/-- Final memory and joined trace of a launch of several CTAs. -/
structure CtaLaunchResult where
  globalMem : Memory
  atomMem : AtomMem
  trace : List CtaAccessEvent

/-- Run CTA `ctaId` like `runCtaPhased`, with its number in `.ctaid` and on every event. -/
def runCtaAt (code : List CtaInstr) (blockDimX ctaId : UInt32)
    (globalMem sharedMem : Memory) (atomMem : AtomMem)
    (phaseFuel maxPhases : Nat) : Except CtaError CtaResult :=
  if blockDimX == 0 then .error (.trap 0)
  else if mixesAtomics code then .error .mixedAtomics
  else do
    let threads := (mkCtaThreads blockDimX.toNat 0).map fun ts =>
      { ts with regs := setCtaReg .ctaid (.u32 ctaId) ts.regs }
    let res ← runCtaPhasesLoop code phaseFuel 0 threads globalMem sharedMem atomMem [] maxPhases
    .ok { res with trace := res.trace.map fun e => { e with cta := ctaId } }

def runCtasFrom (code : List CtaInstr) (blockDimX : UInt32) (sharedInit : Memory)
    (phaseFuel maxPhases nextCta : Nat) (gmem : Memory) (amem : AtomMem) :
    Nat → Except CtaLaunchError CtaLaunchResult
  | 0 => .ok { globalMem := gmem, atomMem := amem, trace := [] }
  | remaining + 1 =>
    let ctaId := UInt32.ofNat nextCta
    match runCtaAt code blockDimX ctaId gmem sharedInit amem phaseFuel maxPhases with
    | .error e => .error (.inCta ctaId e)
    | .ok res => do
      let rest ← runCtasFrom code blockDimX sharedInit phaseFuel maxPhases (nextCta + 1)
        res.globalMem res.atomMem remaining
      .ok { rest with trace := res.trace ++ rest.trace }

/-- Run `gridDimX` CTAs of one kernel on one device. They run one after another over the same
global memory and counters, each with its own `.shared` memory that starts as `sharedInit`. The
joined trace is for `checkPhaseRaceFree`, which takes no order between the CTAs for granted. -/
def runCtas (code : List CtaInstr) (gridDimX blockDimX : UInt32)
    (globalMem sharedInit : Memory) (atomMem : AtomMem)
    (phaseFuel : Nat := 64) (maxPhases : Nat := 64) : Except CtaLaunchError CtaLaunchResult :=
  if gridDimX == 0 then .error .noCta
  else if code.any CtaInstr.isSharedAtomic then .error .sharedAtomic
  else runCtasFrom code blockDimX sharedInit phaseFuel maxPhases 0 globalMem atomMem gridDimX.toNat

/-- Power-of-two test for positive 32-bit block sizes (`1, 2, 4, 8, 16, 32, ...`). -/
def isPowerOfTwo (n : UInt32) : Bool :=
  n > 0 && (n &&& (n - 1)) == 0

/-- Deterministic binary-tree shared-memory sum reduction for power-of-two `blockX`:
each thread loads `global[tid]` into `shared[tid]`, synchronizes, halves `stride` from
`blockX / 2` down to `1` computing `shared[tid] += shared[tid + stride]` with a uniform
`bar.sync 0` after every step, and thread 0 writes `shared[0]` to `global[0]`. -/
def reduceSumCtaCode (blockX : UInt32) : List CtaInstr :=
  [ .mulU32Imm .sAddr .tid 4          -- 0: sAddr = tid * 4
  , .ldGlobalF32 .tmp0 .sAddr         -- 1: tmp0 = global[tid]
  , .stSharedF32 .sAddr .tmp0         -- 2: shared[tid] = tmp0
  , .barSync 0                        -- 3: uniform barrier after shared init
  , .movU32 .stride (blockX / 2)      -- 4: stride = blockX / 2
  , .movU32 .count 1                  -- 5: constant 1
  , .setpLtU32 .p .stride .count      -- 6: p = (stride < 1)
  , .braIf .p 20                      -- 7: skip loop if blockX == 1
  , .setpGeU32 .p .tid .stride        -- 8: loop head: p = (tid >= stride)
  , .braIf .p 16                      -- 9: inactive threads skip to bar.sync 0
  , .addU32 .idx .tid .stride         -- 10: idx = tid + stride
  , .mulU32Imm .gAddr .idx 4          -- 11: gAddr = (tid + stride) * 4
  , .ldSharedF32 .tmp0 .sAddr         -- 12: tmp0 = shared[tid]
  , .ldSharedF32 .tmp1 .gAddr         -- 13: tmp1 = shared[tid + stride]
  , .addF32 .acc .tmp0 .tmp1          -- 14: acc = tmp0 + tmp1
  , .stSharedF32 .sAddr .acc          -- 15: shared[tid] = acc
  , .barSync 0                        -- 16: uniform barrier per reduction step
  , .shrU32Imm .stride .stride 1      -- 17: stride >>= 1
  , .setpGeU32 .p .stride .count      -- 18: p = (stride >= 1)
  , .braIf .p 8                       -- 19: repeat loop while stride >= 1
  , .setpGeU32 .p .tid .count         -- 20: write_out: p = (tid >= 1)
  , .braIf .p 25                      -- 21: non-zero threads return
  , .movU32 .gAddr 0                  -- 22: gAddr = 0
  , .ldSharedF32 .tmp0 .gAddr         -- 23: tmp0 = shared[0]
  , .stGlobalF32 .gAddr .tmp0         -- 24: global[0] = tmp0
  , .ret                              -- 25: exit
  ]

/-- Deliberately racy variant of `reduceSumCtaCode` with the initial `bar.sync 0` removed:
barriers remain uniform, but phase 0 races between `shared[tid]` stores and neighbor loads. -/
def racyReduceSumCtaCode (blockX : UInt32) : List CtaInstr :=
  [ .mulU32Imm .sAddr .tid 4          -- 0
  , .ldGlobalF32 .tmp0 .sAddr         -- 1
  , .stSharedF32 .sAddr .tmp0         -- 2
  , .movU32 .stride (blockX / 2)      -- 3 (missing bar.sync 0!)
  , .movU32 .count 1                  -- 4
  , .setpLtU32 .p .stride .count      -- 5
  , .braIf .p 19                      -- 6
  , .setpGeU32 .p .tid .stride        -- 7
  , .braIf .p 15                      -- 8
  , .addU32 .idx .tid .stride         -- 9
  , .mulU32Imm .gAddr .idx 4          -- 10
  , .ldSharedF32 .tmp0 .sAddr         -- 11
  , .ldSharedF32 .tmp1 .gAddr         -- 12
  , .addF32 .acc .tmp0 .tmp1          -- 13
  , .stSharedF32 .sAddr .acc          -- 14
  , .barSync 0                        -- 15
  , .shrU32Imm .stride .stride 1      -- 16
  , .setpGeU32 .p .stride .count      -- 17
  , .braIf .p 7                       -- 18
  , .setpGeU32 .p .tid .count         -- 19
  , .braIf .p 24                      -- 20
  , .movU32 .gAddr 0                  -- 21
  , .ldSharedF32 .tmp0 .gAddr         -- 22
  , .stGlobalF32 .gAddr .tmp0         -- 23
  , .ret                              -- 24
  ]

/-- Deliberately divergent kernel: even threads hit `bar.sync 0`, odd threads hit `ret`. -/
def divergentBarrierCode : List CtaInstr :=
  [ .shrU32Imm .tmp0 .tid 1           -- 0: tmp0 = tid / 2
  , .mulU32Imm .tmp0 .tmp0 2          -- 1: tmp0 = (tid / 2) * 2
  , .setpLtU32 .p .tmp0 .tid          -- 2: p = ((tid % 2) != 0)
  , .braIf .p 5                       -- 3: odd threads branch to ret
  , .barSync 0                        -- 4: even threads enter bar.sync 0
  , .ret                              -- 5
  ]

/-- Deliberately mismatched barrier ID kernel: thread 0 hits `bar.sync 0`, others hit `bar.sync 1`. -/
def mismatchedBarrierCode : List CtaInstr :=
  [ .movU32 .count 1                  -- 0
  , .setpGeU32 .p .tid .count         -- 1: p = (tid >= 1)
  , .braIf .p 5                       -- 2: tid >= 1 branches to bar.sync 1
  , .barSync 0                        -- 3: tid 0 hits barrier 0
  , .ret                              -- 4
  , .barSync 1                        -- 5: tid >= 1 hits barrier 1
  , .ret                              -- 6
  ]

/-- Every thread atomically increments global atomic counter 0 by 1 with the given scope. -/
def atomicAddCode (scope : AtomScope) : List CtaInstr :=
  [ .movU32 .gAddr 0                  -- 0
  , .movU32 .tmp0 1                   -- 1
  , .atomAddU32 scope .global .old .gAddr .tmp0 -- 2
  , .ret                              -- 3
  ]

/-- Like `atomicAddCode`, but CTA 0 uses `cta` scope and the other CTAs use `gpu` scope. -/
def mixedScopeAddCode : List CtaInstr :=
  [ .movU32 .gAddr 0                  -- 0
  , .movU32 .tmp0 1                   -- 1
  , .setpGeU32 .p .ctaid .tmp0        -- 2
  , .braIf .p 6                       -- 3
  , .atomAddU32 .cta .global .old .gAddr .tmp0 -- 4
  , .ret                              -- 5
  , .atomAddU32 .gpu .global .old .gAddr .tmp0 -- 6
  , .ret                              -- 7
  ]

/-- Every thread atomically increments global atomic counter 0 by 1 with CTA scope. -/
def atomicAddCtaCode : List CtaInstr :=
  [ .movU32 .gAddr 0                  -- 0
  , .movU32 .tmp0 1                   -- 1
  , .atomAddU32 .cta .global .old .gAddr .tmp0 -- 2
  , .ret                              -- 3
  ]

/-- Mixed atomic + non-atomic conflict: thread 0 reads global address 0 non-atomically
while other threads execute `atom.add.u32` on global address 0 in the same phase. -/
def mixedAtomicConflictCode : List CtaInstr :=
  [ .movU32 .gAddr 0                  -- 0
  , .movU32 .count 1                  -- 1
  , .setpGeU32 .p .tid .count         -- 2
  , .braIf .p 6                       -- 3
  , .ldGlobalF32 .tmp1 .gAddr         -- 4: non-atomic read at addr 0
  , .ret                              -- 5
  , .movU32 .tmp0 1                   -- 6
  , .atomAddU32 .cta .global .old .gAddr .tmp0 -- 7: atomic RMW at addr 0
  , .ret                              -- 8
  ]

end PTXModel
