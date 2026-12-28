-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Barrier
public meta import PTXModel.Barrier

@[expose] public section

namespace PTXModel

set_option maxRecDepth 10000

private def ctaNegZero : Float32 := Float32.ofBits 0x80000000
private def ctaTwoPow24 : Float32 := Float32.ofBits 0x4b800000 -- 16777216.0

-- 1. Correct 4-thread CTA tree reduction in `.shared` memory.
#guard match runCtaPhased (reduceSumCtaCode 4) 4 [1.0, 2.0, 3.0, 4.0] [0.0, 0.0, 0.0, 0.0] [] with
  | .ok res =>
      res.globalMem.head? == some 10.0 &&
      res.phases == 4 &&
      checkPhaseRaceFree res.trace == true &&
      res.trace.any (fun e => e.space == .shared)
  | .error _ => false

-- 1b. Generic 8-thread CTA tree reduction in `.shared` memory.
#guard match runCtaPhased (reduceSumCtaCode 8) 8
    [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0] (List.replicate 8 0.0) [] with
  | .ok res =>
      res.globalMem.head? == some 36.0 &&
      res.phases == 5 &&
      checkPhaseRaceFree res.trace == true
  | .error _ => false

-- 1c. Edge case: 1-thread reduction skips the stride loop cleanly.
#guard match runCtaPhased (reduceSumCtaCode 1) 1 [42.5] [0.0] [] with
  | .ok res =>
      res.globalMem.head? == some 42.5 &&
      res.phases == 2 &&
      checkPhaseRaceFree res.trace == true
  | .error _ => false

-- 2. Deliberately divergent kernel: even threads hit `bar.sync 0`, odd threads `ret`.
#guard match runCtaPhased divergentBarrierCode 4 [] [] [] with
  | .error (.divergentBarrier 0) => true
  | _ => false

-- 3. Mismatched barrier ID kernel: thread 0 hits `bar.sync 0`, others hit `bar.sync 1`.
#guard match runCtaPhased mismatchedBarrierCode 2 [] [] [] with
  | .error (.divergentBarrier 0) => true
  | _ => false

-- 4. Deliberately racy shared-memory kernel (initial `bar.sync 0` removed):
-- barriers remain uniform, but phase-scoped race detection catches the phase-0 conflict.
#guard match runCtaPhased (racyReduceSumCtaCode 4) 4 [1.0, 2.0, 3.0, 4.0] [0.0, 0.0, 0.0, 0.0] [] with
  | .ok res =>
      checkPhaseRaceFree res.trace == false &&
      (findPhaseDataRace res.trace).isSome
  | .error _ => false

-- 5. Atomic add kernel: 4 threads atomically add 1 to global counter 0 -> 4, race-free.
#guard match runCtaPhased atomicAddCtaCode 4 [] [] [0] with
  | .ok res =>
      res.atomMem == [4] &&
      res.phases == 1 &&
      checkPhaseRaceFree res.trace == true
  | .error _ => false

-- 6. Mixed atomic + non-atomic conflict on the same space, address, and phase.
#guard match runCtaPhased mixedAtomicConflictCode 2 [0.0] [] [0] with
  | .ok res =>
      res.atomMem == [1] &&
      checkPhaseRaceFree res.trace == false &&
      match findPhaseDataRace res.trace with
      | some (e1, e2) =>
          e1.phase == 0 && e2.phase == 0 &&
          e1.space == .global && e2.space == .global &&
          e1.address == 0 && e2.address == 0 &&
          e1.kind == .read && e2.kind == .atomicReadWrite .cta
      | none => false
  | .error _ => false

-- 7. Binary32 reduction order and sign-bit edge cases.
-- 7a. All -0.0 preserves negative zero (0x80000000).
#guard match runCtaPhased (reduceSumCtaCode 4) 4
    [ctaNegZero, ctaNegZero, ctaNegZero, ctaNegZero] (List.replicate 4 0.0) [] with
  | .ok res =>
      res.globalMem.head?.map Float32.toBits == some 0x80000000 &&
      checkPhaseRaceFree res.trace == true
  | .error _ => false

