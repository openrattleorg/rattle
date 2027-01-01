//! QPACK: RFC 9204 Appendix B on both sides, each rule, and two peers whose
//! streams arrive late and in any order.

use super::{Numbers, unhex};
use crate::error::ErrorCode;
use crate::qpack::static_table::STATIC_TABLE;
use crate::qpack::table::Table;
use crate::qpack::{Decoder, Encoder, Header, Section};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const FAILED: ErrorCode = ErrorCode::QPACK_DECOMPRESSION_FAILED;
const ENCODER_STREAM: ErrorCode = ErrorCode::QPACK_ENCODER_STREAM_ERROR;
const DECODER_STREAM: ErrorCode = ErrorCode::QPACK_DECODER_STREAM_ERROR;

fn field(name: &str, value: &str) -> Header {
    Header::new(name.as_bytes(), value.as_bytes())
}

fn encoded(encoder: &mut Encoder, stream: u64, fields: &[Header]) -> Vec<u8> {
    let mut out = Vec::new();
    encoder.encode(stream, fields, &mut out);
    out
}

/// Both sides of Appendix B, in one conversation.
#[test]
fn the_conversation_of_appendix_b_is_the_same_byte_for_byte() {
    let mut encoder = Encoder::new(false);
    let mut decoder = Decoder::new(220, 1, 10_000);
    let state = |table: &Table| (table.dropped(), table.inserted(), table.size());

    // B.1
    let index = [field(":path", "/index.html")];
    let section = encoded(&mut encoder, 0, &index);
    assert_eq!(section, unhex("0000 510b 2f69 6e64 6578 2e68 746d 6c"));
    assert_eq!(decoder.decode(0, &section), Ok(Section::Fields(index.to_vec())));
    assert_eq!((encoder.take_output(), decoder.take_output()), (vec![], vec![]));

    // B.2
    encoder.start(220, 1, 4096);
    let fields = [field(":authority", "www.example.com"), field(":path", "/sample/path")];
    let section = encoded(&mut encoder, 4, &fields);
    let instructions = encoder.take_output();
    assert_eq!(
        instructions,
        unhex("3fbd01 c00f 7777 772e 6578 616d 706c 652e 636f 6d c10c 2f73 616d 706c 652f 7061 7468")
    );
    assert_eq!(section, unhex("0381 10 11"));
    assert_eq!(decoder.decode(4, &section), Ok(Section::Blocked(2)));
    decoder.read_encoder_stream(&instructions).unwrap();
    assert_eq!(decoder.decode(4, &section), Ok(Section::Fields(fields.to_vec())));
    assert_eq!((state(encoder.table()), state(decoder.table())), ((0, 2, 106), (0, 2, 106)));
    let acknowledgment = decoder.take_output();
    assert_eq!(acknowledgment, unhex("84"));
    encoder.read_decoder_stream(&acknowledgment).unwrap();

    // B.3
    assert!(encoder.insert(b"custom-key", b"custom-value"));
    let instructions = encoder.take_output();
    assert_eq!(instructions, unhex("4a63 7573 746f 6d2d 6b65 790c 6375 7374 6f6d 2d76 616c 7565"));
    decoder.read_encoder_stream(&instructions).unwrap();
    let increment = decoder.take_output();
    assert_eq!(increment, unhex("01"));
    encoder.read_decoder_stream(&increment).unwrap();
    assert_eq!((state(encoder.table()), state(decoder.table())), ((0, 3, 160), (0, 3, 160)));

    // B.4
    assert!(encoder.insert(b":authority", b"www.example.com"));
    let late = encoder.take_output();
    assert_eq!(late, unhex("02"));
    let fields = [field(":authority", "www.example.com"), field(":path", "/"), field("custom-key", "custom-value")];
    let section = encoded(&mut encoder, 8, &fields);
    assert_eq!(section, unhex("0500 80 c1 81"));
    assert_eq!(decoder.decode(8, &section), Ok(Section::Blocked(4)));
    decoder.cancel(8);
    let cancellation = decoder.take_output();
    assert_eq!(cancellation, unhex("48"));
    encoder.read_decoder_stream(&cancellation).unwrap();
    decoder.read_encoder_stream(&late).unwrap();
    assert_eq!((state(encoder.table()), state(decoder.table())), ((0, 4, 217), (0, 4, 217)));

    // B.5
    assert!(encoder.insert(b"custom-key", b"custom-value2"));
    let instructions = encoder.take_output();
    assert_eq!(instructions, unhex("810d 6375 7374 6f6d 2d76 616c 7565 32"));
    decoder.read_encoder_stream(&instructions).unwrap();
    assert_eq!((state(encoder.table()), state(decoder.table())), ((1, 5, 215), (1, 5, 215)));
}

