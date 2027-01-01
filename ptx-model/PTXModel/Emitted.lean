-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import Init.Data.Float.Float32

/-!
The instructions that `emit_ptx` writes for an elementwise kernel, what each does to one thread, and a reader of the
text, so that a theorem can be about the file that was written.

What a thread does is an `Act`, which doesn't depend on global memory: a load says which address it wants and what the
thread becomes with the value. `Launch.lean` runs many threads against one memory.

A generic address is either a number, which is in global memory, or an offset into the thread's `values`. Both are
registers of 64 bits to PTX; keeping them apart assumes that the driver's window for local memory holds no buffer.
-/

@[expose] public section

namespace PTXModel.Emitted

/-- A 64-bit register: a number, or an address in the thread's own `values`. -/
inductive Wide
  | num (x : BitVec 64)
  | loc (offset : Nat)

/-- The registers that say where a thread is in its launch. -/
inductive Special
  | ctaid | ntid | tid
deriving DecidableEq

/-- A register is written by its number in its class: `%rd4` is 4 of `.reg .u64 %rd`. -/
inductive Instr
  | ldParam64 (d param : Nat)
  | ldParam32 (d param : Nat)
  | ldParamF32 (d param : Nat)
  | mulF32 (d a b : Nat)
  | bra (target : Nat)
  | movValues (d : Nat)
  | mov64 (d s : Nat)
  | cvtaLocal (d s : Nat)
  | st64 (addr src : Nat)
  | ld64 (d addr : Nat)
  | add64 (d a b : Nat)
  | add64Imm (d a : Nat) (imm : Nat)
  | mulLo64Imm (d a : Nat) (imm : Nat)
  | cvtU64U32 (d s : Nat)
  | movSpecial (d : Nat) (s : Special)
  | mov32 (d s : Nat)
  | mov32Imm (d imm : Nat)
  | mulLo32 (d a b : Nat)
  | add32 (d a b : Nat)
  | add32Imm (d a imm : Nat)
  | setpLt32 (p a b : Nat)
  | setpGt32Imm (p a imm : Nat)
  | braUnless (p target : Nat)
  | movF32 (d s : Nat)
  | movF32Zero (d : Nat)
  | ldF32 (d addr : Nat)
  | addF32 (d a b : Nat)
  | stF32 (addr src : Nat)
  | ret
deriving DecidableEq

/-- What a launch gives one thread. -/
structure Env where
  param64 : Nat → BitVec 64
  param32 : Nat → BitVec 32
  ctaid : BitVec 32
  ntid : BitVec 32
  tid : BitVec 32
  paramF32 : Nat → Float32 := fun _ => 0

def Env.special (env : Env) : Special → BitVec 32
  | .ctaid => env.ctaid
  | .ntid => env.ntid
  | .tid => env.tid

/-- One thread: its program counter, its registers, and its own memory, by the offset of each 8-byte cell. -/
structure Thread where
  pc : Nat
  done : Bool
  p : Nat → Bool
  r : Nat → BitVec 32
  rd : Nat → Wide
  f : Nat → Float32
  values : Nat → BitVec 64

def Thread.start : Thread :=
  { pc := 0, done := false, p := fun _ => false, r := fun _ => 0, rd := fun _ => .num 0, f := fun _ => 0,
    values := fun _ => 0 }

def set {α : Type} (file : Nat → α) (d : Nat) (v : α) : Nat → α :=
  fun x => if x = d then v else file x

/-- What the next instruction of a thread does. -/
inductive Act
  | next (t : Thread)
  | load (addr : BitVec 64) (k : Float32 → Thread)
  | store (addr : BitVec 64) (v : Float32) (t : Thread)

/-- The offsets of the 8-byte cells of `values`, which has `bytes` bytes. -/
def isCell (bytes offset : Nat) : Bool :=
  offset % 8 == 0 && offset + 8 ≤ bytes

