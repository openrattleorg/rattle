-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Grid
public meta import PTXModel.Grid

@[expose] public section

namespace PTXModel

set_option maxRecDepth 10000

/-- Two accesses conflict (form a data race) when distinct threads touch the same
byte address and at least one access is a write. -/
def conflicts (e1 e2 : AccessEvent) : Bool :=
  e1.threadIdx != e2.threadIdx &&
  e1.address == e2.address &&
  (e1.kind == .write || e2.kind == .write)

def findConflictWith (e : AccessEvent) : AccessTrace → Option AccessEvent
  | [] => none
  | other :: rest =>
    if conflicts e other then some other else findConflictWith e rest

/-- Return the first conflicting pair of accesses in `trace`, if any. -/
def findDataRace : AccessTrace → Option (AccessEvent × AccessEvent)
  | [] => none
  | e :: rest =>
    match findConflictWith e rest with
    | some other => some (e, other)
    | none => findDataRace rest

/-- True iff no pair of accesses in `trace` forms a data race. -/
def raceFree (trace : AccessTrace) : Bool :=
  (findDataRace trace).isNone

/-- Verify every write byte address `addr` in `trace` satisfies `startAddr ≤ addr && addr < endAddr`. -/
def allWritesInRange (trace : AccessTrace) (startAddr endAddr : UInt32) : Bool :=
  trace.all fun ev =>
    match ev.kind with
    | .read => true
    | .write => startAddr ≤ ev.address && ev.address < endAddr

/-- Count writes emitted by threads whose index is at or above `limit`. -/
def oobWriteCount (trace : AccessTrace) (limit : UInt32) : Nat :=
  trace.foldl (fun acc ev =>
    if ev.kind == .write && ev.threadIdx ≥ limit then acc + 1 else acc) 0

/-- Verify out-of-bounds threads (`threadIdx ≥ limit`) emit zero writes. -/
def noWriteByThreadsAtOrAbove (trace : AccessTrace) (limit : UInt32) : Bool :=
  trace.all fun ev =>
    !(ev.kind == .write && ev.threadIdx ≥ limit)

/-- Conflict relation is symmetric. -/
theorem conflicts_symm (e1 e2 : AccessEvent) : conflicts e1 e2 = conflicts e2 e1 := by
  cases e1 with
  | mk t1 a1 k1 =>
    cases e2 with
    | mk t2 a2 k2 =>
      apply Bool.eq_iff_iff.mpr
      cases k1 <;> cases k2 <;>
        simp [conflicts] <;>
        exact ⟨fun ⟨h1, h2⟩ => ⟨Ne.symm h1, h2.symm⟩, fun ⟨h1, h2⟩ => ⟨Ne.symm h1, h2.symm⟩⟩

/-- A single access never conflicts with itself. -/
theorem conflicts_irrefl (e : AccessEvent) : conflicts e e = false := by
  simp [conflicts]