#[test]
fn every_static_field_takes_one_index_and_comes_back() {
    let mut encoder = Encoder::new(true);
    let mut decoder = Decoder::new(0, 0, 10_000);
    for (at, (name, value)) in STATIC_TABLE.iter().enumerate() {
        let fields = vec![Header::new(name, value)];
        let section = encoded(&mut encoder, 0, &fields);
        let expected = if at < 63 { vec![0, 0, 0xc0 | at as u8] } else { vec![0, 0, 0xff, at as u8 - 63] };
        assert_eq!(section, expected);
        assert_eq!(decoder.decode(0, &section), Ok(Section::Fields(fields)));
    }
    // One past the end of it.
    assert_eq!(decoder.decode(0, &unhex("0000 ff24")), Err(FAILED));
    assert_eq!(decoder.decode(0, &unhex("0000 5f54 00")), Err(FAILED));
}

#[test]
fn the_required_insert_count_wraps_as_in_section_4_5_1_1() {
    let mut decoder = Decoder::new(100, 0, 1000);
    decoder.read_encoder_stream(&unhex("3f45")).unwrap();
    for _ in 0..10 {
        decoder.read_encoder_stream(&unhex("4161 00")).unwrap();
    }
    let required: Vec<_> = (0..8).map(|it| decoder.required(it)).collect();
    // The RFC's example is 4, which stands for 9.
    let expected = [Some(0), Some(12), Some(13), Some(8), Some(9), Some(10), Some(11), None];
    assert_eq!(required, expected);
    // Near the start, a count that would be 0 or less stands for nothing.
    let new = Decoder::new(100, 0, 1000);
    let required: Vec<_> = (0..8).map(|it| new.required(it)).collect();
    assert_eq!(required, [Some(0), None, Some(1), Some(2), Some(3), None, None, None]);
}

/// A decoder with two entries of 34 bytes, `a` = `b` and `c` = `d`.
fn with_two(max_capacity: u64) -> Decoder {
    let mut decoder = Decoder::new(max_capacity, 0, 1000);
    decoder.read_encoder_stream(&unhex("3f45 4161 0162 4163 0164")).unwrap();
    decoder
}

#[test]
fn field_lines_refer_before_and_after_the_base() {
    let mut decoder = with_two(100);
    let (a, c) = (field("a", "b"), field("c", "d"));
    let x = |name: &str, sensitive| Header { sensitive, ..field(name, "x") };
    for (section, fields) in [
        // Base 2 and 0 with a count of 2, then base 1.
        ("0300 80 81", vec![c.clone(), a.clone()]),
        ("0381 10 11", vec![a.clone(), c.clone()]),
        ("0380 80 10", vec![a, c]),
        // Names of entries, before and after the base, sensitive or not.
        ("0300 40 0178 61 0178", vec![x("c", false), x("a", true)]),
        ("0381 00 0178 09 0178", vec![x("a", false), x("c", true)]),
        // Names in full and from the static table.
        ("0000 21 7a 0178 31 7a 0178", vec![x("z", false), x("z", true)]),
        ("0000 52 0178 72 0178", vec![x("age", false), x("age", true)]),
        ("0000", vec![]),
    ] {
        assert_eq!(decoder.decode(0, &unhex(section)), Ok(Section::Fields(fields)), "{section}");
    }
}

