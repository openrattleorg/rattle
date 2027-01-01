-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Barrier
public import PTXModel.Emitted
public import PTXModel.EmittedLaunch
import Std.Data.HashMap
import Std.Data.HashSet

/-!
Runs what `emit_ptx` writes for kernels whose threads work together: memory that a block shares, `bar.sync`, and
atomic operations on cells of 32 and 64 bits. `EmittedLaunch.lean` runs one thread after the other; here the threads of
all blocks take turns, so that a compare-and-exchange can lose against another thread and a missing barrier shows.

What an atomic operation does and which accesses are a data race are those of `Barrier.lean`. Memory has one order for
all threads. PTX promises less to a kernel that uses an atomic operation to say that other cells are ready.
-/

public section

namespace PTXModel.EmittedGroup

open PTXModel.Emitted (words register parameter special Special)

/-- A 64-bit register. PTX has one number for each of these; keeping them apart assumes that the driver's window for
shared memory holds no buffer. -/
inductive Wide where
  | num (x : BitVec 64)
  /-- An offset in `.shared`, before `cvta.shared` makes an address of it. A load or store of it is a fault. -/
  | offset (x : BitVec 64)
  /-- The generic address of an offset in the block's shared memory. -/
  | shared (x : BitVec 64)
deriving Inhabited

inductive Source where
  | reg (r : Nat)
  | imm (n : Nat)
deriving DecidableEq

inductive Compare where
  | lt | gt | eq
deriving DecidableEq

/-- `neu` holds also when one of the two is a NaN; the others don't. -/
inductive CompareFloat where
  | lt | gt | neu
deriving DecidableEq

inductive Instr where
  | ldParam64 (d param : Nat)
  | ldParam32 (d param : Nat)
  | movSpecial (d : Nat) (s : Special)
  | mov32 (d : Nat) (a : Source)
  | mov64 (d : Nat) (a : Source)
  | movShared (d : Nat)
  | cvtaShared (d a : Nat)
  | add32 (d a : Nat) (b : Source)
  | mulLo32 (d a b : Nat)
  | div32Imm (d a imm : Nat)
  | cvtU64U32 (d a : Nat)
  | mulLo64Imm (d a imm : Nat)
  | add64 (d a : Nat) (b : Source)
  | setp (c : Compare) (p a : Nat) (b : Source)
  | setpEq64 (p a b : Nat)
  /-- Compares signed numbers. -/
  | setpS32 (c : Compare) (p a b : Nat)
  | movF32 (d a : Nat)
  | movF32Imm (d : Nat) (bits : UInt32)
  | addF32 (d a b : Nat)
  | setpF32 (c : CompareFloat) (p a b : Nat)
  | ldF32 (d addr : Nat)
  | stF32 (addr src : Nat)
  | bra (target : Nat)
  | braUnless (p target : Nat)
  | ld32 (d addr : Nat)
  | st32 (addr src : Nat)
  | atom (op : AtomOp) (d addr src : Nat)
  | cas (d addr expected new : Nat)
  | ld64 (d addr : Nat)
  | st64 (addr src : Nat)
  | atom64 (op : AtomOp) (d addr src : Nat)
  | cas64 (d addr expected new : Nat)
  | barSync (barrier : Nat)
  | ret
deriving DecidableEq

/-! ## Reading the text -/

private def source (cls word : String) : Option Source :=
  match register cls word with
  | some r => some (.reg r)
  | none => do some (.imm (← word.toNat?))

/-- A register, or a signed number in its one spelling. -/
private def signedSource (word : String) : Option Source :=
  match register "%r" word with
  | some r => some (.reg r)
  | none => do
    let n ← word.toInt?
    if word == toString n && -2 ^ 31 ≤ n && n < 2 ^ 31 then some (.imm (n % 2 ^ 32).toNat) else none

/-- The bits of a float as `emit_ptx` spells it: `0f` and eight digits, `0fBF800000` for -1. -/
private def floatBits (word : String) : Option UInt32 := do
  let digits := (word.drop 2).toString.toList
  unless word.startsWith "0f" && digits.length == 8 do none
  let values ← digits.mapM fun c => ("0123456789ABCDEF".toList.idxOf? c)
  some (UInt32.ofNat (values.foldl (16 * · + ·) 0))

