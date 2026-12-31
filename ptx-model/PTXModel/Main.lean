-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Grid
public import PTXModel.RaceCheck
public import PTXModel.Barrier
import PTXModel.EmittedLaunch
import PTXModel.EmittedLaunchTests

public section

open PTXModel

private def parseHexDigit (c : Char) : Option Nat :=
  if '0' ≤ c && c ≤ '9' then some (c.toNat - '0'.toNat)
  else if 'a' ≤ c && c ≤ 'f' then some (10 + c.toNat - 'a'.toNat)
  else if 'A' ≤ c && c ≤ 'F' then some (10 + c.toNat - 'A'.toNat)
  else none

private def parseUInt32Hex (raw : String) : Option UInt32 :=
  let s :=
    if raw.startsWith "0x" || raw.startsWith "0X" then (raw.drop 2).toString
    else raw
  let chars := s.toList
  if chars.isEmpty || chars.length > 8 then none
  else
    let rec go (cs : List Char) (acc : Nat) : Option Nat :=
      match cs with
      | [] => some acc
      | c :: rest => do
          let d ← parseHexDigit c
          go rest (acc * 16 + d)
    (go chars 0).map UInt32.ofNat

private def hexDigitChar (n : Nat) : Char :=
  if n < 10 then Char.ofNat ('0'.toNat + n)
  else Char.ofNat ('a'.toNat + (n - 10))

private def toHex8 (x : UInt32) : String :=
  let n := x.toNat
  let d0 := hexDigitChar ((n >>> 28) &&& 0xF)
  let d1 := hexDigitChar ((n >>> 24) &&& 0xF)
  let d2 := hexDigitChar ((n >>> 20) &&& 0xF)
  let d3 := hexDigitChar ((n >>> 16) &&& 0xF)
  let d4 := hexDigitChar ((n >>> 12) &&& 0xF)
  let d5 := hexDigitChar ((n >>> 8) &&& 0xF)
  let d6 := hexDigitChar ((n >>> 4) &&& 0xF)
  let d7 := hexDigitChar (n &&& 0xF)
  String.ofList [d0, d1, d2, d3, d4, d5, d6, d7]

private def parseUInt32Dec (s : String) : Option UInt32 := do
  let n ← s.toNat?
  if n < UInt32.size then some (UInt32.ofNat n) else none

private def parseFloat32Csv (s : String) : Option (List Float32) :=
  if s.isEmpty || s == "-" then some []
  else
    let parts := s.splitOn ","
    parts.mapM fun tok => do
      let bits ← parseUInt32Hex tok
      pure (Float32.ofBits bits)

private def formatJsonOut (vals : List Float32) : String :=
  let quoted := vals.map fun v => "\"" ++ toHex8 v.toBits ++ "\""
  "[" ++ String.intercalate "," quoted ++ "]"

private def escapeJsonString (s : String) : String :=
  s.foldl (fun acc c =>
    match c with
    | '"' => acc ++ "\\\""
    | '\\' => acc ++ "\\\\"
    | '\n' => acc ++ "\\n"
    | '\r' => acc ++ "\\r"
    | _ => if c.toNat < 32 then acc ++ "\\u" ++ ((toHex8 (UInt32.ofNat c.toNat)).drop 4).toString
           else acc.push c) ""

private def jsonError (msg : String) : String :=
  "{\"ok\":false,\"error\":\"" ++ escapeJsonString msg ++ "\"}"

private def parseEmittedArg (s : String) : Option EmittedLaunch.Argument :=
  match s.splitOn ":" with
  | ["u64", raw] => do
    let n ← raw.toNat?
    if n < 2^64 then some (.u64 (BitVec.ofNat 64 n)) else none
  | ["u32", raw] => do
    let n ← parseUInt32Dec raw
    some (.u32 (BitVec.ofNat 32 n.toNat))
  | ["f32", raw] => (parseUInt32Hex raw).map (fun bits => .f32 (Float32.ofBits bits))
  | _ => none

private def parseEmittedBuffer (s : String) : Option EmittedLaunch.Buffer := do
  let [base, values] := s.splitOn ":" | none
  return { base := ← base.toNat?, cells := (← parseFloat32Csv values).toArray }

private def runEmittedArgs (args : List String) : IO (Except String String) := do
  let file :: entry :: grid :: block :: budget :: params :: buffers := args
    | return .error "expected --emitted FILE ENTRY BLOCKS THREADS STEPS ARGS [BASE:HEX_CSV ...]"
  let (some blocks, some threads) := (grid.toNat?, block.toNat?) | return .error "bad launch size"
  let some steps := budget.toNat? | return .error "invalid step budget"
  let some params := (if params == "-" then [] else params.splitOn ",").mapM parseEmittedArg
    | return .error "wrong parameters: expected u64:DEC, u32:DEC or f32:HEX arguments"
  let some buffers := buffers.mapM parseEmittedBuffer
    | return .error "invalid mapped buffer: expected BASE:HEX_CSV"
  try
    let source ← IO.FS.readFile file
    let cfg : EmittedLaunch.Config := { blocks, threads, steps, args := params.toArray, buffers := buffers.toArray }
    return do
      let result ← EmittedLaunch.run source entry cfg
      let out := String.intercalate "," (result.buffers.toList.map (fun b => formatJsonOut b.toList))
      pure s!"\{\"ok\":true,\"verdict\":\"this launch of this kernel showed no race in the model\",\"events\":{result.trace.size},\"buffers\":[{out}]}"
  catch e =>
    return .error s!"could not read PTX: {e}"

