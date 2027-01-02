-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

import PTXModel.EmittedBlockSums
meta import PTXModel.EmittedBlockSums

import PTXModel.EmittedGroup
meta import PTXModel.EmittedGroup

namespace PTXModel.EmittedGroup

private def saved := include_str "../emitted/group.ptx"

/-- Numbers that are unlike each other and use all 32 bits. -/
private def numbers (count : Nat) : Array UInt32 :=
  (Array.range count).map fun i => UInt32.ofNat ((i + 1) * 2654435761 + i * i * 40503)

/-- The turns to try: each instruction by itself, a few, and one thread after the other, from both ends. -/
private def turns : List (Nat × Bool) :=
  [(1, false), (1, true), (3, false), (7, true), (1000, false), (1000, true)]

private def failsWith (result : Except String Result) (start : String) : Bool :=
  match result with
  | .error e => e.startsWith start
  | .ok _ => false

/-! ## `block_sums`: a block adds up its numbers in shared memory, with a barrier before each step -/

private def sums (blocks threads : Nat) (turn : Nat × Bool := (1, false)) : Config :=
  { blocks, threads, shared := 4 * threads, turn := turn.1, backwards := turn.2
    args := #[.u64 4096, .u64 65536]
    buffers := #[⟨4096, numbers (blocks * threads)⟩, ⟨65536, Array.replicate blocks 7⟩] }

private def sumsRight (blocks threads : Nat) (turn : Nat × Bool) : Bool :=
  let given := numbers (blocks * threads)
  let expected := (Array.range blocks).map fun b => (given.extract (b * threads) ((b + 1) * threads)).foldl (· + ·) 0
  match run saved "block_sums" (sums blocks threads turn) with
  | .ok r => r.buffers == #[given, expected]
  | .error _ => false

#guard turns.all fun turn => [1, 2, 4, 16].all fun threads => sumsRight 3 threads turn
#guard sumsRight 2 64 (5, true)

-- Eight threads halve three times: the numbers are written in phase 0 and the sum is read in phase 3.
#guard match run saved "block_sums" (sums 1 8) with
  | .ok r => r.trace.map (·.phase) |>.foldl max 0 |> (· == 3)
  | .error _ => false

private def withoutBarrier := saved.replace "    bar.sync 0;\n" ""

-- Without the barrier a launch is refused, also where the threads ran one after the other and the sum came out right.
#guard turns.all fun turn => [2, 4, 16].all fun threads =>
  failsWith (run withoutBarrier "block_sums" (sums 1 threads turn)) "race at shared offset" ||
  failsWith (run withoutBarrier "block_sums" (sums 1 threads turn)) "shared memory at the offset"
#guard failsWith (run withoutBarrier "block_sums" (sums 1 2 (1000, true))) "race at shared offset"

-- Only the threads that add wait: the others end.
#guard failsWith (run (saved.replace
    "    bar.sync 0;\n    setp.lt.u32 %p1, %r0, %r8;\n    @!%p1 bra L5;\n"
    "    setp.lt.u32 %p1, %r0, %r8;\n    @!%p1 bra L5;\n    bar.sync 0;\n") "block_sums" (sums 1 4))
  "a thread ended while others wait"

#guard failsWith (run saved "block_sums" { sums 1 4 with shared := 12 }) "no shared memory at the offset 12"
#guard failsWith (run (saved.replace "    cvta.shared.u64 %rd2, %rd2;\n" "") "block_sums" (sums 1 4))
  "an offset in shared memory is no address"
#guard failsWith (run (saved.replace "    st.u32 [%rd8], %r6;\n" "") "block_sums" (sums 1 4))
  "shared memory at the offset 0 is read before it is written"
#guard failsWith (run saved "block_sums" { sums 1 4 with steps := 100 }) "step budget exhausted"

/-! ## `atomics_u32` and its like: every thread changes the same six cells -/

/-- Numbers of 64 bits whose halves are unlike each other. -/
private def numbers64 (count : Nat) : Array UInt64 :=
  (Array.range count).map fun i => UInt64.ofNat ((i + 1) * 11400714819323198485 + i * i * 40503)

