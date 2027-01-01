//! What the decoder and the encoder share: the opcodes of RFC 6455 section
//! 5.2 and the two frame lengths that matter.

/// A frame's opcode. The ones that RFC 6455 reserves are not here: the
/// decoder refuses them, the encoder cannot write them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Opcode {
    Continuation = 0x0,
    Text = 0x1,
    Binary = 0x2,
    Close = 0x8,
    Ping = 0x9,
    Pong = 0xA,
}

impl Opcode {
    pub(crate) fn from_bits(bits: u8) -> Option<Opcode> {
        Some(match bits {
            0x0 => Opcode::Continuation,
            0x1 => Opcode::Text,
            0x2 => Opcode::Binary,
            0x8 => Opcode::Close,
            0x9 => Opcode::Ping,
            0xA => Opcode::Pong,
            _ => return None,
        })
    }

    /// Control frames have the top bit of the opcode set (section 5.5).
    pub(crate) fn is_control(self) -> bool {
        self as u8 & 0x8 != 0
    }
}

/// The most bytes in the payload of a control frame (section 5.5).
pub(crate) const MAX_CONTROL: usize = 125;