def number : Wide → Option (BitVec 64)
  | .num x => some x
  | .loc _ => none

def plus : Wide → BitVec 64 → Wide
  | .num x, y => .num (x + y)
  | .loc o, y => .loc (o + y.toNat)

/-- One instruction of a thread whose `values` has `bytes` bytes. `none` is a fault: an access outside `values`, a
number where an address in it is wanted or the reverse. -/
def exec (bytes : Nat) (env : Env) (t : Thread) : Instr → Option Act
  | .ldParam64 d k => some (.next { t with pc := t.pc + 1, rd := set t.rd d (.num (env.param64 k)) })
  | .ldParam32 d k => some (.next { t with pc := t.pc + 1, r := set t.r d (env.param32 k) })
  -- The address of `values` in local memory, which `cvta.local` makes generic.
  | .movValues d => some (.next { t with pc := t.pc + 1, rd := set t.rd d (.loc 0) })
  | .mov64 d s => some (.next { t with pc := t.pc + 1, rd := set t.rd d (t.rd s) })
  | .cvtaLocal d s => some (.next { t with pc := t.pc + 1, rd := set t.rd d (t.rd s) })
  | .st64 addr src =>
    match t.rd addr, t.rd src with
    | .loc o, .num v =>
      if isCell bytes o then some (.next { t with pc := t.pc + 1, values := set t.values o v }) else none
    | _, _ => none
  | .ld64 d addr =>
    match t.rd addr with
    | .loc o =>
      if isCell bytes o then some (.next { t with pc := t.pc + 1, rd := set t.rd d (.num (t.values o)) }) else none
    | .num _ => none
  | .add64 d a b => do
    let y ← number (t.rd b)
    some (.next { t with pc := t.pc + 1, rd := set t.rd d (plus (t.rd a) y) })
  | .add64Imm d a imm => some (.next { t with pc := t.pc + 1, rd := set t.rd d (plus (t.rd a) (BitVec.ofNat 64 imm)) })
  | .mulLo64Imm d a imm => do
    let x ← number (t.rd a)
    some (.next { t with pc := t.pc + 1, rd := set t.rd d (.num (x * BitVec.ofNat 64 imm)) })
  | .cvtU64U32 d s => some (.next { t with pc := t.pc + 1, rd := set t.rd d (.num ((t.r s).setWidth 64)) })
  | .movSpecial d s => some (.next { t with pc := t.pc + 1, r := set t.r d (env.special s) })
  | .mov32 d s => some (.next { t with pc := t.pc + 1, r := set t.r d (t.r s) })
  | .mov32Imm d imm => some (.next { t with pc := t.pc + 1, r := set t.r d (BitVec.ofNat 32 imm) })
  | .mulLo32 d a b => some (.next { t with pc := t.pc + 1, r := set t.r d (t.r a * t.r b) })
  | .add32 d a b => some (.next { t with pc := t.pc + 1, r := set t.r d (t.r a + t.r b) })
  | .add32Imm d a imm => some (.next { t with pc := t.pc + 1, r := set t.r d (t.r a + BitVec.ofNat 32 imm) })
  | .setpLt32 p a b => some (.next { t with pc := t.pc + 1, p := set t.p p ((t.r a).ult (t.r b)) })
  | .setpGt32Imm p a imm =>
    some (.next { t with pc := t.pc + 1, p := set t.p p ((BitVec.ofNat 32 imm).ult (t.r a)) })
  | .braUnless p target => some (.next { t with pc := if t.p p then t.pc + 1 else target })
  | .movF32 d s => some (.next { t with pc := t.pc + 1, f := set t.f d (t.f s) })
  | .movF32Zero d => some (.next { t with pc := t.pc + 1, f := set t.f d (Float32.ofBits 0) })
  | .ldF32 d addr => do
    let x ← number (t.rd addr)
    some (.load x fun v => { t with pc := t.pc + 1, f := set t.f d v })
  | .addF32 d a b => some (.next { t with pc := t.pc + 1, f := set t.f d (t.f a + t.f b) })
  | .stF32 addr src => do
    let x ← number (t.rd addr)
    some (.store x (t.f src) { t with pc := t.pc + 1 })
  | .ret => some (.next { t with pc := t.pc + 1, done := true })
  | .ldParamF32 d k => some (.next { t with pc := t.pc + 1, f := set t.f d (env.paramF32 k) })
  | .mulF32 d a b => some (.next { t with pc := t.pc + 1, f := set t.f d (t.f a * t.f b) })
  | .bra target => some (.next { t with pc := target })

