// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use super::{folder, names, parsed, png, program};
use crate::args::Command;
use crate::deb::{File, architecture, build, valid_command};
use crate::{package, run};
use std::fs;

const SHOP: &str = r#"{"name": "Tea \\ Co", "id": "com.Example.shop", "version": "1.4", "copyright": "© 2026 A",
    "maintainer": "Shop <shop@example.com>", "description": "Sells tea", "depends": "libc6 (>= 2.34)"}"#;

/// The start of a Linux program: 64 bits, little-endian, for this machine number.
pub fn elf(machine: u16) -> Vec<u8> {
    let mut bytes = b"\x7fELF\x02\x01\x01".to_vec();
    bytes.resize(1500, 0);
    bytes[18..20].copy_from_slice(&machine.to_le_bytes());
    bytes
}

pub fn file(path: &str, bytes: &str, runs: bool) -> File {
    File { path: path.into(), bytes: bytes.into(), runs }
}

/// The members of an `ar` archive: name and bytes.
fn members(mut rest: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    rest = rest.strip_prefix(b"!<arch>\n").unwrap();
    while !rest.is_empty() {
        let (header, after) = rest.split_at(60);
        assert_eq!(&header[58..], b"`\n");
        let field = |from: usize, to: usize| std::str::from_utf8(&header[from..to]).unwrap().trim_end();
        let size: usize = field(48, 58).parse().unwrap();
        out.push((field(0, 16).into(), after[..size].to_vec()));
        rest = &after[size.next_multiple_of(2)..];
    }
    out
}

/// The entries of a tar archive: kind, mode, path, and the bytes or the link's target.
fn entries(tar: &[u8]) -> Vec<(char, String, String, Vec<u8>)> {
    let (mut out, mut at, mut long) = (Vec::new(), 0, None);
    assert_eq!(tar.len() % 512, 0);
    loop {
        let block = &tar[at..at + 512];
        at += 512;
        if block.iter().all(|&b| b == 0) {
            assert!(tar[at..].len() == 512 && tar[at..].iter().all(|&b| b == 0), "not two empty blocks at the end");
            return out;
        }
        let text = |from: usize, to: usize| String::from_utf8(block[from..to].split(|&b| b == 0).next().unwrap().to_vec()).unwrap();
        let octal = |from: usize, to: usize| usize::from_str_radix(text(from, to).trim(), 8).unwrap();
        let sum: usize = block.iter().enumerate().map(|(i, &b)| if (148..156).contains(&i) { 32 } else { usize::from(b) }).sum();
        assert_eq!(octal(148, 156), sum, "checksum");
        let size = octal(124, 136);
        let bytes = tar[at..at + size].to_vec();
        at += size.next_multiple_of(512);
        match block[156] {
            b'L' => long = Some(String::from_utf8(bytes[..size - 1].to_vec()).unwrap()),
            b'2' => out.push(('2', text(100, 108), text(0, 100), text(157, 257).into_bytes())),
            kind => out.push((char::from(kind), text(100, 108), long.take().unwrap_or_else(|| text(0, 100)), bytes)),
        }
    }
}

/// The control file and the files of a package.
fn opened(bytes: &[u8]) -> (String, Vec<(char, String, String, Vec<u8>)>) {
    let members = members(bytes);
    let kinds: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(kinds, ["debian-binary", "control.tar.gz", "data.tar.gz"]);
    assert_eq!(members[0].1, b"2.0\n");
    let open = |at: usize| entries(&compress::gzip::gunzip(&members[at].1, 1 << 30).unwrap());
    let control = open(1);
    assert_eq!((control.len(), control[1].2.as_str()), (2, "./control"));
    (String::from_utf8(control[1].3.clone()).unwrap(), open(2))
}

#[test]
fn a_deb_command_names_a_linux_package() {
    let plain = Command::Deb { program: "shop".into(), config: "app.json".into(), out: "dist".into() };
    assert_eq!(parsed("package shop --deb"), Ok(plain));
    let full = Command::Deb { program: "shop".into(), config: "a.json".into(), out: "o".into() };
    assert_eq!(parsed("package --deb --config a.json --out o shop"), Ok(full));
    for refused in ["package --deb", "package a --deb --deb", "package a --deb --dmg", "package a --sign Me --deb"] {
        assert!(parsed(refused).is_err(), "{refused:?} was taken");
    }
}

