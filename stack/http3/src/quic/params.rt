//! Transport parameters (RFC 9000 section 18), which each side sends once, in
//! the TLS extension `quic_transport_parameters`.
//!
//! Never absorbs the checks that take the handshake: whether the connection IDs
//! in them are those of its packets (section 7.3).

use super::error::{ErrorCode, TransportError};
use super::frame::MAX_STREAMS;
use super::varint::{self, Reader, TooLarge};
use super::{MAX_CONNECTION_ID, Side};
use std::collections::BTreeSet;

mod id {
    pub const ORIGINAL_DESTINATION_CONNECTION_ID: u64 = 0x00;
    pub const MAX_IDLE_TIMEOUT: u64 = 0x01;
    pub const STATELESS_RESET_TOKEN: u64 = 0x02;
    pub const MAX_UDP_PAYLOAD_SIZE: u64 = 0x03;
    pub const INITIAL_MAX_DATA: u64 = 0x04;
    pub const INITIAL_MAX_STREAM_DATA_BIDI_LOCAL: u64 = 0x05;
    pub const INITIAL_MAX_STREAM_DATA_BIDI_REMOTE: u64 = 0x06;
    pub const INITIAL_MAX_STREAM_DATA_UNI: u64 = 0x07;
    pub const INITIAL_MAX_STREAMS_BIDI: u64 = 0x08;
    pub const INITIAL_MAX_STREAMS_UNI: u64 = 0x09;
    pub const ACK_DELAY_EXPONENT: u64 = 0x0a;
    pub const MAX_ACK_DELAY: u64 = 0x0b;
    pub const DISABLE_ACTIVE_MIGRATION: u64 = 0x0c;
    pub const PREFERRED_ADDRESS: u64 = 0x0d;
    pub const ACTIVE_CONNECTION_ID_LIMIT: u64 = 0x0e;
    pub const INITIAL_SOURCE_CONNECTION_ID: u64 = 0x0f;
    pub const RETRY_SOURCE_CONNECTION_ID: u64 = 0x10;
}

/// Where a server would rather be reached after the handshake. An address and
/// port of zeros means none of that family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreferredAddress {
    pub ipv4: ([u8; 4], u16),
    pub ipv6: ([u8; 16], u16),
    pub id: Vec<u8>,
    pub reset_token: [u8; 16],
}

/// What one side told the other. A parameter that wasn't sent has the value
/// that the RFC gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    /// Only from a server.
    pub original_destination_connection_id: Option<Vec<u8>>,
    /// In milliseconds. 0 is none.
    pub max_idle_timeout: u64,
    /// Only from a server.
    pub stateless_reset_token: Option<[u8; 16]>,
    pub max_udp_payload_size: u64,
    pub initial_max_data: u64,
    pub initial_max_stream_data_bidi_local: u64,
    pub initial_max_stream_data_bidi_remote: u64,
    pub initial_max_stream_data_uni: u64,
    pub initial_max_streams_bidi: u64,
    pub initial_max_streams_uni: u64,
    pub ack_delay_exponent: u64,
    /// In milliseconds.
    pub max_ack_delay: u64,
    pub disable_active_migration: bool,
    /// Only from a server.
    pub preferred_address: Option<PreferredAddress>,
    pub active_connection_id_limit: u64,
    pub initial_source_connection_id: Option<Vec<u8>>,
    /// Only from a server.
    pub retry_source_connection_id: Option<Vec<u8>>,
}

impl Default for Params {
    fn default() -> Params {
        Params {
            original_destination_connection_id: None,
            max_idle_timeout: 0,
            stateless_reset_token: None,
            max_udp_payload_size: 65527,
            initial_max_data: 0,
            initial_max_stream_data_bidi_local: 0,
            initial_max_stream_data_bidi_remote: 0,
            initial_max_stream_data_uni: 0,
            initial_max_streams_bidi: 0,
            initial_max_streams_uni: 0,
            ack_delay_exponent: 3,
            max_ack_delay: 25,
            disable_active_migration: false,
            preferred_address: None,
            active_connection_id_limit: 2,
            initial_source_connection_id: None,
            retry_source_connection_id: None,
        }
    }
}