private def atomNames : List (String × AtomOp) :=
  [("atom.add.u32", .add), ("atom.add.s32", .add), ("atom.exch.b32", .exch),
    ("atom.min.u32", .minU), ("atom.max.u32", .maxU), ("atom.min.s32", .minS), ("atom.max.s32", .maxS),
    ("atom.and.b32", .and), ("atom.or.b32", .or), ("atom.xor.b32", .xor)]

private def atomNames64 : List (String × AtomOp) :=
  [("atom.add.u64", .add), ("atom.exch.b64", .exch),
    ("atom.min.u64", .minU), ("atom.max.u64", .maxU), ("atom.min.s64", .minS), ("atom.max.s64", .maxS),
    ("atom.and.b64", .and), ("atom.or.b64", .or), ("atom.xor.b64", .xor)]

/-- Instructions that do the same to signed and to unsigned numbers. -/
private def unsignedName (name : String) : String :=
  if ["add.s32", "setp.eq.s32", "ld.s32", "st.s32"].contains name then
    (name.dropEnd 3).toString ++ "u32"
  else if ["mov.s64", "add.s64", "setp.eq.s64", "ld.s64", "st.s64"].contains name then
    (name.dropEnd 3).toString ++ "u64"
  else name

private def instruction (labels : List (String × Nat)) : List String → Option Instr
  | ["ld.param.u64", d, p] => do some (.ldParam64 (← register "%rd" d) (← parameter p))
  | ["ld.param.u32", d, p] => do some (.ldParam32 (← register "%r" d) (← parameter p))
  | ["mov.u32", d, a] => do
    let d ← register "%r" d
    match special a with
    | some s => some (.movSpecial d s)
    | none => do some (.mov32 d (← source "%r" a))
  | ["mov.s32", d, a] => do some (.mov32 (← register "%r" d) (← signedSource a))
  | ["mov.f32", d, a] => do
    let d ← register "%f" d
    match register "%f" a with
    | some a => some (.movF32 d a)
    | none => do some (.movF32Imm d (← floatBits a))
  | ["mov.u64", d, "rattle_shared"] => do some (.movShared (← register "%rd" d))
  | ["mov.u64", d, a] => do some (.mov64 (← register "%rd" d) (← source "%rd" a))
  | ["cvta.shared.u64", d, a] => do some (.cvtaShared (← register "%rd" d) (← register "%rd" a))
  | ["add.u32", d, a, b] => do some (.add32 (← register "%r" d) (← register "%r" a) (← source "%r" b))
  | ["mul.lo.u32", d, a, b] => do some (.mulLo32 (← register "%r" d) (← register "%r" a) (← register "%r" b))
  | ["div.u32", d, a, n] => do some (.div32Imm (← register "%r" d) (← register "%r" a) (← n.toNat?))
  | ["cvt.u64.u32", d, a] => do some (.cvtU64U32 (← register "%rd" d) (← register "%r" a))
  | ["mul.lo.u64", d, a, n] => do some (.mulLo64Imm (← register "%rd" d) (← register "%rd" a) (← n.toNat?))
  | ["add.u64", d, a, b] => do some (.add64 (← register "%rd" d) (← register "%rd" a) (← source "%rd" b))
  | ["setp.lt.u32", p, a, b] => do some (.setp .lt (← register "%p" p) (← register "%r" a) (← source "%r" b))
  | ["setp.gt.u32", p, a, b] => do some (.setp .gt (← register "%p" p) (← register "%r" a) (← source "%r" b))
  | ["setp.eq.u32", p, a, b] => do some (.setp .eq (← register "%p" p) (← register "%r" a) (← source "%r" b))
  | ["setp.eq.u64", p, a, b] => do
    some (.setpEq64 (← register "%p" p) (← register "%rd" a) (← register "%rd" b))
  | ["setp.lt.s32", p, a, b] => do
    some (.setpS32 .lt (← register "%p" p) (← register "%r" a) (← register "%r" b))
  | ["setp.gt.s32", p, a, b] => do
    some (.setpS32 .gt (← register "%p" p) (← register "%r" a) (← register "%r" b))
  | ["setp.lt.f32", p, a, b] => do
    some (.setpF32 .lt (← register "%p" p) (← register "%f" a) (← register "%f" b))
  | ["setp.gt.f32", p, a, b] => do
    some (.setpF32 .gt (← register "%p" p) (← register "%f" a) (← register "%f" b))
  | ["setp.neu.f32", p, a, b] => do
    some (.setpF32 .neu (← register "%p" p) (← register "%f" a) (← register "%f" b))
  | ["add.rn.f32", d, a, b] => do some (.addF32 (← register "%f" d) (← register "%f" a) (← register "%f" b))
  | ["ld.f32", d, a] => do some (.ldF32 (← register "%f" d) (← register "%rd" a))
  | ["st.f32", a, s] => do some (.stF32 (← register "%rd" a) (← register "%f" s))
  | [guard, "bra", l] =>
    if guard.startsWith "@!" then do
      some (.braUnless (← register "%p" (guard.drop 2).toString) (← labels.lookup l))
    else none
  | ["bra", l] => do some (.bra (← labels.lookup l))
  | ["ld.u32", d, a] => do some (.ld32 (← register "%r" d) (← register "%rd" a))
  | ["st.u32", a, s] => do some (.st32 (← register "%rd" a) (← register "%r" s))
  | ["atom.cas.b32", d, a, e, n] => do
    some (.cas (← register "%r" d) (← register "%rd" a) (← register "%r" e) (← register "%r" n))
  | ["ld.u64", d, a] => do some (.ld64 (← register "%rd" d) (← register "%rd" a))
  | ["st.u64", a, s] => do some (.st64 (← register "%rd" a) (← register "%rd" s))
  | ["atom.cas.b64", d, a, e, n] => do
    some (.cas64 (← register "%rd" d) (← register "%rd" a) (← register "%rd" e) (← register "%rd" n))
  | [name, d, a, s] =>
    match atomNames.lookup name with
    | some op => do some (.atom op (← register "%r" d) (← register "%rd" a) (← register "%r" s))
    | none => do
      some (.atom64 (← atomNames64.lookup name) (← register "%rd" d) (← register "%rd" a) (← register "%rd" s))
  | ["bar.sync", n] => do some (.barSync (← n.toNat?))
  | ["ret"] => some .ret
  | _ => none