private def halves (given : Array UInt64) : Array UInt32 :=
  given.flatMap fun (x : UInt64) => #[x.toUInt32, (x >>> 32).toUInt32]

/-- A launch of `atomics_…`: the cells start at the first number. `width` counts cells of 32 bits. -/
private def changes (count : Nat) (turn : Nat × Bool) (width : Nat := 1) : Config :=
  let given := if width == 2 then halves (numbers64 count) else numbers count
  { blocks := 3, threads := 4, turn := turn.1, backwards := turn.2
    args := #[.u64 4096, .u64 65536, .u32 (UInt32.ofNat count)]
    buffers := #[⟨4096, given⟩, ⟨65536, (Array.replicate 6 (given.extract 0 width)).flatten⟩] }

private def changesRight (entry : String) (least most : AtomOp) (count : Nat) (turn : Nat × Bool) : Bool :=
  let given := numbers count
  let all (op : AtomOp) := given.foldl op.apply given[0]!
  match run saved entry (changes count turn) with
  | .ok r => r.buffers == #[given, #[all .add, all least, all most, all .and, all .or, all .xor]]
  | .error _ => false

private def changesRight64 (entry : String) (least most : AtomOp) (count : Nat) (turn : Nat × Bool) : Bool :=
  let given := numbers64 count
  let all (op : AtomOp) := given.foldl op.apply64 given[0]!
  match run saved entry (changes count turn 2) with
  | .ok r => r.buffers == #[halves given, halves #[all .add, all least, all most, all .and, all .or, all .xor]]
  | .error _ => false

#guard turns.all fun turn => [1, 5, 12].all fun count =>
  changesRight "atomics_u32" .minU .maxU count turn && changesRight "atomics_i32" .minS .maxS count turn &&
  changesRight64 "atomics_u64" .minU .maxU count turn && changesRight64 "atomics_i64" .minS .maxS count turn
-- The two readings of the numbers differ, or the lines above would not tell `min.s64` from `min.u64`.
#guard !changesRight "atomics_i32" .minU .maxS 12 (1, false) && !changesRight "atomics_i32" .minS .maxU 12 (1, false)
#guard !changesRight64 "atomics_i64" .minU .maxS 12 (1, false) && !changesRight64 "atomics_i64" .minS .maxU 12 (1, false)

-- A load and a store are no atomic operation.
#guard turns.all fun turn => failsWith (run (saved.replace "    atom.add.u32 %r7, [%rd1], %r6;\n"
    "    ld.u32 %r7, [%rd1];\n    add.u32 %r7, %r7, %r6;\n    st.u32 [%rd1], %r7;\n") "atomics_u32" (changes 12 turn))
  "race at address 65536"

-- One operation of 32 bits and one of 64 bits on the same bytes are a race, also when both are atomic.
#guard turns.all fun turn => failsWith (run (saved.replace "    atom.add.u64 %rd6, [%rd1], %rd3;\n    add.u64 %rd8, %rd1, 8;\n    mov.u64 %rd7, %rd8;\n    atom.min.u64"
    "    atom.add.u64 %rd6, [%rd1], %rd3;\n    atom.add.u32 %r5, [%rd1], %r5;\n    add.u64 %rd8, %rd1, 8;\n    mov.u64 %rd7, %rd8;\n    atom.min.u64")
  "atomics_u64" (changes 12 turn 2)) "race at address 65536"

private def atomicAt (threadIdx address : UInt32) (width : Nat) : CtaAccessEvent :=
  { threadIdx, space := .global, address, kind := .atomicReadWrite .gpu, phase := 0, width }
-- The narrow one is in the upper half: the two have different addresses.
#guard (race #[atomicAt 0 0 8, atomicAt 1 4 4]).isSome
#guard (race #[atomicAt 0 0 8, atomicAt 1 0 8, atomicAt 1 8 4, atomicAt 0 12 4]).isNone