#[test]
fn bad_field_sections_close_the_connection() {
    for section in [
        // Cut in the prefix, an index, a name and a value.
        "", "00", "0000 ff", "0000 23 7a", "0000 21 7a 05 78",
        // A count that no encoder sends, and a base below 0.
        "0700", "0382",
        // An entry at the count, one before the first and one after the last.
        "0200 10", "0300 82", "0381 12", "0381 02 00",
        // Padding of a Huffman string that isn't all ones.
        "0000 21 7a 8100",
        // An integer that never ends.
        "0000 ffffffffffffffffffffffffffff",
    ] {
        assert_eq!(with_two(100).decode(0, &unhex(section)), Err(FAILED), "{section}");
    }
    // An entry that was dropped.
    let mut decoder = with_two(100);
    decoder.read_encoder_stream(&unhex("4165 0166")).unwrap();
    assert_eq!(decoder.decode(0, &unhex("0200 80")), Err(FAILED));
    assert_eq!(decoder.decode(0, &unhex("0300 80")), Ok(Section::Fields(vec![field("c", "d")])));
}

#[test]
fn bad_encoder_instructions_close_the_connection() {
    for instruction in [
        // More capacity than allowed, and an entry that doesn't fit.
        "3f46", "4161 7f00",
        // The next index of the static table and of ours, by name and by Duplicate.
        "ff24 00", "82 00", "02",
        // A name that is longer than the table, before it arrives.
        "5f46",
        // A Huffman string with bad padding.
        "4161 8100",
    ] {
        assert_eq!(with_two(100).read_encoder_stream(&unhex(instruction)), Err(ENCODER_STREAM), "{instruction}");
    }
    // Before a capacity is set, the table takes nothing.
    assert_eq!(Decoder::new(100, 0, 1000).read_encoder_stream(&unhex("4000")), Err(ENCODER_STREAM));
    let mut decoder = with_two(100);
    // A lower capacity drops the oldest, and 0 drops all.
    decoder.read_encoder_stream(&unhex("3f05")).unwrap();
    assert_eq!((decoder.table().dropped(), decoder.table().size()), (1, 34));
    decoder.read_encoder_stream(&unhex("20")).unwrap();
    assert_eq!((decoder.table().dropped(), decoder.table().size()), (2, 0));
}

#[test]
fn a_new_entry_may_name_the_one_that_it_drops() {
    let mut decoder = Decoder::new(40, 0, 1000);
    decoder.read_encoder_stream(&unhex("3f09 4161 0162")).unwrap();
    decoder.read_encoder_stream(&unhex("80 0163 00")).unwrap();
    assert_eq!(decoder.table().get(2), Some((&b"a"[..], &b"c"[..])));
    assert_eq!((decoder.table().get(1), decoder.table().size()), (None, 34));
}

#[test]
fn a_table_is_filled_to_the_last_byte() {
    // Two entries of 34 bytes in 68, and one of 68, but none of 69.
    let mut decoder = Decoder::new(68, 0, 1000);
    decoder.read_encoder_stream(&unhex("3f25 4161 0162 4163 0164")).unwrap();
    assert_eq!((decoder.table().dropped(), decoder.table().size()), (0, 68));
    let entry = |len: usize| [unhex("4161"), vec![len as u8], vec![b'x'; len]].concat();
    decoder.read_encoder_stream(&entry(35)).unwrap();
    assert_eq!((decoder.table().dropped(), decoder.table().size()), (2, 68));
    assert_eq!(decoder.read_encoder_stream(&entry(36)), Err(ENCODER_STREAM));
}

