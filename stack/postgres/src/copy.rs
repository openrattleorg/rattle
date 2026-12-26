//! COPY operations, chapter 55 of the PostgreSQL frontend/backend protocol:
//! `COPY FROM STDIN` and `COPY TO STDOUT` in text format.
//!
//! The flow. A `COPY ... TO STDOUT` statement goes out as `Parse`, `Bind`,
//! `Execute`, `Sync`, a `COPY ... FROM STDIN` statement as `Parse`, `Bind`,
//! `Execute`, `Flush` (no `Describe` in either: a COPY portal has no row
//! description). The server answers `ParseComplete`, `BindComplete`, then
//! `CopyOutResponse` for a `TO STDOUT` or `CopyInResponse` for a
//! `FROM STDIN`. A `TO STDOUT` copy continues with zero or more `CopyData`,
//! `CopyDone`, `CommandComplete` (`COPY n`) and `ReadyForQuery`; a
//! `FROM STDIN` copy continues with the client sending `CopyData` messages,
//! and ending with `CopyDone` (the server answers `CommandComplete`) or
//! aborting with `CopyFail` (the server answers an `ErrorResponse`).
//!
//! A `FROM STDIN` copy has exactly one `Sync`, the one that follows
//! `CopyDone` or `CopyFail`, and exactly one `ReadyForQuery` answers it. A
//! `Sync` right after `Execute` would be a second one: the server may fail
//! after `CopyInResponse` and before it reads any data (`COPY a_view FROM
//! STDIN` does: the check that a view cannot be copied to comes after the
//! response), and then it skips to the first `Sync` it reads, which is that
//! early one, and answers each of the two with a `ReadyForQuery`. The second
//! would stay unread, and the next statement would take it for its own.
//! `Flush` after `Execute` makes the server send what it has, which is all
//! the client needs there.
//!
//! If a copy fails in the middle, an `ErrorResponse` takes the place of the
//! rest. In a `TO STDOUT` copy its `ReadyForQuery` follows on its own (its
//! `Sync` is already sent); in a `FROM STDIN` copy the server discards what
//! it gets until a `Sync`, so the client sends its one `Sync` there and reads
//! on to `ReadyForQuery`; the same holds for an error in answer to the
//! statement itself.
//!
//! What it keeps, each with a test:
//! - Only text format is taken: the format codes of a `CopyInResponse` or
//!   `CopyOutResponse` must all be text, and `CopyBothResponse` (streaming
//!   replication) is refused.
//! - The order is checked, as in `exchange`: `CopyOutExchange` and
//!   `CopyInExchange` are state machines with no I/O.
//! - The bytes and the rows of a `COPY TO STDOUT` are limited
//!   (`max_result_bytes`, `max_rows`, rows counted by newline), and every
//!   `CopyData` from the server is bounded by `max_message` as any message
//!   is.
//! - An error in the middle of a copy is read on to `ReadyForQuery`, so the
//!   connection is in a known state; a `CopyFail` abort leaves it usable
//!   too. Before each write of a `COPY FROM STDIN`, what the server has
//!   already sent is read — a bounded amount, see `poll` — so an error in
//!   the middle stops the writes, and the client sends `Sync` before reading
//!   on (the server sends `ReadyForQuery` only in answer to it).
//! - A copy left unfinished is aborted with `CopyFail` when its guard is
//!   dropped, the way a dropped transaction rolls back.
//!
//! Not done: binary format, `COPY BOTH`, parameters in COPY statements.
//!
//! Like the rest of the crate: Rattle's Rust dialect, plain `std`.

use crate::error::{Error, ServerError};
use crate::exchange::Limits;
use crate::message::{Backend, TxStatus};
use crate::{Connection, Wire};
use std::io;
use std::time::Instant;

// ---- the messages we send ----

fn cstr(out: &mut Vec<u8>, text: &str) {
    out.extend_from_slice(text.as_bytes());
    out.push(0);
}

