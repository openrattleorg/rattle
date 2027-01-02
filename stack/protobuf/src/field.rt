// Copyright 2027 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Scalar encodings and the forms in which fields can occur.

use std::collections::BTreeMap;

use crate::wire::{self, Budget, Reader, Tag};
use crate::{Error, ErrorKind};

/// The field operations a declared message provides to the binary codec.
pub trait Message: Default {
    /// Append present fields in number order.
    fn write_fields(&self, out: &mut Vec<u8>);

    /// Returns false if this number and wire type do not name a known field.
    fn merge_field(
        &mut self, tag: Tag, input: &mut Reader<'_>, budget: &mut Budget,
    ) -> Result<bool, Error>;

    /// Merge fields from one bounded input, skipping unknown fields.
    fn merge_fields(&mut self, input: &mut Reader<'_>, budget: &mut Budget) -> Result<(), Error> {
        while !input.done() {
            let tag = input.tag()?;
            if !self.merge_field(tag, input, budget)? {
                input.skip(tag, budget)?;
            }
        }
        Ok(())
    }
}

impl<T: Message> Message for Box<T> {
    fn write_fields(&self, out: &mut Vec<u8>) {
        (**self).write_fields(out);
    }

    fn merge_field(
        &mut self, tag: Tag, input: &mut Reader<'_>, budget: &mut Budget,
    ) -> Result<bool, Error> {
        (**self).merge_field(tag, input, budget)
    }
}

/// How one value is stored and merged for a particular field encoding.
pub trait Codec<T: Default> {
    /// The wire type of a single value.
    fn wire() -> u8;
    /// Whether this value is omitted when presence is implicit.
    fn is_default(value: &T) -> bool;
    /// Write the payload of one value after its tag.
    fn write(value: &T, out: &mut Vec<u8>);
    /// Read one payload into the existing value, replacing scalars and merging messages.
    fn merge(
        value: &mut T, input: &mut Reader<'_>, budget: &mut Budget, offset: usize,
    ) -> Result<(), Error>;
}

macro_rules! varint_codec {
    ($codec:ident, $ty:ty, $value:ident => $write:expr, $bits:ident => $read:expr) => {
        pub struct $codec;

        impl Codec<$ty> for $codec {
            fn wire() -> u8 { 0 }
            fn is_default(value: &$ty) -> bool { *value == <$ty>::default() }

            fn write($value: &$ty, out: &mut Vec<u8>) {
                wire::varint($write, out);
            }

            fn merge(
                value: &mut $ty, input: &mut Reader<'_>, _: &mut Budget, _: usize,
            ) -> Result<(), Error> {
                let $bits = input.varint()?;
                *value = $read;
                Ok(())
            }
        }
    };
}

varint_codec!(Int32, i32, v => *v as i64 as u64, n => n as i32);
varint_codec!(Enumeration, i32, v => *v as i64 as u64, n => n as i32);
varint_codec!(Int64, i64, v => *v as u64, n => n as i64);
varint_codec!(Uint32, u32, v => u64::from(*v), n => n as u32);
varint_codec!(Uint64, u64, v => *v, n => n);
varint_codec!(Sint32, i32,
    v => u64::from(((*v as u32) << 1) ^ ((*v >> 31) as u32)),
    n => {
        let low = n as u32;
        ((low >> 1) as i32) ^ -((low & 1) as i32)
    }
);
varint_codec!(Sint64, i64,
    v => ((*v as u64) << 1) ^ ((*v >> 63) as u64),
    n => ((n >> 1) as i64) ^ -((n & 1) as i64)
);
varint_codec!(Bool, bool, v => u64::from(*v), n => n != 0);

macro_rules! fixed_codec {
    ($codec:ident, $ty:ty, $wire:literal, $width:literal, $value:ident => $default:expr) => {
        pub struct $codec;

        impl Codec<$ty> for $codec {
            fn wire() -> u8 { $wire }
            fn is_default($value: &$ty) -> bool { $default }

            fn write(value: &$ty, out: &mut Vec<u8>) {
                out.extend_from_slice(&value.to_le_bytes());
            }

            fn merge(
                value: &mut $ty, input: &mut Reader<'_>, _: &mut Budget, _: usize,
            ) -> Result<(), Error> {
                let mut bytes = [0; $width];
                bytes.copy_from_slice(input.take($width)?);
                *value = <$ty>::from_le_bytes(bytes);
                Ok(())
            }
        }
    };
}

