//! The frames of HTTP/3 (RFC 9114 section 7), and what kind of stream each is
//! allowed on.
//!
//! Owns: a [`Reader`] for each stream, which takes its bytes cut anywhere,
//! hands on DATA as it comes and never keeps more than one other frame. Never
//! absorbs the order of a message's frames (`message`) or the fields inside
//! them (`qpack`).

use crate::error::ErrorCode;
use crate::quic::Side;
use crate::quic::varint::{self, TooLarge};
use crate::settings::Settings;

mod kind {
    pub const DATA: u64 = 0x00;
    pub const HEADERS: u64 = 0x01;
    pub const CANCEL_PUSH: u64 = 0x03;
    pub const SETTINGS: u64 = 0x04;
    pub const PUSH_PROMISE: u64 = 0x05;
    pub const GOAWAY: u64 = 0x07;
    pub const MAX_PUSH_ID: u64 = 0x0d;
}

/// The types of a unidirectional stream (RFC 9114 section 6.2 and RFC 9204
/// section 4.2).
mod stream_kind {
    pub const CONTROL: u64 = 0x00;
    pub const PUSH: u64 = 0x01;
    pub const QPACK_ENCODER: u64 = 0x02;
    pub const QPACK_DECODER: u64 = 0x03;
}

/// One frame with its whole payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frame {
    Data(Vec<u8>),
    /// An encoded field section, for a `qpack::Decoder`.
    Headers(Vec<u8>),
    CancelPush(u64),
    Settings(Settings),
    PushPromise { push: u64, section: Vec<u8> },
    /// From a server, the first stream that it won't answer; from a client, the
    /// first push that it won't take.
    GoAway(u64),
    MaxPushId(u64),
}

impl Frame {
    /// Appends the frame. On an error `out` is not changed.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), TooLarge> {
        let mut payload = Vec::new();
        let (kind, payload) = match self {
            Frame::Data(data) => (kind::DATA, data),
            Frame::Headers(section) => (kind::HEADERS, section),
            Frame::CancelPush(push) => (kind::CANCEL_PUSH, number(*push, &mut payload)?),
            Frame::Settings(settings) => {
                settings.encode(&mut payload)?;
                (kind::SETTINGS, &payload)
            }
            Frame::PushPromise { push, section } => {
                varint::write(*push, &mut payload)?;
                payload.extend_from_slice(section);
                (kind::PUSH_PROMISE, &payload)
            }
            Frame::GoAway(id) => (kind::GOAWAY, number(*id, &mut payload)?),
            Frame::MaxPushId(push) => (kind::MAX_PUSH_ID, number(*push, &mut payload)?),
        };
        varint::len(payload.len() as u64)?;
        varint::write(kind, out)?;
        varint::write(payload.len() as u64, out)?;
        out.extend_from_slice(payload);
        Ok(())
    }
}

fn number(value: u64, payload: &mut Vec<u8>) -> Result<&Vec<u8>, TooLarge> {
    varint::write(value, payload)?;
    Ok(payload)
}

/// What a unidirectional stream is for, from its first bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamKind {
    Control,
    /// A server's answer to this promise.
    Push(u64),
    QpackEncoder,
    QpackDecoder,
    /// Not an error: read nothing more of it (RFC 9114 section 6.2).
    Unknown(u64),
}

impl StreamKind {
    /// The kind and how many bytes it takes, or `None` to wait for more.
    pub fn read(bytes: &[u8]) -> Option<(StreamKind, usize)> {
        let mut reader = varint::Reader::new(bytes);
        let kind = match reader.varint()? {
            stream_kind::CONTROL => StreamKind::Control,
            stream_kind::PUSH => StreamKind::Push(reader.varint()?),
            stream_kind::QPACK_ENCODER => StreamKind::QpackEncoder,
            stream_kind::QPACK_DECODER => StreamKind::QpackDecoder,
            other => StreamKind::Unknown(other),
        };
        Some((kind, reader.position()))
    }

    pub fn write(&self, out: &mut Vec<u8>) -> Result<(), TooLarge> {
        match self {
            StreamKind::Control => varint::write(stream_kind::CONTROL, out),
            StreamKind::Push(push) => {
                varint::len(*push)?;
                varint::write(stream_kind::PUSH, out)?;
                varint::write(*push, out)
            }
            StreamKind::QpackEncoder => varint::write(stream_kind::QPACK_ENCODER, out),
            StreamKind::QpackDecoder => varint::write(stream_kind::QPACK_DECODER, out),
            StreamKind::Unknown(kind) => varint::write(*kind, out),
        }
    }
}