/// Appends one message: the type byte, the length and the body, which `fill`
/// writes.
fn message(out: &mut Vec<u8>, ty: u8, fill: impl FnOnce(&mut Vec<u8>)) -> Result<(), Error> {
    let mut body = Vec::new();
    fill(&mut body);
    let length = i32::try_from(body.len() + 4).map_err(|_| Error::TooLarge("a message to the server"))?;
    out.push(ty);
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(&body);
    Ok(())
}

/// `Parse`, `Bind`, `Execute` and `Sync` for one `COPY ... TO STDOUT`
/// statement: the unnamed statement and portal, no parameters, no `Describe`
/// (a COPY portal has no row description), no row limit. A NUL byte in the
/// SQL is refused before anything is sent. For `COPY ... FROM STDIN` see
/// [`copy_in_query`].
pub fn copy_query(sql: &str) -> Result<Vec<u8>, Error> {
    let mut out = copy_statement(sql)?;
    out.extend_from_slice(&SYNC);
    Ok(out)
}

/// `Parse`, `Bind`, `Execute` and `Flush` for one `COPY ... FROM STDIN`
/// statement: as [`copy_query`], but with `Flush` in place of `Sync`. The
/// copy's one `Sync` follows `CopyDone` or `CopyFail`.
pub fn copy_in_query(sql: &str) -> Result<Vec<u8>, Error> {
    let mut out = copy_statement(sql)?;
    out.extend_from_slice(&FLUSH);
    Ok(out)
}

/// `Parse`, `Bind` and `Execute`.
fn copy_statement(sql: &str) -> Result<Vec<u8>, Error> {
    if sql.as_bytes().contains(&0) {
        return Err(Error::BadRequest("the SQL has a NUL byte"));
    }
    let mut out = Vec::new();
    message(&mut out, b'P', |b| {
        cstr(b, ""); // the unnamed statement
        cstr(b, sql);
        b.extend_from_slice(&0i16.to_be_bytes()); // no types given: the server infers them
    })?;
    message(&mut out, b'B', |b| {
        cstr(b, ""); // the unnamed portal
        cstr(b, ""); // from the unnamed statement
        b.extend_from_slice(&0i16.to_be_bytes()); // no format codes: all values are text
        b.extend_from_slice(&0i16.to_be_bytes()); // no parameters
        b.extend_from_slice(&0i16.to_be_bytes()); // no result format codes: all text
    })?;
    message(&mut out, b'E', |b| {
        cstr(b, ""); // the unnamed portal
        b.extend_from_slice(&0i32.to_be_bytes()); // no row limit
    })?;
    Ok(out)
}

/// One `CopyData` message: the bytes of copy data, as they are. The data is
/// raw: a NUL byte inside it is fine, it has its own length.
pub fn copy_data(data: &[u8]) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    message(&mut out, b'd', |b| b.extend_from_slice(data))?;
    Ok(out)
}

/// One row in text format, for `CopyIn::write`: the fields separated by
/// tabs and ended by a line feed, `None` written as `\N`, and a backslash,
/// tab, line feed or carriage return in a value escaped, so that a value
/// cannot add a column or a row.
pub fn text_row(fields: &[Option<&str>]) -> Vec<u8> {
    let mut row = String::new();
    for (i, field) in fields.iter().enumerate() {
        if i > 0 {
            row.push('\t');
        }
        let Some(value) = field else {
            row.push_str("\\N");
            continue;
        };
        for c in value.chars() {
            match c {
                '\\' => row.push_str("\\\\"),
                '\t' => row.push_str("\\t"),
                '\n' => row.push_str("\\n"),
                '\r' => row.push_str("\\r"),
                c => row.push(c),
            }
        }
    }
    row.push('\n');
    row.into_bytes()
}

/// `CopyDone`: the copy data is complete.
pub fn copy_done() -> Vec<u8> {
    vec![b'c', 0, 0, 0, 4]
}

/// `Sync`: the server answers it with `ReadyForQuery`. Of a copy-in it is
/// the one that follows the message that ends the copy, and the only one.
const SYNC: [u8; 5] = [b'S', 0, 0, 0, 4];

/// `Flush`: the server sends what it has, and nothing else happens.
const FLUSH: [u8; 5] = [b'H', 0, 0, 0, 4];

