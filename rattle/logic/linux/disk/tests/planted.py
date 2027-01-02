#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Plants one error at a time in a copy, and passes if antt then refuses the named lemma.

`model` changes the model. Its first change makes each write durable at once, which would make any
program safe. The others each drop an assumption, so none is in the model without a use.
`replace` changes the program that replaces a file, and `calls` its system calls. `here` lets the
calls that take a folder's descriptor claim too much, and those about a file's mode and owner.

    planted.py model|replace|calls|here [ANTT]
"""

import concurrent.futures
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

ANTT = sys.argv[2] if len(sys.argv) > 2 else "antt"
DISK = pathlib.Path(__file__).resolve().parent.parent

WRITE = "with_file disk n (changed (disk.files n) (overwrite (content (disk.files n)) at bytes))"
FLUSH = "act disk (sync_file n) = with_file disk n (settled (content (disk.files n)))"
FOLDER = """act disk (sync_folder n) =
    with_folder disk n (record { synced = names_of (disk.folders n); later = [] })"""
MODEL = [
    ("strong_model", "a_write_may_be_lost", WRITE,
     "with_file disk n (settled (overwrite (content (disk.files n)) at bytes))"),
    ("no_A1_shorter", "settled_survives", "  pub no_shorter :", "  pub other_shorter :"),
    ("no_A1_longer", "settled_survives", "  pub no_longer :", "  pub other_longer :"),
    ("no_A2", "settled_survives", "  pub bytes :\n", "  pub other_bytes :\n"),
    ("no_A3", "renamed", "[ (from_name, none), (to_name, some file) ] ∷ folder.later",
     "[ (from_name, none) ] ∷ [ (to_name, some file) ] ∷ folder.later"),
    ("no_A4", "settled_holds", "Kept synced [] left = left ≡ synced", "Kept synced [] left = left ≡ left"),
    ("no_A5", "after_sync", FLUSH, "act disk (sync_file n) = disk"),
    ("no_A6", "new_after_the_folder", FOLDER, "act disk (sync_folder n) = disk"),
    ("no_A7", "after_create", "cond (eqb disk.next other) (settled []) (disk.files other)",
     "cond (eqb disk.next other) (settled [ 0 ]) (disk.files other)"),
]

TAIL = "[ sync_file file, rename folder partial name, sync_folder folder ]"
START = "create folder partial ∷ writes file 0 pieces"
REPLACE = [
    ("no_fsync", "replace_is_old_or_new", TAIL, "[ rename folder partial name, sync_folder folder ]"),
    ("rename_before_the_fsync", "replace_is_old_or_new", TAIL,
     "[ rename folder partial name, sync_file file, sync_folder folder ]"),
    ("rename_before_the_writes", "replace_is_old_or_new", START + "\n    ++ " + TAIL,
     "create folder partial ∷ rename folder partial name ∷ writes file 0 pieces\n"
     "    ++ [ sync_file file, sync_folder folder ]"),
    ("fsync_of_another_file", "replace_is_old_or_new", TAIL,
     "[ sync_file (suc file), rename folder partial name, sync_folder folder ]"),
    ("no_fsync_of_the_folder", "replace_is_durable", TAIL, "[ sync_file file, rename folder partial name ]"),
]
FLUSH_IT = 'called "fsync" [ descriptor ] [] 0,'
CLOSE_IT = 'called "close" [ descriptor ] [] 0,'
RENAME_IT = 'called "rename" [] [ partial_path, path ] 0,'
ENDING = f"{FLUSH_IT} {CLOSE_IT}\n        {RENAME_IT}"
CALLS = [
    ("no_sync_all", "ending_asks", ENDING, f"{CLOSE_IT} {RENAME_IT}"),
    ("rename_before_sync_all", "ending_asks", ENDING, f"{RENAME_IT} {FLUSH_IT} {CLOSE_IT}"),
]
BOTH_HERE = "from_here [ get_or arguments 0 0, get_or arguments 1 0 ]"
FROM = "from_here [ get_or arguments 0 0 ]"
UNLINK = "\n        (cond (eqb (get_or arguments 1 0) 0) (unlink_path path) none)"
LOOK = "\n        (cond (eqb (get_or arguments 1 0) 0) (some ([], now.handles)) none)"
OPEN_FAILS = "(from_here [ get_or arguments 0 0 ] (open_fails (get_or arguments 1 0) error))"
MAY_MAKE = "(cond (has_flag flags 0x80) (cond (eqb error 17) nothing none) none)"
# What `fails` says of each call, the lemma about EIO, the one about another error, and those about calls that the
# model doesn't know.
BY_PATH = '|| is_call "newfstatat" name) (look_from arguments)'
BY_DESCRIPTOR = "(is_about_a_file name) (keep (get_or arguments 0 0))"
FAILURES = [
    ("unlinkat", BY_PATH, "a_failed_removal_is_unknown", "a_refused_removal_does_nothing",
     ["a_refused_removal_from_another_is_unknown", "a_refused_removal_with_a_flag_is_unknown"]),
    ("newfstatat", BY_PATH, "a_failed_look_is_unknown", "a_refused_look_does_nothing",
     ["a_refused_look_from_another_is_unknown", "a_refused_look_with_a_flag_is_unknown"]),
    ("fstat", BY_DESCRIPTOR, "a_failed_status_is_unknown", "a_refused_status_does_nothing",
     ["a_refused_status_elsewhere_is_unknown"]),
    ("fchmod", BY_DESCRIPTOR, "a_failed_mode_is_unknown", "a_refused_mode_does_nothing",
     ["a_refused_mode_elsewhere_is_unknown"]),
    ("fchown", BY_DESCRIPTOR, "a_failed_owner_is_unknown", "a_refused_owner_does_nothing",
     ["a_refused_owner_elsewhere_is_unknown"]),
]


def but_for(name, rule, answer):
    """The rule, with another answer for this call."""
    test, effect = rule.split(") (", 1)
    return f'{test}) (cond (is_call "{name}" name) {answer} ({effect})'


HERE = [
    ("openat_from_any_folder", "another_folder_is_unknown", "from_here [ get_or arguments 0 0 ] (open_path",
     "from_here [] (open_path"),
    ("renameat2_from_any_folder", "a_rename_from_another_is_unknown", BOTH_HERE + "\n        (cond",
     "from_here [ get_or arguments 1 0 ]\n        (cond"),
    ("renameat2_to_any_folder", "a_rename_to_another_is_unknown", BOTH_HERE + "\n        (cond",
     "from_here [ get_or arguments 0 0 ]\n        (cond"),
    ("renameat2_with_any_flag", "an_exchange_is_unknown",
     "(cond (eqb (get_or arguments 2 0) 0) (rename_path from_path to_path) none)",
     "(rename_path from_path to_path)"),
    ("openat_that_ends_in_EIO", "a_failed_open_is_unknown", "cond (eqb error 5) none (",
     'cond (eqb error 5) (cond (is_call "openat" name) (some ([], now.handles)) none) ('),
    ("renameat2_that_ends_in_EIO", "a_failed_rename_is_unknown", "cond (eqb error 5) none (",
     'cond (eqb error 5) (cond (is_call "renameat2" name) (some ([], now.handles)) none) ('),
    ("openat_that_fails_left_out", "a_refused_open_does_nothing", OPEN_FAILS, "none"),
    ("openat_that_fails_in_any_folder", "a_refusal_in_another_folder_is_unknown", OPEN_FAILS,
     "(open_fails (get_or arguments 1 0) error)"),
    ("openat_that_fails_with_its_mode", "open_fails_as_openat", OPEN_FAILS,
     "(from_here [ get_or arguments 0 0 ] (open_fails (get_or arguments 2 0) error))"),
    ("a_new_file_refused_with_any_error", "a_new_file_that_was_refused_is_unknown", MAY_MAKE,
     "(cond (has_flag flags 0x80) nothing none)"),
    ("a_new_file_refused_without_O_EXCL", "a_refused_open_that_makes_files_is_unknown", MAY_MAKE,
     "(cond (eqb error 17) nothing none)"),
    ("EEXIST_left_out", "a_file_that_was_there_is_left_alone", MAY_MAKE, "none"),
    ("renameat2_that_fails_left_out", "a_refused_rename_does_nothing",
     "(cond (eqb (get_or arguments 2 0) 0) nothing none)", "none"),
    ("renameat2_that_fails_with_any_flag", "a_refused_exchange_is_unknown",
     "(cond (eqb (get_or arguments 2 0) 0) nothing none)", "nothing"),
    ("renameat2_that_fails_to_any_folder", "a_refused_rename_to_another_is_unknown", BOTH_HERE + "\n                  (cond",
     "from_here [ get_or arguments 0 0 ]\n                  (cond"),
    ("openat_gives_another_descriptor", "opens_as_open", "(open_path (get_or arguments 1 0) result path)",
     "(open_path (get_or arguments 1 0) 7 path)"),
    ("renameat2_that_replaces_nothing", "one_that_replaces_nothing_is_unknown",
     "(cond (eqb (get_or arguments 2 0) 0) (rename_path",
     "(cond (eqb (get_or arguments 2 0) 0 || eqb (get_or arguments 2 0) 1) (rename_path"),
    ("an_exclusive_open_that_keeps_the_old_bytes", "an_exclusive_open_of_a_file_is_unknown",
     "cond (has_flag flags 0x80) none", "cond false none"),
    ("an_exclusive_open_left_out", "an_exclusive_open_creates", "cond (has_flag flags 0x40)\n          (opens_file",
     "cond (cond (has_flag flags 0x80) false (has_flag flags 0x40))\n          (opens_file"),
    ("an_exclusive_open_that_need_not_create", "an_exclusive_open_that_creates_nothing_is_unknown",
     "cond (has_flag flags 0x40)\n          (opens_file", "cond (has_flag flags 0x40 || has_flag flags 0x80)\n          (opens_file"),
    ("unlinkat_from_any_folder", "a_removal_from_another_is_unknown", FROM + UNLINK, "from_here []" + UNLINK),
    ("unlinkat_of_a_folder", "a_removal_of_a_folder_is_unknown", UNLINK, "\n        (unlink_path path)"),
    ("newfstatat_from_any_folder", "a_look_from_another_is_unknown", FROM + LOOK, "from_here []" + LOOK),
    ("newfstatat_with_any_flag", "a_look_with_a_flag_is_unknown", LOOK, "\n        (some ([], now.handles))"),
    ("a_mode_that_flushes", "a_mode_flushes_nothing", "(keep first)", "(sync first)"),
    ("a_mode_of_nothing", "a_mode_of_what_isnt_open_is_unknown", "[ some _ ↦ some ([], now.handles) | none ↦ none ]",
     "[ some _ ↦ some ([], now.handles) | none ↦ some ([], now.handles) ]"),
]
for call, rule, after_eio, after_another, unknown in FAILURES:
    HERE += [
        (call + "_that_ends_in_EIO", after_eio, "cond (eqb error 5) none (",
         'cond (eqb error 5) (cond (is_call "%s" name) (some ([], now.handles)) none) (' % call),
        (call + "_that_fails_left_out", after_another, rule, but_for(call, rule, "none")),
    ] + [
        (f"{call}_that_fails_anyhow_{n}", lemma, rule, but_for(call, rule, "nothing"))
        for n, lemma in enumerate(unknown)
    ]
# The file that each group changes, and the libraries that are then checked.
GROUPS = {
    "model": ("src/Disk.antt", ["src", "tests/src"], MODEL),
    "replace": ("src/Replace.antt", ["src", "tests/src"], REPLACE),
    "calls": ("calls/src/Program.antt", ["calls/src"], CALLS),
    "here": ("calls/src/Effect.antt", ["calls/src", "calls/tests/src"], HERE),
}


def lay_out(copy):
    """Copies the libraries of this folder. What they mount from elsewhere stays where it is."""
    for project in DISK.rglob("antt-project.json"):
        folder = project.parent
        there = copy / folder.relative_to(DISK)
        shutil.copytree(folder / "src", there / "src")
        text = json.loads(project.read_text())
        for name, path in text["mounts"].items():
            mounted = (folder / path).resolve()
            if not mounted.is_relative_to(DISK):
                text["mounts"][name] = str(mounted)
        (there / "antt-project.json").write_text(json.dumps(text))


def check(folder):
    run = subprocess.run([ANTT, "check", "-j", "1", str(folder)], capture_output=True, text=True)
    return run.returncode, run.stdout + run.stderr


def refuses(words, lemma):
    """Whether an error is about the lemma. A note and a warning name theirs in the same way, and refuse nothing."""
    return any(f"in `{lemma}`" in line and ": note: " not in line and ": warning: " not in line for line in words.splitlines())


def unchanged(libraries, work):
    copy = work / "unchanged/disk"
    lay_out(copy)
    passed = all(check(copy / library)[0] == 0 for library in libraries)
    return passed, "accepted" if passed else "refused"


def refused(path, libraries, change, work):
    name, lemma, old, new = change
    copy = work / name / "disk"
    lay_out(copy)
    file = copy / path
    text = file.read_text()
    if text.count(old) != 1:
        return False, f"the rule stands {text.count(old)} times in {path}"
    file.write_text(text.replace(old, new))
    # A change that is no more than bad syntax shows nothing.
    if path == "src/Disk.antt" and check(file)[0] != 0:
        return False, "the changed model itself is refused"
    hit = False
    for library in libraries:
        status, words = check(copy / library)
        hit = hit or status == 1 and refuses(words, lemma)
        if status not in (0, 1) or ": Parse:" in words or ": Scope:" in words:
            return False, f"antt ended with {status}, not for the lemma"
    if hit:
        return True, f"`{lemma}` is refused"
    return False, f"`{lemma}` is still accepted"


def main():
    path, libraries, changes = GROUPS[sys.argv[1]]
    with tempfile.TemporaryDirectory() as folder:
        work = pathlib.Path(folder)
        os.environ.setdefault("ANTT_CACHE_DIR", str(work / "cache"))
        os.environ["ANTT_NO_PROJECT_YAML"] = "1"
        # This one goes first and alone, and fills the cache for the others.
        names, results = ["unchanged"], [unchanged(libraries, work)]
        with concurrent.futures.ThreadPoolExecutor(3) as pool:
            results += pool.map(lambda change: refused(path, libraries, change, work), changes)
        names += [f"{change[0]}_refused" for change in changes]
    for name, (passed, why) in zip(names, results):
        print(f"{'ok  ' if passed else 'FAIL'} {name}: {why}")
    count = sum(passed for passed, _ in results)
    print(f"{count} of {len(results)} ok")
    return 0 if count == len(results) else 1


if __name__ == "__main__":
    sys.exit(main())