fixed_codec!(Fixed32, u32, 5, 4, v => *v == 0);
fixed_codec!(Fixed64, u64, 1, 8, v => *v == 0);
fixed_codec!(Sfixed32, i32, 5, 4, v => *v == 0);
fixed_codec!(Sfixed64, i64, 1, 8, v => *v == 0);
fixed_codec!(Float, f32, 5, 4, v => v.to_bits() == 0);
fixed_codec!(Double, f64, 1, 8, v => v.to_bits() == 0);

/// The length-delimited encoding for UTF-8 strings.
pub struct Text;

impl Codec<String> for Text {
    fn wire() -> u8 { 2 }
    fn is_default(value: &String) -> bool { value.is_empty() }

    fn write(value: &String, out: &mut Vec<u8>) {
        wire::delimited(value.as_bytes(), out);
    }

    fn merge(
        value: &mut String, input: &mut Reader<'_>, _: &mut Budget, _: usize,
    ) -> Result<(), Error> {
        let bytes = input.delimited()?;
        let start = input.offset() - bytes.len();
        let text = std::str::from_utf8(bytes)
            .map_err(|e| Error { offset: start + e.valid_up_to(), kind: ErrorKind::Utf8 })?;
        *value = text.to_string();
        Ok(())
    }
}

/// The length-delimited encoding for arbitrary bytes.
pub struct Bytes;

impl Codec<Vec<u8>> for Bytes {
    fn wire() -> u8 { 2 }
    fn is_default(value: &Vec<u8>) -> bool { value.is_empty() }

    fn write(value: &Vec<u8>, out: &mut Vec<u8>) {
        wire::delimited(value, out);
    }

    fn merge(
        value: &mut Vec<u8>, input: &mut Reader<'_>, _: &mut Budget, _: usize,
    ) -> Result<(), Error> {
        *value = input.delimited()?.to_vec();
        Ok(())
    }
}

/// The length-delimited encoding for embedded messages.
pub struct Embedded;

impl<T: Message> Codec<T> for Embedded {
    fn wire() -> u8 { 2 }
    fn is_default(_: &T) -> bool { false }

    fn write(value: &T, out: &mut Vec<u8>) {
        let mut bytes = Vec::new();
        value.write_fields(&mut bytes);
        wire::delimited(&bytes, out);
    }

    fn merge(
        value: &mut T, input: &mut Reader<'_>, budget: &mut Budget, offset: usize,
    ) -> Result<(), Error> {
        let mut child = input.child(budget, offset)?;
        value.merge_fields(&mut child, budget)
    }
}

pub mod kinds {
    pub use super::{
        Bool as bool, Bytes as bytes, Double as double, Embedded as message,
        Fixed32 as fixed32, Fixed64 as fixed64, Float as float, Enumeration as enumeration,
        Int32 as int32, Int64 as int64, Sfixed32 as sfixed32, Sfixed64 as sfixed64,
        Sint32 as sint32, Sint64 as sint64, Text as string, Uint32 as uint32, Uint64 as uint64,
    };
}

/// Write a present value with its tag.
pub fn put<C: Codec<T>, T: Default>(number: u32, value: &T, out: &mut Vec<u8>) {
    wire::tag(number, C::wire(), out);
    C::write(value, out);
}

/// Write a value with implicit presence if it differs from its default.
pub fn put_implicit<C: Codec<T>, T: Default>(number: u32, value: &T, out: &mut Vec<u8>) {
    if !C::is_default(value) {
        put::<C, T>(number, value, out);
    }
}

/// Write a value if its option is present.
pub fn put_optional<C: Codec<T>, T: Default>(number: u32, value: &Option<T>, out: &mut Vec<u8>) {
    if let Some(value) = value {
        put::<C, T>(number, value, out);
    }
}

/// Write each length-delimited value separately, or pack numeric payloads together.
pub fn put_repeated<C: Codec<T>, T: Default>(number: u32, values: &[T], out: &mut Vec<u8>) {
    if values.is_empty() {
        return;
    }
    if C::wire() == 2 {
        for value in values {
            put::<C, T>(number, value, out);
        }
    } else {
        let mut packed = Vec::new();
        for value in values {
            C::write(value, &mut packed);
        }
        wire::tag(number, 2, out);
        wire::delimited(&packed, out);
    }
}

