// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Where a flag may stand and which command takes it, through the built binary. The flags' own
//! effects are tested elsewhere; this pins the reading of the command line.

mod common;

use std::process::{Command, Output};

/// Runs antt with a cache directory that does not exist, so that the caller's own is not touched.
fn antt(args: &[&str]) -> Output {
    Command::new(common::antt_program())
        // (a path that is absolute where it is read: a drive letter is needed on Windows)
        .env(
            "ANTT_CACHE_DIR",
            if cfg!(windows) {
                "Z:/nonexistent/antt-cli-flags"
            } else {
                "/nonexistent/antt-cli-flags"
            },
        )
        .args(args)
        .output()
        .expect("antt runs")
}

/// The whole usage text; or the reason and one line of usage, which is what a command that was called wrongly, and a word that is no command, get.
fn is_usage_error(o: &Output) -> bool {
    let err = String::from_utf8_lossy(&o.stderr);
    let lines: Vec<&str> = err.lines().collect();
    let short = matches!(lines[..], [why, usage] if why.starts_with("antt: `") && usage.starts_with("usage: antt "));
    o.status.code() == Some(2) && (o.stderr.starts_with(b"usage: antt check") || short)
}

fn church() -> String {
    let here = env!("CARGO_MANIFEST_DIR");
    format!("{here}/../../fixtures/accept/core/Church.core.antt")
}

/// `--step-limit`, `-j` and `--timings` are taken after FILE as before it: `--timings` prints its
/// table, and a step limit of 1 refuses the file.
#[test]
fn a_flag_is_taken_before_file_and_after_it() {
    let core = church();
    for args in [
        ["check", "-j", "1", "--timings", core.as_str()],
        ["check", core.as_str(), "-j", "1", "--timings"],
        ["check", "--timings", core.as_str(), "-j", "1"],
    ] {
        let o = antt(&args);
        assert_eq!(o.status.code(), Some(0), "{args:?}");
        let out = String::from_utf8_lossy(&o.stdout);
        assert!(out.starts_with("name\tkind\tmicros"), "{args:?}: {out}");
    }
    for args in [
        ["check", "--step-limit", "1", core.as_str()],
        ["check", core.as_str(), "--step-limit", "1"],
    ] {
        let o = antt(&args);
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(3), "{args:?}: {err}");
        assert!(err.contains("[ResourceLimit]"), "{args:?}: {err}");
    }
}

/// A flag given twice and a spelling that antt does not know are usage errors: two lines, of which the first names the flag, and not the whole
/// usage text.
#[test]
fn a_flag_twice_or_unknown_is_a_usage_error() {
    let core = church();
    let cases: [&[&str]; 4] = [
        &["check", "-j", "1", "-j", "2", &core],
        &["check", "--step-limit", "9", &core, "--step-limit", "8"],
        &["check", "--timings", "--timings", &core],
        &["check", "--jobs", "1", &core],
    ];
    for args in cases {
        let o = antt(args);
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(is_usage_error(&o), "{args:?}: {err}");
        assert_eq!(err.lines().count(), 2, "{args:?}: {err}");
        let flag = args.iter().rfind(|a| a.starts_with('-')).expect("a flag");
        let named = format!("antt: `{flag}` is not a flag that `antt check` takes");
        let first = err.lines().next().unwrap_or_default();
        assert!(first.starts_with(&named), "{args:?}: {first}");
    }
}

/// `antt --version` prints one line on standard output, with the build's stamp, and exits 0. The help names whom a bug is reported to.
#[test]
fn the_version_is_one_line_and_the_help_has_an_address() {
    let o = antt(&["--version"]);
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(0), "{out}");
    let begins = format!("antt {} (build ", env!("CARGO_PKG_VERSION"));
    assert!(
        out.starts_with(&begins) && out.lines().count() == 1,
        "{out}"
    );
    let help = antt(&["help"]);
    let help = String::from_utf8_lossy(&help.stdout);
    let address = format!("report it to {}", antt_elab::report::REPORT_BUGS_TO);
    assert!(help.contains(&address), "{help}");
}