#guard failsWith (run saved "atomics_u64" { changes 12 (1, false) 2 with
  buffers := #[⟨4100, halves (numbers64 12)⟩, ⟨65536, Array.replicate 12 0⟩], args := #[.u64 4100, .u64 65536, .u32 12] })
  "the address 4100 is not aligned to 8 bytes"
#guard failsWith (run saved "atomics_u64" { changes 1 (1, false) 2 with
  buffers := #[⟨4096, #[1]⟩, ⟨65536, Array.replicate 12 0⟩] }) "no buffer holds 8 bytes at 4096"

/-! ## `exchanges_u32` and its like: every thread adds one with compare-and-exchange, and passes a number on with exchange -/

private def exchanges (count : Nat) (turn : Nat × Bool) (width : Nat := 1) : Config :=
  { blocks := 3, threads := 4, turn := turn.1, backwards := turn.2
    args := #[.u64 4096, .u64 8192, .u64 65536, .u32 (UInt32.ofNat count)]
    buffers := #[⟨4096, Array.replicate width 0⟩, ⟨8192, Array.replicate width 0⟩,
      ⟨65536, Array.replicate (width * count) 99⟩] }

/-- The numbers of a buffer, `width` cells each. -/
private def joined (width : Nat) (cells : Array UInt32) : List Nat :=
  (List.range (cells.size / width)).map fun i =>
    (List.range width).foldl (fun n k => n + cells[width * i + k]!.toNat * 2 ^ (32 * k)) 0

/-- The counter is right, and each number that a thread left was found once or is still there. -/
private def exchangesRight (entry : String) (width count : Nat) (turn : Nat × Bool) : Bool :=
  match run saved entry (exchanges count turn width) with
  | .ok r => match r.buffers.map (joined width) with
    | #[total, last, found] => total == [count] && (last ++ found).mergeSort == List.range (count + 1)
    | _ => false
  | .error _ => false

#guard turns.all fun turn => [0, 1, 5, 12].all fun count =>
  exchangesRight "exchanges_u32" 1 count turn && exchangesRight "exchanges_i32" 1 count turn &&
  exchangesRight "exchanges_u64" 2 count turn && exchangesRight "exchanges_i64" 2 count turn

/-- What twelve threads leave of a counter of 64 bits that starts with these halves. -/
private def countsFrom (low high : UInt32) : Option (Array UInt32) :=
  match run saved "exchanges_u64" { exchanges 12 (1, false) 2 with
    buffers := #[⟨4096, #[low, high]⟩, ⟨8192, #[0, 0]⟩, ⟨65536, Array.replicate 24 99⟩] } with
  | .ok r => r.buffers[0]?
  | .error _ => none

-- The counter passes from its lower half into the upper one.
#guard countsFrom 0xFFFFFFFA 6 == some #[6, 7]
-- The lower half alone is the 0 that each thread tries first.
#guard countsFrom 0 6 == some #[12, 6]

private def tries (turn : Nat × Bool) : Nat :=
  match run saved "exchanges_u32" (exchanges 12 turn) with
  | .ok r => (r.trace.filter (·.address == 4096)).size
  | .error _ => 0

-- One thread after the other: the first needs one try and each later one two. Turns of one instruction make them fail.
#guard tries (1000, false) == 23
#guard tries (1, false) > 23

#guard failsWith (run (saved.replace "    atom.exch.b32 %r11, [%rd1], %r10;\n"
    "    ld.u32 %r11, [%rd1];\n    st.u32 [%rd1], %r10;\n") "exchanges_u32" (exchanges 12 (1, false)))
  "race at address 8192"

-- 50,000 equal loads and one store of another thread: found at once, and no race when the phases differ.
private def loads (storePhase : Nat) : Array CtaAccessEvent :=
  (Array.replicate 50000 { threadIdx := 0, space := .global, address := 64, kind := .read, phase := 0 }).push
    { threadIdx := 1, space := .global, address := 64, kind := .write, phase := storePhase }
