// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use super::deb::{elf, file, settings};
use super::{names, parsed, png, program};
use crate::args::Command;
use crate::package::{self, requirements};
use crate::rpm::{Rpm, build};
use crate::run;
use std::collections::BTreeMap;
use std::fs;

const SHOP: &str = r#"{"name": "Tea", "id": "com.Example.shop", "version": "1.4", "copyright": "© 2026 A", "license": "MIT",
    "maintainer": "Shop <shop@example.com>", "description": "Sells tea", "depends": "libc6", "requires": "openssl-libs, glibc >= 2.34, /bin/sh"}"#;

fn number(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes.try_into().unwrap())
}

/// The tags of a header.
struct Header(BTreeMap<u32, (u32, usize, Vec<u8>)>);

impl Header {
    /// The header that starts `bytes`, and what comes after it. `rpm` refuses
    /// one whose tags are out of order, whose numbers are not aligned, or whose first
    /// tag does not span it.
    fn read(region: u32, bytes: &[u8]) -> (Self, &[u8]) {
        assert_eq!(&bytes[..8], b"\x8e\xad\xe8\x01\0\0\0\0");
        let (count, size) = (number(&bytes[8..12]) as usize, number(&bytes[12..16]) as usize);
        let (list, rest) = bytes[16..].split_at(count * 16);
        let (store, rest) = rest.split_at(size);
        let list: Vec<[u32; 4]> = list.chunks(16).map(|one| [0, 4, 8, 12].map(|at| number(&one[at..at + 4]))).collect();
        assert_eq!(list[0], [region, 7, size as u32 - 16, 16]);
        let end: Vec<u32> = store[size - 16..].chunks(4).map(number).collect();
        assert_eq!(end, [region, 7, (count as u32 * 16).wrapping_neg(), 16]);
        let mut tags = BTreeMap::new();
        for (at, &[tag, kind, from, many]) in list.iter().enumerate().skip(1) {
            assert!(at == 1 || tag > list[at - 1][0], "tag {tag} is out of order");
            let to = list.get(at + 1).map_or(size - 16, |next| next[2] as usize);
            let align = match kind { 3 => 2, 4 => 4, _ => 1 };
            assert_eq!(from as usize % align, 0, "tag {tag} is not aligned");
            tags.insert(tag, (kind, many as usize, store[from as usize..to].to_vec()));
        }
        (Self(tags), rest)
    }

    fn texts(&self, tag: u32) -> Vec<String> {
        let (kind, count, bytes) = &self.0[&tag];
        assert!(matches!(kind, 6 | 8 | 9) && (*kind == 8 || *count == 1), "tag {tag}");
        // Zeros after the last text align the next tag.
        bytes.split(|&b| b == 0).take(*count).map(|text| String::from_utf8(text.to_vec()).unwrap()).collect()
    }

    fn text(&self, tag: u32) -> String {
        self.texts(tag).remove(0)
    }

    fn numbers(&self, tag: u32) -> Vec<u32> {
        let (kind, count, bytes) = &self.0[&tag];
        let size = match kind { 3 => 2, 4 => 4, other => panic!("tag {tag} has kind {other}") };
        bytes.chunks(size).take(*count).map(|n| n.iter().fold(0, |sum, &b| sum << 8 | u32::from(b))).collect()
    }
}

/// The entries of the archive: number, mode, path and bytes.
fn entries(mut rest: &[u8]) -> Vec<(u32, u32, String, Vec<u8>)> {
    let mut out = Vec::new();
    loop {
        assert_eq!(&rest[..6], b"070701");
        let field = |at: usize| u32::from_str_radix(std::str::from_utf8(&rest[6 + at * 8..14 + at * 8]).unwrap(), 16).unwrap();
        let (size, path) = (field(6) as usize, field(11) as usize);
        let from = (110 + path).next_multiple_of(4);
        let name = String::from_utf8(rest[110..110 + path - 1].to_vec()).unwrap();
        assert_eq!(rest[110 + path - 1], 0);
        if name == "TRAILER!!!" {
            assert_eq!(rest.len(), from);
            return out;
        }
        out.push((field(0), field(1), name, rest[from..from + size].to_vec()));
        rest = &rest[(from + size).next_multiple_of(4)..];
    }
}