/-- `words` drops the punctuation, so the line must be the one spelling of its words that `emit_ptx` has. -/
private def spelling : List String → String
  | [] => ""
  | [guard, "bra", l] => s!"{guard} bra {l};"
  | [op] => s!"{op};"
  | op :: args =>
    let args := match args with
      | [d, a] =>
        if op.startsWith "ld." then [d, s!"[{a}]"] else if op.startsWith "st." then [s!"[{d}]", a] else args
      | d :: a :: rest => if op.startsWith "atom." then d :: s!"[{a}]" :: rest else args
      | _ => args
    s!"{op} {String.intercalate ", " args};"

private def registerClasses : List (String × String) :=
  [(".pred", "%p"), (".u32", "%r"), (".u64", "%rd"), (".f32", "%f")]

private def declaration (line : String) : Option (String × Nat) := do
  let [head, suffix] := line.splitOn "<" | none
  let [".reg", ty, cls] := head.splitOn " " | none
  let n ← (suffix.dropEnd 2).toString.toNat?
  if registerClasses.lookup ty == some cls && line == s!".reg {ty} {cls}<{n}>;" then some (cls, n) else none

/-- A register that is declared, or no register. Numbers have one spelling: `4`, not `04`. -/
private def wellNamed (regs : List (String × Nat)) (word : String) : Bool :=
  let w := if word.startsWith "@!" then (word.drop 2).toString else word
  if w.startsWith "%" then
    (special w).isSome || regs.any fun (cls, count) =>
      match register cls w with
      | some n => n < count && w == s!"{cls}{n}"
      | none => false
  else match w.toNat? with
    | some n => w == toString n && n < 2 ^ 32
    | none => true

