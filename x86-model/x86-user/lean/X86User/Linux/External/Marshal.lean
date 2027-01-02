-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0
module

public import X86User.Linux.External.AttrUses
public import X86User.Linux.External.OpenFiles
public import X86User.Linux.Mm.Freed
public import X86User.Linux.Signal.Pending
public import X86User.Linux.External.Rows
public import X86User.Linux.External.Replies
public import X86User.Linux.External.SignalRecords
public import X86User.Linux.Mm.UserCopy

/-! A world call as a stay in the kernel: pin the buffers, ask the world, store its reply. -/

@[expose] public section
namespace X86.User.Linux

/-- Where the world may write, and how many bytes a successful result promises. -/
structure OutBuffer where
  ranges : List Buffer
  minWritten : (result : Nat) → Nat
  /-- No more is written, and nothing on failure. -/
  exact : Bool
  valid : List Byte → Bool

/-- One argument, ready to send. -/
structure Marshalled where
  arg : Arg
  out : Option OutBuffer
  /-- The largest successful result. -/
  maxResult : Option Nat

abbrev Marshalled.plain (arg : Arg) : Marshalled := ⟨arg, none, none⟩

abbrev Marshalled.value (v : U64) : Marshalled := .plain (.value v)

/-- Written whole if the call succeeds, and not at all if it fails. -/
def outWhole (x : Buffer) (valid : List Byte → Bool) : OutBuffer :=
  ⟨[x], fun _ => x.size, true, valid⟩

/-- As many items as the result says, up to the size of the buffer. -/
def outItems (x : Buffer) (itemBytes : Nat) : OutBuffer :=
  ⟨[x], fun result => min (result * itemBytes) x.size, true, fun _ => true⟩

/-- At least `least result` bytes on success. More may be written, even if the call fails. -/
def outAtLeast (ranges : List Buffer) (least : (result : Nat) → Nat) : OutBuffer :=
  ⟨ranges, least, false, fun _ => true⟩

def totalSize (ranges : List Buffer) : Nat := (ranges.map (·.size)).sum

def disjointFrom (a : U64) (size : Nat) (x : Buffer) : Bool :=
  a.toNat + size ≤ᵇ x.start.toNat || x.start.toNat + x.size ≤ᵇ a.toNat