/// The header and the archive's entries, with each size and digest checked.
fn opened(rpm: &[u8]) -> (Header, Vec<(u32, u32, String, Vec<u8>)>) {
    assert_eq!(&rpm[..10], b"\xed\xab\xee\xdb\x03\0\0\0\0\x01");
    let (signature, rest) = Header::read(62, &rpm[96..]);
    let about = &rest[(rpm.len() - rest.len()).next_multiple_of(8) - (rpm.len() - rest.len())..];
    let (header, payload) = Header::read(63, about);
    let sum = |bytes: &[u8]| crypto::sha256(bytes).iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert_eq!(signature.text(273), sum(&about[..about.len() - payload.len()]));
    assert_eq!(signature.numbers(1000), [about.len() as u32]);
    assert_eq!((header.texts(5092), header.numbers(5093)), (vec![sum(payload)], vec![8]));
    let archive = compress::gzip::gunzip(payload, 1 << 30).unwrap();
    assert_eq!(signature.numbers(1007), [archive.len() as u32]);

    // The header's list and the archive say the same of each file.
    let entries = entries(&archive);
    let (folders, at, last) = (header.texts(1118), header.numbers(1116), header.texts(1117));
    assert_eq!(last.len(), entries.len());
    for (i, (inode, mode, path, bytes)) in entries.iter().enumerate() {
        assert_eq!(*path, format!(".{}{}", folders[at[i] as usize], last[i]));
        assert_eq!((header.numbers(1096)[i], header.numbers(1030)[i], header.numbers(1028)[i]), (*inode, *mode, bytes.len() as u32), "{path}");
        let (file, link) = (mode >> 12 == 0o10, mode >> 12 == 0o12);
        assert_eq!(header.texts(1035)[i], if file { sum(bytes) } else { String::new() }, "{path}");
        assert_eq!(header.texts(1036)[i].as_bytes(), if link { &bytes[..] } else { b"" }, "{path}");
    }
    (header, entries)
}

fn shop(architecture: u16, files: &[crate::deb::File]) -> Rpm {
    build(&package::config(SHOP).unwrap(), "shop", &elf(architecture), None, files).unwrap()
}

#[test]
fn a_rpm_command_names_a_linux_package() {
    assert_eq!(parsed("package shop --rpm"), Ok(Command::Rpm { program: "shop".into(), config: "app.json".into(), out: "dist".into() }));
    assert_eq!(parsed("package --rpm --config a --out o shop"), Ok(Command::Rpm { program: "shop".into(), config: "a".into(), out: "o".into() }));
    for refused in ["package --rpm", "package a --rpm --rpm", "package a --rpm --deb", "package a --rpm --dmg", "package a --sign Me --rpm"] {
        assert!(parsed(refused).is_err(), "{refused:?} was taken");
    }
}