/// `CopyFail`: aborts a `COPY ... FROM STDIN` with a message. A NUL byte in
/// the message is refused before anything is sent.
pub fn copy_fail(text: &str) -> Result<Vec<u8>, Error> {
    if text.as_bytes().contains(&0) {
        return Err(Error::BadRequest("the COPY fail message has a NUL byte"));
    }
    let mut out = Vec::new();
    message(&mut out, b'f', |b| cstr(b, text))?;
    Ok(out)
}

/// The format codes of a `CopyInResponse` or `CopyOutResponse` body: an
/// `Int8` overall format, an `Int16` column count, then an `Int16` format per
/// column (chapter 55). Only text format (0) is taken; anything else is
/// refused, and a body that is not exactly its fields is a protocol error.
pub fn check_text_formats(body: &[u8]) -> Result<(), Error> {
    if body.len() < 3 {
        return Err(Error::Protocol("a COPY response is shorter than its format codes"));
    }
    let overall = body[0];
    let n = i16::from_be_bytes([body[1], body[2]]);
    if n < 0 || body.len() != 3 + 2 * n as usize {
        return Err(Error::Protocol("a COPY response has a bad format code list"));
    }
    let binary = overall != 0 || body[3..].chunks_exact(2).any(|c| c[0] != 0 || c[1] != 0);
    if binary {
        return Err(Error::Unsupported("the COPY is in binary format; this client does text format only"));
    }
    Ok(())
}

// ---- COPY TO STDOUT: reading the answer ----

/// The data of a `COPY ... TO STDOUT` and the command tag of its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyOut {
    /// The text-format data, exactly as the server sent it.
    pub data: Vec<u8>,
    /// The command tag, such as `COPY 42`.
    pub tag: String,
}

impl CopyOut {
    /// The count in the tag (`COPY n`); `None` when the tag has no count.
    pub fn rows_affected(&self) -> Option<u64> {
        self.tag.rsplit(' ').next().and_then(|n| n.parse().ok())
    }
}

enum OutState {
    ParseComplete,
    BindComplete,
    /// `BindComplete` was read; `CopyOutResponse` is expected.
    Response,
    Data,
    /// `CopyDone` was read; `CommandComplete` is expected.
    Tag,
    /// The command is complete; only `ReadyForQuery` is left.
    Complete,
    /// An error was reported; only `ReadyForQuery` is left.
    Skipping(ServerError),
    /// Done, or failed: nothing more is taken.
    Closed,
}

/// Reading the answer to `COPY ... TO STDOUT`, as a state machine with no
/// I/O. What it keeps, each with a test:
/// - The order is checked. Data before its `CopyOutResponse`, a
///   `CommandComplete` without a `CopyDone`, a `ReadyForQuery` in the middle
///   are protocol errors.
/// - After an `ErrorResponse` the machine reads on to `ReadyForQuery`, so
///   the connection is in a known state. A fatal error ends at once.
/// - Notices, notifications and parameter changes are ignored in any state.
/// - The bytes and the rows of the data are limited.
pub struct CopyOutExchange {
    state: OutState,
    limits: Limits,
    data: Vec<u8>,
    rows: usize,
    bytes: usize,
    tag: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CopyOutOutcome {
    More,
    /// The answer is complete and the connection is at `ReadyForQuery`.
    Done(Result<CopyOut, ServerError>, TxStatus),
    /// The server said FATAL: it is closing the connection.
    Fatal(ServerError),
}

impl CopyOutExchange {
    pub fn new(limits: Limits) -> CopyOutExchange {
        CopyOutExchange { state: OutState::ParseComplete, limits, data: Vec::new(), rows: 0, bytes: 0, tag: String::new() }
    }

