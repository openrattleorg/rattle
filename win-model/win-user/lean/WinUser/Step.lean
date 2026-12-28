-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Check

/-! The steps of a process, one event at a time. A call is two events, its start and its return, and
events of other threads may come between them. `../../docs/CLAIM.md` says how the events of a real
run are read. -/

namespace WinUser

inductive Event
  /-- The thread calls a function. -/
  | start (thread : Nat) (api : Api) (args : List Arg)
  /-- Its call returns. -/
  | finish (thread : Nat) (reply : Reply)
  /-- A thread starts to run. It is that of a `CreateThread` which has returned or, with `parent`,
  which that thread is still in. -/
  | begin (thread : Nat) (parent : Option Nat)
  /-- The start function of a thread returns. -/
  | leave (thread : Nat)
  deriving DecidableEq, Repr

/-- What a program did that the model does not cover. Nothing is claimed from here on. -/
inductive Undefined
  /-- No such thread, or it is still in a call. -/
  | thread
  /-- The arguments do not fit the row: a buffer of the wrong size, a value that is not covered, or a
  handle that is not open or not of the right kind. -/
  | arguments
  /-- Closing what another thread's call still uses. -/
  | handleInUse
  /-- Freeing what is not a mapping, or a block that was not lent. -/
  | notOwned
  /-- A call of Winsock before `WSAStartup`, or the last `WSACleanup` too early. -/
  | winsock
  deriving DecidableEq, Repr

/-- What Windows did that the model does not allow. -/
inductive Impossible
  | thread
  /-- The function does not return, or not this. -/
  | result
  /-- It wrote outside a buffer, or not what a success promises. -/
  | outputs
  /-- A handle, socket or mapping that is not new, or is not of a form that Windows gives. -/
  | notNew
  /-- The call had to fail and did not, or the reverse. -/
  | outcome
  /-- An answer that disagrees with an earlier one. -/
  | changed
  deriving DecidableEq, Repr

inductive Outcome
  | next (s : State)
  | undefined (why : Undefined)
  | impossible (why : Impossible)
  deriving DecidableEq, Repr

/-! ## The start of a call -/

/-- The first parameter, which is a handle or an address. -/
def firstNumber (args : List Arg) : Nat := (argNumber args 0).getD 0

/-- The change to the process at the start of the call, or what is wrong. -/
def startEffect (s : State) (args : List Arg) : Effect → Outcome
  | .closes | .closesSocket =>
    let v := firstNumber args
    if inUse v s.threads then .undefined .handleInUse else
    .next { s with
      handles := startClosing v s.handles
      standardClosed := s.standardClosed
        || (match open? v s.handles with | some h => h.kind == .standard | none => false) }
  | .frees =>
    match regionOf (firstNumber args) s.regions with
    | none => .undefined .notOwned
    | some r =>
      if r.base == firstNumber args then
        .next { s with regions := startFreeing r.base s.regions }
      else .next s
  | .takesBack =>
    if has (firstNumber args) s.loans then
      .next { s with loans := s.loans.erase (firstNumber args) }
    else .undefined .notOwned
  | .stopsWinsock =>
    if s.winsock == 0 then .undefined .winsock
    else if s.winsock == 1 && !(noSockets s.handles && !inWinsock s.threads) then .undefined .winsock
    else .next { s with winsock := s.winsock - 1 }
  /- Another thread may find the old flags or the new ones, and calls may overlap in any order, so
  the model forgets the flags that a program sets. -/
  | .setsFlags =>
    match open? (firstNumber args) s.handles with
    | some h =>
      let mask := (argNumber args 1).getD 0
      .next { s with
        handles := setFlags h.value (if mask % 2 == 1 then none else h.inherits)
          (if mask / 2 == 1 then none else h.keeps) s.handles }
    | none => .next s
  | .ends param => .next { s with ending := (argNumber args param).getD 0 :: s.ending }
  | _ => .next s

/-- Winsock is ready, or the function does not need it. -/
def winsockReady (s : State) (r : Row) : Bool :=
  r.dll != .ws2_32 || 0 < s.winsock || r.effect == .startsWinsock || r.effect == .tellsSocketError