-- 7b. Tree order matters!
-- Input [2^24, 1.0, 0.0, 1.0]:
--   stride=2: s[0] = 2^24 + 0.0 = 2^24, s[1] = 1.0 + 1.0 = 2.0
--   stride=1: s[0] = 2^24 + 2.0 = 16777218.0 (0x4b800001)!
-- Whereas sequential left-to-right ((2^24 + 1) + 0) + 1 = 2^24 (0x4b800000)!
#guard match runCtaPhased (reduceSumCtaCode 4) 4
    [ctaTwoPow24, 1.0, 0.0, 1.0] (List.replicate 4 0.0) [] with
  | .ok res =>
      res.globalMem.head?.map Float32.toBits == some 0x4b800001 &&
      checkPhaseRaceFree res.trace == true
  | .error _ => false

-- Additional sanity checks: power-of-two helper, zero-thread rejection, cross-space isolation,
-- and PTX-matching shift >= 32 semantics.
#guard isPowerOfTwo 0 == false
#guard isPowerOfTwo 1 == true
#guard isPowerOfTwo 4 == true
#guard isPowerOfTwo 6 == false
#guard isPowerOfTwo 32 == true
#guard match runCtaPhased atomicAddCtaCode 0 [] [] [0] with
  | .error (.trap 0) => true
  | _ => false
#guard checkPhaseRaceFree
  [ { threadIdx := 0, space := .global, address := 0, kind := .write, phase := 0 }
  , { threadIdx := 1, space := .shared, address := 0, kind := .write, phase := 0 } ] == true
#guard checkPhaseRaceFree
  [ { threadIdx := 0, space := .shared, address := 0, kind := .write, phase := 0 }
  , { threadIdx := 1, space := .shared, address := 0, kind := .read, phase := 1 } ] == true