private def perThreadFuel : Nat := 32
private def ctaPhaseFuel : Nat := 64
private def ctaMaxPhases : Nat := 64

private def runReduceArgs (args : List String) : Except String String :=
  match args with
  | [blockStr, aStr] =>
    match parseUInt32Dec blockStr, parseFloat32Csv aStr with
    | some blockX, some vals =>
      if !isPowerOfTwo blockX then
        .error "blockX must be a non-zero power of two"
      else if vals.length != blockX.toNat then
        .error "input length must equal blockX"
      else if vals.length * 4 > UInt32.size then
        .error "input buffer byte size overflows UInt32"
      else
        let sharedInit := List.replicate vals.length (Float32.ofBits 0)
        match runCtaPhased (reduceSumCtaCode blockX) blockX vals sharedInit [] ctaPhaseFuel ctaMaxPhases with
        | .error (.divergentBarrier phase) =>
          .error s!"divergent barrier at phase {phase}"
        | .error .outOfFuel =>
          .error "runCtaPhased exhausted fuel"
        | .error (.trap tid) =>
          .error s!"runCtaPhased trapped in thread {tid}"
        | .error .mixedAtomics =>
          .error "runCtaPhased refuses atomics on both memory spaces"
        | .ok res =>
          match res.globalMem.head? with
          | none => .error "empty global memory after reduction"
          | some outVal =>
            let rf := checkPhaseRaceFree res.trace
            .ok s!"\{\"ok\":true,\"uniform\":true,\"race_free\":{rf},\"phases\":{res.phases},\"out\":\"{toHex8 outVal.toBits}\"}"
    | _, _ =>
      .error "failed to parse arguments (expected: --reduce blockX a_hex_csv)"
  | _ =>
    .error "expected 2 arguments for --reduce: blockX a_hex_csv"

private def runCaseArgs (args : List String) : Except String String :=
  match args with
  | "reduce" :: rest => runReduceArgs rest
  | [gridStr, blockStr, countStr, aStr, bStr, outStr] =>
    match parseUInt32Dec gridStr, parseUInt32Dec blockStr, parseUInt32Dec countStr,
          parseFloat32Csv aStr, parseFloat32Csv bStr, parseFloat32Csv outStr with
    | some gridX, some blockX, some count, some a, some b, some out =>
      let cfg : LaunchConfig := { gridX, blockX }
      if !cfg.isValid then
        .error "invalid or overflowing launch configuration"
      else if !validVectorAddLayout count a b out then
        .error "invalid vectorAdd buffer layout"
      else
        let mem := buildVectorAddMemory a b out
        match runGridTraced vectorAddCode gridX blockX count mem perThreadFuel with
        | none => .error "runGridTraced trapped or exhausted per-thread fuel"
        | some (finalMem, trace) =>
          let rf := raceFree trace
          let oob := oobWriteCount trace count
          let outSlice := finalMem.drop (a.length + b.length)
          .ok s!"\{\"ok\":true,\"race_free\":{rf},\"oob_writes\":{oob},\"events\":{trace.length},\"out\":{formatJsonOut outSlice}}"
    | _, _, _, _, _, _ =>
      .error "failed to parse arguments (expected: gridX blockX count a_hex_csv b_hex_csv out_hex_csv)"
  | _ =>
    .error "expected 6 arguments: gridX blockX count a_hex_csv b_hex_csv out_hex_csv"