/// `--help` or `-h`, before the command or anywhere after it, and `antt help CMD` print that command's own help on standard output, exit 0: its
/// synopsis, what it does, and a line for each of its flags. FILE need not exist. (That its lines are short and keep step with the usage text:
/// `help_tests` in `src/lib.rs`.)
#[test]
fn a_command_has_a_help_of_its_own() {
    for cmd in [
        "check", "print", "nf", "type", "fmt", "lsp", "info", "tokens", "report", "init",
    ] {
        let asked: [&[&str]; 7] = [
            &[cmd, "--help"],
            &[cmd, "-h"],
            &["help", cmd],
            &["--help", cmd],
            &["-h", cmd],
            &[cmd, "/nonexistent/A.antt", "--help"],
            &["--help", cmd, "/nonexistent/A.antt"],
        ];
        let first = antt(asked[0]);
        for args in asked {
            let o = antt(args);
            let out = String::from_utf8_lossy(&o.stdout);
            assert_eq!(o.status.code(), Some(0), "{args:?}: {out}");
            assert!(o.stderr.is_empty(), "{args:?}");
            assert!(
                out.starts_with(&format!("usage: antt {cmd}")),
                "{args:?}: {out}"
            );
            assert_eq!(o.stdout, first.stdout, "{args:?}");
        }
    }
    let check = antt(&["check", "--help"]);
    let out = String::from_utf8_lossy(&check.stdout);
    for line in [
        "  --no-cache: reads and writes nothing in the cache, and checks everything in this run; ",
        "  --step-limit N: the most kernel steps that one task may take; ",
        "  --process-memory SIZE: ",
        "exit status: 0 accepted; 1 refused; 2 called incorrectly; 3 could not tell: ",
    ] {
        assert!(out.lines().any(|l| l.starts_with(line)), "{line}: {out}");
    }
    let nf = antt(&["nf", "--help"]);
    assert!(String::from_utf8_lossy(&nf.stdout).contains("here 0 says only that"));
    // (a flag of another command is not told)
    assert!(
        !out.contains("--shared") && !out.contains("--type-limit"),
        "{out}"
    );
    // (the whole text is still there, and a word that is no command has no help)
    assert!(antt(&["help"]).stdout.len() > 4 * check.stdout.len());
    assert!(is_usage_error(&antt(&["frobnicate", "--help"])));
    // and asked for by name first, a word that is no command is the same usage error (#130)
    for args in [
        ["help", "frobnicate"],
        ["--help", "frobnicate"],
        ["-h", "frobnicate"],
    ] {
        assert!(is_usage_error(&antt(&args)), "{args:?}");
    }
}