inductive Argument where
  | u64 (value : BitVec 64)
  | u32 (value : UInt32)

private def Argument.type : Argument → String
  | .u64 _ => "u64"
  | .u32 _ => "u32"

private def decode (entry : String) (args : List Argument) (regs : List (String × Nat))
    (labels : List (String × Nat)) (size : Nat) (line : String) : Except String Instr := do
  let ws := words line
  unless spelling ws == line && ws.all (wellNamed regs) do throw s!"unsupported instruction: {line}"
  let some instr := instruction labels (ws.modifyHead unsignedName) | throw s!"unsupported instruction: {line}"
  let fits : Bool := match instr with
    | .ldParam64 _ k => (args[k]?.map Argument.type) == some "u64" && ws.getLast? == some s!"{entry}_param_{k}"
    | .ldParam32 _ k => (args[k]?.map Argument.type) == some "u32" && ws.getLast? == some s!"{entry}_param_{k}"
    | .div32Imm _ _ n => n > 0
    | .bra target | .braUnless _ target => target < size
    | .barSync n => n < 16
    | _ => true
  unless fits do throw s!"unsupported instruction: {line}"
  return instr

/-- The instructions of one kernel of a module of `emit_ptx`. Other kernels and functions of the module are skipped. -/
def read (text entry : String) (args : List Argument) : Except String (Array Instr) := do
  let lines := (text.splitOn "\n").map (·.trimAscii.toString) |>.filter fun l => l != "" && !l.startsWith "//"
  let ".version 8.0" :: ".target sm_70" :: ".address_size 64" :: rest := lines | throw "unsupported module directives"
  let header := s!".visible .entry {entry}("
  unless rest.count header == 1 do throw s!"no single entry {entry}"
  let body := (rest.dropWhile (· != header)).drop 1
  let declared := body.takeWhile (· != ")")
  let params := args.zipIdx.map fun (arg, i) =>
    s!".param .{arg.type} {entry}_param_{i}" ++ (if i + 1 == args.length then "" else ",")
  unless declared == params do throw "wrong parameters"
  let ")" :: "{" :: body := body.drop declared.length | throw "invalid entry body"
  let whole := body.takeWhile (· != "}")
  if whole.length == body.length then throw "invalid entry body"
  let decls := whole.takeWhile (·.startsWith ".reg")
  let some regs := decls.mapM declaration | throw "unsupported register declaration"
  unless (regs.map Prod.fst).eraseDups.length == regs.length do throw "duplicate register declaration"
  let code := whole.drop decls.length
  let labels ← PTXModel.EmittedLaunch.checkedLabels code
  let code := code.filter (!·.endsWith ":")
  if code.any fun l => (words l).contains "rattle_shared" then
    unless rest.contains ".extern .shared .align 16 .b8 rattle_shared[];" do throw "no declaration of rattle_shared"
  return (← code.mapM (decode entry args regs labels code.length)).toArray

/-! ## One thread -/

structure Thread where
  block : Nat
  index : Nat
  pc : Nat := 0
  done : Bool := false
  /-- The barrier that it waits at. -/
  waits : Option Nat := none
  p : Nat → Bool := fun _ => false
  r : Nat → UInt32 := fun _ => 0
  rd : Nat → Wide := fun _ => .num 0
  /-- The bits of the floats, so that a load and a store keep those of a NaN. -/
  f : Nat → UInt32 := fun _ => 0
deriving Inhabited

structure Env where
  args : Array Argument
  threads : Nat

/-- What the next instruction of a thread asks for. -/
inductive Act where
  | next (t : Thread)
  /-- `width` is 4 or 8 bytes. Of 4 bytes, the upper half of the value is 0 or is not looked at. -/
  | load (width : Nat) (addr : Wide) (k : UInt64 → Thread)
  | store (width : Nat) (addr : Wide) (v : UInt64) (t : Thread)
  | atom (width : Nat) (addr : Wide) (change : UInt64 → UInt64) (k : UInt64 → Thread)