/// The unidirectional streams that a peer has opened. It may have one of each
/// kind that a connection can't go on without.
#[derive(Clone, Copy, Debug)]
pub struct PeerStreams {
    from: Side,
    control: bool,
    encoder: bool,
    decoder: bool,
}

impl PeerStreams {
    pub fn new(from: Side) -> PeerStreams {
        PeerStreams { from, control: false, encoder: false, decoder: false }
    }

    /// Notes a new stream. An error closes the connection.
    pub fn open(&mut self, kind: StreamKind) -> Result<(), ErrorCode> {
        let is_open = match kind {
            StreamKind::Control => &mut self.control,
            StreamKind::QpackEncoder => &mut self.encoder,
            StreamKind::QpackDecoder => &mut self.decoder,
            StreamKind::Push(_) if self.from == Side::Client => return Err(ErrorCode::STREAM_CREATION_ERROR),
            StreamKind::Push(_) | StreamKind::Unknown(_) => return Ok(()),
        };
        if std::mem::replace(is_open, true) { Err(ErrorCode::STREAM_CREATION_ERROR) } else { Ok(()) }
    }

    /// The end or the reset of a stream. The first three kinds have to stay
    /// open as long as the connection.
    pub fn close(&self, kind: StreamKind) -> Result<(), ErrorCode> {
        match kind {
            StreamKind::Push(_) | StreamKind::Unknown(_) => Ok(()),
            _ => Err(ErrorCode::CLOSED_CRITICAL_STREAM),
        }
    }
}

/// The three kinds of streams that carry frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Control,
    Request,
    Push,
}

/// A piece of a stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Any frame but DATA.
    Frame(Frame),
    /// A DATA frame starts, with this many bytes. It may be empty.
    DataStart(u64),
    /// Its next bytes, never none.
    Data(Vec<u8>),
}

#[derive(Debug)]
enum State {
    /// Inside a frame's type and length.
    Head,
    /// Inside a payload, with this many bytes to come.
    Data(u64),
    Skip(u64),
    Payload { kind: u64, left: usize },
}

/// Reads the frames of one stream.
#[derive(Debug)]
pub struct Reader {
    place: Place,
    from: Side,
    max_payload: usize,
    state: State,
    /// What has come of the head or the payload that `state` is in.
    partial: Vec<u8>,
    is_first: bool,
    /// The last GOAWAY, which only goes down, and MAX_PUSH_ID, which only goes up.
    go_away: Option<u64>,
    max_push: Option<u64>,
}

/// The longest type and length: two integers of 8 bytes.
const MAX_HEAD: usize = 16;

impl Reader {
    /// For what `from` sends on a stream. A frame other than DATA with more than
    /// `max_payload` bytes is refused before they come.
    pub fn new(place: Place, from: Side, max_payload: usize) -> Reader {
        Reader {
            place,
            from,
            max_payload,
            state: State::Head,
            partial: Vec::new(),
            is_first: true,
            go_away: None,
            max_push: None,
        }
    }

    /// Reads the next bytes and appends what they hold to `events`. An error
    /// closes the connection, and nothing more may be read then.
    pub fn read(&mut self, mut bytes: &[u8], events: &mut Vec<Event>) -> Result<(), ErrorCode> {
        loop {
            match &mut self.state {
                State::Head => {
                    let known = self.partial.len();
                    let more = bytes.len().min(MAX_HEAD - known);
                    self.partial.extend_from_slice(&bytes[..more]);
                    let mut reader = varint::Reader::new(&self.partial);
                    let (Some(kind), Some(len)) = (reader.varint(), reader.varint()) else {
                        return Ok(());
                    };
                    bytes = &bytes[reader.position() - known..];
                    self.partial.clear();
                    self.state = self.payload(kind, len)?;
                    if let State::Data(len) = self.state {
                        events.push(Event::DataStart(len));
                    }
                }
                State::Data(left) | State::Skip(left) => {
                    let count = usize::try_from(*left).unwrap_or(usize::MAX).min(bytes.len());
                    let (now, later) = bytes.split_at(count);
                    *left -= count as u64;
                    let is_done = *left == 0;
                    if matches!(self.state, State::Data(_)) && !now.is_empty() {
                        events.push(Event::Data(now.to_vec()));
                    }
                    bytes = later;
                    if !is_done {
                        return Ok(());
                    }
                    self.state = State::Head;
                }
                State::Payload { kind, left } => {
                    let (now, later) = bytes.split_at(bytes.len().min(*left));
                    self.partial.extend_from_slice(now);
                    *left -= now.len();
                    bytes = later;
                    if *left > 0 {
                        return Ok(());
                    }
                    let kind = *kind;
                    self.state = State::Head;
                    let payload = std::mem::take(&mut self.partial);
                    events.push(Event::Frame(self.frame(kind, payload)?));
                }
            }
        }
    }