    pub fn on_message(&mut self, m: Backend) -> Result<CopyOutOutcome, Error> {
        match m {
            Backend::Notice(_) | Backend::Notification { .. } | Backend::ParameterStatus { .. } | Backend::NegotiateProtocolVersion => {
                return Ok(CopyOutOutcome::More);
            }
            Backend::Error(e) if e.is_fatal() => return Ok(CopyOutOutcome::Fatal(e)),
            _ => {}
        }
        let wrong = Error::Protocol("a message that does not belong at this point of a COPY TO STDOUT");
        let state = std::mem::replace(&mut self.state, OutState::Closed);
        let next = match (state, m) {
            (OutState::Skipping(e), Backend::ReadyForQuery(status)) => {
                return Ok(CopyOutOutcome::Done(Err(e), status));
            }
            (OutState::Complete, Backend::ReadyForQuery(status)) => {
                let out = CopyOut { data: std::mem::take(&mut self.data), tag: std::mem::take(&mut self.tag) };
                return Ok(CopyOutOutcome::Done(Ok(out), status));
            }
            (OutState::Closed | OutState::Skipping(_), _) => return Err(wrong),
            (_, Backend::Error(e)) => OutState::Skipping(e),
            (OutState::ParseComplete, Backend::ParseComplete) => OutState::BindComplete,
            (OutState::BindComplete, Backend::BindComplete) => OutState::Response,
            (OutState::Response, Backend::CopyOut(body)) => {
                check_text_formats(&body)?;
                OutState::Data
            }
            (OutState::Response, Backend::CopyIn(_)) => {
                return Err(Error::Unsupported("the statement is a COPY FROM STDIN; use copy_from_stdin"));
            }
            (OutState::Response, Backend::CopyBoth(_)) => {
                return Err(Error::Unsupported("COPY BOTH is streaming replication, which this client does not do"));
            }
            (OutState::Data, Backend::CopyData(bytes)) => {
                let limits = self.limits;
                self.bytes = self.bytes.checked_add(bytes.len()).filter(|&b| b <= limits.max_bytes).ok_or(Error::TooLarge("the size of the COPY data"))?;
                self.rows = self.rows.checked_add(bytes.iter().filter(|&&b| b == b'\n').count()).filter(|&r| r <= limits.max_rows).ok_or(Error::TooLarge("the number of rows in the COPY data"))?;
                self.data.extend_from_slice(&bytes);
                OutState::Data
            }
            (OutState::Data, Backend::CopyDone) => OutState::Tag,
            (OutState::Tag, Backend::CommandComplete(tag)) => {
                self.tag = tag;
                OutState::Complete
            }
            _ => return Err(wrong),
        };
        self.state = next;
        Ok(CopyOutOutcome::More)
    }
}

// ---- COPY FROM STDIN: what the server sends while we write ----

enum InState {
    /// `CopyInResponse` was received; data may be sent.
    Writing,
    /// `CopyDone` was sent; `CommandComplete` or an error is expected.
    Finishing,
    /// `CommandComplete` was read; `ReadyForQuery` is expected.
    FinishingTagged,
    /// `CopyFail` was sent; the error that answers it is expected.
    Failing,
    /// That error was read; `ReadyForQuery` is expected.
    FailingAborted,
    /// A server error ended the copy; `ReadyForQuery` is expected.
    Skipping,
    /// Done, or failed: nothing more is taken.
    Closed,
}

/// What the server sent during a `COPY ... FROM STDIN`, and what the client
/// does about it. Pure: no I/O.
#[derive(Debug, PartialEq, Eq)]
pub enum CopyInOutcome {
    /// A notice, a notification or a parameter change: ignore it.
    More,
    /// The server ended the copy with an error. Read on to `ReadyForQuery`;
    /// the connection is usable again unless the error is fatal.
    Ended(ServerError),
    /// `CommandComplete` after `CopyDone`: the copy succeeded. Read
    /// `ReadyForQuery` next; the tag carries the count (`COPY n`).
    Tagged(String),
    /// The error that answers `CopyFail`: the abort is acknowledged. Read
    /// `ReadyForQuery` next.
    Aborted,
    /// `ReadyForQuery`: the copy is over.
    Done(TxStatus),
    /// FATAL: the server is closing the connection.
    Fatal(ServerError),
}

/// The state of a `COPY ... FROM STDIN` while the server's messages are
/// read, as a machine with no I/O.
pub struct CopyInExchange {
    state: InState,
}

impl CopyInExchange {
    pub fn new() -> CopyInExchange {
        CopyInExchange { state: InState::Writing }
    }