#[test]
fn a_deb_says_what_it_is_and_holds_each_file_in_its_place() {
    let config = package::config(SHOP).unwrap();
    let files = [file("run.sh", "#!", true), file("deep/prices.txt", "tea 3", false)];
    let icon = png(256, 256);
    let config = package::Config { icon: Some("i.png".into()), ..config };
    let made = build(&config, "shop", &elf(62), Some(&icon), &files).unwrap();
    assert_eq!(made.name, "com.example.shop_1.4_amd64.deb");
    let (control, files) = opened(&made.bytes);
    // 2 for the program, 1 for each other file, the link and each of the 15 folders.
    assert_eq!(control, "Package: com.example.shop\nVersion: 1.4\nArchitecture: amd64\nMaintainer: Shop <shop@example.com>\n\
        Installed-Size: 23\nDepends: libc6 (>= 2.34)\nSection: misc\nPriority: optional\nDescription: Sells tea\n");
    let folders = files.iter().filter(|f| f.0 == '5').inspect(|f| assert!(f.1 == "0000755" && f.2.ends_with('/'), "{f:?}")).count();
    assert_eq!(folders, 16, "the top and 15 below it");
    let files: Vec<_> = files.iter().filter(|f| f.0 != '5').map(|(kind, mode, path, bytes)| (*kind, mode.as_str(), path.as_str(), bytes.clone())).collect();
    let entry = "[Desktop Entry]\nType=Application\nName=Tea \\\\ Co\nComment=Sells tea\nExec=/usr/bin/shop\nIcon=com.Example.shop\nTerminal=false\n";
    assert_eq!(files, [
        ('2', "0000777", "./usr/bin/shop", b"../lib/com.example.shop/bin/shop".to_vec()),
        ('0', "0000644", "./usr/lib/com.example.shop/Resources/deep/prices.txt", b"tea 3".to_vec()),
        ('0', "0000755", "./usr/lib/com.example.shop/Resources/run.sh", b"#!".to_vec()),
        ('0', "0000755", "./usr/lib/com.example.shop/bin/shop", elf(62)),
        ('0', "0000644", "./usr/share/applications/com.Example.shop.desktop", entry.into()),
        ('0', "0000644", "./usr/share/doc/com.example.shop/copyright", "© 2026 A\n".into()),
        ('0', "0000644", "./usr/share/icons/hicolor/256x256/apps/com.Example.shop.png", icon),
    ]);
}

#[test]
fn a_folder_comes_before_what_is_in_it_and_a_long_path_is_kept_whole() {
    let config = package::config(SHOP).unwrap();
    let long = format!("{}/é{}.txt", "a".repeat(120), "b".repeat(200));
    let files = [file(&long, "x", false), file("a.txt", "", false), file("a/z", "", false), file("a-b/z", "", false)];
    let made = build(&config, "shop", &elf(183), None, &files).unwrap();
    assert!(made.name.ends_with("_arm64.deb"));
    let (_, files) = opened(&made.bytes);
    assert!(files.iter().any(|f| f.2 == format!("./usr/lib/com.example.shop/Resources/{long}") && f.3 == b"x"));
    let mut seen = vec!["./"];
    for (_, _, path, _) in &files[1..] {
        let folder = &path[..=path.trim_end_matches('/').rfind('/').unwrap()];
        assert!(seen.contains(&folder), "{path} comes before {folder}");
        assert!(!seen.contains(&path.as_str()), "{path} is there twice");
        seen.push(path);
    }
}

#[test]
fn a_deb_is_refused_with_the_reason() {
    let config = package::config(SHOP).unwrap();
    let fault = |config: &package::Config, program: &str, bytes: &[u8], icon: Option<&[u8]>, files: &[File]| build(config, program, bytes, icon, files).unwrap_err();
    let (none, good) = ([], elf(62));
    let without = |change: fn(&mut package::Config)| {
        let mut config = config.clone();
        change(&mut config);
        fault(&config, "shop", &good, None, &none)
    };
    assert!(without(|c| c.maintainer = None).starts_with("maintainer: missing"));
    assert!(without(|c| c.description = None).starts_with("description: missing"));
    assert!(without(|c| c.id = "-a.b".into()).starts_with("id: "));
    for name in ["-shop", ".shop", "my shop", "shop%f", "é", ""] {
        assert!(!valid_command(name) && fault(&config, name, &good, None, &none).contains("command"), "{name:?} was taken");
    }
    assert!(fault(&config, "shop", b"\xcf\xfa\xed\xfe a program for macOS, which is longer than an ELF header", None, &none).contains("not a program for Linux"));
    assert!(fault(&config, "shop", &good, Some(&png(64, 64)), &none).contains("icon: 64 by 64"));
    for path in ["../x", "a/../../x", "/x", "a//b", "a\nb", "", "./a"] {
        assert!(fault(&config, "shop", &good, None, &[file(path, "", false)]).contains("not a path"), "{path:?} was taken");
    }
    assert!(fault(&config, "shop", &good, None, &[file("a", "", false), file("a", "", false)]).contains("given twice"));
    assert!(fault(&config, "shop", &good, None, &[file("a", "", false), file("a/b", "", false)]).contains("both a file and a folder"));
    assert!(fault(&config, "shop", &good, None, &[file("a/b", "", false), file("a", "", false)]).contains("given twice"));
}

