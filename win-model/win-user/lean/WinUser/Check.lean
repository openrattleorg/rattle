-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.State

/-! Whether the arguments of a call and the reply to it fit the row. -/

namespace WinUser

/-! ## What the program owes -/

def argNumber (args : List Arg) (param : Nat) : Option Nat :=
  match at? args param with
  | some (.num v) => some v
  | _ => none

/-- The 32-bit number that is in memory for a parameter before the call. -/
def argPointed (args : List Arg) (param : Nat) : Option Nat :=
  match at? args param with
  | some (.cell bytes) => if bytes.length == 4 then some (number bytes) else none
  | _ => none

def Extent.bytes (args : List Arg) : Extent → Option Nat
  | .fixed n => some n
  | .items param itemBytes => (argNumber args param).map (· * itemBytes)
  | .pointed param => argPointed args param

def Extent.isFixed : Extent → Bool
  | .fixed _ => true
  | _ => false

def Need.accepts : Need → Kind → Bool
  | .io, .file | .io, .pipe | .io, .standard => true
  | .kernel, k => k != .socket
  | .timer, .timer => true
  | .waitable, .timer | .waitable, .thread => true
  | .socket, .socket => true
  | .any, _ => true
  | _, _ => false

/-- No handle: what `std` passes for a standard stream that the process does not have. -/
def isNoHandle (value : Nat) : Bool := value == 0 || value == ones64

def handleFits (handles : List Handle) (need : Need) (value : Nat) : Bool :=
  match open? value handles with
  | some h => need.accepts h.kind
  | none => need == .io && isNoHandle value

/-- A parameter that must be a file has no handle, so the call has to fail. -/
def lacksHandle : List Param → List Arg → Bool
  | .handle .io :: params, .num v :: args => isNoHandle v || lacksHandle params args
  | _ :: params, _ :: args => lacksHandle params args
  | _, _ => false

/-- Each entry of `WSAPoll` names an open socket or is to be skipped. -/
def allSockets (handles : List Handle) : List Nat → Bool
  | [] => true
  | v :: rest => handleFits handles .socket v && allSockets handles rest

def paramFits (handles : List Handle) (args : List Arg) : Param → Arg → Bool
  | .below limit, .num v => v < limit
  | .oneOf values, .num v => has v values
  | .flags mask, .num v => within 32 v mask
  | .null, .null => true
  | .address, .num v => 0 < v && v < top64
  | .handle need, .num v => handleFits handles need v
  | .security, .null => true
  /- Its length, then no descriptor, then a `BOOL`. -/
  | .security, .bytes b =>
    b.length == 24 && areBytes b && number (b.take 4) == 24 && number ((b.drop 8).take 8) == 0
  | .text, .bytes b => areBytes b && isText b
  | .reads size _, .bytes b => size.bytes args == some b.length && areBytes b
  | .reads size optional, .null => optional && (size.isFixed || size.bytes args == some 0)
  | .writes size _ _, .room n => size.bytes args == some n
  | .writes _ _ optional, .null => optional
  | .updates size _ _, .cell b => size.bytes args == some b.length && areBytes b
  | .updates _ _ optional, .null => optional
  | .polled param, .cell b =>
    (argNumber args param).map (· * 16) == some b.length && areBytes b
      && allSockets handles (handlesIn.sockets b.length b)
  | _, _ => false

def paramsFit (handles : List Handle) (all : List Arg) : List Param → List Arg → Bool
  | [], [] => true
  | p :: params, a :: args => paramFits handles all p a && paramsFit handles all params args
  | _, _ => false

/-! ## What Windows owes -/

/-- Whether the call succeeded, or none if the function cannot answer this. -/
def Returns.reads (args : List Arg) (result : Nat) : Returns → Option Bool
  | .nothing => some true
  | .never => none
  | .any limit => if result < limit then some true else none
  | .nonzero limit => if 0 < result && result < limit then some true else none
  | .unless limit bad =>
    if result == bad then some false else if result < limit then some true else none
  | .among values bad =>
    if has result values then some true else if result == bad then some false else none
  | .count param bad =>
    if result == bad then some false else
    match argNumber args param with
    | some n => if result ≤ n then some true else none
    | none => none
  | .code => if result == 0 then some true else if result < top32 then some false else none
  | .wait param =>
    if result == 0 then some true
    else if result == 258 then (if argNumber args param == some ones32 then none else some true)
    else if result == ones32 then some false else none