    /// We sent `CopyDone`: from now on `CommandComplete` or an error is
    /// expected.
    pub fn copying_done(&mut self) {
        self.state = InState::Finishing;
    }

    /// We sent `CopyFail`: from now on the error that answers it is expected.
    pub fn failing(&mut self) {
        self.state = InState::Failing;
    }

    pub fn on_message(&mut self, m: Backend) -> Result<CopyInOutcome, Error> {
        match m {
            Backend::Notice(_) | Backend::Notification { .. } | Backend::ParameterStatus { .. } | Backend::NegotiateProtocolVersion => {
                return Ok(CopyInOutcome::More);
            }
            Backend::Error(e) if e.is_fatal() => return Ok(CopyInOutcome::Fatal(e)),
            _ => {}
        }
        let wrong = Error::Protocol("a message that does not belong during a COPY FROM STDIN");
        let state = std::mem::replace(&mut self.state, InState::Closed);
        match (state, m) {
            // The error that answers our `CopyFail`.
            (InState::Failing, Backend::Error(_)) => {
                self.state = InState::FailingAborted;
                Ok(CopyInOutcome::Aborted)
            }
            // A server error ends the copy, from any active phase.
            (InState::Writing | InState::Finishing, Backend::Error(e)) => {
                self.state = InState::Skipping;
                Ok(CopyInOutcome::Ended(e))
            }
            (InState::Finishing, Backend::CommandComplete(tag)) => {
                self.state = InState::FinishingTagged;
                Ok(CopyInOutcome::Tagged(tag))
            }
            (InState::Skipping | InState::FinishingTagged | InState::FailingAborted, Backend::ReadyForQuery(status)) => {
                Ok(CopyInOutcome::Done(status))
            }
            _ => Err(wrong),
        }
    }
}

// ---- the connection ----

impl Connection {
    /// Starts `COPY ... FROM STDIN` in text format: sends the statement and
    /// reads until the server is ready for data, then gives back a guard
    /// that sends the data. A server error at the start is read on to
    /// `ReadyForQuery` and the connection stays usable; a COPY in the wrong
    /// direction, or in binary format, is refused and the connection becomes
    /// unusable.
    pub fn copy_from_stdin(&mut self, sql: &str) -> Result<CopyIn<'_>, Error> {
        if self.unusable {
            return Err(Error::Unusable);
        }
        // A trigger or function in the COPY can execute LISTEN.
        self.listen_stale = true;
        match self.start_copy_in(sql) {
            Ok(()) => Ok(CopyIn { conn: self, exchange: CopyInExchange::new(), done: false }),
            Err(e) => {
                if !e.leaves_connection_usable() {
                    self.make_unusable();
                }
                Err(e)
            }
        }
    }

    /// Runs `COPY ... TO STDOUT` in text format: sends the statement and reads
    /// the whole copy, within the limits, and gives the data and the command
    /// tag. An error in the middle of the copy is read on to
    /// `ReadyForQuery`, so the connection stays usable.
    pub fn copy_to_stdout(&mut self, sql: &str) -> Result<CopyOut, Error> {
        if self.unusable {
            return Err(Error::Unusable);
        }
        // The COPY query can call a function that executes LISTEN.
        self.listen_stale = true;
        let result = self.run_copy_out(sql);
        if let Err(e) = &result && !e.leaves_connection_usable() {
            self.make_unusable();
        }
        result
    }