def start (s : State) (id : Nat) (api : Api) (args : List Arg) : Outcome :=
  match thread? id s.threads with
  | none => .undefined .thread
  | some t =>
    if t.pending.isSome then .undefined .thread else
    if !paramsFit s.handles args (row api).params args then .undefined .arguments else
    if !winsockReady s (row api) then .undefined .winsock else
    match startEffect s args (row api).effect with
    | .next s' =>
      let p : Pending := { api, args, ticks := s.ticks, begun := false }
      .next { s' with threads := setThread { t with pending := some p } s'.threads }
    | other => other

/-! ## The return of a call -/

/-- What a `security` parameter says of a new handle. A row without one says nothing. -/
def inheritsBy (args : List Arg) (param : Nat) : Option Bool :=
  match at? args param with
  | some .null => some false
  | some (.bytes b) => some (number ((b.drop 16).take 4) != 0)
  | _ => none

def newHandle (value : Nat) (kind : Kind) (inherits : Option Bool) : Handle :=
  { value, kind, inherits, keeps := some false, closing := false }

/-- The process with one more handle, or `notNew`. -/
def giveHandle (s : State) (h : Handle) : Outcome :=
  match addHandle h s.handles with
  | some handles => .next { s with handles }
  | none => .impossible .notNew

def written (reply : Reply) (param : Nat) : Nat := number ((find param reply.outputs).getD [])

/-- The first answer under a key is kept, and later ones have to be the same. -/
def giveFact (s : State) (key value : Nat) : Outcome :=
  match find key s.facts with
  | none => .next { s with facts := (key, value) :: s.facts }
  | some known => if known == value then .next s else .impossible .changed

/-- What `GetStdHandle` gave. The first time, it is a handle that the program may use, unless it is
none, or may be the number of one that the program has closed. -/
def giveStandard (s : State) (key value : Nat) : Outcome :=
  match find key s.facts with
  | some known => if known == value then .next s else .impossible .changed
  | none =>
    let s := { s with facts := (key, value) :: s.facts }
    if isNoHandle value || s.standardClosed || isOpen value s.handles then .next s
    else giveHandle s { newHandle value .standard none with keeps := none }

def Known.allows (code : Nat) : Known → Bool
  | .unknown => true
  | .failure => code != 0
  | .exactly c => c == code

/-- What was known is not contradicted. -/
def agrees (known : Option Bool) (now : Bool) : Bool :=
  match known with
  | some b => b == now
  | none => true

/-- The change to the process at the return of a call that succeeded. -/
def successEffect (s : State) (t : Thread) (p : Pending) (reply : Reply) : Effect → Outcome
  | .none | .stopsWinsock | .takesBack | .setsError | .setsFlags | .polls => .next s
  | .startsWinsock => .next { s with winsock := s.winsock + 1 }
  | .opens kind security => giveHandle s (newHandle reply.result kind (inheritsBy p.args security))
  | .startsThread =>
    giveHandle { s with unborn := s.unborn + if p.begun then 0 else 1 }
      (newHandle reply.result .thread (some false))
  | .opensPipe =>
    match giveHandle s (newHandle (written reply 0) .pipe (inheritsBy p.args 2)) with
    | .next s' => giveHandle s' (newHandle (written reply 1) .pipe (inheritsBy p.args 2))
    | other => other
  | .copies =>
    match open? ((argNumber p.args 1).getD 0) s.handles with
    | some source =>
      giveHandle s (newHandle (written reply 3) source.kind (some (argNumber p.args 5 != some 0)))
    | none => .impossible .outcome
  | .closes | .closesSocket =>
    match closing? (firstNumber p.args) s.handles with
    | some _ => .next { s with handles := dropClosing (firstNumber p.args) s.handles }
    | none => .impossible .outcome
  | .tellsFlags =>
    match open? (firstNumber p.args) s.handles with
    | some h =>
      let flags := written reply 1
      if flags < 4 && agrees h.inherits (flags % 2 == 1) && agrees h.keeps (flags / 2 == 1) then .next s
      else .impossible .changed
    | none => .impossible .outcome
  | .opensSocket =>
    let inherits := if (argNumber p.args 5).getD 0 / 128 == 1 then some false else none
    giveHandle s (newHandle reply.result .socket inherits)
  | .accepts => giveHandle s (newHandle reply.result .socket none)
  | .allocates =>
    let size := roundUp pageBytes ((argNumber p.args 1).getD 0)
    match addRegion { base := reply.result, size, freeing := false } s.regions with
    | some regions => .next { s with regions }
    | none => .impossible .notNew
  | .frees =>
    if isFreeing (firstNumber p.args) s.regions then
      .next { s with regions := dropFreeing (firstNumber p.args) s.regions }
    else .impossible .outcome
  | .lends =>
    if has reply.result s.loans then .impossible .notNew
    else .next { s with loans := reply.result :: s.loans }
  | .standard => giveStandard s (firstNumber p.args) reply.result
  | .constant key => giveFact s key reply.result
  | .constantOut key =>
    if written reply 0 == 0 then .impossible .outputs else giveFact s key (written reply 0)
  | .ticks =>
    /- The clocks of two processors may differ by one tick. -/
    if p.ticks ≤ written reply 0 + 1 then .next { s with ticks := max s.ticks (written reply 0) }
    else .impossible .changed
  | .tellsError => if t.error.allows reply.result then .next s else .impossible .changed
  | .tellsSocketError => if t.socketError.allows reply.result then .next s else .impossible .changed
  | .ends _ => .impossible .result