/-! ## Reading the text

This reads what `emit_ptx` writes for the instructions above and refuses the rest. -/

/-- The words of an instruction, without commas, brackets or the semicolon. -/
def words (line : String) : List String :=
  (line.toList.map fun c => if c == ',' || c == '[' || c == ']' || c == ';' then ' ' else c)
    |> String.ofList |>.splitOn " " |>.filter (· != "")

def register (cls word : String) : Option Nat :=
  if word.startsWith cls then (word.drop cls.length).toNat? else none

/-- The canonical decimal index in an emitted `_param_<index>` suffix. -/
def parameter (word : String) : Option Nat := do
  let suffix ← (word.splitOn "_").getLast?
  let index ← suffix.toNat?
  if word.endsWith s!"_param_{index}" then some index else none

def special : String → Option Special
  | "%ctaid.x" => some .ctaid
  | "%ntid.x" => some .ntid
  | "%tid.x" => some .tid
  | _ => none

/-- An unsigned 32-bit immediate in the emitter's decimal spelling. -/
def immediate32 (word : String) : Option Nat := do
  let n ← word.toNat?
  if n < 2 ^ 32 && word == toString n then some n else none

def instruction (labels : List (String × Nat)) : List String → Option Instr
  | ["ld.param.u64", d, p] => do some (.ldParam64 (← register "%rd" d) (← parameter p))
  | ["ld.param.u32", d, p] => do some (.ldParam32 (← register "%r" d) (← parameter p))
  | ["mov.u64", d, "values"] => do some (.movValues (← register "%rd" d))
  | ["mov.u64", d, s] => do some (.mov64 (← register "%rd" d) (← register "%rd" s))
  | ["cvta.local.u64", d, s] => do some (.cvtaLocal (← register "%rd" d) (← register "%rd" s))
  | ["st.u64", a, s] => do some (.st64 (← register "%rd" a) (← register "%rd" s))
  | ["ld.u64", d, a] => do some (.ld64 (← register "%rd" d) (← register "%rd" a))
  | ["add.u64", d, a, b] => do
    let d ← register "%rd" d
    let a ← register "%rd" a
    match register "%rd" b with
    | some b => some (.add64 d a b)
    | none => do some (.add64Imm d a (← b.toNat?))
  | ["mul.lo.u64", d, a, imm] => do some (.mulLo64Imm (← register "%rd" d) (← register "%rd" a) (← imm.toNat?))
  | ["cvt.u64.u32", d, s] => do some (.cvtU64U32 (← register "%rd" d) (← register "%r" s))
  | ["mov.u32", d, s] => do
    let d ← register "%r" d
    if let some s := special s then some (.movSpecial d s)
    else if let some s := register "%r" s then some (.mov32 d s)
    else some (.mov32Imm d (← immediate32 s))
  | ["mul.lo.u32", d, a, b] => do some (.mulLo32 (← register "%r" d) (← register "%r" a) (← register "%r" b))
  | ["add.u32", d, a, b] => do
    let d ← register "%r" d
    let a ← register "%r" a
    if let some b := register "%r" b then some (.add32 d a b)
    else some (.add32Imm d a (← immediate32 b))
  | ["setp.lt.u32", p, a, b] => do some (.setpLt32 (← register "%p" p) (← register "%r" a) (← register "%r" b))
  | ["setp.gt.u32", p, a, b] => do some (.setpGt32Imm (← register "%p" p) (← register "%r" a) (← immediate32 b))
  | [guard, "bra", l] =>
    if guard.startsWith "@!" then do some (.braUnless (← register "%p" (guard.drop 2).toString) (← labels.lookup l))
    else none
  | ["bra", l] => do some (.bra (← labels.lookup l))
  | ["ld.param.f32", d, p] => do some (.ldParamF32 (← register "%f" d) (← parameter p))
  | ["mov.f32", d, "0f00000000"] => do some (.movF32Zero (← register "%f" d))
  | ["mov.f32", d, s] => do some (.movF32 (← register "%f" d) (← register "%f" s))
  | ["mul.rn.f32", d, a, b] => do some (.mulF32 (← register "%f" d) (← register "%f" a) (← register "%f" b))
  | ["ld.f32", d, a] => do some (.ldF32 (← register "%f" d) (← register "%rd" a))
  | ["add.rn.f32", d, a, b] => do some (.addF32 (← register "%f" d) (← register "%f" a) (← register "%f" b))
  | ["st.f32", a, s] => do some (.stF32 (← register "%rd" a) (← register "%f" s))
  | ["ret"] => some .ret
  | _ => none

