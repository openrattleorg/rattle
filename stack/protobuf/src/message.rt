// Copyright 2027 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use crate::wire::MAX_FIELD;

/// The one list used by both the writer and the schema check includes oneof cases.
#[doc(hidden)]
pub const fn valid_numbers(numbers: &[u32]) -> bool {
    let mut i = 0;
    while i < numbers.len() {
        let number = numbers[i];
        if number == 0 || number > MAX_FIELD {
            return false;
        }
        // proto3 keeps these for its implementations, and protoc refuses them. On the wire they are fields like any.
        if number >= 19_000 && number <= 19_999 {
            return false;
        }
        let mut before = 0;
        while before < i {
            if numbers[before] == number {
                return false;
            }
            before += 1;
        }
        i += 1;
    }
    true
}

/// Declare a Protocol Buffers message and its field encodings.
///
/// Ordinary fields come first, then any oneofs. Each oneof declares the enum
/// named in its `Option`. Numbers need not be in order in the declaration.
/// See the crate README for an example.
#[macro_export]
macro_rules! message {
    (
        $(#[$attr:meta])* $vis:vis struct $name:ident {
            $( $number:literal => $field:ident : $ty:ty as
                $kind:ident $($inner:ident)? $(($key:ident, $value:ident))? , )*
            $( $(#[$choice_attr:meta])* oneof $one:ident : Option<$choice:ident> {
                $( $case_number:literal => $case:ident($case_ty:ty) as $case_kind:ident ),+ $(,)?
            }, )*
        }
    ) => {
        const _: () = assert!(
            $crate::valid_numbers(&[$($number,)* $($($case_number,)*)*]),
            "field numbers must be unique, in 1..=536870911 and outside 19000..=19999"
        );

        $(#[$attr])*
        #[derive(Default)]
        $vis struct $name {
            $(pub $field: $ty,)*
            $(pub $one: Option<$choice>,)*
        }

        $(
            $(#[$choice_attr])*
            $vis enum $choice {
                $($case($case_ty),)*
            }
        )*

        impl $name {
            /// Encode this message in field number order.
            pub fn encode(&self) -> Vec<u8> {
                let mut out = Vec::new();
                $crate::field::Message::write_fields(self, &mut out);
                out
            }

            /// Decode with the default limits.
            pub fn decode(bytes: &[u8]) -> ::std::result::Result<Self, $crate::Error> {
                Self::decode_with(bytes, &$crate::Limits::default())
            }

            /// Decode with limits shared by the entire message.
            pub fn decode_with(bytes: &[u8], limits: &$crate::Limits) -> ::std::result::Result<Self, $crate::Error> {
                let mut input = $crate::wire::Reader::new(bytes);
                let mut budget = $crate::wire::Budget::new(limits);
                let mut value = Self::default();
                $crate::field::Message::merge_fields(&mut value, &mut input, &mut budget)?;
                Ok(value)
            }
        }

        impl $crate::field::Message for $name {
            fn write_fields(&self, out: &mut Vec<u8>) {
                let numbers: &mut [u32] = &mut [$($number,)* $($($case_number,)*)*];
                numbers.sort_unstable();
                for &number in numbers.iter() {
                    match number {
                        $($number => $crate::message!(@put number, &self.$field, out;
                            $kind $($inner)? $(($key, $value))?),)*
                        $($($case_number => {
                            if let Some($choice::$case(value)) = &self.$one {
                                $crate::field::put::<$crate::field::kinds::$case_kind, $case_ty>(
                                    number, value, out,
                                );
                            }
                        },)*)*
                        _ => unreachable!(),
                    }
                }
            }

            fn merge_field(
                &mut self,
                tag: $crate::wire::Tag,
                input: &mut $crate::wire::Reader<'_>,
                budget: &mut $crate::wire::Budget,
            ) -> ::std::result::Result<bool, $crate::Error> {
                match tag.number {
                    $($number => $crate::message!(@read &mut self.$field, tag, input, budget;
                        $kind $($inner)? $(($key, $value))?),)*
                    $($($case_number => {
                        if !$crate::field::accepts::<$crate::field::kinds::$case_kind, $case_ty>(tag) {
                            return Ok(false);
                        }
                        budget.item(tag.offset)?;
                        if let Some($choice::$case(value)) = &mut self.$one {
                            <$crate::field::kinds::$case_kind as $crate::field::Codec<$case_ty>>::merge(
                                value, input, budget, tag.offset,
                            )?;
                        } else {
                            let mut value = <$case_ty>::default();
                            <$crate::field::kinds::$case_kind as $crate::field::Codec<$case_ty>>::merge(
                                &mut value, input, budget, tag.offset,
                            )?;
                            self.$one = Some($choice::$case(value));
                        }
                        Ok(true)
                    },)*)*
                    _ => Ok(false),
                }
            }
        }
    };

    (@put $number:expr, $field:expr, $out:expr; optional $kind:ident) => {
        $crate::field::put_optional::<$crate::field::kinds::$kind, _>($number, $field, $out)
    };
    (@put $number:expr, $field:expr, $out:expr; message) => {
        $crate::message!(@put $number, $field, $out; optional message)
    };
    (@put $number:expr, $field:expr, $out:expr; repeated $kind:ident) => {
        $crate::field::put_repeated::<$crate::field::kinds::$kind, _>($number, $field, $out)
    };
    (@put $number:expr, $field:expr, $out:expr; map($key:ident, $value:ident)) => {
        $crate::field::put_map::<$crate::field::kinds::$key, $crate::field::kinds::$value, _, _>(
            $number, $field, $out,
        )
    };
    (@put $number:expr, $field:expr, $out:expr; $kind:ident) => {
        $crate::field::put_implicit::<$crate::field::kinds::$kind, _>($number, $field, $out)
    };

    (@read $field:expr, $tag:expr, $input:expr, $budget:expr; optional $kind:ident) => {
        $crate::field::read_optional::<$crate::field::kinds::$kind, _>($field, $tag, $input, $budget)
    };
    (@read $field:expr, $tag:expr, $input:expr, $budget:expr; message) => {
        $crate::message!(@read $field, $tag, $input, $budget; optional message)
    };
    (@read $field:expr, $tag:expr, $input:expr, $budget:expr; repeated $kind:ident) => {
        $crate::field::read_repeated::<$crate::field::kinds::$kind, _>($field, $tag, $input, $budget)
    };
    (@read $field:expr, $tag:expr, $input:expr, $budget:expr; map($key:ident, $value:ident)) => {
        $crate::field::read_map::<$crate::field::kinds::$key, $crate::field::kinds::$value, _, _>(
            $field, $tag, $input, $budget,
        )
    };
    (@read $field:expr, $tag:expr, $input:expr, $budget:expr; $kind:ident) => {
        $crate::field::read::<$crate::field::kinds::$kind, _>($field, $tag, $input, $budget)
    };
}