    /// The clean end of the stream. It may not come inside a frame. The control
    /// stream has no end: see [`PeerStreams::close`].
    pub fn end(&self) -> Result<(), ErrorCode> {
        let is_between = matches!(self.state, State::Head) && self.partial.is_empty();
        if is_between { Ok(()) } else { Err(ErrorCode::FRAME_ERROR) }
    }

    /// Checks a frame by its head alone (RFC 9114 Table 1).
    fn payload(&mut self, kind: u64, len: u64) -> Result<State, ErrorCode> {
        let is_first = std::mem::replace(&mut self.is_first, false);
        let is_control = self.place == Place::Control;
        if is_control && is_first && kind != kind::SETTINGS {
            return Err(ErrorCode::MISSING_SETTINGS);
        }
        let is_allowed = match kind {
            kind::DATA | kind::HEADERS => !is_control,
            kind::SETTINGS => is_control && is_first,
            kind::CANCEL_PUSH | kind::GOAWAY => is_control,
            kind::MAX_PUSH_ID => is_control && self.from == Side::Client,
            kind::PUSH_PROMISE => self.place == Place::Request && self.from == Side::Server,
            // Those of HTTP/2 that HTTP/3 doesn't have.
            0x02 | 0x06 | 0x08 | 0x09 => false,
            _ => return Ok(State::Skip(len)),
        };
        if !is_allowed {
            return Err(ErrorCode::FRAME_UNEXPECTED);
        }
        if kind == kind::DATA {
            return Ok(State::Data(len));
        }
        let is_number = matches!(kind, kind::CANCEL_PUSH | kind::GOAWAY | kind::MAX_PUSH_ID);
        if is_number && len > 8 {
            return Err(ErrorCode::FRAME_ERROR);
        }
        let left = usize::try_from(len).ok().filter(|it| is_number || *it <= self.max_payload);
        Ok(State::Payload { kind, left: left.ok_or(ErrorCode::EXCESSIVE_LOAD)? })
    }

    fn frame(&mut self, kind: u64, payload: Vec<u8>) -> Result<Frame, ErrorCode> {
        let mut reader = varint::Reader::new(&payload);
        let frame = match kind {
            kind::HEADERS => return Ok(Frame::Headers(payload)),
            kind::SETTINGS => return Ok(Frame::Settings(Settings::decode(&payload)?)),
            kind::PUSH_PROMISE => {
                let push = reader.varint().ok_or(ErrorCode::FRAME_ERROR)?;
                Frame::PushPromise { push, section: reader.rest().to_vec() }
            }
            _ => {
                let id = reader.varint().ok_or(ErrorCode::FRAME_ERROR)?;
                match kind {
                    kind::CANCEL_PUSH => Frame::CancelPush(id),
                    kind::GOAWAY => {
                        // A server names one of the client's bidirectional streams.
                        let is_stream = id % 4 == 0;
                        if self.from == Side::Server && !is_stream || self.go_away.is_some_and(|it| id > it) {
                            return Err(ErrorCode::ID_ERROR);
                        }
                        self.go_away = Some(id);
                        Frame::GoAway(id)
                    }
                    _ => {
                        if self.max_push.is_some_and(|it| id < it) {
                            return Err(ErrorCode::ID_ERROR);
                        }
                        self.max_push = Some(id);
                        Frame::MaxPushId(id)
                    }
                }
            }
        };
        if reader.left() > 0 { Err(ErrorCode::FRAME_ERROR) } else { Ok(frame) }
    }
}