/-- The answer that means a failure, or that nothing is known (`FILE_TYPE_UNKNOWN`). -/
def Returns.isBad (result : Nat) : Returns → Bool
  | .unless _ bad | .among _ bad | .count _ bad => result == bad
  | _ => false

/-- The size of a class of `GetFileInformationByHandleEx`: the four times and the attributes
(`FILE_BASIC_INFO`), the sizes (`FILE_STANDARD_INFO`), the attributes and tag, or, for a listing of
a folder, the fixed part of its first entry. -/
def infoBytes : Nat → Nat
  | 0 => 40
  | 1 => 24
  | 9 => 8
  | 10 => 104
  | _ => 0

/-- What a success wrote for a parameter fits this. `size` is that of the buffer. -/
def Fill.fits (args : List Arg) (reply : Reply) (size : Nat) (written : List Nat) : Fill → Bool
  | .whole => written.length == size
  | .first bytes => bytes ≤ written.length
  | .counted param itemBytes =>
    match find param reply.outputs with
    | some count => number count * itemBytes ≤ written.length
    | none => false
  | .result => reply.result ≤ written.length
  | .text param =>
    match argNumber args param with
    | some room =>
      room ≤ reply.result || textLength written == some reply.result
    | none => false
  | .atMost param =>
    match argNumber args param with
    | some limit => written.length == size && number written ≤ limit
    | none => false
  | .info param =>
    match argNumber args param with
    | some c => infoBytes c ≤ written.length
    | none => false
  | .perhaps => true

/-- `WSAPoll` left the socket and `events` of each entry, and counted those with a `revents`. It
marks an entry to skip as `POLLNVAL` and does not count it. -/
def polledFits : Nat → List Nat → List Nat → Option Nat
  | 0, _, _ => none
  | fuel + 1, before, after =>
    if before.isEmpty then (if after.isEmpty then some 0 else none) else
    if before.take 10 == after.take 10 && 16 ≤ after.length then
      (polledFits fuel (before.drop 16) (after.drop 16)).map
        (· + if number ((after.drop 10).take 2) == 0 || number (before.take 8) == ones64 then 0 else 1)
    else none

/-- The bytes that a call may write for a parameter are in the buffer and, after a success, as the
row says. -/
def outputFits (args : List Arg) (reply : Reply) (success : Bool) (param : Param) (arg : Arg)
    (written : Option (List Nat)) : Bool :=
  match param, arg with
  | .writes _ fill _, .room size => filled fill size
  | .updates _ fill _, .cell b => filled fill b.length
  | .polled _, .cell b =>
    match written with
    | none => !success
    | some w =>
      w.length ≤ b.length && areBytes w
        && (!success || polledFits (b.length + 1) b w == some reply.result)
  | _, _ => written.isNone
where
  filled (fill : Fill) (size : Nat) : Bool :=
    let w := written.getD []
    w.length ≤ size && areBytes w && (!success || fill.fits args reply size w)

def outputsFit (all : List Arg) (reply : Reply) (success : Bool) (index : Nat) :
    List Param → List Arg → Bool
  | p :: params, a :: args =>
    outputFits all reply success p a (find index reply.outputs)
      && outputsFit all reply success (index + 1) params args
  | _, _ => true

/-- No output is for a parameter that the call does not have. -/
def outputsNamed (count : Nat) : List (Nat × List Nat) → Bool
  | [] => true
  | (param, _) :: rest => param < count && outputsNamed count rest

def behindFits (success : Bool) (bytes : List Nat) : Behind → Bool
  | .nothing => bytes.isEmpty
  | .text => areBytes bytes && isText bytes
  | .environment =>
    if success then areBytes bytes && isEnvironment (bytes.length + 1) bytes else bytes.isEmpty

def replyFits (r : Row) (args : List Arg) (reply : Reply) (success : Bool) : Bool :=
  outputsFit args reply success 0 r.params args && outputsNamed r.params.length reply.outputs
    && behindFits success reply.behind r.behind

end WinUser
