//! What one side tells the other first on its control stream (RFC 9114 section
//! 7.2.4, RFC 9204 section 5).

use crate::error::ErrorCode;
use crate::quic::varint::{self, Reader, TooLarge};
use std::collections::BTreeSet;

const QPACK_MAX_TABLE_CAPACITY: u64 = 0x01;
const MAX_FIELD_SECTION_SIZE: u64 = 0x06;
const QPACK_BLOCKED_STREAMS: u64 = 0x07;

/// A setting that isn't sent has its default value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub qpack_max_table_capacity: u64,
    pub qpack_blocked_streams: u64,
    /// `None` is no limit, or one that wasn't told.
    pub max_field_section_size: Option<u64>,
}

impl Settings {
    /// Reads a SETTINGS frame's payload. Settings that nobody here knows are
    /// ignored, and those that only HTTP/2 has are refused.
    pub fn decode(payload: &[u8]) -> Result<Settings, ErrorCode> {
        let (mut settings, mut seen, mut reader) = (Settings::default(), BTreeSet::new(), Reader::new(payload));
        while reader.left() > 0 {
            let id = reader.varint().ok_or(ErrorCode::FRAME_ERROR)?;
            let value = reader.varint().ok_or(ErrorCode::FRAME_ERROR)?;
            if !seen.insert(id) {
                return Err(ErrorCode::SETTINGS_ERROR);
            }
            match id {
                QPACK_MAX_TABLE_CAPACITY => settings.qpack_max_table_capacity = value,
                QPACK_BLOCKED_STREAMS => settings.qpack_blocked_streams = value,
                MAX_FIELD_SECTION_SIZE => settings.max_field_section_size = Some(value),
                0x00 | 0x02..=0x05 => return Err(ErrorCode::SETTINGS_ERROR),
                _ => {}
            }
        }
        Ok(settings)
    }

    /// Appends the payload, without the settings that have their default value.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), TooLarge> {
        for (id, value, is_set) in [
            (QPACK_MAX_TABLE_CAPACITY, self.qpack_max_table_capacity, self.qpack_max_table_capacity > 0),
            (MAX_FIELD_SECTION_SIZE, self.max_field_section_size.unwrap_or(0), self.max_field_section_size.is_some()),
            (QPACK_BLOCKED_STREAMS, self.qpack_blocked_streams, self.qpack_blocked_streams > 0),
        ] {
            if is_set {
                varint::write(id, out)?;
                varint::write(value, out)?;
            }
        }
        Ok(())
    }
}
