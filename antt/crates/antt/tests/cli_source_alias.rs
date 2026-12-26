// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
#![cfg(unix)]
mod common;

use std::os::unix::fs::symlink;
use std::process::Command;

#[test]
fn a_link_to_a_source_root_must_not_hide_a_nearer_project() {
    let dir = std::env::temp_dir().join(format!("antt-source-alias-{}", common::unique()));
    std::fs::create_dir(&dir).unwrap();
    for folder in ["outer", "host", "shared", "sibling/src"] {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
    }
    let write = |path: &str, text: &str| std::fs::write(dir.join(path), text).unwrap();
    write(
        "outer/antt-project.json",
        r#"{"name":"outer","src":"../host/src"}"#,
    );
    write("shared/Lib.antt", "pub data U : Type 0 where\n  u : U\n");
    symlink("../shared", dir.join("host/src")).unwrap();
    let check = |cwd: &str, path: &str| {
        let out = Command::new(common::antt_program())
            .current_dir(dir.join(cwd))
            .args(["check", "--no-cache", path])
            .output()
            .unwrap();
        (
            out.status.code(),
            format!("{}{}", common::said(&out.stdout), common::said(&out.stderr)),
        )
    };
    let accepts = |cwd: &str, path: &str| {
        let (code, said) = check(cwd, path);
        assert_eq!(code, Some(0), "{cwd} {path}: {said}");
    };
    // Without a project over either path, the working directory supplies it.
    for path in [".", "../host/src/Lib.antt", "../shared/Lib.antt"] {
        accepts("outer", path);
    }
    write("host/antt-project.json", r#"{"name":"host"}"#);
    write("sibling/antt-project.json", r#"{"name":"sibling"}"#);
    symlink("../../shared/Lib.antt", dir.join("sibling/src/Lib.antt")).unwrap();
    for cwd in ["host", "sibling"] {
        for path in ["src", "src/Lib.antt"] {
            accepts(cwd, path);
        }
    }
    for path in [".", "../shared/Lib.antt"] {
        let (code, said) = check("outer", path);
        assert!(
            matches!(code, Some(1 | 2)) && said.contains("nearest to the source root"),
            "{path}: {code:?} {said}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