#[test]
fn an_entry_that_the_peer_may_need_is_never_dropped() {
    // Room for three entries.
    let mut encoder = Encoder::new(false);
    encoder.start(102, 1, 102);
    let insert = |encoder: &mut Encoder, name: &str| encoder.insert(name.as_bytes(), b"1");
    assert!(insert(&mut encoder, "a") && insert(&mut encoder, "b") && insert(&mut encoder, "c"));
    // It refers to the last, and nothing says that the first has arrived.
    assert_eq!(encoded(&mut encoder, 0, &[field("c", "1")]), unhex("0400 80"));
    assert!(!insert(&mut encoder, "d"));
    encoder.read_decoder_stream(&unhex("01")).unwrap();
    assert!(insert(&mut encoder, "d") && !insert(&mut encoder, "e"));
    // All have arrived, but the section may still be read.
    encoder.read_decoder_stream(&unhex("03")).unwrap();
    assert!(insert(&mut encoder, "e") && !insert(&mut encoder, "f"));
    encoder.read_decoder_stream(&unhex("80")).unwrap();
    assert!(insert(&mut encoder, "f"));
}

#[test]
fn a_section_over_the_limit_is_told_apart_and_still_acknowledged() {
    // `a` = `b` counts for 34 bytes.
    let mut decoder = with_two(100);
    decoder.take_output();
    for (count, is_taken) in [(29, true), (30, false)] {
        let section = [unhex("0300"), vec![0x81; count]].concat();
        let expected = if is_taken { Section::Fields(vec![field("a", "b"); count]) } else { Section::TooLarge };
        assert_eq!(decoder.decode(0, &section), Ok(expected));
        assert_eq!(decoder.take_output(), unhex("80"));
    }
    // A long string is refused by its length alone.
    assert_eq!(decoder.decode(0, &unhex("0000 21 7a 7f ea07")), Ok(Section::TooLarge));
}

#[test]
fn only_so_many_streams_may_wait() {
    let mut decoder = Decoder::new(100, 2, 1000);
    assert_eq!(decoder.decode(0, &unhex("0200 80")), Ok(Section::Blocked(1)));
    assert_eq!(decoder.decode(4, &unhex("0200 80")), Ok(Section::Blocked(1)));
    // The same stream again is no third one.
    assert_eq!(decoder.decode(4, &unhex("0200 80")), Ok(Section::Blocked(1)));
    decoder.cancel(0);
    assert_eq!(decoder.decode(8, &unhex("0200 80")), Ok(Section::Blocked(1)));
    // A stream whose entries have come waits no more, even if nobody has decoded it.
    decoder.read_encoder_stream(&unhex("3f45 4161 0162")).unwrap();
    assert_eq!(decoder.decode(12, &unhex("0300 80")), Ok(Section::Blocked(2)));
    assert_eq!(decoder.decode(16, &unhex("0300 80")), Ok(Section::Blocked(2)));
    assert_eq!(decoder.decode(20, &unhex("0300 80")), Err(FAILED));
}

#[test]
fn bad_decoder_instructions_close_the_connection() {
    let encoder = || {
        let mut encoder = Encoder::new(false);
        encoder.start(1000, 1, 1000);
        encoded(&mut encoder, 4, &[field("a", "b"), field("c", "d")]);
        encoder
    };
    // An increment of 0 and one past what was sent, a section on another stream,
    // and one that was acknowledged or cancelled before.
    for bytes in ["00", "03", "80", "84 84", "44 84", "84 01"] {
        assert_eq!(encoder().read_decoder_stream(&unhex(bytes)), Err(DECODER_STREAM), "{bytes}");
    }
    for bytes in ["02", "84", "01 01", "01 84", "44", "40"] {
        assert_eq!(encoder().read_decoder_stream(&unhex(bytes)), Ok(()), "{bytes}");
    }
}

