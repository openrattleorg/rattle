-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.VectorAdd

@[expose] public section

namespace PTXModel

/-- Three-dimensional extent matching CUDA/PTX `gridDim` and `blockDim`. -/
structure Dim3 where
  x : UInt32
  y : UInt32
  z : UInt32
deriving DecidableEq, Repr

/-- Convenience constructor for a 1D extent `(x, 1, 1)`. -/
def Dim3.ofX (x : UInt32) : Dim3 :=
  { x, y := 1, z := 1 }

/-- Total number of items in a 3D extent as an unbounded `Nat` (never wraps). -/
def Dim3.total (d : Dim3) : Nat :=
  d.x.toNat * d.y.toNat * d.z.toNat

/-- One-dimensional grid/block launch configuration (`gridDim.x`, `blockDim.x`). -/
structure LaunchConfig where
  gridX : UInt32
  blockX : UInt32
deriving DecidableEq, Repr

/-- Total launched threads as an unbounded `Nat` (never wraps). -/
def LaunchConfig.totalThreads (cfg : LaunchConfig) : Nat :=
  cfg.gridX.toNat * cfg.blockX.toNat

/-- Overflow-free launch validation matching RFC #74:
both dimensions must be non-zero, and the total thread count must fit in `UInt32`
so linear indices do not wrap silently across the launch. -/
def LaunchConfig.isValid (cfg : LaunchConfig) : Bool :=
  cfg.gridX > 0 && cfg.blockX > 0 && cfg.totalThreads ≤ UInt32.size

/-- Overflow-free ceiling division matching RFC #74:
returns the minimum `gridX` covering `count` elements with block size `blockX`,
or `none` when `blockX == 0`.
Note that `ceilBlocks 0 blockX = some 0`, which must be bumped to a non-zero
`gridX` before calling `runGridTraced` (CUDA rejects `gridX = 0`). -/
def ceilBlocks (count blockX : UInt32) : Option UInt32 :=
  if blockX == 0 then none
  else
    let full := count / blockX
    let rem := count % blockX
    some (if rem == 0 then full else full + 1)

/-- Thread coordinates inside a 1D grid launch. -/
structure ThreadId where
  ctaX : UInt32
  tidX : UInt32
  blockDimX : UInt32
deriving DecidableEq, Repr

/-- Wrapping 32-bit linear thread index matching PTX `mad.lo.u32 %r, %ctaid.x, %ntid.x, %tid.x`. -/
def ThreadId.linearIndex (t : ThreadId) : UInt32 :=
  t.ctaX * t.blockDimX + t.tidX

/-- Kind of global memory access recorded in a trace. -/
inductive AccessKind
  | read
  | write
deriving DecidableEq, Repr

/-- One global f32 memory access event issued by a thread. -/
structure AccessEvent where
  threadIdx : UInt32
  address : UInt32
  kind : AccessKind
deriving DecidableEq, Repr

/-- Ordered log of global memory accesses produced by sequential grid execution. -/
abbrev AccessTrace := List AccessEvent

/-- Build contiguous `vectorAdd` memory (`a ++ b ++ out`).
`initialRegs` sets `aPtr = 0`, `bPtr = count * 4`, `outPtr = count * 8`, so `a.length == count`,
`b.length == count`, and `out.length >= count` (extra cells in `out` act as sentinels). -/
def buildVectorAddMemory (a b out : List Float32) : Memory :=
  a ++ b ++ out

/-- Check that `a`, `b`, and `out` satisfy `initialRegs`'s contiguous layout without
32-bit byte-address overflow. -/
def validVectorAddLayout (count : UInt32) (a b out : List Float32) : Bool :=
  a.length == count.toNat &&
  b.length == count.toNat &&
  out.length >= count.toNat &&
  (a.length + b.length + out.length) * 4 ≤ UInt32.size

def enumerateCta (cta blockX remainingTid tid : Nat) (acc : List UInt32) : List UInt32 :=
  match remainingTid with
  | 0 => acc
  | r + 1 =>
    let t : ThreadId :=
      { ctaX := UInt32.ofNat cta
        tidX := UInt32.ofNat tid
        blockDimX := UInt32.ofNat blockX }
    enumerateCta cta blockX r (tid + 1) (t.linearIndex :: acc)

def enumerateGrid (blockX remainingCta cta : Nat) (acc : List UInt32) : List UInt32 :=
  match remainingCta with
  | 0 => acc.reverse
  | r + 1 =>
    let acc' := enumerateCta cta blockX blockX 0 acc
    enumerateGrid blockX r (cta + 1) acc'

