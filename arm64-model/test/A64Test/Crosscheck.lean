-- SPDX-License-Identifier: Apache-2.0
import A64Test.Replay

/-! Whole calls from A64 Crosscheck. The words are data for A64.step.
See test/hardware/README.md for the recording and how to reproduce it. -/

namespace A64Test.Crosscheck
open A64 A64Test.Hardware

private def trial (words : Array (BitVec 32)) (row : String) : Check (Nat × Nat × Nat) := do
  let [a, b, f, out, flags, count] := row.splitOn " " | throw "expected six fields"
  let x ← hex 16 a
  let y ← hex 16 b
  let nzcv ← hex 1 f
  let steps ← hex 2 count
  -- Each instruction runs at most once. Only the outer RET reaches the
  -- original link. Inner returns continue at a caller inside this image.
  unless 1 ≤ steps && steps ≤ words.size do throw "invalid step count"
  let initial : State := {
    regs := fun i => BitVec.ofNat 64 (match i.val with
      | 0 => x | 1 => y | 29 => 0x800100 | 30 => 0x200000 | _ => 0)
    sp := 0x800000, pc := 0x400000
    code := fun a => if a ≥ 0x400000 && a % 4 == 0 then words[(a - 0x400000) / 4]? else none
    mem := fun _ => none
    flags := ⟨nzcv.testBit 3, nzcv.testBit 2, nzcv.testBit 1, nzcv.testBit 0⟩ }
  let mut s := initial
  for i in [:steps] do
    if i + 1 == steps && s.code s.pc.toNat != some 0xd65f03c0 then
      throw "last instruction was not RET X30"
    let some next := step s | throw s!"fetch or decode failed at step {i + 1}"
    s := next
  compareValue "x0" (← hex 16 out) (s.regs 0).toNat
  compareValue "x1" y (s.regs 1).toNat
  let ⟨n, z, c, v⟩ := s.flags
  compareValue "nzcv" (← hex 1 flags) (8 * n.toNat + 4 * z.toNat + 2 * c.toNat + v.toNat)
  compareValue "sp" initial.sp.toNat s.sp.toNat
  compareValue "x29" (initial.regs 29).toNat (s.regs 29).toNat
  compareValue "x30" (initial.regs 30).toNat (s.regs 30).toNat
  compareValue "pc" (initial.regs 30).toNat s.pc.toNat
  return (x, y, nzcv)

private def replayAll (text : String) : Check Unit := do
  let programs := text.trimAscii.toString.splitOn "\n\n"
  unless programs.length == 32 do throw "expected 32 functions"
  let mut seen := []
  for block in programs do
    let header :: rows := block.splitOn "\n" | throw "missing function"
    if seen.contains header then throw "duplicate function"
    seen := header :: seen
    let words ← (header.splitOn " ").toArray.mapM fun w => do return BitVec.ofNat 32 (← hex 8 w)
    unless rows.length == 32 do throw s!"function {seen.length} needs 32 inputs"
    let mut inputs := []
    for row in rows do
      match trial words row with
      | .error msg => throw s!"function {seen.length}, input {inputs.length + 1}: {msg}"
      | .ok args =>
        if inputs.contains args then throw s!"function {seen.length} repeats an input"
        inputs := args :: inputs

#eval show IO Unit from do
  let text := (include_str "../hardware/crosscheck.txt").replace "\r\n" "\n"
  if let .error msg := replayAll text then throw (IO.userError msg)
  -- FNV-1a catches accidental edits that still give the same results, e.g. reordered rows.
  let checksum := text.toUTF8.foldl (fun h b => (h ^^^ b.toUInt64) * 1099511628211)
    (14695981039346656037 : UInt64)
  unless checksum == 0x2a8be1bd7a6c8099 do
    throw (IO.userError s!"recording changed ({showHex checksum.toNat}). See test/hardware/README.md.")

end A64Test.Crosscheck