#[test]
fn instructions_may_be_cut_anywhere() {
    let mut encoder = Encoder::new(true);
    encoder.start(1000, 0, 1000);
    for at in 0..20 {
        encoder.insert(format!("name-{}", at % 7).as_bytes(), format!("value {at}").as_bytes());
    }
    let instructions = encoder.take_output();
    let mut whole = Decoder::new(1000, 0, 1000);
    whole.read_encoder_stream(&instructions).unwrap();
    let mut cut = Decoder::new(1000, 0, 1000);
    for byte in &instructions {
        cut.read_encoder_stream(&[*byte]).unwrap();
    }
    for index in 0..20 {
        assert_eq!(whole.table().get(index), encoder.table().get(index));
        assert_eq!(cut.table().get(index), encoder.table().get(index));
    }
    let mut decoder = Encoder::new(false);
    decoder.start(1000, 100, 1000);
    encoded(&mut decoder, 1000, &[field("a", "b")]);
    // Section Acknowledgment for stream 1000, a byte at a time.
    for byte in unhex("ffe906") {
        assert_eq!(decoder.read_decoder_stream(&[byte]), Ok(()));
    }
    assert!(decoder.read_decoder_stream(&unhex("ffe906")).is_err());
}

#[test]
fn a_sensitive_field_never_enters_a_table() {
    let mut encoder = Encoder::new(true);
    encoder.start(1000, 10, 1000);
    let fields = [
        Header::sensitive(b"cookie", b"secret"),
        Header::sensitive(b"x-token", b"secret"),
        Header::sensitive(b"age", b"0"),
    ];
    let section = encoded(&mut encoder, 0, &fields);
    // Only the capacity goes out.
    assert_eq!((encoder.table().inserted(), encoder.take_output()), (0, unhex("3fc907")));
    let mut decoder = Decoder::new(1000, 0, 1000);
    assert_eq!(decoder.decode(0, &section), Ok(Section::Fields(fields.to_vec())));
}

#[test]
fn a_field_in_steady_use_stays_indexed_while_others_come_and_go() {
    let mut encoder = Encoder::new(true);
    let mut decoder = Decoder::new(500, 0, 10_000);
    encoder.start(500, 0, 500);
    let mut short = 0;
    for stream in 0..200 {
        let steady = field("x-client", "the same in each request");
        let section = encoded(&mut encoder, stream, std::slice::from_ref(&steady));
        short += (section.len() == 3) as u32;
        decoder.read_encoder_stream(&encoder.take_output()).unwrap();
        assert_eq!(decoder.decode(stream, &section), Ok(Section::Fields(vec![steady])));
        encoder.insert(b"x-request", stream.to_string().as_bytes());
        decoder.read_encoder_stream(&encoder.take_output()).unwrap();
        encoder.read_decoder_stream(&decoder.take_output()).unwrap();
    }
    // New copies replace the old, each sent in full once at most.
    assert!(encoder.table().dropped() > 150 && short > 150, "{short} of 200");
}