    /// Sends the statement of a `COPY ... FROM STDIN` and reads to its
    /// `CopyInResponse`. An error before it is read on to `ReadyForQuery`,
    /// after the `Sync` that the statement does not carry.
    fn start_copy_in(&mut self, sql: &str) -> Result<(), Error> {
        let bytes = copy_in_query(sql)?;
        let deadline = Instant::now().checked_add(self.options.timeout).ok_or(Error::BadRequest("the timeout is too long"))?;
        self.wire.write(&bytes, deadline)?;
        // 0: `ParseComplete` expected, 1: `BindComplete`, 2: the COPY response.
        let mut stage = 0;
        loop {
            let m = self.wire.read_message(deadline)?;
            match m {
                Backend::ParseComplete if stage == 0 => stage = 1,
                Backend::BindComplete if stage == 1 => stage = 2,
                Backend::Notice(_) | Backend::Notification { .. } | Backend::ParameterStatus { .. } | Backend::NegotiateProtocolVersion => {}
                Backend::CopyIn(body) if stage == 2 => {
                    check_text_formats(&body)?;
                    return Ok(());
                }
                Backend::CopyOut(_) => {
                    return Err(Error::Unsupported("the statement is a COPY TO STDOUT; use copy_to_stdout"));
                }
                Backend::CopyBoth(_) => {
                    return Err(Error::Unsupported("COPY BOTH is streaming replication, which this client does not do"));
                }
                Backend::Error(e) => {
                    if e.is_fatal() {
                        return Err(Error::Server(e));
                    }
                    // The server skips to the next `Sync` after an error, and
                    // none was sent yet: this is the copy's one.
                    self.wire.write(&SYNC, deadline)?;
                    loop {
                        let m = self.wire.read_message(deadline)?;
                        match m {
                            Backend::ReadyForQuery(status) => {
                                self.tx = status;
                                break;
                            }
                            Backend::Notice(_) | Backend::Notification { .. } | Backend::ParameterStatus { .. } | Backend::NegotiateProtocolVersion => {}
                            Backend::Error(e2) if e2.is_fatal() => return Err(Error::Server(e2)),
                            _ => return Err(Error::Protocol("a message that does not belong after the error at the start of a COPY")),
                        }
                    }
                    return Err(Error::Server(e));
                }
                _ => return Err(Error::Protocol("a message that does not belong at the start of a COPY FROM STDIN")),
            }
        }
    }

    /// Sends the statement of a `COPY ... TO STDOUT` and reads the whole
    /// answer.
    fn run_copy_out(&mut self, sql: &str) -> Result<CopyOut, Error> {
        let bytes = copy_query(sql)?;
        let deadline = Instant::now().checked_add(self.options.timeout).ok_or(Error::BadRequest("the timeout is too long"))?;
        self.wire.write(&bytes, deadline)?;
        let mut exchange = CopyOutExchange::new(Limits { max_rows: self.options.max_rows, max_bytes: self.options.max_result_bytes });
        loop {
            let m = self.wire.read_message(deadline)?;
            match exchange.on_message(m)? {
                CopyOutOutcome::More => {}
                CopyOutOutcome::Fatal(e) => return Err(Error::Server(e)),
                CopyOutOutcome::Done(result, status) => {
                    self.tx = status;
                    return result.map_err(Error::Server);
                }
            }
        }
    }
}

// ---- a COPY FROM STDIN in progress ----

/// A `COPY ... FROM STDIN` in progress, from `Connection::copy_from_stdin`.
/// Sends data with `write`, ends the copy with `finish`, or aborts it with
/// `fail`. Dropping it without either aborts it with a `CopyFail`, the way a
/// dropped transaction rolls back.
pub struct CopyIn<'a> {
    conn: &'a mut Connection,
    exchange: CopyInExchange,
    done: bool,
}