/// Reads what `from` sent. Each error is a TRANSPORT_PARAMETER_ERROR: a cut or
/// invalid value, a parameter sent twice, or one that `from` may not send.
/// Unknown ones are ignored, as section 7.4.2 requires.
pub fn decode(bytes: &[u8], from: Side) -> Result<Params, TransportError> {
    let bad = TransportError { code: ErrorCode::TRANSPORT_PARAMETER_ERROR, frame_type: 0 };
    let (mut params, mut seen, mut reader) = (Params::default(), BTreeSet::new(), Reader::new(bytes));
    while reader.left() > 0 {
        let id = reader.varint().ok_or(bad)?;
        let value = reader.counted().ok_or(bad)?;
        if !seen.insert(id) {
            return Err(bad);
        }
        params.set(id, value).ok_or(bad)?;
    }
    if !params.is_valid(from) {
        return Err(bad);
    }
    Ok(params)
}

/// The value as one integer, with nothing after it.
fn integer(value: &[u8]) -> Option<u64> {
    let mut reader = Reader::new(value);
    let integer = reader.varint()?;
    (reader.left() == 0).then_some(integer)
}

impl Params {
    fn set(&mut self, id: u64, value: &[u8]) -> Option<()> {
        match id {
            id::ORIGINAL_DESTINATION_CONNECTION_ID => self.original_destination_connection_id = Some(value.to_vec()),
            id::MAX_IDLE_TIMEOUT => self.max_idle_timeout = integer(value)?,
            id::STATELESS_RESET_TOKEN => self.stateless_reset_token = Some(value.try_into().ok()?),
            id::MAX_UDP_PAYLOAD_SIZE => self.max_udp_payload_size = integer(value)?,
            id::INITIAL_MAX_DATA => self.initial_max_data = integer(value)?,
            id::INITIAL_MAX_STREAM_DATA_BIDI_LOCAL => self.initial_max_stream_data_bidi_local = integer(value)?,
            id::INITIAL_MAX_STREAM_DATA_BIDI_REMOTE => self.initial_max_stream_data_bidi_remote = integer(value)?,
            id::INITIAL_MAX_STREAM_DATA_UNI => self.initial_max_stream_data_uni = integer(value)?,
            id::INITIAL_MAX_STREAMS_BIDI => self.initial_max_streams_bidi = integer(value)?,
            id::INITIAL_MAX_STREAMS_UNI => self.initial_max_streams_uni = integer(value)?,
            id::ACK_DELAY_EXPONENT => self.ack_delay_exponent = integer(value)?,
            id::MAX_ACK_DELAY => self.max_ack_delay = integer(value)?,
            id::DISABLE_ACTIVE_MIGRATION => {
                if !value.is_empty() {
                    return None;
                }
                self.disable_active_migration = true;
            }
            id::PREFERRED_ADDRESS => self.preferred_address = Some(preferred_address(value)?),
            id::ACTIVE_CONNECTION_ID_LIMIT => self.active_connection_id_limit = integer(value)?,
            id::INITIAL_SOURCE_CONNECTION_ID => self.initial_source_connection_id = Some(value.to_vec()),
            id::RETRY_SOURCE_CONNECTION_ID => self.retry_source_connection_id = Some(value.to_vec()),
            _ => {}
        }
        Some(())
    }

    /// The limits of section 18.2, and what only a server may send.
    fn is_valid(&self, from: Side) -> bool {
        let is_id = |id: &Option<Vec<u8>>| id.as_ref().is_none_or(|it| it.len() <= MAX_CONNECTION_ID);
        let is_client_free = self.original_destination_connection_id.is_none()
            && self.stateless_reset_token.is_none()
            && self.preferred_address.is_none()
            && self.retry_source_connection_id.is_none();
        self.max_udp_payload_size >= 1200
            && self.initial_max_streams_bidi <= MAX_STREAMS
            && self.initial_max_streams_uni <= MAX_STREAMS
            && self.ack_delay_exponent <= 20
            && self.max_ack_delay < 1 << 14
            && self.active_connection_id_limit >= 2
            && self.preferred_address.as_ref().is_none_or(|it| (1..=MAX_CONNECTION_ID).contains(&it.id.len()))
            && is_id(&self.original_destination_connection_id)
            && is_id(&self.initial_source_connection_id)
            && is_id(&self.retry_source_connection_id)
            && (from == Side::Server || is_client_free)
    }