#[test]
fn a_rpm_says_what_it_is_and_what_it_needs() {
    let made = shop(62, &[]);
    assert_eq!(made.name, "com.example.shop-1.4-1.x86_64.rpm");
    let (header, files) = opened(&made.bytes);
    let texts = [
        (1000, "com.example.shop"), (1001, "1.4"), (1002, "1"), (1004, "Sells tea"), (1005, "Sells tea"), (1014, "MIT"), (1015, "Shop <shop@example.com>"),
        (1021, "linux"), (1022, "x86_64"), (1044, "com.example.shop-1.4-1.src.rpm"), (1124, "cpio"), (1125, "gzip"),
    ];
    for (tag, expected) in texts {
        assert_eq!(header.text(tag), expected, "tag {tag}");
    }
    assert_eq!(header.texts(1047), ["com.example.shop", "com.example.shop(x86-64)"]);
    assert_eq!((header.numbers(1112), header.texts(1113)), (vec![8, 8], vec!["1.4-1".to_string(), "1.4-1".to_string()]));
    let needs: Vec<_> = header.texts(1049).into_iter().zip(header.numbers(1048)).zip(header.texts(1050)).map(|((n, f), v)| format!("{n} {f:x} {v}")).collect();
    // 2 is less, 4 greater, 8 equal, and 1000000 a need of rpm itself.
    assert_eq!(needs, [
        "/bin/sh 0 ", "glibc c 2.34", "openssl-libs 0 ", "rpmlib(CompressedFileNames) 100000a 3.0.4-1", "rpmlib(FileDigests) 100000a 4.6.0-1",
        "rpmlib(PayloadFilesHavePrefix) 100000a 4.0-1",
    ]);
    let size: usize = files.iter().filter(|f| f.1 >> 12 == 0o10).map(|f| f.3.len()).sum();
    assert_eq!(header.numbers(1009), [size as u32]);
    for (machine, name) in [(183, "aarch64"), (243, "riscv64")] {
        assert_eq!(shop(machine, &[]).name, format!("com.example.shop-1.4-1.{name}.rpm"));
    }
}

#[test]
fn a_rpm_holds_each_file_in_its_place_and_owns_only_its_own_folders() {
    let long = format!("{}/é{}.txt", "a".repeat(120), "b".repeat(200));
    let made = shop(62, &[file("run.sh", "#!", true), file(&long, "x", false), file("a-b/z", "", false)]);
    let home = "./usr/lib/com.example.shop";
    let entry = "[Desktop Entry]\nType=Application\nName=Tea\nComment=Sells tea\nExec=/usr/bin/shop\nTerminal=false\n";
    let expected = [
        (0o120777, "./usr/bin/shop".to_string(), b"../lib/com.example.shop/bin/shop".to_vec()),
        (0o040755, home.to_string(), Vec::new()),
        (0o040755, format!("{home}/Resources"), Vec::new()),
        (0o040755, format!("{home}/Resources/a-b"), Vec::new()),
        (0o100644, format!("{home}/Resources/a-b/z"), Vec::new()),
        (0o040755, format!("{home}/Resources/{}", "a".repeat(120)), Vec::new()),
        (0o100644, format!("{home}/Resources/{long}"), b"x".to_vec()),
        (0o100755, format!("{home}/Resources/run.sh"), b"#!".to_vec()),
        (0o040755, format!("{home}/bin"), Vec::new()),
        (0o100755, format!("{home}/bin/shop"), elf(62)),
        (0o100644, "./usr/share/applications/com.Example.shop.desktop".to_string(), entry.into()),
        (0o040755, "./usr/share/doc/com.example.shop".to_string(), Vec::new()),
        (0o100644, "./usr/share/doc/com.example.shop/copyright".to_string(), "© 2026 A\n".into()),
    ];
    let files: Vec<_> = opened(&made.bytes).1.into_iter().map(|(_, mode, path, bytes)| (mode, path, bytes)).collect();
    assert_eq!(files, expected);
}

#[test]
fn a_rpm_is_refused_with_the_reason() {
    let fault = |change: fn(&mut package::Config)| {
        let mut config = package::config(SHOP).unwrap();
        change(&mut config);
        build(&config, "shop", &elf(62), None, &[]).unwrap_err()
    };
    assert!(fault(|c| c.description = None).starts_with("description: missing"));
    assert!(fault(|c| c.license = None).starts_with("license: missing"));
    assert!(fault(|c| c.rpm_requires = Some("a b".into())).starts_with("requires: "));
    let config = package::config(SHOP).unwrap();
    assert!(build(&config, "shop", b"#!/bin/sh", None, &[]).unwrap_err().contains("not a program for Linux"));
    assert!(build(&config, "my shop", &elf(62), None, &[]).unwrap_err().contains("command"));
    assert!(build(&config, "shop", &elf(62), None, &[file("../x", "", false)]).unwrap_err().contains("not a path"));
}