/-- The lines of a kernel's body after its declarations: each is a label or an instruction. -/
def bodyLines (text entry : String) : List String :=
  let lines := (text.splitOn "\n").map fun l => l.trimAscii.toString
  let fromEntry := lines.dropWhile (· != s!".visible .entry {entry}(")
  let body := (fromEntry.dropWhile (· != "{")).drop 1 |>.takeWhile (· != "}")
  body.filter fun l => l != "" && !l.startsWith "."

/-- Each label with the number of the instruction after it. -/
def labelsOf : List String → Nat → List (String × Nat)
  | [], _ => []
  | l :: rest, n =>
    if l.endsWith ":" then ((l.dropEnd 1).toString, n) :: labelsOf rest n else labelsOf rest (n + 1)

/-- The types of a kernel's parameters, as it declares them: `u64` for `.param .u64 vector_add_param_0,`.
A launch passes its arguments by position, and the instructions read them by name. So a parameter whose name doesn't
have its own position is given as its whole line instead, which is no type. -/
def parameterTypes (text entry : String) : List String :=
  let lines := (text.splitOn "\n").map fun l => l.trimAscii.toString
  let declared := (lines.dropWhile (· != s!".visible .entry {entry}(")).drop 1 |>.takeWhile (· != ")")
  declared.zipIdx.map fun (line, i) =>
    let type := ((line.splitOn " ").getD 1 "").drop 1 |>.toString
    let comma := if i + 1 == declared.length then "" else ","
    if line == s!".param .{type} {entry}_param_{i}{comma}" then type else line

/-- The bytes of the thread's own memory, as a kernel declares it: `.local .align 8 .b8 values[24];`, or 0 when it
declares none. `none` for any other declaration of such memory. -/
def valuesSize (text entry : String) : Option Nat :=
  let lines := (text.splitOn "\n").map fun l => l.trimAscii.toString
  let body := (lines.dropWhile (· != s!".visible .entry {entry}(")).dropWhile (· != "{") |>.takeWhile (· != "}")
  match body.filter (·.startsWith ".local") with
  | [] => some 0
  | [line] =>
    match line.splitOn " .b8 values[" with
    | [_, size] => (size.dropEnd 2).toString.toNat?
    | _ => none
  | _ => none

def read (text entry : String) : Option (List Instr) :=
  let lines := bodyLines text entry
  (lines.filter fun l => !l.endsWith ":").mapM fun l => instruction (labelsOf lines 0) (words l)

end PTXModel.Emitted