/// Whether the tag carries the wire type of one value of this encoding.
pub fn accepts<C: Codec<T>, T: Default>(tag: Tag) -> bool {
    C::wire() == tag.wire
}

/// Merge one value if the tag has the expected wire type.
pub fn read<C: Codec<T>, T: Default>(
    value: &mut T, tag: Tag, input: &mut Reader<'_>, budget: &mut Budget,
) -> Result<bool, Error> {
    if !accepts::<C, T>(tag) {
        return Ok(false);
    }
    budget.item(tag.offset)?;
    C::merge(value, input, budget, tag.offset)?;
    Ok(true)
}

/// Merge a present value, creating it on the first occurrence.
pub fn read_optional<C: Codec<T>, T: Default>(
    value: &mut Option<T>, tag: Tag, input: &mut Reader<'_>, budget: &mut Budget,
) -> Result<bool, Error> {
    if !accepts::<C, T>(tag) {
        return Ok(false);
    }
    budget.item(tag.offset)?;
    C::merge(value.get_or_insert_with(T::default), input, budget, tag.offset)?;
    Ok(true)
}

/// Charge the element budget and decode a fresh value.
fn read_new<C: Codec<T>, T: Default>(
    input: &mut Reader<'_>, budget: &mut Budget, offset: usize,
) -> Result<T, Error> {
    budget.item(offset)?;
    let mut value = T::default();
    C::merge(&mut value, input, budget, offset)?;
    Ok(value)
}

/// Append packed items or one unpacked value in the order read.
pub fn read_repeated<C: Codec<T>, T: Default>(
    values: &mut Vec<T>, tag: Tag, input: &mut Reader<'_>, budget: &mut Budget,
) -> Result<bool, Error> {
    if accepts::<C, T>(tag) {
        values.push(read_new::<C, T>(input, budget, tag.offset)?);
    } else if tag.wire == 2 {
        let mut packed = input.packed()?;
        while !packed.done() {
            let offset = packed.offset();
            let value = read_new::<C, T>(&mut packed, budget, offset).map_err(|error| {
                if error.kind == ErrorKind::Truncated {
                    Error { offset: error.offset, kind: ErrorKind::TruncatedPacked }
                } else {
                    error
                }
            })?;
            values.push(value);
        }
    } else {
        return Ok(false);
    }
    Ok(true)
}

/// Only integral, boolean and string encodings can be map keys.
pub trait KeyCodec<T: Default>: Codec<T> {}

macro_rules! keys {
    ($( $codec:ident : $ty:ty ),* $(,)?) => {
        $(impl KeyCodec<$ty> for $codec {})*
    };
}

keys! {
    Int32: i32, Int64: i64, Uint32: u32, Uint64: u64, Sint32: i32, Sint64: i64,
    Fixed32: u32, Fixed64: u64, Sfixed32: i32, Sfixed64: i64, Bool: bool, Text: String,
}

/// Write map entries in the map's key order.
pub fn put_map<KC: KeyCodec<K>, VC: Codec<V>, K: Default + Ord, V: Default>(
    number: u32, values: &BTreeMap<K, V>, out: &mut Vec<u8>,
) {
    for (key, value) in values {
        let mut entry = Vec::new();
        put_implicit::<KC, K>(1, key, &mut entry);
        put_implicit::<VC, V>(2, value, &mut entry);
        wire::tag(number, 2, out);
        wire::delimited(&entry, out);
    }
}

/// Read and insert an entry, replacing the value of a key already in the map.
pub fn read_map<KC: KeyCodec<K>, VC: Codec<V>, K: Default + Ord, V: Default>(
    values: &mut BTreeMap<K, V>, tag: Tag, input: &mut Reader<'_>, budget: &mut Budget,
) -> Result<bool, Error> {
    if tag.wire != 2 {
        return Ok(false);
    }
    budget.item(tag.offset)?;
    let mut entry = input.child(budget, tag.offset)?;
    let mut key = K::default();
    let mut value = V::default();
    while !entry.done() {
        let part = entry.tag()?;
        let known = match part.number {
            1 => read::<KC, K>(&mut key, part, &mut entry, budget)?,
            2 => read::<VC, V>(&mut value, part, &mut entry, budget)?,
            _ => false,
        };
        if !known {
            entry.skip(part, budget)?;
        }
    }
    values.insert(key, value);
    Ok(true)
}