-- Launch validation and overflow-free ceiling division (RFC #74).
#guard ({ gridX := 2, blockX := 4 } : LaunchConfig).isValid == true
#guard ({ gridX := 0, blockX := 4 } : LaunchConfig).isValid == false
#guard ({ gridX := 1, blockX := 0 } : LaunchConfig).isValid == false
#guard ({ gridX := 65536, blockX := 65537 } : LaunchConfig).isValid == false
#guard ceilBlocks 0 256 == some 0
#guard ceilBlocks 256 256 == some 1
#guard ceilBlocks 300 256 == some 2
#guard ceilBlocks 5 0 == none
#guard ceilBlocks 0xFFFFFFFF 256 == some 0x01000000
#guard ({ ctaX := 1, tidX := 2, blockDimX := 0xFFFFFFFF } : ThreadId).linearIndex == 1
#guard allThreadIndices 2 4 == [0, 1, 2, 3, 4, 5, 6, 7]

-- Reject invalid launch configs in runGridTraced.
#guard runGridTraced vectorAddCode 0 4 0 [] 32 == none
#guard runGridTraced vectorAddCode 1 0 0 [] 32 == none

-- Multi-block vectorAdd: gridX = 2, blockX = 4, count = 5 (threads 5..7 OOB), 3 sentinel cells.
private def multiBlockA : List Float32 := [1, 2, 3, 4, 5]
private def multiBlockB : List Float32 := [10, 20, 30, 40, 50]
private def multiBlockOut : List Float32 := [0, 0, 0, 0, 0, -999.25, -999.25, -999.25]
private def multiBlockMem : Memory := buildVectorAddMemory multiBlockA multiBlockB multiBlockOut
private def multiBlockExpected : Memory :=
  buildVectorAddMemory multiBlockA multiBlockB [11, 22, 33, 44, 55, -999.25, -999.25, -999.25]

#guard validVectorAddLayout 5 multiBlockA multiBlockB multiBlockOut == true

#guard match runGridTraced vectorAddCode 2 4 5 multiBlockMem 32 with
  | some (finalMem, trace) =>
      finalMem == multiBlockExpected &&
      raceFree trace &&
      noWriteByThreadsAtOrAbove trace 5 &&
      oobWriteCount trace 5 == 0 &&
      allWritesInRange trace 40 60 &&
      trace.length == 15
  | none => false

-- count = 0 with gridX = 1, blockX = 4: zero writes, race-free, sentinels untouched.
private def emptyOut : List Float32 := [-1.5, -2.5]
private def emptyMem : Memory := buildVectorAddMemory [] [] emptyOut

#guard validVectorAddLayout 0 [] [] emptyOut == true

#guard match runGridTraced vectorAddCode 1 4 0 emptyMem 32 with
  | some (finalMem, trace) =>
      finalMem == emptyMem &&
      trace.isEmpty &&
      raceFree trace &&
      noWriteByThreadsAtOrAbove trace 0 &&
      allWritesInRange trace 0 0
  | none => false

-- Synthetic race-detector sanity checks.
#guard raceFree
  [ { threadIdx := 0, address := 16, kind := .write }
  , { threadIdx := 1, address := 16, kind := .write } ] == false

#guard (findDataRace
  [ { threadIdx := 0, address := 16, kind := .write }
  , { threadIdx := 1, address := 16, kind := .write } ]).isSome == true

#guard raceFree
  [ { threadIdx := 0, address := 16, kind := .read }
  , { threadIdx := 1, address := 16, kind := .write } ] == false

-- Same thread read + write to the same address is not a race.
#guard raceFree
  [ { threadIdx := 0, address := 16, kind := .read }
  , { threadIdx := 0, address := 16, kind := .write } ] == true

-- Two distinct threads reading the same address is not a race.
#guard raceFree
  [ { threadIdx := 0, address := 16, kind := .read }
  , { threadIdx := 1, address := 16, kind := .read } ] == true

-- Deliberately racy kernel: every thread writes to outPtr (address count * 8).
def racyStoreCode : List Instr :=
  [ .stGlobalF32 .outPtr .aValue
  , .ret ]

#guard match runGridTraced racyStoreCode 1 2 2 [1, 2, 3, 4, 0, 0] 16 with
  | some (_, trace) =>
      !raceFree trace &&
      findDataRace trace == some
        ( { threadIdx := 0, address := 16, kind := .write }
        , { threadIdx := 1, address := 16, kind := .write } )
  | none => false

-- Binary32 precision edge case inside runGridTraced: 2^24 + 1.0 == 2^24.
#guard match runGridTraced vectorAddCode 1 2 1 [16777216.0, 1.0, 0.0] 32 with
  | some (finalMem, trace) =>
      finalMem == [16777216.0, 1.0, 16777216.0] &&
      raceFree trace &&
      noWriteByThreadsAtOrAbove trace 1
  | none => false

-- Sign bit preservation: -0.0 + (-0.0) == -0.0 (0x80000000).
private def negZero : Float32 := Float32.ofBits 0x80000000
#guard match runGridTraced vectorAddCode 1 1 1 [negZero, negZero, 0.0] 32 with
  | some ([_, _, out], trace) =>
      out.toBits == 0x80000000 &&
      raceFree trace
  | _ => false

end PTXModel