@[expose] def set {α : Type} (file : Nat → α) (d : Nat) (v : α) : Nat → α := fun x => if x = d then v else file x

@[expose] def Thread.value (t : Thread) : Source → UInt32
  | .reg r => t.r r
  | .imm n => UInt32.ofNat n

/-- An address and a number make an address; two addresses make a fault. -/
@[expose] def plus : Wide → Wide → Option Wide
  | .num x, .num y => some (.num (x + y))
  | .offset x, .num y | .num y, .offset x => some (.offset (x + y))
  | .shared x, .num y | .num y, .shared x => some (.shared (x + y))
  | _, _ => none

@[expose] def Thread.number (t : Thread) (r : Nat) : Option UInt64 :=
  match t.rd r with
  | .num x => some (UInt64.ofBitVec x)
  | _ => none

/-- The thread after an instruction whose result is a number of 32 or 64 bits. -/
@[expose] def Thread.gets32 (t : Thread) (d : Nat) (v : UInt64) : Thread :=
  { t with pc := t.pc + 1, r := set t.r d v.toUInt32 }

@[expose] def Thread.gets64 (t : Thread) (d : Nat) (v : UInt64) : Thread :=
  { t with pc := t.pc + 1, rd := set t.rd d (.num v.toBitVec) }

@[expose] def step (env : Env) (t : Thread) : Instr → Option Act
  | .ldParam64 d k => match env.args[k]? with
    | some (.u64 v) => some (.next { t with pc := t.pc + 1, rd := set t.rd d (.num v) })
    | _ => none
  | .ldParam32 d k => match env.args[k]? with
    | some (.u32 v) => some (.next { t with pc := t.pc + 1, r := set t.r d v })
    | _ => none
  | .movSpecial d s =>
    let v := match s with
      | .ctaid => t.block
      | .ntid => env.threads
      | .tid => t.index
    some (.next { t with pc := t.pc + 1, r := set t.r d (UInt32.ofNat v) })
  | .mov32 d a => some (.next { t with pc := t.pc + 1, r := set t.r d (t.value a) })
  | .mov64 d a =>
    let v := match a with
      | .reg r => t.rd r
      | .imm n => .num (BitVec.ofNat 64 n)
    some (.next { t with pc := t.pc + 1, rd := set t.rd d v })
  | .movShared d => some (.next { t with pc := t.pc + 1, rd := set t.rd d (.offset 0) })
  | .cvtaShared d a => match t.rd a with
    | .offset x => some (.next { t with pc := t.pc + 1, rd := set t.rd d (.shared x) })
    | _ => none
  | .add32 d a b => some (.next { t with pc := t.pc + 1, r := set t.r d (t.r a + t.value b) })
  | .mulLo32 d a b => some (.next { t with pc := t.pc + 1, r := set t.r d (t.r a * t.r b) })
  | .div32Imm d a n => some (.next { t with pc := t.pc + 1, r := set t.r d (t.r a / UInt32.ofNat n) })
  | .cvtU64U32 d a =>
    some (.next { t with pc := t.pc + 1, rd := set t.rd d (.num (BitVec.ofNat 64 (t.r a).toNat)) })
  | .mulLo64Imm d a n => match t.rd a with
    | .num x => some (.next { t with pc := t.pc + 1, rd := set t.rd d (.num (x * BitVec.ofNat 64 n)) })
    | _ => none
  | .add64 d a b => do
    let y := match b with
      | .reg r => t.rd r
      | .imm n => .num (BitVec.ofNat 64 n)
    some (.next { t with pc := t.pc + 1, rd := set t.rd d (← plus (t.rd a) y) })
  | .setp c p a b =>
    let (x, y) := (t.r a, t.value b)
    let v := match c with
      | .lt => decide (x < y)
      | .gt => decide (x > y)
      | .eq => x == y
    some (.next { t with pc := t.pc + 1, p := set t.p p v })
  | .setpS32 c p a b =>
    let (x, y) := ((t.r a).toInt32, (t.r b).toInt32)
    let v := match c with
      | .lt => decide (x < y)
      | .gt => decide (x > y)
      | .eq => x == y
    some (.next { t with pc := t.pc + 1, p := set t.p p v })
  | .movF32 d a => some (.next { t with pc := t.pc + 1, f := set t.f d (t.f a) })
  | .movF32Imm d bits => some (.next { t with pc := t.pc + 1, f := set t.f d bits })
  -- PTX leaves open which NaN comes out. Here it is always the same one.
  | .addF32 d a b =>
    some (.next { t with pc := t.pc + 1, f := set t.f d (.ofBits (t.f a) + .ofBits (t.f b) : Float32).toBits })
  | .setpF32 c p a b =>
    let (x, y) := (Float32.ofBits (t.f a), Float32.ofBits (t.f b))
    let v := match c with
      | .lt => decide (x < y)
      | .gt => decide (x > y)
      | .neu => !(x == y)
    some (.next { t with pc := t.pc + 1, p := set t.p p v })
  | .ldF32 d addr =>
    some (.load 4 (t.rd addr) fun v => { t with pc := t.pc + 1, f := set t.f d v.toUInt32 })
  | .stF32 addr s => some (.store 4 (t.rd addr) (t.f s).toUInt64 { t with pc := t.pc + 1 })
  | .bra target => some (.next { t with pc := target })
  | .braUnless p target => some (.next { t with pc := if t.p p then t.pc + 1 else target })
  | .setpEq64 p a b => do
    let v := (← t.number a) == (← t.number b)
    some (.next { t with pc := t.pc + 1, p := set t.p p v })
  | .ld32 d addr => some (.load 4 (t.rd addr) (t.gets32 d))
  | .st32 addr s => some (.store 4 (t.rd addr) (t.r s).toUInt64 { t with pc := t.pc + 1 })
  | .atom op d addr s =>
    some (.atom 4 (t.rd addr) (fun old => (op.apply old.toUInt32 (t.r s)).toUInt64) (t.gets32 d))
  | .cas d addr e n =>
    some (.atom 4 (t.rd addr) (fun old => (atomCas old.toUInt32 (t.r e) (t.r n)).toUInt64) (t.gets32 d))
  | .ld64 d addr => some (.load 8 (t.rd addr) (t.gets64 d))
  | .st64 addr s => do some (.store 8 (t.rd addr) (← t.number s) { t with pc := t.pc + 1 })
  | .atom64 op d addr s => do
    let src ← t.number s
    some (.atom 8 (t.rd addr) (op.apply64 · src) (t.gets64 d))
  | .cas64 d addr e n => do
    let (expected, new) := (← t.number e, ← t.number n)
    some (.atom 8 (t.rd addr) (atomCas · expected new) (t.gets64 d))
  | .barSync n => some (.next { t with pc := t.pc + 1, waits := some n })
  | .ret => some (.next { t with done := true })