/// A command that is given too few arguments or too many says what it takes and what it was given, in two lines, and not the whole
/// usage text.
#[test]
fn a_wrong_number_of_arguments_gets_a_reason() {
    for (args, says, usage) in [
        (
            &["check", "A.antt", "B.antt"][..],
            "antt: `antt check` takes one FILE or DIR, and 2 arguments were given: A.antt B.antt",
            "usage: antt check [flags] FILE|DIR (`antt check --help` says what each flag does)",
        ),
        (
            &["check"][..],
            "antt: `antt check` takes one FILE or DIR, and none was given",
            "usage: antt check [flags] FILE|DIR (`antt check --help` says what each flag does)",
        ),
        (
            &["type", "A.antt"][..],
            "antt: `antt type` takes a FILE and a NAME, and `A.antt` alone was given",
            "usage: antt type [flags] FILE NAME (`antt type --help` says what each flag does)",
        ),
        (
            &["report", "A.antt", "B.antt"][..],
            "antt: `antt report` takes one FILE or DIR, and 2 arguments were given: A.antt B.antt",
            "usage: antt report [flags] FILE.antt|DIR (`antt report --help` says what each flag does)",
        ),
        // (of a long list the first three)
        (
            &["check", "A.antt", "B.antt", "C.antt", "D.antt", "E.antt"][..],
            "antt: `antt check` takes one FILE or DIR, and 5 arguments were given: A.antt B.antt C.antt …",
            "usage: antt check [flags] FILE|DIR (`antt check --help` says what each flag does)",
        ),
        // (a position that is no position)
        (
            &["info", "A.antt:3"][..],
            "antt: `A.antt:3` is none of FILE, FILE:LINE:COL and FILE:LINE:COL-LINE:COL, with each LINE and COL a whole number",
            "usage: antt info [flags] FILE[:LINE:COL[-LINE:COL]] (`antt info --help` says what each flag does)",
        ),
        (
            &["info", "A.antt:x:y"][..],
            "antt: `A.antt:x:y` is none of FILE, FILE:LINE:COL and FILE:LINE:COL-LINE:COL, with each LINE and COL a whole number",
            "usage: antt info [flags] FILE[:LINE:COL[-LINE:COL]] (`antt info --help` says what each flag does)",
        ),
        // (of two that begin with a dash the one with two is named: a NAME may begin with one)
        (
            &["nf", "A.antt", "-x", "--bogus"][..],
            "antt: `--bogus` is not a flag that `antt nf` takes (or it was given twice)",
            "usage: antt nf [flags] FILE NAME (`antt nf --help` says what each flag does)",
        ),
        // (`--json` is for checked files: a source file, no file at all, and `--standalone` beside it are miscalls)
        (
            &["print", "--json", "A.antt"][..],
            "antt: `antt print --json` takes checked files (FILE.oantt), interfaces (FILE.iantt) and folders: `A.antt` is none of these",
            "usage: antt print --json [-j N] FILE.oantt…|FILE.iantt…|DIR… (`antt print --help` says what each flag does)",
        ),
        (
            &["print", "--json"][..],
            "antt: `antt print --json` takes checked files (FILE.oantt), interfaces (FILE.iantt) and folders, and none was given",
            "usage: antt print --json [-j N] FILE.oantt…|FILE.iantt…|DIR… (`antt print --help` says what each flag does)",
        ),
        (
            &["print", "--json", "--standalone", "A.oantt"][..],
            "antt: `--standalone` has no meaning with `--json`",
            "usage: antt print --json [-j N] FILE.oantt…|FILE.iantt…|DIR… (`antt print --help` says what each flag does)",
        ),
        // (a flag that the command does not take, or that was given twice, is what is wrong)
        (
            &["report", "--declared", "A.antt"][..],
            "antt: `--declared` goes with `antt report DIR` alone, because the report of a FILE already lists its declarations",
            "usage: antt report [flags] FILE.antt|DIR (`antt report --help` says what each flag does)",
        ),
        (
            &["report", "-j", "4", "A.antt"][..],
            "antt: `-j` goes with `antt report DIR` alone: a FILE and the modules that it imports are elaborated one after the other",
            "usage: antt report [flags] FILE.antt|DIR (`antt report --help` says what each flag does)",
        ),
        (
            &["fmt", "--check", "-j", "2", "A.antt"][..],
            "antt: `-j` is not a flag that `antt fmt` takes (or it was given twice)",
            "usage: antt fmt [--check | --stdout] FILE… (`antt fmt --help` says what each flag does)",
        ),
        (
            &["fmt", "--stdout", "A.antt", "B.antt"][..],
            "antt: `antt fmt` takes one or more FILEs, or exactly one with --stdout, and 2 arguments were given: A.antt B.antt",
            "usage: antt fmt [--check | --stdout] FILE… (`antt fmt --help` says what each flag does)",
        ),
        (
            &["check", "-j", "1", "-j", "2", "A.antt"][..],
            "antt: `-j` is not a flag that `antt check` takes (or it was given twice)",
            "usage: antt check [flags] FILE|DIR (`antt check --help` says what each flag does)",
        ),
    ] {
        let o = antt(args);
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {err}");
        assert_eq!(err.lines().collect::<Vec<_>>(), [says, usage], "{args:?}");
    }
    // (what the second line names is there)
    let help = antt(&["help"]);
    assert!(String::from_utf8_lossy(&help.stdout).starts_with("usage: antt check"));
}