/// Two peers, with the encoder stream, the decoder stream and each request
/// delayed by chance. The decoder refuses any entry dropped too early and any
/// stream blocked over the limit, so it checks the encoder too.
#[test]
fn sections_arrive_whole_whatever_the_delays() {
    let mut numbers = Numbers(11);
    let (mut waited, mut dropped, mut refused) = (0, 0, 0);
    for round in 0..150 {
        let (capacity, max_blocked) = ([0, 31, 100, 300, 4096][round % 5], [0, 1, 3, 100][round % 4]);
        let mut encoder = Encoder::new(round % 2 == 0);
        let mut decoder = Decoder::new(capacity, max_blocked, 1 << 20);
        encoder.start(capacity, max_blocked, 1 + numbers.next() % 4096);
        let (mut up, mut down) = (Vec::new(), Vec::new());
        let mut requests: BTreeMap<u64, VecDeque<(Vec<u8>, Vec<Header>)>> = BTreeMap::new();
        let mut cancelled = BTreeSet::new();
        for step in 0..400 {
            match numbers.below(5) {
                0 | 1 if step < 300 => {
                    let count = numbers.below(5);
                    let fields: Vec<Header> = (0..count)
                        .map(|_| {
                            let value = format!("value-{}", numbers.below(12));
                            let name = ["x-one", "x-two", "accept", ":path", "etag"][numbers.below(5)];
                            Header { sensitive: numbers.below(9) == 0, ..field(name, &value) }
                        })
                        .collect();
                    let stream = 4 * (step / 10 + numbers.below(8)) as u64;
                    // Nobody reads a stream again after giving up on it.
                    if cancelled.contains(&stream) {
                        continue;
                    }
                    let section = encoded(&mut encoder, stream, &fields);
                    up.extend(encoder.take_output());
                    requests.entry(stream).or_default().push_back((section, fields));
                }
                2 => {
                    let count = numbers.below(up.len() + 1);
                    decoder.read_encoder_stream(&up[..count]).unwrap();
                    up.drain(..count);
                    down.extend(decoder.take_output());
                }
                3 => {
                    let count = numbers.below(down.len() + 1);
                    encoder.read_decoder_stream(&down[..count]).unwrap();
                    down.drain(..count);
                }
                _ => {
                    let Some(stream) = requests.keys().copied().nth(numbers.below(requests.len().max(1))) else {
                        continue;
                    };
                    let sections = requests.get_mut(&stream).unwrap();
                    let (section, fields) = &sections[0];
                    match decoder.decode(stream, section).unwrap() {
                        Section::Fields(read) => {
                            assert_eq!(&read, fields);
                            sections.pop_front();
                        }
                        Section::Blocked(required) => {
                            assert!(required > decoder.inserted());
                            waited += 1;
                            // Now and then the reader gives up on the stream.
                            if numbers.below(4) == 0 {
                                decoder.cancel(stream);
                                sections.clear();
                                cancelled.insert(stream);
                                refused += 1;
                            }
                        }
                        Section::TooLarge => panic!(),
                    }
                    if sections.is_empty() {
                        requests.remove(&stream);
                    }
                    down.extend(decoder.take_output());
                }
            }
        }
        // In the end all arrives.
        decoder.read_encoder_stream(&up).unwrap();
        for (stream, sections) in requests {
            for (section, fields) in sections {
                assert_eq!(decoder.decode(stream, &section), Ok(Section::Fields(fields)));
            }
        }
        dropped += encoder.table().dropped();
    }
    assert!(waited > 100 && dropped > 100 && refused > 20, "{waited} waited, {dropped} dropped, {refused} refused");
}

#[test]
fn no_bytes_make_qpack_panic() {
    let mut numbers = Numbers(12);
    for _ in 0..20_000 {
        let mut decoder = with_two(100);
        let mut encoder = Encoder::new(false);
        encoder.start(100, 1, 100);
        encoded(&mut encoder, 0, &[field("a", "b")]);
        let len = numbers.below(24);
        let bytes = numbers.bytes(len);
        let _ = decoder.read_encoder_stream(&bytes);
        assert!(decoder.table().size() <= 100);
        let _ = encoder.read_decoder_stream(&bytes);
        // A prefix that is right, so that the lines are read too.
        let section = [unhex("0300"), bytes].concat();
        let _ = decoder.decode(0, &section);
    }
}

#[test]
fn an_instruction_that_comes_in_small_pieces_is_decoded_once() {
    use http2::hpack::{huffman, integer};
    let mut decoder = Decoder::new(1 << 20, 0, 1 << 20);
    let mut bytes = Vec::new();
    // Set Dynamic Table Capacity 65536, then an insert with a literal name of 200,000 bytes.
    integer::encode(5, 0x20, 1 << 19, &mut bytes).unwrap();
    decoder.read_encoder_stream(&bytes).unwrap();
    let text = vec![b'a'; 200_000];
    let mut insert = Vec::new();
    let coded = huffman::encoded_len(&text);
    integer::encode(5, 0x40 | 0x20, coded as u64, &mut insert).unwrap();
    huffman::encode(&text, &mut insert);
    integer::encode(7, 0, 30_000, &mut insert).unwrap();
    insert.extend_from_slice(&text[..30_000]);
    let started = std::time::Instant::now();
    for byte in insert {
        decoder.read_encoder_stream(&[byte]).unwrap();
    }
    // Decoding the name again for each of the 30,000 bytes of the value would take minutes.
    assert!(started.elapsed() < std::time::Duration::from_secs(30), "{:?}", started.elapsed());
    assert_eq!(decoder.inserted(), 1);
}