/-! ## A launch -/

/-- A buffer of the launch, as cells of 32 bits. A number of 64 bits has its lower half first. -/
structure Buffer where
  base : Nat
  cells : Array UInt32

structure Config where
  blocks : Nat
  threads : Nat
  /-- The bytes of shared memory that the launch gives each block. -/
  shared : Nat := 0
  args : Array Argument
  buffers : Array Buffer
  /-- How many instructions a thread runs before the next one has its turn. -/
  turn : Nat := 1
  /-- Whether the last thread has the first turn. -/
  backwards : Bool := false
  steps : Nat := 100000

structure Result where
  buffers : Array (Array UInt32)
  trace : Array CtaAccessEvent

private structure State where
  /-- The cells of the buffers, by address. -/
  memory : Std.HashMap Nat UInt32
  /-- The cells of shared memory that were written, by block and offset. -/
  shared : Std.HashMap (Nat × Nat) UInt32 := {}
  /-- How many barriers each block has passed. -/
  phases : Array Nat
  trace : Array CtaAccessEvent := #[]
  steps : Nat

/-- The addresses of the 32-bit cells of an access. -/
private def cells (width address : Nat) : List Nat :=
  (List.range (width / 4)).map (address + 4 * ·)

private def access (cfg : Config) (t : Thread) (width : Nat) (addr : Wide) (kind : CtaAccessKind) (s : State) :
    Except String (MemSpace × Nat × State) := do
  let (space, at_) ← match addr with
    | .num x =>
      let at_ := x.toNat
      unless at_ % width == 0 do throw s!"the address {at_} is not aligned to {width} bytes"
      unless (cells width at_).all s.memory.contains do throw s!"no buffer holds {width} bytes at {at_}"
      pure (MemSpace.global, at_)
    | .shared x =>
      let at_ := x.toNat
      unless at_ % width == 0 do throw s!"the shared offset {at_} is not aligned to {width} bytes"
      unless at_ + width ≤ cfg.shared do throw s!"no shared memory at the offset {at_}"
      pure (MemSpace.shared, at_)
    | .offset _ => throw "an offset in shared memory is no address"
  let event : CtaAccessEvent :=
    { threadIdx := UInt32.ofNat t.index, space, address := UInt32.ofNat at_, kind,
      phase := s.phases[t.block]!, cta := UInt32.ofNat t.block, width }
  return (space, at_, { s with trace := s.trace.push event })