impl CopyIn<'_> {
    /// Sends one `CopyData` message. Before sending, what the server has
    /// already sent is read: a server error in the middle of the copy ends
    /// it here, and nothing more is sent.
    pub fn write(&mut self, data: &[u8]) -> Result<(), Error> {
        if self.done {
            return Err(Error::BadRequest("the copy has ended"));
        }
        let deadline = self.deadline()?;
        self.read_pending(deadline)?;
        let bytes = copy_data(data)?;
        match self.conn.wire.write(&bytes, deadline) {
            Ok(()) => Ok(()),
            Err(e) => {
                // A failed write kills the connection, and with it the copy.
                self.done = true;
                self.conn.make_unusable();
                Err(e)
            }
        }
    }

    /// `CopyDone`: the data is complete. Reads the server's answer to
    /// `ReadyForQuery` and gives the count from the command tag (`COPY n`).
    /// A server error in the middle of the copy is reported here, without
    /// `CopyDone` being sent, and the connection stays usable.
    pub fn finish(mut self) -> Result<u64, Error> {
        if self.done {
            return Err(Error::BadRequest("the copy has ended"));
        }
        let deadline = self.deadline()?;
        self.read_pending(deadline)?;
        self.exchange.copying_done();
        let result = self.send_done_and_read(deadline);
        self.done = true;
        if let Err(e) = &result && !e.leaves_connection_usable() {
            self.conn.make_unusable();
        }
        result
    }

    /// `CopyFail`: aborts the copy with a message. The server answers with an
    /// error that repeats the message and then `ReadyForQuery`; the abort is
    /// acknowledged and the connection stays usable. A server error that was
    /// already on its way is reported instead, and nothing is sent.
    pub fn fail(mut self, text: &str) -> Result<(), Error> {
        self.abort(text)
    }

    fn deadline(&self) -> Result<Instant, Error> {
        Instant::now().checked_add(self.conn.options.timeout).ok_or(Error::BadRequest("the timeout is too long"))
    }

    /// Sends `CopyFail` with `text` and reads the server's answer to
    /// `ReadyForQuery`. Manages `done` itself: it stays false only when the
    /// copy is still in progress, so that a drop aborts it.
    fn abort(&mut self, text: &str) -> Result<(), Error> {
        if self.done {
            return Err(Error::BadRequest("the copy has ended"));
        }
        let deadline = self.deadline()?;
        self.read_pending(deadline)?;
        let bytes = copy_fail(text)?;
        self.exchange.failing();
        let result = self.send_fail_and_read(&bytes, deadline);
        self.done = true;
        if let Err(e) = &result && !e.leaves_connection_usable() {
            self.conn.make_unusable();
        }
        result
    }

    /// Reads the messages the server has already sent, without waiting. A
    /// server error ends the copy: it is read on to `ReadyForQuery` and
    /// reported. Any other message that does not belong while we are sending
    /// data is a protocol error.
    fn read_pending(&mut self, deadline: Instant) -> Result<(), Error> {
        let result = self.poll_and_handle(deadline);
        if let Err(e) = &result {
            self.done = true;
            if !e.leaves_connection_usable() {
                self.conn.make_unusable();
            }
        }
        result
    }

    fn poll_and_handle(&mut self, deadline: Instant) -> Result<(), Error> {
        let polled = poll(&mut self.conn.wire, deadline)?;
        let mut at = 0;
        while at < polled.len() {
            let m = polled[at].clone();
            at += 1;
            match self.exchange.on_message(m)? {
                CopyInOutcome::More => {}
                CopyInOutcome::Ended(e) => {
                    // The server ended the copy with an error, and discards
                    // what it gets until a `Sync`; `ReadyForQuery` answers it.
                    let rest = &polled[at..];
                    self.conn.wire.write(&SYNC, deadline)?;
                    let status = self.read_to_ready(deadline, rest)?;
                    self.conn.tx = status;
                    return Err(Error::Server(e));
                }
                CopyInOutcome::Fatal(e) => return Err(Error::Server(e)),
                _ => return Err(Error::Protocol("the server ended the copy while data was being sent")),
            }
        }
        Ok(())
    }

    /// Reads on to `ReadyForQuery` after the server ended the copy: first the
    /// messages that were already polled, then the socket.
    fn read_to_ready(&mut self, deadline: Instant, mut rest: &[Backend]) -> Result<TxStatus, Error> {
        loop {
            let m = match rest.split_first() {
                Some((first, tail)) => {
                    rest = tail;
                    first.clone()
                }
                None => self.conn.wire.read_message(deadline)?,
            };
            match self.exchange.on_message(m)? {
                CopyInOutcome::More => {}
                CopyInOutcome::Done(status) => return Ok(status),
                CopyInOutcome::Fatal(e) => return Err(Error::Server(e)),
                _ => return Err(Error::Protocol("a message that does not belong after the copy ended")),
            }
        }
    }

    /// Sends `CopyDone` and reads to the end of the copy.
    fn send_done_and_read(&mut self, deadline: Instant) -> Result<u64, Error> {
        let mut bytes = copy_done();
        bytes.extend_from_slice(&SYNC);
        self.conn.wire.write(&bytes, deadline)?;
        loop {
            let m = self.conn.wire.read_message(deadline)?;
            match self.exchange.on_message(m)? {
                CopyInOutcome::More => {}
                CopyInOutcome::Tagged(tag) => {
                    let status = self.read_to_ready(deadline, &[])?;
                    self.conn.tx = status;
                    return Ok(tag.rsplit(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0));
                }
                CopyInOutcome::Ended(e) => {
                    let status = self.read_to_ready(deadline, &[])?;
                    self.conn.tx = status;
                    return Err(Error::Server(e));
                }
                CopyInOutcome::Fatal(e) => return Err(Error::Server(e)),
                _ => return Err(Error::Protocol("a message that does not belong after CopyDone")),
            }
        }
    }

    /// Sends `CopyFail` and reads to the end of the copy.
    fn send_fail_and_read(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), Error> {
        self.conn.wire.write(&[bytes, SYNC.as_slice()].concat(), deadline)?;
        loop {
            let m = self.conn.wire.read_message(deadline)?;
            match self.exchange.on_message(m)? {
                CopyInOutcome::More => {}
                CopyInOutcome::Aborted => {
                    let status = self.read_to_ready(deadline, &[])?;
                    self.conn.tx = status;
                    return Ok(());
                }
                CopyInOutcome::Fatal(e) => return Err(Error::Server(e)),
                _ => return Err(Error::Protocol("a message that does not belong after CopyFail")),
            }
        }
    }
}