/-- Enumerate all linear thread indices for `(gridX, blockX)` in `(ctaX, tidX)` order.
Tail-recursive with a single reversal at the end. -/
def allThreadIndices (gridX blockX : UInt32) : List UInt32 :=
  enumerateGrid blockX.toNat gridX.toNat 0 []

/-- Execute one instruction for `threadIdx`, recording a global load/store byte address.
State transitions delegate directly to `step` so traced execution stays faithful to `Interp`. -/
def stepTrace (code : List Instr) (threadIdx : UInt32) (s : State) :
    Option (State × Option AccessEvent) := do
  let instr ← instructionAt s.pc code
  let next ← step code s
  let ev : Option AccessEvent ←
    match instr with
    | .ldGlobalF32 _ addr =>
        let address ← getU32 s.regs addr
        pure (some { threadIdx, address, kind := .read })
    | .stGlobalF32 addr _ =>
        let address ← getU32 s.regs addr
        pure (some { threadIdx, address, kind := .write })
    | _ => pure none
  pure (next, ev)

def runTraceRev (code : List Instr) (threadIdx : UInt32) (s : State)
    (revTrace : AccessTrace) : Nat → Option (State × AccessTrace)
  | 0 => none
  | fuel + 1 =>
    if s.halted then some (s, revTrace)
    else do
      let (next, evOpt) ← stepTrace code threadIdx s
      let revTrace' :=
        match evOpt with
        | some ev => ev :: revTrace
        | none => revTrace
      runTraceRev code threadIdx next revTrace' fuel

/-- Execute one thread with a fuel bound (recursion budget, not a hardware guarantee),
returning its final state and global memory access trace in execution order. -/
def runTrace (code : List Instr) (threadIdx : UInt32) (s : State) (fuel : Nat) :
    Option (State × AccessTrace) := do
  let (finalState, revTrace) ← runTraceRev code threadIdx s [] fuel
  pure (finalState, revTrace.reverse)

/-- Execute one thread from `initialRegs count threadIdx` and `mem`, returning final memory
and its access trace in execution order. -/
def runThreadTraced (code : List Instr) (count threadIdx : UInt32) (mem : Memory) (fuel : Nat) :
    Option (Memory × AccessTrace) := do
  let state : State :=
    { regs := initialRegs count threadIdx
      mem := mem
      pc := 0
      halted := false }
  let (finalState, trace) ← runTrace code threadIdx state fuel
  pure (finalState.mem, trace)

def runThreadsTracedRev (code : List Instr) (indices : List UInt32) (count : UInt32)
    (mem : Memory) (revTrace : AccessTrace) (fuel : Nat) :
    Option (Memory × AccessTrace) :=
  match indices with
  | [] => some (mem, revTrace.reverse)
  | idx :: rest => do
    let state : State :=
      { regs := initialRegs count idx
        mem := mem
        pc := 0
        halted := false }
    let (finalState, revTrace') ← runTraceRev code idx state revTrace fuel
    runThreadsTracedRev code rest count finalState.mem revTrace' fuel

/-- Execute a kernel across all `(ctaX, tidX)` in `0..gridX-1 × 0..blockX-1` sequentially,
threading shared memory through each thread and returning the accumulated access trace.
Rejects invalid/overflowing launch configurations with `none`. `fuel` is a per-thread
recursion budget for interpretability, not a threat-model assumption or hardware guarantee. -/
def runGridTraced (code : List Instr) (gridX blockX count : UInt32)
    (mem : Memory) (fuel : Nat) : Option (Memory × AccessTrace) :=
  let cfg : LaunchConfig := { gridX, blockX }
  if !cfg.isValid then none
  else
    runThreadsTracedRev code (allThreadIndices gridX blockX) count mem [] fuel

/-- Traced stepping produces the exact same successor state as `step` whenever it succeeds. -/
theorem stepTrace_fst_eq_step (code : List Instr) (threadIdx : UInt32) (s : State)
    (next : State) (ev : Option AccessEvent) :
    stepTrace code threadIdx s = some (next, ev) → step code s = some next := by
  intro h
  simp only [stepTrace, bind, Option.bind, pure] at h
  cases hi : instructionAt s.pc code with
  | none => simp [hi] at h
  | some instr =>
    cases hs : step code s with
    | none => simp [hi, hs] at h
    | some next' =>
      cases instr with
      | ldGlobalF32 _ addr =>
        cases hg : getU32 s.regs addr <;> simp [hi, hs, hg] at h
        exact h.1 ▸ rfl
      | stGlobalF32 addr _ =>
        cases hg : getU32 s.regs addr <;> simp [hi, hs, hg] at h
        exact h.1 ▸ rfl
      | _ =>
        simp [hi, hs] at h
        exact h.1 ▸ rfl

end PTXModel