private def load (t : Thread) (width : Nat) (space : MemSpace) (at_ : Nat) (s : State) : Except String UInt64 := do
  let mut value : UInt64 := 0
  for cell in (cells width at_).reverse do
    let some v := (if space == .global then s.memory[cell]? else s.shared[(t.block, cell)]?)
      | throw s!"shared memory at the offset {cell} is read before it is written"
    value := value <<< 32 ||| v.toUInt64
  return value

private def store (t : Thread) (width : Nat) (space : MemSpace) (at_ : Nat) (v : UInt64) (s : State) : State :=
  ((cells width at_).foldl (init := (s, v)) fun (s, v) cell =>
    (if space == .global then { s with memory := s.memory.insert cell v.toUInt32 }
      else { s with shared := s.shared.insert (t.block, cell) v.toUInt32 }, v >>> 32)).1

/-- Runs one thread until its turn is over, it waits or it ends. -/
private def takeTurn (cfg : Config) (code : Array Instr) (env : Env) :
    Nat → Thread → State → Except String (Thread × State)
  | 0, t, s => return (t, s)
  | n + 1, t, s => do
    if t.done || t.waits.isSome then return (t, s)
    if s.steps == 0 then throw "step budget exhausted"
    let s := { s with steps := s.steps - 1 }
    let some instr := code[t.pc]? | throw "a thread ran past the end of the entry"
    let some act := step env t instr | throw s!"fault at instruction {t.pc}"
    match act with
    | .next t => takeTurn cfg code env n t s
    | .load width addr k =>
      let (space, at_, s) ← access cfg t width addr .read s
      takeTurn cfg code env n (k (← load t width space at_ s)) s
    | .store width addr v t' =>
      let (space, at_, s) ← access cfg t width addr .write s
      takeTurn cfg code env n t' (store t width space at_ v s)
    -- Without a scope in its name, an atomic operation of PTX has the scope `.gpu`.
    | .atom width addr change k =>
      let (space, at_, s) ← access cfg t width addr (.atomicReadWrite .gpu) s
      let old ← load t width space at_ s
      takeTurn cfg code env n (k old) (store t width space at_ (change old) s)

/-- Lets a block go on when all its threads wait at one barrier. A thread that ended while others wait is an error,
though PTX lets the others go on. -/
private def release (block : Array Thread) : Except String (Array Thread × Bool) := do
  let some first := block[0]? | return (block, false)
  if block.any fun t => !t.done && t.waits.isNone then return (block, false)
  if block.all (·.done) then return (block, false)
  if block.any (·.done) then throw "a thread ended while others wait at a barrier"
  unless block.all (·.waits == first.waits) do throw "the threads of a block wait at different barriers"
  return (block.map ({ · with waits := none }), true)