#[test]
fn the_processor_is_read_from_the_program() {
    for (machine, name) in [(62, "amd64"), (183, "arm64"), (243, "riscv64")] {
        assert_eq!(architecture(&elf(machine)), Ok(name));
    }
    let mut small = elf(40);
    small[4] = 1;
    assert!(architecture(&small).unwrap_err().contains("ELF machine 40"), "a 32-bit ARM program without the hard-float flag");
    small[37] = 0x04;
    assert_eq!(architecture(&small), Ok("armhf"));
    small[18] = 3;
    assert_eq!(architecture(&small), Ok("i386"));
    let mut big_endian = elf(62);
    big_endian[5] = 2;
    assert!(architecture(&big_endian).is_err());
    assert!(architecture(&elf(62)[..51]).is_err());
}

/// A folder with settings for a Linux package, a program, an icon and resources.
pub fn settings(name: &str) -> std::path::PathBuf {
    let dir = folder(name);
    fs::write(dir.join("app.json"), r#"{"name": "My Shop", "id": "com.example.shop", "version": "1.0", "icon": "i.png", "resources": "files",
        "maintainer": "Shop <shop@example.com>", "description": "Sells tea", "license": "MIT"}"#).unwrap();
    fs::write(dir.join("i.png"), png(512, 512)).unwrap();
    fs::create_dir_all(dir.join("files/deep")).unwrap();
    fs::write(dir.join("files/deep/prices.txt"), "tea 3").unwrap();
    fs::write(dir.join("files/.DS_Store"), "x").unwrap();
    fs::write(dir.join("shop"), elf(62)).unwrap();
    dir
}

#[test]
fn making_a_deb_again_gives_the_same_bytes_and_a_failure_leaves_it() {
    let dir = settings("deb-again");
    let (config, out, program) = (dir.join("app.json"), dir.join("out"), dir.join("shop"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::write(dir.join("files/run.sh"), "#!").unwrap();
        fs::set_permissions(dir.join("files/run.sh"), fs::Permissions::from_mode(0o700)).unwrap();
    }
    let place = run::deb(&program, &config, &out).unwrap();
    assert_eq!(place, out.join("com.example.shop_1.0_amd64.deb"));
    let first = fs::read(&place).unwrap();
    let (_, files) = opened(&first);
    let resources: Vec<_> = files.iter().filter_map(|f| Some((f.2.split_once("/Resources/")?.1, f.1.as_str()))).filter(|f| !f.0.is_empty()).collect();
    let expected = [("deep/", "0000755"), ("deep/prices.txt", "0000644"), ("run.sh", "0000755")];
    assert_eq!(resources, expected[..if cfg!(unix) { 3 } else { 2 }]);

    run::deb(&program, &config, &out).unwrap();
    assert!(fs::read(&place).unwrap() == first, "the same input gave other bytes");
    fs::write(dir.join("i.png"), "no picture").unwrap();
    assert!(run::deb(&program, &config, &out).unwrap_err().contains("not a PNG"));
    assert!(fs::read(&place).unwrap() == first, "a failure touched the package");
    assert_eq!(names(&out), ["com.example.shop_1.0_amd64.deb"], "something was left beside the package");
}

#[test]
fn a_deb_is_never_packed_into_the_next_or_given_a_link() {
    let dir = settings("deb-links");
    let (config, program) = (dir.join("app.json"), dir.join("shop"));
    assert!(run::deb(&program, &config, &dir.join("files/out")).unwrap_err().contains("write outside it"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc/hosts", dir.join("files/hosts")).unwrap();
        assert!(run::deb(&program, &config, &dir.join("out")).unwrap_err().contains("only files and folders"));
        assert!(!dir.join("out").exists());
    }
}

/// On Debian and Ubuntu, what their own tool says: this test program, packaged,
/// is read and unpacked by `dpkg-deb`, and runs from where it lies.
#[test]
fn dpkg_reads_the_package_and_its_program_runs() {
    if !cfg!(target_os = "linux") || !std::path::Path::new("/usr/bin/dpkg-deb").exists() {
        return;
    }
    let dir = settings("deb-dpkg");
    fs::copy(program(), dir.join("shop")).unwrap();
    let made = run::deb(&dir.join("shop"), &dir.join("app.json"), &dir.join("out")).unwrap();
    let say = |program: &std::path::Path, args: &[&std::ffi::OsStr]| {
        let done = std::process::Command::new(program).args(args).output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    };
    let dpkg = std::path::Path::new("/usr/bin/dpkg-deb");
    assert_eq!(say(dpkg, &["--field".as_ref(), made.as_ref(), "Package".as_ref()]).trim(), "com.example.shop");
    let root = dir.join("root");
    say(dpkg, &["--extract".as_ref(), made.as_ref(), root.as_ref()]);
    assert_eq!(fs::read_to_string(root.join("usr/lib/com.example.shop/Resources/deep/prices.txt")).unwrap(), "tea 3");
    let listed = say(&root.join("usr/bin/shop"), &["--list".as_ref()]);
    assert!(listed.contains("dpkg_reads_the_package_and_its_program_runs"), "{listed}");
}