    /// The bytes for `from` to send, without the parameters that have their
    /// default value. `None` if a peer would have to refuse them.
    pub fn encode(&self, from: Side) -> Option<Vec<u8>> {
        if !self.is_valid(from) {
            return None;
        }
        self.write().ok()
    }

    fn write(&self) -> Result<Vec<u8>, TooLarge> {
        let mut out = Vec::new();
        let default = Params::default();
        for (id, value, default) in [
            (id::MAX_IDLE_TIMEOUT, self.max_idle_timeout, default.max_idle_timeout),
            (id::MAX_UDP_PAYLOAD_SIZE, self.max_udp_payload_size, default.max_udp_payload_size),
            (id::INITIAL_MAX_DATA, self.initial_max_data, 0),
            (id::INITIAL_MAX_STREAM_DATA_BIDI_LOCAL, self.initial_max_stream_data_bidi_local, 0),
            (id::INITIAL_MAX_STREAM_DATA_BIDI_REMOTE, self.initial_max_stream_data_bidi_remote, 0),
            (id::INITIAL_MAX_STREAM_DATA_UNI, self.initial_max_stream_data_uni, 0),
            (id::INITIAL_MAX_STREAMS_BIDI, self.initial_max_streams_bidi, 0),
            (id::INITIAL_MAX_STREAMS_UNI, self.initial_max_streams_uni, 0),
            (id::ACK_DELAY_EXPONENT, self.ack_delay_exponent, default.ack_delay_exponent),
            (id::MAX_ACK_DELAY, self.max_ack_delay, default.max_ack_delay),
            (id::ACTIVE_CONNECTION_ID_LIMIT, self.active_connection_id_limit, default.active_connection_id_limit),
        ] {
            if value != default {
                varint::write(id, &mut out)?;
                varint::write(varint::len(value)? as u64, &mut out)?;
                varint::write(value, &mut out)?;
            }
        }
        if self.disable_active_migration {
            push(id::DISABLE_ACTIVE_MIGRATION, &[], &mut out)?;
        }
        for (id, value) in [
            (id::ORIGINAL_DESTINATION_CONNECTION_ID, &self.original_destination_connection_id),
            (id::INITIAL_SOURCE_CONNECTION_ID, &self.initial_source_connection_id),
            (id::RETRY_SOURCE_CONNECTION_ID, &self.retry_source_connection_id),
        ] {
            if let Some(value) = value {
                push(id, value, &mut out)?;
            }
        }
        if let Some(token) = &self.stateless_reset_token {
            push(id::STATELESS_RESET_TOKEN, token, &mut out)?;
        }
        if let Some(address) = &self.preferred_address {
            let mut value = address.ipv4.0.to_vec();
            value.extend_from_slice(&address.ipv4.1.to_be_bytes());
            value.extend_from_slice(&address.ipv6.0);
            value.extend_from_slice(&address.ipv6.1.to_be_bytes());
            value.push(address.id.len() as u8);
            value.extend_from_slice(&address.id);
            value.extend_from_slice(&address.reset_token);
            push(id::PREFERRED_ADDRESS, &value, &mut out)?;
        }
        Ok(out)
    }
}

fn push(id: u64, value: &[u8], out: &mut Vec<u8>) -> Result<(), TooLarge> {
    varint::write(id, out)?;
    varint::write(value.len() as u64, out)?;
    out.extend_from_slice(value);
    Ok(())
}

fn preferred_address(value: &[u8]) -> Option<PreferredAddress> {
    let mut reader = Reader::new(value);
    let ipv4 = (reader.array()?, u16::from_be_bytes(reader.array()?));
    let ipv6 = (reader.array()?, u16::from_be_bytes(reader.array()?));
    let len = reader.u8()? as usize;
    let address = PreferredAddress { ipv4, ipv6, id: reader.take(len)?.to_vec(), reset_token: reader.array()? };
    (reader.left() == 0).then_some(address)
}