/-- A pair of accesses that race, if there is one. The two have a 32-bit cell in common, so each cell is looked at
alone, with every access that touches it. -/
def race (trace : Array CtaAccessEvent) : Option (CtaAccessEvent × CtaAccessEvent) :=
  -- A thread that does the same to a cell again in the same phase adds no new pair. Without this a loop of n loads
  -- costs n² checks.
  let (kept, _) := trace.foldl (init := (#[], ({} : Std.HashSet CtaAccessEvent))) fun (kept, seen) e =>
    if seen.contains e then (kept, seen) else (kept.push e, seen.insert e)
  -- The events that touch each cell, and the cells in the order of their first event.
  let (order, events) := kept.foldl (init := (#[], ({} : Std.HashMap Nat (List CtaAccessEvent)))) fun found e =>
    (cells e.width e.address.toNat).foldl (init := found) fun (order, events) cell => match events[cell]? with
      | some before => (order, events.insert cell (e :: before))
      | none => (order.push cell, events.insert cell [e])
  order.findSome? fun cell => findPhaseDataRace (events.getD cell []).reverse

private def mapBuffers (buffers : Array Buffer) : Except String (Std.HashMap Nat UInt32) := do
  let mut memory : Std.HashMap Nat UInt32 := {}
  for buffer in buffers do
    if buffer.base % 4 != 0 then throw s!"unaligned buffer base {buffer.base}"
    -- The events of `Barrier.lean` have addresses of 32 bits.
    if buffer.base + 4 * buffer.cells.size > 2 ^ 32 then throw "a buffer ends above 4 GiB"
    for i in [:buffer.cells.size] do
      let address := buffer.base + 4 * i
      if memory.contains address then throw s!"two buffers hold the address {address}"
      memory := memory.insert address buffer.cells[i]!
  return memory

/-- Runs one kernel of a module and refuses a launch with a data race, whether it changed the result or not. -/
def run (text entry : String) (cfg : Config) : Except String Result := do
  if cfg.blocks == 0 || cfg.threads == 0 || cfg.threads > 1024 || cfg.blocks * cfg.threads > 4096 then
    throw "bad launch size: positive dimensions, at most 1024 threads per block and 4096 total"
  if cfg.turn == 0 || cfg.steps > 1000000 then throw "a turn has an instruction, and a launch at most 1000000"
  if cfg.shared ≥ 2 ^ 32 then throw "shared memory ends above 4 GiB"
  let code ← read text entry cfg.args.toList
  let env : Env := { args := cfg.args, threads := cfg.threads }
  let mut state : State :=
    { memory := ← mapBuffers cfg.buffers, phases := Array.replicate cfg.blocks 0, steps := cfg.steps }
  let mut threads := Array.ofFn (n := cfg.blocks) fun block =>
    Array.ofFn (n := cfg.threads) fun index => ({ block := block, index := index } : Thread)
  -- Each round runs an instruction or lets a block go on, so there are at most twice as many as steps.
  for _ in [:2 * cfg.steps + 1] do
    if threads.all (·.all (·.done)) then break
    for i in [:cfg.blocks * cfg.threads] do
      let i := if cfg.backwards then cfg.blocks * cfg.threads - 1 - i else i
      -- One thread of each block after the other: the blocks take turns too.
      let (block, index) := (i % cfg.blocks, i / cfg.blocks)
      let (t, s) ← takeTurn cfg code env cfg.turn threads[block]![index]! state
      state := s
      threads := threads.modify block (·.set! index t)
    for block in [:cfg.blocks] do
      let (freed, passed) ← release threads[block]!
      if passed then
        threads := threads.set! block freed
        state := { state with phases := state.phases.modify block (· + 1) }
  unless threads.all (·.all (·.done)) do throw "step budget exhausted"
  if let some (a, b) := race state.trace then
    throw s!"race at {if a.space == .global then "address" else "shared offset"} {a.address}: thread ({a.cta},{a.threadIdx}) and thread ({b.cta},{b.threadIdx})"
  let buffers ← cfg.buffers.mapM fun buffer => (Array.range buffer.cells.size).mapM fun i =>
    match state.memory[buffer.base + 4 * i]? with
    | some v => pure v
    | none => throw "a buffer lost a cell"
  return { buffers, trace := state.trace }

end PTXModel.EmittedGroup