#[test]
fn what_a_rpm_needs_is_taken_whole_or_refused() {
    assert_eq!(requirements("glibc >= 2.34, libssl.so.3()(64bit)"), Some(vec![("glibc", ">=", "2.34"), ("libssl.so.3()(64bit)", "", "")]));
    assert_eq!(requirements("a < 1:2~rc1-3,b = 1^x"), Some(vec![("a", "<", "1:2~rc1-3"), ("b", "=", "1^x")]));
    for refused in ["", "a,", "a b", "a >= ", "a => 1", "a >> 1", "a (>= 1)", "(a or b)", "a  = 1", "a\nb", "-a", "rpmlib(X)", "a = 1 b"] {
        assert_eq!(requirements(refused), None, "{refused:?} was taken");
        let text = SHOP.replace("openssl-libs, glibc >= 2.34, /bin/sh", &refused.replace('\n', "\\n"));
        assert!(package::config(&text).unwrap_err().starts_with("requires: "), "{refused:?}");
    }
    assert!(package::config(&SHOP.replace("MIT", " MIT")).unwrap_err().starts_with("license: "));
}

#[test]
fn making_a_rpm_again_gives_the_same_bytes_and_a_failure_leaves_it() {
    let dir = settings("rpm-again");
    let (config, out, program) = (dir.join("app.json"), dir.join("out"), dir.join("shop"));
    let place = run::rpm(&program, &config, &out).unwrap();
    assert_eq!(place, out.join("com.example.shop-1.0-1.x86_64.rpm"));
    let first = fs::read(&place).unwrap();
    let (_, files) = opened(&first);
    assert!(files.iter().any(|f| f.2.ends_with("/Resources/deep/prices.txt") && f.3 == b"tea 3"));
    assert!(files.iter().any(|f| f.2 == "./usr/share/icons/hicolor/512x512/apps/com.example.shop.png" && f.3 == png(512, 512)));
    run::rpm(&program, &config, &out).unwrap();
    assert!(fs::read(&place).unwrap() == first, "the same input gave other bytes");
    fs::write(dir.join("i.png"), "no picture").unwrap();
    assert!(run::rpm(&program, &config, &out).unwrap_err().contains("not a PNG"));
    assert!(fs::read(&place).unwrap() == first, "a failure touched the package");
    assert_eq!(names(&out), ["com.example.shop-1.0-1.x86_64.rpm"], "something was left beside the package");
}

/// On a Linux that has it, what `rpm` itself says of this test program,
/// packaged: its digests are right and it lists the files.
#[test]
fn rpm_reads_the_package() {
    if !cfg!(target_os = "linux") || !std::path::Path::new("/usr/bin/rpm").exists() {
        return;
    }
    let dir = settings("rpm-rpm");
    fs::copy(program(), dir.join("shop")).unwrap();
    let made = run::rpm(&dir.join("shop"), &dir.join("app.json"), &dir.join("out")).unwrap();
    let say = |args: &[&str]| {
        let done = std::process::Command::new("/usr/bin/rpm").args(args).arg(&made).output().unwrap();
        assert!(done.status.success(), "{args:?}: {}{}", String::from_utf8_lossy(&done.stdout), String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    };
    assert_eq!(say(&["-qp", "--queryformat", "%{NAME} %{VERSION} %{RELEASE}"]), "com.example.shop 1.0 1");
    assert!(say(&["-K", "--nosignature"]).to_lowercase().contains("digests ok"));
    let listed = say(&["-qpl"]);
    assert!(listed.lines().any(|line| line == "/usr/lib/com.example.shop/Resources/deep/prices.txt"), "{listed}");
}