#guard match stepCta [ .shrU32Imm .tmp0 .tid 32 ] 0
    { threadIdx := 7, regs := [(.tid, .u32 0xFFFFFFFF)], pc := 0, halted := false, waitingBarrier := none }
    [] [] [] with
  | some (ts', _, _, _, none) => getCtaU32 ts'.regs .tmp0 == some 0
  | _ => false

-- 9. Scopes of atomics. Four CTAs of two threads count on one global cell. The count is 8 in the
-- order that the model runs, and whether it is a race depends on the scopes alone.
private def countedRaceFree (code : List CtaInstr) (ctas : UInt32) : Option (AtomMem × Bool) :=
  match runCtas code ctas 2 [] [] [0] with
  | .ok res => some (res.atomMem, checkPhaseRaceFree res.trace)
  | .error _ => none

#guard countedRaceFree (atomicAddCode .gpu) 4 == some ([8], true)
#guard countedRaceFree (atomicAddCode .sys) 4 == some ([8], true)
#guard countedRaceFree (atomicAddCode .cta) 4 == some ([8], false)
-- `cta` scope is enough while there is one CTA.
#guard countedRaceFree (atomicAddCode .cta) 1 == some ([2], true)
-- One side that fits is not enough: CTA 0 adds with `cta` scope, CTA 1 with `gpu` scope.
#guard match runCtas mixedScopeAddCode 2 2 [] [] [0] with
  | .ok res =>
      res.atomMem == [4] &&
      match findPhaseDataRace res.trace with
      | some (e1, e2) =>
          e1.kind == .atomicReadWrite .cta && e1.cta == 0 &&
          e2.kind == .atomicReadWrite .gpu && e2.cta == 1
      | none => false
  | .error _ => false

-- A barrier separates the threads of its own CTA, not two CTAs: thread 0 of each CTA stores to
-- global cell 0 in phase 0, and thread 1 loads it in phase 1.
private def storeBarrierLoadCode : List CtaInstr :=
  [ .ldSharedF32 .acc .sAddr          -- 0
  , .movU32 .count 1                  -- 1
  , .setpGeU32 .p .tid .count         -- 2
  , .braIf .p 7                       -- 3
  , .stGlobalF32 .gAddr .acc          -- 4
  , .barSync 0                        -- 5
  , .ret                              -- 6
  , .barSync 0                        -- 7
  , .ldGlobalF32 .tmp1 .gAddr         -- 8
  , .ret ]                            -- 9
#guard match runCtas storeBarrierLoadCode 1 2 [0.0] [1.0] [] with
  | .ok res => checkPhaseRaceFree res.trace && res.trace.any (·.phase == 1)
  | .error _ => false
#guard match runCtas storeBarrierLoadCode 2 2 [0.0] [1.0] [] with
  | .ok res => !checkPhaseRaceFree res.trace
  | .error _ => false

-- Every CTA has its own `.shared` memory: the reductions of two CTAs only meet at the global cell
-- where each stores its sum.
#guard match runCtas (reduceSumCtaCode 4) 2 4 [1.0, 2.0, 3.0, 4.0] [0.0, 0.0, 0.0, 0.0] [] with
  | .ok res =>
      checkPhaseRaceFree (res.trace.filter (·.space == .shared)) &&
      res.trace.any (·.space == .shared) &&
      !checkPhaseRaceFree res.trace
  | .error _ => false

-- The two CTAs above also write in the same phase. Here their only conflict is across phases, on a
-- written trace: CTA 0 writes in phase 0, CTA 1 reads in phase 1.
#guard checkPhaseRaceFree
  [ { threadIdx := 0, space := .global, address := 0, kind := .write, phase := 0 }
  , { threadIdx := 0, space := .global, address := 0, kind := .read, phase := 1, cta := 1 } ] == false

-- A CTA that reads its `.shared` cell before it writes it gets `sharedInit`, not what the CTA
-- before it left there: CTA 0 leaves 5 behind, and CTA 1 still reads 0.
private def sharedLeftBehindCode : List CtaInstr :=
  [ .movU32 .sAddr 0
  , .movU32 .gAddr 0
  , .ldGlobalF32 .tmp1 .gAddr
  , .ldSharedF32 .acc .sAddr
  , .stSharedF32 .sAddr .tmp1
  , .stGlobalF32 .gAddr .acc
  , .ret ]
#guard match runCtas sharedLeftBehindCode 2 1 [5.0] [0.0] [] with
  | .ok res => res.globalMem == [0.0]
  | .error _ => false

-- Two devices, on written traces since a launch runs on one device: `gpu` scope ends at the
-- device, also for CTAs of the same number, and only `sys` reaches the other one.
private def atomicOn (device : Nat) (scope : AtomScope) : CtaAccessEvent :=
  { threadIdx := 0, space := .global, address := 0, kind := .atomicReadWrite scope, phase := 0, device }
#guard ctaConflicts (atomicOn 0 .sys) (atomicOn 1 .sys) == false
#guard ctaConflicts (atomicOn 0 .gpu) (atomicOn 1 .gpu) == true
#guard ctaConflicts (atomicOn 0 .cta) (atomicOn 1 .cta) == true
#guard ctaConflicts (atomicOn 0 .sys) (atomicOn 1 .gpu) == true

-- An atomic against a plain access stays a race whatever the scope says.
#guard ctaConflicts (atomicOn 0 .sys) { atomicOn 1 .sys with kind := .write } == true
#guard ctaConflicts (atomicOn 0 .sys) { atomicOn 1 .sys with kind := .read } == true

-- Launches that the model refuses.
#guard match runCtas (atomicAddCode .gpu) 0 2 [] [] [0] with
  | .error .noCta => true
  | _ => false
#guard match runCtas (atomicAddCode .gpu) 2 0 [] [] [0] with
  | .error (.inCta 0 (.trap 0)) => true
  | _ => false
#guard match runCtas [.atomAddU32 .cta .shared .old .gAddr .tid, .ret] 2 2 [] [] [0] with
  | .error .sharedAtomic => true
  | _ => false
#guard match runCtas divergentBarrierCode 2 4 [] [] [] with
  | .error (.inCta 0 (.divergentBarrier 0)) => true
  | _ => false

-- Count the lanes that take the true branch. The last lanes exit before
-- voting, and the vote overwrites its own input predicate.
private def voteCount (mode : VoteMode) (threads live yes : UInt32) : Option UInt32 :=
  let code : List CtaInstr :=
    [ .movU32 .count live, .setpLtU32 .p .tid .count, .braIf .p 4, .ret
    , .movU32 .count yes, .setpLtU32 .p .tid .count, .vote mode .p .p
    , .braIf .p 9, .ret, .movU32 .tmp0 1, .atomAddU32 .cta .global .old .gAddr .tmp0, .ret ]
  match runCtaPhased code threads [] [] [0] with
  | .ok res => if res.phases == 1 then res.atomMem.head? else none
  | .error _ => none

#guard voteCount .all 4 3 3 == some 3
#guard voteCount .all 4 3 2 == some 0
#guard voteCount .any 4 3 1 == some 3
#guard voteCount .any 4 3 0 == some 0
-- The last partial warp must not see the first warp's votes.
#guard voteCount .all 34 34 32 == some 32
#guard voteCount .any 34 34 32 == some 32

-- Only lane 0 had a true predicate, and it exited. The remaining lanes
-- should see false and retain their original indices for the next shuffle.
#guard match runCtaPhased
    [ .movU32 .count 1, .setpLtU32 .p .tid .count, .braIf .p 7
    , .vote .any .p .p, .braIf .p 7, .shfl .idx .tmp0 .tid 1 31
    , .atomAddU32 .cta .global .old .gAddr .tmp0, .ret ] 3 [] [] [0] with
  | .ok res => res.atomMem == [2] && res.phases == 1
  | _ => false

-- A true first vote cannot hide an invalid predicate in a later lane.
#guard match runCtaPhased
    [ .movU32 .count 1, .setpLtU32 .p .tid .count, .braIf .p 4
    , .movU32 .p 0, .vote .any .p .p, .ret ] 2 [] [] [] with
  | .error (.trap 1) => true
  | _ => false

-- The first warp waits at a CTA barrier while the second votes.
#guard match runCtaPhased
    [ .movU32 .count 32, .setpLtU32 .p .tid .count, .braIf .p 4
    , .vote .any .p .p, .barSync 0, .ret ] 33 [] [] [] with
  | .ok res => res.phases == 2
  | _ => false

-- Shuffle in place. Read the other lane's original word, then record it.
#guard match runCtaPhased
    [ .mulU32Imm .gAddr .tid 4, .shfl .bfly .tid .tid 1 31
    , .atomAddU32 .cta .global .old .gAddr .tid, .barSync 0, .ret ]
    4 [] [] [0, 0, 0, 0] with
  | .ok res => res.atomMem == [1, 0, 3, 2] && res.phases == 2
  | _ => false

-- Two 16-lane segments. Crossing a segment boundary selects the caller.
#guard shflSource .up 16 1 0x1000 == 16
#guard shflSource .up 17 1 0x1000 == 16
#guard shflSource .up 0 1 0 == 0
#guard shflSource .down 14 1 0x100f == 15
#guard shflSource .down 15 1 0x100f == 15
#guard shflSource .idx 17 3 0x100f == 19

-- Reading an exited lane is undefined in PTX, so the model rejects it.
#guard match runCtaPhased
    [ .movU32 .count 1, .setpGeU32 .p .tid .count, .braIf .p 4
    , .shfl .idx .tmp0 .tid 1 31, .ret ] 2 [] [] [] with
  | .error (.trap 0) => true
  | _ => false

-- Live lanes cannot rendezvous at different full-mask instructions.
#guard match runCtaPhased
    [ .movU32 .count 1, .setpGeU32 .p .tid .count, .braIf .p 4
    , .vote .all .p .p, .vote .any .p .p, .ret ] 2 [] [] [] with
  | .error (.trap 1) => true
  | _ => false

end PTXModel