private def runSelfTest : IO UInt32 := do
  -- 1. Multi-block count=5 with sentinels.
  let a5 : List Float32 := [1, 2, 3, 4, 5]
  let b5 : List Float32 := [10, 20, 30, 40, 50]
  let s : Float32 := Float32.ofBits 0xc479d000 -- -999.25
  let out5 : List Float32 := [0, 0, 0, 0, 0, s, s, s]
  let res5 := runGridTraced vectorAddCode 2 4 5 (buildVectorAddMemory a5 b5 out5) perThreadFuel
  let ok5 := match res5 with
    | some (mem, trace) =>
        mem.drop 10 == [11, 22, 33, 44, 55, s, s, s] &&
        raceFree trace &&
        noWriteByThreadsAtOrAbove trace 5 &&
        allWritesInRange trace 40 60
    | none => false
  -- 2. count=0 empty launch with sentinels untouched.
  let res0 := runGridTraced vectorAddCode 1 4 0 (buildVectorAddMemory [] [] [s, s]) perThreadFuel
  let ok0 := match res0 with
    | some (mem, trace) => mem == [s, s] && trace.isEmpty && raceFree trace
    | none => false
  -- 3. Binary32 rounding: 2^24 + 1.0 == 2^24.
  let resRnd := runGridTraced vectorAddCode 1 2 1 [16777216.0, 1.0, 0.0] perThreadFuel
  let okRnd := match resRnd with
    | some ([_, _, out], trace) => out.toBits == 0x4b800000 && raceFree trace
    | _ => false
  -- 4. Deliberately racy kernel must fail raceFree.
  let resRace := runGridTraced racyStoreCode 1 2 2 [1, 2, 3, 4, 0, 0] perThreadFuel
  let okRace := match resRace with
    | some (_, trace) => !raceFree trace
    | none => false
  -- 5. Hex codec round-trip including -0.0.
  let okHex := parseUInt32Hex (toHex8 0x80000000) == some 0x80000000 &&
               parseUInt32Hex (toHex8 0x00000001) == some 0x00000001
  -- 6. CTA 4-thread tree reduction in `.shared` memory.
  let okReduce := match runCtaPhased (reduceSumCtaCode 4) 4 [1.0, 2.0, 3.0, 4.0]
      (List.replicate 4 0.0) [] ctaPhaseFuel ctaMaxPhases with
    | .ok res => res.globalMem.head? == some 10.0 && res.phases == 4 && checkPhaseRaceFree res.trace
    | .error _ => false
  -- 7. Divergent barrier detection (even threads hit `bar.sync 0`, odd threads `ret`).
  let okDiv := match runCtaPhased divergentBarrierCode 4 [] [] [] ctaPhaseFuel ctaMaxPhases with
    | .error (.divergentBarrier 0) => true
    | _ => false
  -- 8. Mismatched barrier ID detection (`bar.sync 0` vs `bar.sync 1`).
  let okMismatch := match runCtaPhased mismatchedBarrierCode 2 [] [] [] ctaPhaseFuel ctaMaxPhases with
    | .error (.divergentBarrier 0) => true
    | _ => false
  -- 9. Missing-barrier shared-memory reduction caught as a phase-0 race.
  let okCtaRace := match runCtaPhased (racyReduceSumCtaCode 4) 4 [1.0, 2.0, 3.0, 4.0]
      (List.replicate 4 0.0) [] ctaPhaseFuel ctaMaxPhases with
    | .ok res => !checkPhaseRaceFree res.trace
    | .error _ => false
  -- 10. CTA scoped atomic add (4 threads increment counter 0 -> 4, race-free).
  let okAtom := match runCtaPhased atomicAddCtaCode 4 [] [] [0] ctaPhaseFuel ctaMaxPhases with
    | .ok res => res.atomMem == [4] && res.phases == 1 && checkPhaseRaceFree res.trace
    | .error _ => false
  -- 11. Mixed atomic + non-atomic access caught as a race.
  let okMixAtom := match runCtaPhased mixedAtomicConflictCode 2 [0.0] [] [0] ctaPhaseFuel ctaMaxPhases with
    | .ok res => !checkPhaseRaceFree res.trace
    | .error _ => false
  let okEmitted ← EmittedLaunch.cliTest
  if ok5 && ok0 && okRnd && okRace && okHex && okReduce && okDiv && okMismatch && okCtaRace && okAtom && okMixAtom && okEmitted then
    IO.println "{\"ok\":true,\"self_test\":\"passed\"}"
    pure 0
  else
    IO.eprintln s!"self-test failed: ok5={ok5} ok0={ok0} okRnd={okRnd} okRace={okRace} okHex={okHex} okReduce={okReduce} okDiv={okDiv} okMismatch={okMismatch} okCtaRace={okCtaRace} okAtom={okAtom} okMixAtom={okMixAtom} okEmitted={okEmitted}"
    pure 1

private partial def runStdinLoop (stdin : IO.FS.Stream) (hadError : Bool) : IO UInt32 := do
  let line ← stdin.getLine
  if line.isEmpty then
    pure (if hadError then 1 else 0)
  else
    let trimmed := line.trimAscii.toString
    if trimmed.isEmpty then
      runStdinLoop stdin hadError
    else
      let parts := trimmed.splitOn " " |>.filter (!·.isEmpty)
      match runCaseArgs parts with
      | .ok out =>
        IO.println out
        runStdinLoop stdin hadError
      | .error msg =>
        IO.println (jsonError msg)
        runStdinLoop stdin true

public def main (args : List String) : IO UInt32 := do
  match args with
  | ["--self-test"] => runSelfTest
  | "--emitted" :: rest =>
    match ← runEmittedArgs rest with
    | .ok out =>
      IO.println out
      pure 0
    | .error msg =>
      IO.println (jsonError msg)
      pure 1
  | "--reduce" :: rest =>
    match runReduceArgs rest with
    | .ok out =>
      IO.println out
      pure 0
    | .error msg =>
      IO.println (jsonError msg)
      pure 1
  | [] | ["--stdin"] =>
    let stdin ← IO.getStdin
    runStdinLoop stdin false
  | _ =>
    match runCaseArgs args with
    | .ok out =>
      IO.println out
      pure 0
    | .error msg =>
      IO.println (jsonError msg)
      pure 1