impl Drop for CopyIn<'_> {
    fn drop(&mut self) {
        if self.done || !self.conn.is_usable() {
            return;
        }
        // A copy left unfinished is aborted with `CopyFail`, the way a
        // dropped transaction rolls back. If the abort cannot be completed
        // cleanly, the copy may still be in progress on the server, so the
        // connection is closed rather than handed out again.
        match self.abort("the copy was dropped without finish or fail") {
            Ok(()) => {}
            Err(e) if matches!(e, Error::Server(ref se) if !se.is_fatal()) => {
                // The server had already ended the copy with an error that
                // was read on to `ReadyForQuery`: the connection is fine.
            }
            Err(_) => self.conn.make_unusable(),
        }
    }
}

/// Reads whatever the server has already sent, without waiting, and returns
/// the complete messages in it. A partial message stays buffered for the
/// next blocking read. The read is bounded, so a server that keeps sending
/// cannot hold the caller or grow the buffer without bound: at most
/// `POLL_BUDGET` bytes are taken here — the rest stays in the decoder and on
/// the socket for the next blocking read — and the deadline is checked before
/// every read.
fn poll(wire: &mut Wire, deadline: Instant) -> Result<Vec<Backend>, Error> {
    const POLL_BUDGET: usize = 256 * 1024;
    wire.set_nonblocking(true).map_err(|e| wire.failed(e))?;
    let read = (|| -> Result<(), Error> {
        let mut chunk = [0u8; 32 * 1024];
        let mut left = POLL_BUDGET;
        while left > 0 {
            Wire::left(deadline)?; // the deadline passed: stop, and say so
            let n = left.min(chunk.len());
            match wire.read_now(&mut chunk[..n], deadline) {
                Ok(0) => return Err(Error::Io(io::ErrorKind::UnexpectedEof)),
                Ok(n) => {
                    wire.decoder.feed(&chunk[..n]);
                    left -= n;
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(wire.failed(e)),
            }
        }
        Ok(())
    })();
    let restored = wire.set_nonblocking(false).map_err(|e| wire.failed(e));
    read?;
    restored?;
    let mut out = Vec::new();
    while let Some(m) = wire.decoder.next_message()? {
        out.push(m);
    }
    Ok(out)
}