#guard (race (loads 0)).isSome && (race (loads 1)).isNone
-- 50,000 cells with one load each cost no square either. Of two races, the one whose cell came first is told.
private def cellsOf (count : Nat) (threadIdx : UInt32) (kind : CtaAccessKind) : Array CtaAccessEvent :=
  (Array.range count).map fun i => { threadIdx, space := .global, address := UInt32.ofNat (4 * i), kind, phase := 0 }
#guard (race (cellsOf 50000 0 .read)).isNone
#guard ((race (cellsOf 50000 0 .read ++ (cellsOf 50000 1 .write).extract 700 900)).map (·.1.address)) == some 2800

/-! ## Reductions: `block_sums` with other numbers, launched again on the blocks' results until one is left -/

private def reductions := include_str "../emitted/reductions.ptx"

/-- The numbers of a launch, with `nothing` for the threads that have none, joined as the threads of each block do. -/
private def halve (join : UInt32 → UInt32 → UInt32) : Nat → Array UInt32 → UInt32
  | 0, block => block[0]!
  | k + 1, block =>
    let half := 2 ^ k
    halve join k ((Array.range half).map fun i => join block[i]! block[i + half]!)

/-- Launches a reduction in blocks of `2 ^ k` threads until one number is left, and checks each launch. -/
private def reduce (text entry : String) (nothing : UInt32) (join : UInt32 → UInt32 → UInt32) (k : Nat)
    (turn : Nat × Bool) : Nat → Array UInt32 → Except String UInt32
  | 0, _ => throw "too many launches"
  | launches + 1, values => do
    let threads := 2 ^ k
    let blocks := reductionBlocks threads values.size
    let result ← run text entry
      { blocks, threads, shared := 4 * threads, turn := turn.1, backwards := turn.2
        args := #[.u64 4096, .u64 65536, .u32 (UInt32.ofNat values.size)]
        buffers := #[⟨4096, values⟩, ⟨65536, Array.replicate blocks 7⟩] }
    let full := values ++ Array.replicate (blocks * threads - values.size) nothing
    let expected := (Array.range blocks).map fun b => halve join k (full.extract (b * threads) ((b + 1) * threads))
    unless result.buffers == #[values, expected] do throw "a wrong result"
    let next := result.buffers[1]!
    if blocks == 1 then return next[0]! else reduce text entry nothing join k turn launches next

private def gives (result : Except String UInt32) (bits : UInt32) : Bool :=
  match result with
  | .ok v => v == bits
  | .error _ => false

private def f32 (op : Float32 → Float32 → Float32) (a b : UInt32) : UInt32 :=
  (op (.ofBits a) (.ofBits b)).toBits

/-- The least float, taking the right operand if it is a NaN and keeping the selected bits. -/
private def leastF32 (a b : UInt32) : UInt32 :=
  let (x, y) := (Float32.ofBits a, Float32.ofBits b)
  if y.isNaN || y < x then b else a

private def greatestF32 (a b : UInt32) : UInt32 :=
  let (x, y) := (Float32.ofBits a, Float32.ofBits b)
  if y.isNaN || x < y then b else a

/-- Floats of many sizes and both signs, none of them a NaN or infinite. -/
private def floats (count : Nat) : Array UInt32 :=
  (numbers count).map fun (x : UInt32) =>
    let exponent := UInt32.ofNat (110 + x.toNat / 256 % 32)
    (x &&& (0x807FFFFF : UInt32)) ||| (exponent <<< (23 : UInt32))

-- The integers: the same as one number after the other, for lengths that fill no block and for none.
#guard turns.all fun turn => [0, 1, 3, 4, 5, 17, 40].all fun count =>
  [("sum_u32", (0 : UInt32), AtomOp.add), ("least_u32", 0xFFFFFFFF, .minU), ("greatest_u32", 0, .maxU),
    ("least_i32", 0x7FFFFFFF, .minS), ("greatest_i32", 0x80000000, .maxS)].all fun (entry, nothing, op) =>
      gives (reduce reductions entry nothing op.apply 2 turn 9 (numbers count)) ((numbers count).foldl op.apply nothing)

-- The least i32 has the bits of 2147483648, so a lost sign shows only with another number.
#guard match run (reductions.replace "mov.s32 %r7, -2147483648;" "mov.s32 %r7, -1;") "greatest_i32"
    { blocks := 1, threads := 1, shared := 4, args := #[.u64 4096, .u64 65536, .u32 0]
      buffers := #[⟨4096, #[]⟩, ⟨65536, #[7]⟩] } with
  | .ok r => r.buffers[1]? == some #[0xFFFFFFFF]
  | .error _ => false

private def sumF32 (values : Array UInt32) (k : Nat) (turn : Nat × Bool := (1, false)) : Except String UInt32 :=
  reduce reductions "sum_f32" 0x80000000 (f32 (· + ·)) k turn 9 values

-- A sum of floats doesn't depend on the turns, though it may differ from the one from left to right.
#guard turns.all fun turn => [0, 1, 3, 4, 5, 17, 40].all fun count =>
  match sumF32 (floats count) 2 turn, sumF32 (floats count) 2 with
  | .ok a, .ok b => a == b
  | _, _ => false
#guard !gives (sumF32 (floats 40) 2) ((floats 40).foldl (f32 (· + ·)) 0x80000000)
-- Of no numbers and of -0.0 alone it is -0.0. A 0.0 among them makes it 0.0.
#guard gives (sumF32 #[] 2) 0x80000000 && gives (sumF32 #[0x80000000] 2) 0x80000000 &&
  gives (sumF32 #[0x80000000, 0] 2) 0
-- 2^24 + 1 is no float: the sum rounds to the even one.
#guard gives (sumF32 #[0x4B800000, 0x3F800000] 1) 0x4B800000 &&
  gives (sumF32 #[0x4B800001, 0x3F800000] 1) 0x4B800002

private def leastOf (values : Array UInt32) (turn : Nat × Bool := (1, false)) : Except String UInt32 :=
  reduce reductions "least_f32" 0x7F800000 leastF32 2 turn 9 values
private def greatestOf (values : Array UInt32) (turn : Nat × Bool := (1, false)) : Except String UInt32 :=
  reduce reductions "greatest_f32" 0xFF800000 greatestF32 2 turn 9 values

#guard turns.all fun turn => [0, 1, 3, 4, 5, 17, 40].all fun count =>
  gives (leastOf (floats count) turn) ((floats count).foldl leastF32 0x7F800000) &&
  gives (greatestOf (floats count) turn) ((floats count).foldl greatestF32 0xFF800000)
-- A NaN comes through from every place, with its bits.
#guard (List.range 17).all fun at_ =>
  let values := (floats 17).set! at_ 0xFFC12345
  gives (leastOf values) 0xFFC12345 && gives (greatestOf values) 0xFFC12345
-- In a pair of NaNs the right operand wins. A signaling NaN keeps its bits in either position.
#guard turns.all fun turn =>
  [(#[0xFFC12345, 0x7FC54321], (0x7FC54321 : UInt32)), (#[0x7FC54321, 0xFFC12345], 0xFFC12345),
    (#[0x7F800001, 0x3F800000], 0x7F800001), (#[0x3F800000, 0x7F800001], 0x7F800001)].all fun (values, bits) =>
      gives (leastOf values turn) bits && gives (greatestOf values turn) bits
-- The comparisons preserve subnormals, and equal signed zeros keep the first operand's bits.
#guard turns.all fun turn =>
  gives (leastOf #[2, 1] turn) 1 && gives (greatestOf #[0x80000002, 0x80000001] turn) 0x80000001 &&
  gives (leastOf #[0x80000000, 0] turn) 0x80000000 && gives (greatestOf #[0x80000000, 0] turn) 0x80000000 &&
  gives (leastOf #[0, 0x80000000] turn) 0 && gives (greatestOf #[0, 0x80000000] turn) 0
#guard gives (leastOf #[0x3F800000, 0xFF800000, 0x7F800000]) 0xFF800000 &&
  gives (greatestOf #[0x3F800000, 0xFF800000, 0x7F800000]) 0x7F800000

#guard failsWith (run (reductions.replace "    bar.sync 0;\n" "") "sum_f32"
  { blocks := 1, threads := 4, shared := 16, args := #[.u64 4096, .u64 65536, .u32 4]
    buffers := #[⟨4096, floats 4⟩, ⟨65536, #[7]⟩] }) "race at shared offset"

/-! ## What the reader refuses -/

private def refusesFloat (old new : String) : Bool :=
  reductions.contains old && ["sum_f32", "least_f32", "least_i32"].any fun entry =>
    let launch : Config :=
      { blocks := 1, threads := 1, shared := 4, args := #[.u64 4096, .u64 65536, .u32 1]
        buffers := #[⟨4096, #[1]⟩, ⟨65536, #[7]⟩] }
    failsWith (run (reductions.replace old new) entry launch) "unsupported instruction"

#guard refusesFloat "0f7F800000" "0f7f800000"
#guard refusesFloat "0f7F800000" "0f7F80000"
#guard refusesFloat "0f7F800000" "2139095040"
#guard refusesFloat "add.rn.f32" "add.f32"
#guard refusesFloat "setp.lt.f32" "setp.lt.ftz.f32"
#guard refusesFloat "setp.neu.f32" "setp.ne.f32"
#guard refusesFloat "ld.f32 %f0," "ld.f32 %r0,"
#guard refusesFloat "mov.s32 %r7, 2147483647;" "mov.s32 %r7, 2147483648;"
#guard refusesFloat "mov.s32 %r7, 2147483647;" "mov.s32 %r7, -0;"
#guard refusesFloat "mov.s32 %r7, 2147483647;" "mov.u32 %r7, -1;"

private def refuses (old new start : String) : Bool :=
  saved.contains old && failsWith (run (saved.replace old new) "block_sums" (sums 1 4)) start

#guard refuses "ld.u32 %r13, [%rd2];" "ld.u32 %r13, %rd2;" "unsupported instruction"
#guard refuses "ld.u32 %r13, [%rd2];" "ld.u32 %r99, [%rd2];" "unsupported instruction"
#guard refuses "ld.u32 %r13, [%rd2];" "ld.u32 %r013, [%rd2];" "unsupported instruction"
#guard refuses "ld.u32 %r13, [%rd2];" "ld.b32 %r13, [%rd2];" "unsupported instruction"
#guard refuses "bar.sync 0;" "bar.sync 16;" "unsupported instruction"
#guard refuses "div.u32 %r8, %r8, 2;" "div.u32 %r8, %r8, 0;" "unsupported instruction"
#guard refuses "[block_sums_param_1]" "[atomics_u32_param_1]" "unsupported instruction"
#guard refuses "[block_sums_param_1]" "[block_sums_param_01]" "unsupported instruction"
#guard refuses ".param .u64 block_sums_param_1" ".param .u32 block_sums_param_1" "wrong parameters"
#guard refuses ".extern .shared .align 16 .b8 rattle_shared[];" "" "no declaration of rattle_shared"
#guard refuses ".target sm_70" ".target sm_60" "unsupported module directives"
#guard refuses "L5:" "L2:" "invalid or duplicate label"
-- An instruction in front of a label is not dropped with it.
#guard refuses "st.u32 [%rd20], %r13;" "st.u32 [%rd20], %r13; Lhidden:" "invalid or duplicate label"
#guard refuses "L5:" "5L:" "invalid or duplicate label"
#guard refuses "bra L5;" "bra L9;" "unsupported instruction"
#guard failsWith (run (saved.replace "atom.add.u32" "atom.cta.add.u32") "atomics_u32" (changes 12 (1, false)))
  "unsupported instruction"
#guard failsWith (run saved "block_sum" (sums 1 4)) "no single entry"

end PTXModel.EmittedGroup
