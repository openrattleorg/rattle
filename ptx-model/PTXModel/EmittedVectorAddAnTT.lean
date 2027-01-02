-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

import PTXModel.EmittedVectorAdd
import PTXModel.EmittedSaxpy
meta import PTXModel.EmittedVectorAdd
meta import PTXModel.EmittedSaxpy

namespace PTXModel.Emitted.VectorAdd

private def renderSpecial : Special → String
  | .ctaid => "ctaid"
  | .ntid => "ntid"
  | .tid => "tid"

private def render : Instr → Option String
  | .ldParam64 d k => some s!"ldParam64 {d} {k}"
  | .ldParam32 d k => some s!"ldParam32 {d} {k}"
  | .movValues d => some s!"movValues {d}"
  | .cvtaLocal d s => some s!"cvtaLocal {d} {s}"
  | .st64 a s => some s!"st64 {a} {s}"
  | .ld64 d a => some s!"ld64 {d} {a}"
  | .add64 d a b => some s!"add64 {d} {a} {b}"
  | .add64Imm d a k => some s!"add64Imm {d} {a} {k}"
  | .mulLo64Imm d a k => some s!"mulLo64Imm {d} {a} {k}"
  | .cvtU64U32 d s => some s!"cvtU64U32 {d} {s}"
  | .movSpecial d s => some s!"movSpecial {d} {renderSpecial s}"
  | .mulLo32 d a b => some s!"mulLo32 {d} {a} {b}"
  | .add32 d a b => some s!"add32 {d} {a} {b}"
  | .setpLt32 p a b => some s!"setpLt32 {p} {a} {b}"
  | .braUnless p target => some s!"braUnless {p} {target}"
  | .ldF32 d a => some s!"ldF32 {d} {a}"
  | .addF32 d a b => some s!"addF32 {d} {a} {b}"
  | .stF32 a s => some s!"stF32 {a} {s}"
  | .ret => some "ret"
  | .ldParamF32 d k => some s!"ldParamF32 {d} {k}"
  | .mulF32 d a b => some s!"mulF32 {d} {a} {b}"
  | .bra target => some s!"bra {target}"
  | _ => none

private def renderCode (instructions : List Instr) : Option String := do
  let items ← instructions.mapM render
  return "abbrev pub emitted-code : List Instr\nemitted-code =\n    [ " ++
    String.intercalate ", " items ++ " ]"

private def tokens (text : String) : List String :=
  (String.ofList (text.toList.map fun c => if c.isWhitespace then ' ' else c)).splitOn " " |>.filter (· != "")

private def anttSource : String := include_str "../antt/emitted/src/EmittedVectorAdd.antt"
private def ptxSource : String := include_str "../emitted/vector_add.ptx"

private def anttCode (text : String) : Option (List String) :=
  match text.splitOn "-- BEGIN EMITTED CODE", text.splitOn "-- END EMITTED CODE" with
  | [_, afterStart], [_, _] =>
    match afterStart.splitOn "-- END EMITTED CODE" with
    | [body, _] => some (tokens body)
    | _ => none
  | _, _ => none

-- Check the saved file here too, including when an imported .olean is cached.
#guard read ptxSource "vector_add" = some code
#guard valuesSize ptxSource "vector_add" = some valuesBytes
#guard parameterTypes ptxSource "vector_add" = ["u64", "u64", "u64", "u32"]
#guard (renderCode code).map tokens == anttCode anttSource
#guard (renderCode code).isSome
#guard (anttSource.splitOn "\n").any (·.trimAscii.toString == s!"values-bytes = {valuesBytes}")

private def againPtxSource : String := include_str "../emitted/vector_add_again.ptx"
private def againAnTTSource : String := include_str "../antt/emitted/src/ElementwiseSecond.antt"
private def againCode : Option String :=
  read againPtxSource "vector_add_again" >>= renderCode

#guard againCode.isSome
#guard againCode.map tokens == anttCode againAnTTSource
#guard parameterTypes againPtxSource "vector_add_again" = ["u64", "u64", "u64", "u32"]
#guard match valuesSize againPtxSource "vector_add_again" with
  | some bytes => (againAnTTSource.splitOn "\n").any (·.trimAscii.toString == s!"values-bytes = {bytes}")
  | none => false

private def saxpyPtxSource : String := include_str "../emitted/saxpy.ptx"
private def saxpyAnTTSource : String := include_str "../antt/emitted/src/EmittedSaxpy.antt"

#guard read saxpyPtxSource "saxpy" = some Saxpy.code
#guard (renderCode Saxpy.code).isSome
#guard (renderCode Saxpy.code).map tokens == anttCode saxpyAnTTSource
#guard parameterTypes saxpyPtxSource "saxpy" = ["f32", "u64", "u64", "u32"]
#guard (saxpyAnTTSource.splitOn "\n").any (·.trimAscii.toString == s!"values-bytes = {Saxpy.valuesBytes}")

end PTXModel.Emitted.VectorAdd