def argNat (words : List U64) (arg : Nat) : Nat := (words.getD arg 0#64).toNat

def Extent.bytes (words : List U64) : Extent → Nat
  | .fixed bytes => bytes
  | .items arg itemBytes => argNat words arg * itemBytes
  | .nodes arg => (argNat words arg + 62) / 64 * 8

def Check.passes (bytes : List Byte) : Check → Bool
  | .bits mask => u64At bytes 0 &&& ~~~Bits.ofNat 64 mask == 0#64
  | .range least most => least ≤ᵇ (u64At bytes 0).toNat && (u64At bytes 0).toNat ≤ᵇ most
  | .multipleOf unit => (u64At bytes 0).toNat % unit == 0
  | .part offset size check => check.passes ((bytes.drop offset).take size)
  | .both one other => one.passes bytes && other.passes bytes

/-- At most `left` entries. -/
def areDirents (bytes : List Byte) : (left : Nat) → Bool
  | .zero => bytes.isEmpty
  | .succ left =>
    let size := (u64At (bytes.take 18) 16).toNat
    let entry := bytes.take size
    bytes.isEmpty || (entry.length == size && size % 8 == 0 && (entry.drop 19).contains 0#8
      && areDirents (bytes.drop size) left)

def Shape.holds (bytes : List Byte) : Shape → Bool
  | .string => bytes.getLast?.all (· == 0#8)
  | .dirents => areDirents bytes bytes.length

/-! ## Pinning -/

/-- The string without its final zero, or cut short. `seen` is the part before `a`, backwards. -/
def pinString (a : U64) (seen : List Byte) : (left : Nat) → M (List Byte)
  | .zero => pure seen.reverse
  | .succ left => do
    let byte ← pinRead a 1
    match byte == [0#8] with
    | true => pure seen.reverse
    | false => pinString (a + 1#64) (byte ++ seen) left

def pinIovecs (a : U64) (kind : AccessKind) : (left : Nat) → M (List Buffer)
  | .zero => pure []
  | .succ left => do
    let pair ← pinRead a 16
    pure (⟨u64At pair 0, (u64At pair 8).toNat, kind⟩ :: (← pinIovecs (a + 16#64) kind left))

/-- Linux reads no pair if there are too many. Some vast numbers are left out. -/
def importIovec (a : U64) (pairs : Nat) (kind : AccessKind) : M (List Buffer) := do
  demand (pairs ≤ᵇ UIO_MAXIOV || UIO_MAXIOV <ᵇ pairs % 2 ^ 32)
  pinIovecs a kind (if pairs ≤ᵇ UIO_MAXIOV then pairs else 0)

/-- Pairs that name room to write, outside that room. -/
def importOutIovec (a : U64) (pairs : Nat) : M (List Buffer) := do
  let ranges ← importIovec a pairs .write
  demand (ranges.all (disjointFrom a (16 * pairs)))
  pure ranges

/-- Even an empty range must have a user address. -/
def demandUserStart (x : Buffer) : M Unit :=
  when (!(x.start.toNat ≤ᵇ taskSize)) do demand ((← get).isUserAddress x.start)

def pinReadBuffer (x : Buffer) : M (List Byte) := do
  let bytes ← request (.pinRead x)
  demandUserStart x
  pure bytes

def pinBuffer (x : Buffer) : M Unit := do
  request (.pin x)
  demandUserStart x

/-- Read without a pin if `peek` can, so others may change the bytes before and after. -/
def readNow (a : U64) (size : Nat) : M (List Byte) := do
  match (← peek ⟨a, size, .read⟩).1 with
  | some bytes => pure bytes
  | none => pinRead a size

/-- Others may write the data meanwhile. The result is empty for output. -/
def pinData (x : Buffer) : M (List Byte) := do
  let bytes ← request (.pinLoose x)
  demandUserStart x
  pure bytes

def marshalIn (copy : Buffer → M (List Byte)) (ranges : List Buffer) (most : Option Nat) :
    M Marshalled := do
  pure ⟨.input ((← mapM copy ranges).flatMap fun bytes => bytes), none, most⟩

def marshalOut (target : OutBuffer) (most : Option Nat) : M Marshalled :=
  pure ⟨.output (totalSize target.ranges), some target, most⟩

/-- A shared page may be mapped twice in the buffer. -/
def marshalShaped (x : Buffer) (shape : Shape) : M Marshalled := do
  let y ← getMm
  let valid := fun bytes => shape.holds bytes
    || (splitByPage { x with size := bytes.length }).any fun r => y.sharedAt r.start.toNat r.size
  marshalOut { outItems x 1 with valid := valid } (some x.size)

/-- `keeps` relates the old and new values of each byte, so the pin is not loose. -/
def marshalInout (a : U64) (size : Nat) (most : Option Nat) (keeps : Byte → Byte → Bool) :
    M Marshalled := do
  let old ← pinReadBuffer ⟨a, size, .write⟩
  let valid := fun (new : List Byte) => (old.zip new).all fun x => keeps x.1 x.2
  pure ⟨.input old, some ⟨[⟨a, size, .write⟩], fun _ => 0, false, valid⟩, most⟩

def marshalPollfds (a : U64) (items : Nat) : M Marshalled := do
  let old ← pinData ⟨a, 8 * items, .read⟩
  let answers := (List.range items).map fun k => Buffer.mk (a + Bits.ofNat 64 (8 * k + 6)) 2 .write
  let asked := old.zipIdx.map fun x => if x.2 % 8 <ᵇ 6 then x.1 else 0#8
  pure ⟨.input asked, some (outAtLeast answers fun _ => 2 * items), some items⟩

/-- Null is sent as a number. -/
def Param.nullable : Param → Bool
  | .cString | .inStruct _ | .outStruct _ | .outPartial _ | .inout _ | .inSized _ | .outSizedBy _
  | .outEvenOnError _ | .pollfds _ | .fdSet _ | .outPartialSized _ | .inArray _
  | .outChecked _ _ | .optional _ => true
  | .perhaps p | .checked _ p => p.nullable
  | _ => false

abbrev Param.isNull (p : Param) (a : U64) : Bool := p.nullable && a == 0#64

/-- Linux may read memory after the call has had an effect. -/
def Param.readsLate : Param → Bool
  | .outSizedBy _ | .inCounted _ | .inIovec _ | .pollfds _ => true
  | .optional p | .perhaps p | .checked _ p => p.readsLate
  | _ => false

/-- The buffer of an argument, or the first word of a string or first pair. Empty for a length kept
in memory. Lists of descriptors are read whole before they are written. -/
def Param.buffer (words : List U64) (a : U64) : Param → Buffer
  | .cString | .taskName => ⟨a, 8, .read⟩
  | .inStruct bytes => ⟨a, bytes, .read⟩
  | .inSized arg | .inCounted arg => ⟨a, argNat words arg, .read⟩
  | .outStruct bytes | .outChecked bytes _ | .outEvenOnError bytes | .outPartial bytes =>
    ⟨a, bytes, .write⟩
  | .outStrings count size => ⟨a, count * size, .write⟩
  | .outPartialSized arg | .outShaped arg _ | .outReceived arg => ⟨a, argNat words arg, .write⟩
  | .outCounted arg itemBytes | .outOrCount arg itemBytes =>
    ⟨a, argNat words arg * itemBytes, .write⟩
  | .inArray extent => ⟨a, extent.bytes words, .read⟩
  | .inout extent => ⟨a, extent.bytes words, .write⟩
  | .pollfds arg => ⟨a, 8 * argNat words arg, .read⟩
  | .fdSet arg => ⟨a, (argNat words arg + 63) / 64 * 8, .read⟩
  | .inIovec arg | .outIovec arg | .outIovecPartial arg =>
    let pairs := argNat words arg
    ⟨a, if pairs ≤ᵇ UIO_MAXIOV then 16 * min 1 pairs else 0, .read⟩
  | .iovcnt arg =>
    ⟨words.getD arg 0#64, if a.toNat ≤ᵇ UIO_MAXIOV then 16 * min 1 a.toNat else 0, .read⟩
  | .optional p | .perhaps p | .checked _ p => p.buffer words a
  | _ => ⟨a, 0, .read⟩

/-- `x` is the buffer at `a`. -/
def Param.marshal (words : List U64) (a : U64) (x : Buffer) : Param → M Marshalled
  | .int | .long | .const _ | .flags _ | .null | .descriptor _ _ => pure (.value a)
  | .maxCount => pure ⟨.value a, none, some a.toNat⟩
  | .cString => do return .plain (.input (← pinString a [] PATH_MAX))
  | .taskName => do return .plain (.input (← pinString a [] 15))
  | .inStruct _ | .inSized _ | .inArray _ => marshalIn pinReadBuffer [x] none
  | .inCounted _ => marshalIn pinData [x] (some x.size)
  | .outStruct _ => marshalOut (outWhole x fun _ => true) none
  | .outChecked _ check =>
    marshalOut (outWhole x fun bytes => bytes.isEmpty || check.passes bytes) none
  | .outStrings _ size =>
    marshalOut (outWhole x (·.zipIdx.all fun y => (y.2 + 1) % size != 0 || y.1 == 0#8)) none
  | .outEvenOnError _ => marshalOut (outAtLeast [x] fun _ => x.size) none
  | .outPartial _ | .outPartialSized _ => marshalOut (outAtLeast [x] fun _ => 0) none
  | .outCounted arg itemBytes => marshalOut (outItems x itemBytes) (some (argNat words arg))
  | .outOrCount arg itemBytes =>
    let room := argNat words arg
    marshalOut (outItems x itemBytes) (if room == 0 then none else some room)
  | .outShaped _ shape => marshalShaped x shape
  | .outReceived _ => marshalOut (outAtLeast [x] (min · x.size)) (some x.size)
  | .inout _ => marshalInout a x.size none fun _ _ => true
  | .pollfds arg => marshalPollfds a (argNat words arg)
  | .fdSet arg =>
    marshalInout a x.size (some (3 * argNat words arg)) fun old new => new &&& old == new
  | .outSizedBy arg => do
    let size ← pinReadU32 (words.getD arg 0#64)
    marshalOut (outAtLeast [⟨a, size, .write⟩] fun _ => 0) none
  | .inIovec arg => do
    let ranges ← importIovec a (argNat words arg) .read
    marshalIn pinData ranges (some (totalSize ranges))
  | .outIovec arg => do
    let ranges ← importOutIovec a (argNat words arg)
    marshalOut (outAtLeast ranges fun result => result) (some (totalSize ranges))
  | .outIovecPartial arg => do
    marshalOut (outAtLeast (← importOutIovec a (argNat words arg)) fun _ => 0) none
  | .iovcnt arg => do
    let ranges ← importIovec (words.getD arg 0#64) a.toNat .read
    let lengths := ranges.flatMap fun y => (Bits.ofNat 64 y.size).toBytes
    pure (if a.toNat ≤ᵇ UIO_MAXIOV then .plain (.input lengths) else .value a)
  | .optional p | .perhaps p | .checked _ p => p.marshal words a x

def marshalArg (words : List U64) (x : Param × U64) : M Marshalled :=
  if x.1.isNull x.2 then pure (.value 0#64) else x.1.marshal words x.2 (x.1.buffer words x.2)

def outputs (args : List Marshalled) : List Buffer := (args.filterMap (·.out)).flatMap (·.ranges)

/-- Loose pins, once all arguments are read. -/
def pinOutputs (args : List Marshalled) : M Unit := forM (fun x => void (pinData x)) (outputs args)

/-! ## Replies -/

def OutBuffer.fits (t : OutBuffer) (result : U64) (bytes : List Byte) : Bool :=
  bytes.length ≤ᵇ totalSize t.ranges
    && (isErrno result || t.minWritten result.toNat ≤ᵇ bytes.length)
    && (!t.exact || bytes.length ≤ᵇ if isErrno result then 0 else t.minWritten result.toNat)
    && t.valid bytes

def forSignal (result : U64) : Bool :=
  [EINTR, ERESTARTSYS, ERESTARTNOINTR, ERESTARTNOHAND, ERESTART_RESTARTBLOCK].contains
    (errnoOf result)

def Result.allows (words : List U64) (result : U64) : Result → Bool
  | .zero => isErrno result || result == 0#64
  | .small => isErrno result || result.toNat <ᵇ 2 ^ 31
  | .atLeast arg =>
    isErrno result || (argNat words arg ≤ᵇ result.toNat && result.toNat <ᵇ 2 ^ 31)
  | .passing check => isErrno result || check.passes result.toBytes
  | .unsigned => isErrno result || result.toNat <ᵇ 2 ^ 32
  | .wide => true
  | .same arg => isErrno result || result.toNat == argNat words arg
  | .sameOrPages arg =>
    let most := min (argNat words arg) MAX_RW_COUNT
    isErrno result || result.toNat == most
      || (result != 0#64 && result.toNat <ᵇ most && result.toNat % pageBytes == 0)
  | .infallible r => !isErrno result && r.allows words result
  | .failsWith errors r =>
    (!isErrno result || errors.contains (errnoOf result)) && r.allows words result
  | .cutWith errors r => (forSignal result && errors.contains (errnoOf result))
    || (!forSignal result && r.allows words result)
  | .noWait r => !forSignal result && r.allows words result

def Result.refusable : Result → Bool
  | .infallible _ => false
  | _ => true

def Result.interruptible : Result → Bool
  | .infallible _ | .noWait _ => false
  | _ => true

def Check.accepts (check : Check) : Arg → Bool
  | .value v => check.passes v.toBytes
  | .input bytes => check.passes bytes
  | _ => true

/-- The call cannot succeed without the first byte of the buffer. -/
def Param.needs : Param → Bool
  | .cString | .taskName | .inStruct _ | .inSized _ | .inArray _ | .inout _ | .pollfds _
  | .outStruct _ | .outChecked _ _ | .outStrings _ _ | .outEvenOnError _ => true
  | _ => false

def Param.lacks (p : Param) (words : List U64) (arg : Arg) : Bool :=
  p.needs && (arg == .fault || (arg == .value 0#64 && (p.buffer words 0#64).size != 0))

def Arg.unlessNull (arg : Arg) (errors : List (Errno × Bool)) : List (Errno × Bool) :=
  if arg == .value 0#64 then [] else errors

/-- The errors for an argument that Linux may refuse, and whether it must. -/
def Param.refusals (words : List U64) (arg : Arg) : Param → List (Errno × Bool)
  | .optional p => arg.unlessNull (p.refusals words arg)
  | .perhaps p => (p.refusals words arg).map fun x => (x.1, false)
  | .checked check p =>
    (if check.accepts arg then [] else [(EINVAL, false)]) ++ p.refusals words arg
  | .fdSet _ => if arg == .fault then [(EFAULT, true)] else []
  | p => if p.lacks words arg then [(EFAULT, true)] else []

/-- A driver or server decides what `ioctl` needs. -/
def Signature.refusals (c : Signature) (words : List U64) (args : List Arg) : List (Errno × Bool) :=
  if c.call == .ioctl then [] else (c.params.zip args).flatMap fun x => x.1.refusals words x.2

def Signature.admits (c : Signature) (words : List U64) (args : List Marshalled)
    (allowed : U64 → Bool) : U64 → Bool :=
  let refused := c.refusals words (args.map (·.arg))
  if refused.isEmpty then allowed
  else fun result => refused.any (negErrno ·.1 == result)
    || ((isErrno result || !refused.any (·.2)) && allowed result)

def wellFormedReply (allowed : U64 → Bool) (args : List Marshalled) (a : SyscallReply) : Bool :=
  let targets := args.filterMap (·.out)
  allowed a.result && targets.length == a.outputs.length
    && ((targets.zip a.outputs).all fun x => x.1.fits a.result x.2)
    && (isErrno a.result || (args.filterMap (·.maxResult)).all (a.result.toNat ≤ᵇ ·))

def scatter (bytes : List Byte) : List Buffer → M Unit
  | [] => pure ()
  | x :: rest => do
    store x.start (bytes.take x.size)
    scatter (bytes.drop x.size) rest

def unmarshal (args : List Marshalled) (otherwise : M SyscallReply) :
    Option SyscallReply → M SyscallReply
  | none => otherwise
  | some a => do
    forM (fun x => scatter x.2 x.1.ranges) ((args.filterMap (·.out)).zip a.outputs)
    pure a

/-- Buffers may be left half written. The call is over before other processes see the thread go. -/
def replyWhenKilled (args : List Marshalled) : M SyscallReply := do
  let x ← get
  when (x.writesFiles || !x.alone) (askEvenIfDying .abandon)
  when (← chance .partialWrite) (havocAll (outputs args))
  pure ⟨negErrno EINTR, [], none⟩

/-- Ask and store the reply. Once the state is `ready`, `otherwise` may run instead. -/
abbrev askOr (call : Sysno) (allowed : U64 → Bool) (args : List Marshalled) (cut : Bool)
    (ready : State → Bool) (otherwise : M SyscallReply) : M SyscallReply := do
  let q := Request.syscall call (args.map (·.arg)) cut
  unmarshal args otherwise (← askWorld q (wellFormedReply allowed args) ready)

/-- In a dying process the reply may never come. -/
def askUninterruptibly (call : Sysno) (allowed : U64 → Bool) (args : List Marshalled) :
    M SyscallReply :=
  askOr call allowed args (cut := false) (·.dying) (replyWhenKilled args)

/-- The world hears that the process is dying, and may still reply. If it does not, a call that
waits under another mask may yet restore the old one. -/
def lastReply (i : Nat) (call : Sysno) (allowed : U64 → Bool) (args : List Marshalled) :
    M SyscallReply := do
  notify (.ending none)
  let q := Request.syscall call (args.map (·.arg)) true
  let restore := changeMask i fun t => { t with blocked := t.savedMask.getD t.blocked }
  let killed := do
    when (← chance .failsLate) (modifyState restore)
    replyWhenKilled args
  unmarshal args killed (← awaitReply q (wellFormedReply allowed args) fun _ => true)

def askInterrupted (i : Nat) (call : Sysno) (allowed : U64 → Bool) (args : List Marshalled) :
    M SyscallReply := do
  modifyState (setSigpending i)
  askOr call allowed args (cut := true) (·.dying) (lastReply i call allowed args)

def expose (i : Nat) (x : State) : State :=
  if x.tasks.length == 1 then x else updateTask i (fun t => { t with exposed := true }) x

/-- A thread with a signal due may ask the world to cut an interruptible call short. -/
def sendAndReceive (i : Nat) (c : Signature) (allowed : U64 → Bool) (args : List Marshalled) :
    M SyscallReply := do
  let interrupted := askInterrupted i c.call allowed args
  if !c.result.interruptible then askUninterruptibly c.call allowed args
  else if ((← getModifyState (expose i)).task i).sigpending then interrupted
  else askOr c.call allowed args (cut := false) (·.signalPending i) interrupted

def drainFirst (c : M SyscallReply) : M SyscallReply := do
  drain
  c

/-- A request that has no row and fills no buffer. `kept` must hold until the reply. -/
def askWhile (i : Nat) (call : Sysno) (result : Result) (kept : State → Bool) (args : List Arg) :
    M U64 := do
  let check := fun q => do
    demand (kept (← get))
    request q
  let row := Signature.lockless call result []
  let c := drainFirst (sendAndReceive i row (result.allows []) (args.map .plain))
  ofWord (← c.interpret check).result

/-- Earlier stores reach memory before the request. The call may end before that, which shows as a
reply alone: a failure or, where `Locking` allows it, any result. A lone thread with no shared
mapping that was ever writable needs no such order. -/
def drainThenSend (i : Nat) (c : Signature) (allowed : U64 → Bool) (args : List Marshalled) :
    M SyscallReply := do
  let x ← get
  let free := (x.tasks.length == 1 && c.locks != .evenAlone) || c.locks == .ifSent
  let early := fun (a : SyscallReply) =>
    wellFormedReply allowed args a && (free || isErrno a.result)
  if x.singleThreaded && !x.writesFiles then sendAndReceive i c allowed args
  else
    let a ← awaitReply (.syscall c.call (args.map (·.arg)) false) early fun _ => true
    unmarshal args (drainFirst (sendAndReceive i c allowed args)) a

/-- The order of `drainThenSend` for another request, which only a failure ends early. -/
def failOrSend (q : Request) (fails : q.Reply → Bool) (send : M (Option q.Reply)) :
    M (Option q.Reply) := do
  let x ← get
  if x.singleThreaded && !x.writesFiles then send
  else
    match ← awaitReply q fails fun _ => true with
    | some a => pure (some a)
    | none => do
      drain
      send

def Locking.drains (words : List U64) : Locking → Bool
  | .always | .ifSent | .evenAlone => true
  | .never => false
  | .unlessProbe => argNat words 1 != 0

def Raise.allows (words : List U64) (signal : Signo) : Raise → Bool
  | .sigpipe => signal == SIGPIPE
  | .sigpipeUnlessQuiet =>
    signal == SIGPIPE && !has (words.getD 3 0#64) (Bits.ofNat 64 MSG_NOSIGNAL)
  | .sigxfsz => signal == SIGXFSZ
  | .sent => signal == argNat words 1

def Signature.mayRaise (c : Signature) (words : List U64) (signal : Signo) : Bool :=
  c.raises.any (·.allows words signal)

def Signature.ask (c : Signature) (i : Nat) (words : List U64) :
    (U64 → Bool) → List Marshalled → M SyscallReply :=
  if c.locks.drains words then drainThenSend i c else sendAndReceive i c

def writtenFor (args : List Marshalled) (a : SyscallReply) (arg : Nat) : List Byte :=
  let place := ((args.take arg).filterMap (·.out)).length
  if (args[arg]?.bind (·.out)).isSome then a.outputs.getD place [] else []

/-- What the argument names to fill is in private memory that needs no more stack, and no other
argument overlaps it. -/
def State.fillsApart (x : State) (args : List Marshalled) (arg : Nat) : Bool :=
  !args[arg]?.any (·.arg == .fault) && (outputs args[arg]?.toList).all fun r =>
    (outputs (args.eraseIdx arg)).all (disjointFrom r.start r.size) && !x.unreached r
      && !(splitByPage r).any fun y => x.sharedAt y.start.toNat y.size

/-- Control data shows nothing if it may be overwritten or comes with an error. -/
def receivedFds (x : State) (args : List Marshalled) (arg : Nat) (a : SyscallReply) :
    Option (List Nat) :=
  let written := writtenFor args a arg
  let control := written.take (u64At (writtenFor args a (arg + 2)) 0).toNat
  if x.fillsApart args arg && (written.isEmpty || !isErrno a.result) then
    some (fdsInControl control control.length)
  else none

def filledFds (args : List Marshalled) (arg count : Nat) (a : SyscallReply) : Option (List Nat) :=
  let bytes := writtenFor args a arg
  if isErrno a.result then some [] else admitIf (· == 4 * count) bytes.length (fdsIn bytes)

def Arg.contents : Arg → List Byte
  | .input contents => contents
  | _ => []

/-- A number, or the first word of what is read. -/
def leadingWord (words : List U64) (args : List Marshalled) (arg : Nat) : U64 :=
  match args[arg]?.map (·.arg) with
  | some (Arg.input bytes) => u64At bytes 0
  | _ => words.getD arg 0#64

def controlRoom (words : List U64) (arg : Nat) : Nat :=
  if argNat words arg == 0 then 0 else (argNat words (arg + 1) - 16) / 4

def State.recordRoom (x : State) (args : List Marshalled) : Option Nat :=
  admitIf (x.fillsApart args) 1 (totalSize (outputs args) / 128)

def FdUse.around (i : Nat) (x : State) (words : List U64) (args : List Marshalled)
    (c : M SyscallReply) : FdUse → M SyscallReply
  | .keeps | .uses | .writes | .getsMark | .getsAccess => c
  | .returns lowest file mark =>
    givingFds i .returns 1 ((lowest.map (argNat words)).getD 0) x.fds
      (newFd (leadingWord words args) file mark)
      (fun a => some (if isErrno a.result then [] else [a.result.toNat])) c
  | .fills arg count file mark =>
    givingFds i .fills count 0 x.fds (newFd (leadingWord words args) file mark)
      (filledFds args arg count) c
  | .receives arg =>
    let room := controlRoom words arg
    let marked := has (words.getD 3 0#64) (Bits.ofNat 64 MSG_CMSG_CLOEXEC)
    let new : FdInfo := ⟨none, none, if marked then some true else none⟩
    if room == 0 then c
    else
      givingFds i .fills (min room SCM_MAX_FD + 1) 0 x.fds (fun _ _ => new)
        (receivedFds x args arg) c
  | .replaces arg mark =>
    if argNat words arg == argNat words 0 then c
    else replacingFd i (argNat words arg) x.fds (newFd (leadingWord words args) .copy mark · 0) c
  | .marks first last mark =>
    markingFds i (argNat words first) (argNat words last + 1 - argNat words first)
      (mark.value (leadingWord words args)) x.fds c
  | .closes first last =>
    closingFds i (argNat words first) (argNat words last + 1 - argNat words first) (first == last) c
  | .reads | .scatters => readingSignals i (argNat words 0) x (x.recordRoom args) c
  | .getsLimit arg => gettingFdLimit (writtenFor args · arg) c
  | .setsLimit => settingFdLimit (u64At (args.flatMap (·.arg.contents)) 0).toNat c

/-- The reply keeps the rule, if that holds for such buffers. -/
def keepingRule (x : State) (words : List U64) (args : List Marshalled) (c : M SyscallReply) :
    Option (Answered → Bool) → M SyscallReply
  | none => c
  | some rule =>
    let places := List.range args.length
    let holds := places.all (x.fillsApart args)
    let shown := fun (a : SyscallReply) =>
      Answered.mk x words (args.map (·.arg.contents)) (places.map (writtenFor args a)) a.result
    c.interpret (onReply fun a => admitIf (!holds || rule ·) (shown a))

def FdUse.placing (x : State) (words : List U64) (args : List Marshalled) :
    FdUse → Option Placing :=
  let word := leadingWord words args
  let result := fun (a : SyscallReply) => some (if isErrno a.result then [] else [a.result.toNat])
  fun
  | .returns _ .copy _ => some ⟨some (argNat words 0), none, fun _ => none, result⟩
  | .returns _ .taken _ => some ⟨none, none, fun _ => none, fun a => (result a).filter (·.isEmpty)⟩
  | .returns _ file mark => some ⟨none, none, file.fresh word (mark.flags word), result⟩
  | .fills arg count file mark =>
    some ⟨none, none, file.fresh word (mark.flags word), filledFds args arg count⟩
  | .receives arg => admitIf (· != 0) (controlRoom words arg)
    ⟨none, none, fun _ => none, receivedFds x args arg⟩
  | .replaces arg _ => admitIf (· != argNat words 0) (argNat words arg)
    ⟨some (argNat words 0), some (argNat words arg), fun _ => none, result⟩
  | _ => none

/-- A lone thread's calls are not followed if they place no file and name none in `names`. -/
def Signature.onFiles (c : Signature) (i : Nat) (x : State) (words : List U64)
    (args : List Marshalled) (bare : M SyscallReply) : M SyscallReply :=
  let view := fun y a => Answered.mk y words (args.map (·.arg.contents))
    ((List.range args.length).map (writtenFor args a)) a.result
  let fixed := x.spaceThreads.length == 1
    && !x.mapsAny (.around (words.getD 1 0#64) 8) fun frame =>
      x.shared.get frame || x.files.any (·.frames.contains frame)
  let uses := fileUses i (view x ⟨0#64, [], none⟩) fixed (x.fillsApart args 1) c.call
  let placing := c.fds.placing x words args
  let idle := uses.all fun use => x.tasks.length == 1 && (x.openFiles.names.get use.number).isNone
  if !x.lowestFds || (placing.isNone && idle) then bare
  else followingFiles i x.fds uses (placing.getD .nothing) view bare

/-- The rules about descriptors: the table, open files and promises. -/
def Signature.onTable (c : Signature) (i : Nat) (x : State) (words : List U64)
    (args : List Marshalled) (bare : M SyscallReply) : M SyscallReply :=
  let excused := fun result => c.admits words args (fun _ => false) result
    || (result == negErrno EFAULT && args.any (·.arg == .fault))
  let table := x.fds
  let apart := x.fillsApart args 1
  let promises := fun (y : State) =>
    (c.fdPromises (y.since i table) words (args.map (·.arg.contents)) excused).map
      (fun fits (a : SyscallReply) => fits a.result)
      ++ c.transferPromises (y.since i table) (argNat words 0) apart
  c.fds.around i x words args (c.onFiles i x words args (keepingPromises x promises bare))

def attrsAround (i : Nat) (x : State) (call : Sysno) (words : List U64) (args : List Marshalled)
    (c : M SyscallReply) : M SyscallReply :=
  let asked : CallView := ⟨argNat words, none, fun _ => none, fun _ => none⟩
  let shows := fun arg => argNat words arg != 0 && x.fillsApart args arg
  let output := fun a arg => admitIf shows arg (fdsIn (writtenFor args a arg))
  if (asked.uses call).isEmpty || !x.keepsIds then c else usingAttrs i call asked output c

def Signature.words (c : Signature) (registers : List U64) : List U64 :=
  (c.params.zip registers).map fun x => x.1.truncate x.2

def firstBytes (count : Nat) : List Buffer → List Buffer
  | [] => []
  | x :: rest => { x with size := min count x.size } :: firstBytes (count - x.size) rest

def lastByte (ranges : List Buffer) : List Buffer :=
  (ranges.filter (·.size != 0)).getLast?.toList.map fun x =>
    { x with start := x.start + Bits.ofNat 64 (x.size - 1), size := 1 }

/-- What the result promises, and the last byte of a longer output. `getdents64` skips up to seven
bytes after a name. -/
def Signature.filled (c : Signature) (args : List Marshalled) (a : SyscallReply) : List Buffer :=
  let skipped := if c.call == .getdents64 then 7 else 0
  ((args.filterMap (·.out)).zip a.outputs).flatMap fun x =>
    let promised := if isErrno a.result then 0 else x.1.minWritten a.result.toNat
    firstBytes (promised - skipped) x.1.ranges
      ++ if promised <ᵇ x.2.length then lastByte (firstBytes (x.2.length - skipped) x.1.ranges)
        else []

/-- Marshal, pin, ask under all rules, and raise the signal of the reply. The stack may fail to grow
to a buffer. -/
def Signature.invoke (c : Signature) (i : Nat) (x : State) (words : List U64) (allowed : U64 → Bool)
    (marshal : Param × U64 → M Marshalled) : M U64 := do
  let args ← mapM marshal (c.params.zip words)
  let grows := (c.params.zip words).any fun y => x.unreached (y.1.buffer words y.2)
  let refusals := if grows then EFAULT :: x.refusals else x.refusals
  let fits := fun result =>
    c.admits words args allowed result || (c.result.refusable && isRefusal refusals result)
  let a ← fillingFreed x.mm (outputs args) (c.filled args) do
    pinOutputs args
    when (!c.params.any Param.readsLate) unpinReads
    c.onTable i x words args (attrsAround i x c.call words args
      (keepingRule x words args (c.ask i words fits args) (replyRule c.call)))
  let target := if c.call == .kill then words.getD 0 0#64 else 0#64
  forM (raiseOnSelf i (if c.raises.contains .sent then some target else none))
    (a.signal.filter (c.mayRaise words)).toList
  pure a.result

/-! ## Bad pointers -/

def State.argMustFault (x : State) (words : List U64) (y : Param × U64) : Bool :=
  !y.1.isNull y.2 && x.bufferMustFault (y.1.buffer words y.2)

def expectFaults (i : Nat) (parts : List Buffer) (x : State) : State :=
  { x with expectedFaults := parts.map (fun r => ((x.task i).tid, r)) ++ x.expectedFaults }

/-- The parts that fault, or the others. Linux gets no further than 2 GiB into the buffer. -/
def State.partsOf (x : State) (buffer : Buffer) (faults : Bool) : List Buffer :=
  (splitByPage { buffer with size := min buffer.size (2 ^ 31) }).filter
    (x.bufferMustFault · == faults)

/-- Pages that fault must go on doing so (`expectedFaults`), and Linux may use the others. -/
def marshalFault (i : Nat) (x : State) (buffer : Buffer) (most : Option Nat) : M Marshalled := do
  let refused := x.partsOf buffer true
  modifyState (expectFaults i refused)
  growToRefused x.mm refused
  forM pinBuffer (x.partsOf buffer false)
  pure ⟨.fault, none, most⟩

/-- The largest result if the buffer faults. Some files move no data, or ignore faults. -/
def Param.mostAtFault (x : Buffer) : Param → Option Nat
  | .outCounted _ _ | .outOrCount _ _ | .outShaped _ _ | .inIovec _ | .outIovec _ => some 0
  | .inCounted _ | .outReceived _ => some x.size
  | _ => none

/-- A bad buffer may have been written in part. -/
def leaveJunk (x : State) (words : List U64) (y : Param × U64) : M Unit := do
  let buffer := y.1.buffer words y.2
  when (buffer.kind == .write && (← chance .partialWrite)) (havocAll (x.partsOf buffer false))

def Param.isInout : Param → Bool
  | .inout _ => true
  | .optional p | .perhaps p | .checked _ p => p.isInout
  | _ => false

/-- A bad `inout` buffer must fault for reading too. Other buffers may be written before the call
fails. -/
def marshalArgOrFault (i : Nat) (x : State) (words : List U64) (y : Param × U64) :
    M Marshalled := do
  if x.argMustFault words y then
    demand (!y.1.isInout || x.mustFault .read y.2)
    let buffer := y.1.buffer words y.2
    marshalFault i x buffer (y.1.mostAtFault buffer)
  else
    let arg ← marshalArg words y
    pure { arg with
      out := arg.out.map fun t => { t with exact := false, valid := fun _ => true } }

/-- Thread `i` expects the faults that it did in `x`. -/
def expectAsIn (i : Nat) (x y : State) : State :=
  let own := fun (r : U64 × Buffer) => r.1 == (x.task i).tid
  { y with expectedFaults := x.expectedFaults.filter own ++ y.expectedFaults.filter (!own ·) }

def Signature.perform (c : Signature) (i : Nat) (registers : List U64) : M U64 := do
  let x ← get
  let words := c.words registers
  let allowed := c.result.allows words
  if (c.params.zip words).any (x.argMustFault words) then
    let orFault := fun result => result == negErrno EFAULT || allowed result
    let result ← c.invoke i x words orFault (marshalArgOrFault i x words)
    forM (leaveJunk x words) ((c.params.zip words).filter (x.argMustFault words))
    modifyState (expectAsIn i x)
    pure result
  else c.invoke i x words allowed (marshalArg words)

/-- Pass a call to the world by its row. An error in the reply ends the call. -/
def external (i : Nat) (call : Sysno) (registers : List U64) : M U64 := do
  let row ← orUnmodelled (Signature.find call registers)
  ofWord (← row.perform i registers)

/-! ## Time limits -/

/-- The seconds are not negative, and the nanoseconds are less than a second. -/
def validTimespec (time : List Byte) : Bool := !(u64At time 0).msb && (u64At time 8).toNat <ᵇ 10 ^ 9

/-- Linux may copy the bytes one by one, in any order. -/
def rereadTime (a : U64) (time : List Byte) : (left : Nat) → M (List Byte)
  | .zero => pure time
  | .succ left => do
    let k := (← anyBits 4).toNat
    let byte ← readNow (a + Bits.ofNat 64 k) 1
    rereadTime a (time.take k ++ byte ++ time.drop (k + 1)) left

def pinTimespec (a : U64) : M (List Byte) := do
  failIfFaults ⟨a, 16, .read⟩
  let time ← rereadTime a (← readNow a 16) (← anyBits 4).toNat
  failIf (!validTimespec time) EINVAL
  unpinReads
  pure time

structure TimeLimit where
  (realtime absolute : Bool)
  timespec : List Byte

abbrev TimeLimit.request (d : TimeLimit) : Request := .timeout d.realtime d.absolute d.timespec

/-- A null pointer means no limit. -/
def readTimeLimit (realtime absolute : Bool) (a : U64) : M (Option TimeLimit) := do
  if a == 0#64 then pure none else return some ⟨realtime, absolute, ← pinTimespec a⟩

/-- Whether the time is up. The world keeps it. No reply is needed once the state is `ready`. -/
def waitWithTimeout (d : TimeLimit) (ready : State → Bool) : M Bool := do
  pure (← askWorld d.request (fun _ => true) ready).isSome

end X86.User.Linux