/// A word that is no command is a usage error. It is named, with the commands that there are, in two lines.
#[test]
fn a_word_that_is_no_command_is_named() {
    for args in [&["frobnicate", "."][..], &["frobnicate"][..]] {
        let o = antt(args);
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(is_usage_error(&o), "{args:?}: {err}");
        assert!(
            !err.contains(&format!("antt {}", args[0])),
            "{args:?}: {err}"
        );
        assert_eq!(
            err.lines().collect::<Vec<_>>(),
            [
                &*format!("antt: `{}` is not a command", args[0]),
                "usage: antt COMMAND …, with COMMAND one of check, print, nf, type, fmt, lsp, info, tokens, report, interface, init (`antt help` has every command and flag)"
            ],
            "{args:?}"
        );
    }
}

/// A help word after `--version` prints the whole usage text, as it does before it: `--version` is no command, so it has no help of its own.
#[test]
fn a_help_word_after_version_prints_the_usage() {
    for args in [
        &["--version", "--help"][..],
        &["--version", "-h"][..],
        &["--version", "extra", "--help"][..],
    ] {
        let o = antt(args);
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {err}");
        assert!(o.stdout.starts_with(b"usage: antt check"), "{args:?}");
        assert!(err.is_empty(), "{args:?}: {err}");
    }
    // (with no help word, what follows `--version` is still an error)
    let o = antt(&["--version", "extra"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
}

/// Which command takes which flag. Each command is given one flag and a file that does not exist: a
/// flag that it takes leaves it to complain of the file, and any other is a usage error.
#[test]
fn each_command_takes_its_own_flags_and_no_others() {
    const COMMANDS: [&str; 7] = ["check", "print", "nf", "type", "report", "info", "tokens"];
    let flags: [(&[&str], [bool; 7]); 12] = [
        (&["--allow-native-ext", "nat"], [true; 7]),
        (
            &["--memory-limit", "1GiB"],
            [true, true, true, true, true, false, false],
        ),
        (&["--step-limit", "9"], [true; 7]),
        (
            &["--arena-nodes", "100000"],
            [true, true, true, true, true, false, false],
        ),
        (&["-j", "1"], [true, true, true, true, false, false, false]),
        (
            &["--allow-holes"],
            [true, false, false, false, true, false, false],
        ),
        (
            &["--no-advice"],
            [true, false, false, false, true, false, false],
        ),
        (&["--no-cache"], [true; 7]),
        (
            &["--goals"],
            [true, false, false, false, true, false, false],
        ),
        (
            &["--timings"],
            [true, false, false, false, false, false, false],
        ),
        (
            &["--json"],
            [false, false, false, false, false, true, false],
        ),
        (
            &["--shared"],
            [false, false, true, false, false, false, false],
        ),
    ];
    for (flag, takes) in flags {
        for (cmd, taken) in COMMANDS.into_iter().zip(takes) {
            let mut args = vec![cmd, "/nonexistent/X.antt"];
            if matches!(cmd, "nf" | "type") {
                args.push("x");
            }
            args.extend(flag);
            let o = antt(&args);
            let err = String::from_utf8_lossy(&o.stderr);
            assert_eq!(!is_usage_error(&o), taken, "{args:?}: {err}");
        }
    }
}

/// `--recheck-links` without its DIR is said to want one, where it stands last and where a flag follows it: that flag is
/// not read as the DIR, and the flag is not refused as one that the command does not take.
#[test]
fn a_missing_dir_of_recheck_links_is_said() {
    for args in [
        &["check", "--recheck-links", "--no-cache", "A.antt"][..],
        &["check", "A.antt", "--recheck-links"][..],
        &["report", "--recheck-links", "--declared", "A"][..],
    ] {
        let o = antt(args);
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {err}");
        assert_eq!(
            err.lines().collect::<Vec<_>>(),
            [
                "antt: --recheck-links takes a DIR, the folder that holds the records of all the steps"
            ],
            "{args:?}"
        );
    }
}