/-- The change to the process at the return of a call that failed. -/
def failureEffect (s : State) (p : Pending) : Effect → Outcome
  /- The thread may not have run. -/
  | .startsThread => if p.begun then .impossible .outcome else .next s
  /- The socket stays open, as with `WSAEWOULDBLOCK`, so its number was not given away. -/
  | .closesSocket =>
    match closing? (firstNumber p.args) s.handles with
    | some h =>
      match addHandle { h with closing := false } (dropClosing (firstNumber p.args) s.handles) with
      | some handles => .next { s with handles }
      | none => .impossible .outcome
    | none => .impossible .outcome
  | _ => .next s

/-- What is known of the last error after a call of this row. -/
def errorAfter (r : Row) (args : List Arg) (reply : Reply) (success : Bool) : Known × Known :=
  match r.effect with
  | .tellsError => (.exactly reply.result, .unknown)
  | .tellsSocketError => (.unknown, .exactly reply.result)
  | .setsError => (.exactly (firstNumber args), .unknown)
  | _ =>
    if success || r.returns == .code then (.unknown, .unknown)
    else if r.dll == .ws2_32 then (.unknown, .failure) else (.failure, .unknown)

def finish (s : State) (id : Nat) (reply : Reply) : Outcome :=
  match thread? id s.threads with
  | none => .impossible .thread
  | some t =>
    match t.pending with
    | none => .impossible .thread
    | some p =>
      let r := row p.api
      match r.returns.reads p.args reply.result with
      | none => .impossible .result
      | some success =>
        if lacksHandle r.params p.args && !r.returns.isBad reply.result then .impossible .outcome else
        if !replyFits r p.args reply success then .impossible .outputs else
        match (if success then successEffect s t p reply r.effect else failureEffect s p r.effect) with
        | .next s' =>
          let e := errorAfter r p.args reply success
          .next { s' with
            threads := setThread { t with error := e.1, socketError := e.2, pending := none } s'.threads }
        | other => other

/-! ## Threads -/

def begin (s : State) (id : Nat) (parent : Option Nat) : Outcome :=
  if (thread? id s.threads).isSome then .impossible .thread else
  let new : Thread := { id, error := .unknown, socketError := .unknown, pending := none }
  match parent with
  | none =>
    if s.unborn == 0 then .impossible .thread
    else .next { s with unborn := s.unborn - 1, threads := new :: s.threads }
  | some parent =>
    match thread? parent s.threads with
    | none => .impossible .thread
    | some t =>
      match t.pending with
      | none => .impossible .thread
      | some p =>
        if (row p.api).effect == .startsThread && !p.begun then
          .next { s with
            threads := new :: setThread { t with pending := some { p with begun := true } } s.threads }
        else .impossible .thread

def leave (s : State) (id : Nat) : Outcome :=
  match thread? id s.threads with
  | none => .impossible .thread
  | some t =>
    if t.pending.isSome then .impossible .thread
    else .next { s with threads := dropThread id s.threads }

def step (s : State) : Event → Outcome
  | .start id api args => start s id api args
  | .finish id reply => finish s id reply
  | .begin id parent => begin s id parent
  | .leave id => leave s id

/-- Follows the events of a run until one that the model does not cover or does not allow. -/
def run (s : State) : List Event → Outcome
  | [] => .next s
  | e :: rest =>
    match step s e with
    | .next s' => run s' rest
    | other => other

/-- The process may have ended with this code. -/
def mayEndWith (s : State) (code : Nat) : Bool := has code s.ending

end WinUser
