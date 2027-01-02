//! What the application segments say about a picture: whether it is JFIF
//! (APP0), the EXIF orientation (APP1), the ICC profile (APP2, perhaps in
//! several pieces) and Adobe's colour transform flag (APP14).

use crate::Error;

/// What the application segments of a file said.
#[derive(Default)]
pub(super) struct Meta {
    /// A JFIF APP0 segment was seen, so three components are YCbCr.
    pub(super) jfif: bool,
    /// The transform flag of the first Adobe APP14 segment: 0 means the
    /// components are RGB, 1 YCbCr.
    pub(super) adobe_transform: Option<u8>,
    /// The EXIF orientation, 1 to 8, of the first EXIF segment.
    pub(super) orientation: Option<u8>,
    /// The pieces of the ICC profile: sequence number, count, bytes.
    icc: Vec<(u8, u8, Vec<u8>)>,
}

/// What starts an APP2 segment that holds a piece of an ICC profile.
pub(super) const ICC_TAG: &[u8] = b"ICC_PROFILE\0";

impl Meta {
    /// Takes note of the APPn segment `n` with these bytes (after the
    /// length). Unknown or short segments are passed over, as other readers
    /// do.
    pub(super) fn read(&mut self, n: u8, body: &[u8]) -> Result<(), Error> {
        match n {
            // libjpeg wants 14 bytes in a JFIF segment before it believes it.
            0 if body.len() >= 14 && body.starts_with(b"JFIF\0") => self.jfif = true,
            1 if self.orientation.is_none() && body.starts_with(b"Exif\0\0") => {
                self.orientation = Some(orientation(&body[6..]).unwrap_or(1));
            }
            2 if body.starts_with(ICC_TAG) => {
                let rest = &body[ICC_TAG.len()..];
                if rest.len() < 2 {
                    return Err(Error::Invalid("ICC profile piece without a number"));
                }
                self.icc.push((rest[0], rest[1], rest[2..].to_vec()));
            }
            14 if self.adobe_transform.is_none() && body.len() >= 12 && body.starts_with(b"Adobe") => {
                self.adobe_transform = Some(body[11]);
            }
            _ => {}
        }
        Ok(())
    }

    /// The ICC profile, its pieces joined in the order of their sequence
    /// numbers. Refuses pieces that disagree on how many there are, that
    /// repeat a number, or that leave one out.
    pub(super) fn icc(&mut self) -> Result<Option<Vec<u8>>, Error> {
        let Some(&(_, count, _)) = self.icc.first() else { return Ok(None) };
        if count == 0 || self.icc.len() != count as usize {
            return Err(Error::Invalid("ICC profile pieces do not add up"));
        }
        self.icc.sort_by_key(|piece| piece.0);
        let mut profile = Vec::new();
        for (i, (seq, n, bytes)) in self.icc.iter().enumerate() {
            if *n != count || *seq as usize != i + 1 {
                return Err(Error::Invalid("ICC profile pieces do not add up"));
            }
            profile.extend_from_slice(bytes);
        }
        Ok(Some(profile))
    }
}

/// The orientation tag (0x0112) of the first directory (IFD0) of the TIFF
/// structure in an EXIF segment, if it is there and is 1 to 8.
fn orientation(tiff: &[u8]) -> Option<u8> {
    let big = match tiff.get(..4)? {
        b"II*\0" => false,
        b"MM\0*" => true,
        _ => return None,
    };
    let u16_at = |at: usize| -> Option<u16> {
        let b: [u8; 2] = tiff.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if big { u16::from_be_bytes(b) } else { u16::from_le_bytes(b) })
    };
    let u32_at = |at: usize| -> Option<u32> {
        let b: [u8; 4] = tiff.get(at..at.checked_add(4)?)?.try_into().ok()?;
        Some(if big { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) })
    };
    let ifd = u32_at(4)? as usize;
    let entries = u16_at(ifd)? as usize;
    for i in 0..entries {
        let entry = ifd.checked_add(2 + i * 12)?;
        // Type 3 is SHORT; a count of 1 puts the value in the entry itself.
        if u16_at(entry)? == 0x0112 && u16_at(entry + 2)? == 3 && u32_at(entry + 4)? == 1 {
            let value = u16_at(entry + 8)?;
            return (1..=8).contains(&value).then_some(value as u8);
        }
    }
    None
}
