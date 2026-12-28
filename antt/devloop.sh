#!/usr/bin/env bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
# Modified by the Open Rattle contributors, 2026.

# antt devloop — the gate. This script is what "green" means here: run it before every commit and every hand-off.
#
#   ./devloop.sh               # whole workspace, every test and every step,
#                              # and the gate for the changes that "What --landing leaves out" names
#   ./devloop.sh --landing     # an ordinary landing's gate: all but what "What --landing leaves out" below lists
#   ./devloop.sh --landing --kernel   # the same, and the steps for a change to a kernel
#   ./devloop.sh antt-terms   # one crate (--landing applies to it too)
#   FMT_CHECK=1 ./devloop.sh   # reviewers: check formatting and Cargo.lock instead of rewriting them
#
# Steps, in the order of the log: the lock fits (under FMT_CHECK) -> fmt -> every debug-only check has its row -> docs/elaborator/codes/ is what the sources declare -> the editor's grammar matches the table of words -> the spelling is American -> the nesting floor's tool passes its own cases -> the tool that runs the tests passes its own cases -> the tool that pastes prints back passes its own cases -> the faults that tools/statement-faults plants still fit -> the faults that tools/match-faults plants still fit -> the tool that sweeps sketches passes its own cases -> the tool that makes long mismatches passes its own cases -> the tool that runs right texts under ladders of limits passes its own cases -> no `use` path below a library's root begins with a module of the library's top -> the test programs are built -> clippy -D warnings -> the build with a second kernel compiles -> antt-elab with each of the two audits, and their tests -> the controls of the second reading -> antt-judge's tests in its three test builds -> the release profile compiles -> the crates that Rattle links compile as Rattle builds them -> the tests of API misuse with
# debug assertions off -> test
# -> antt-appendvec and the kernels' unsafe code are unchanged since Miri last passed
# them -> the one dependency of antt-terms -> antt-judge's two, and no global state -> what the proved kernel links, and its global state -> what the elaborator's four crates link, and no global state -> addresses as keys -> antt-core links no elaborator -> unsafe code -> dependency allowlist -> trusted admission granted in one
# place -> orphan
# modules -> generated files are fresh -> every recursion checks the stack
# budget, is a loop or is excused -> private-name exposure (warn-only) -> the tool that mends private names in
# public types passes its own cases.
# The long ones run in the background and are waited for at their place in that order ("Lanes" below).
set -euo pipefail

# What --landing leaves out. The run without the flag leaves out nothing. It is the gate for a change to the cache or
# to what a check reuses after an edit, to checking on several threads, to how steps are counted, to
# a limit on stack or memory, or to code that only an audit build of antt-elab compiles. The last line of a --landing run names what it left out,
# so its log cannot be taken for the whole run's.
# 1. LANDING_SKIP: test programs, as package:test-target (a file under that package's tests/). Each one's own
#    header says what it checks. Each takes 100 to 520 s by the clock. Most check that two ways of checking the same texts agree:
#    with and without the cache, on one thread and on many.
#    Adding an entry is a reviewed, one-line change; an entry that names no test target fails the run.
# 2. tools/par-tests/landing-skip-tests.txt: single tests of a program that runs, by name. The file's head says more.
# 3. antt-elab's two audit builds and its second reading, and antt-judge's three test builds (AUDITS below).
# 4. The steps for a change to a kernel, except where OF_A_KERNEL below says otherwise.
LANDING_SKIP=(antt:schedule_oracle antt:incremental_oracle antt:library_session_oracle antt:walks_oracle
  antt:cli_process_memory antt:parallel_oracle antt:artifact_identity_oracle antt:one_session_oracle
  antt:surface_steps_oracle antt:deep_recursion antt-elab:beneath antt-elab:memory_of_a_chain_of_waits)

# Either variable replaces cargo's configured flags, those of tools/cfg/*.toml too, and cargo says nothing.
if [[ -n "${RUSTFLAGS+x}${CARGO_ENCODED_RUSTFLAGS+x}" ]]; then
  echo "devloop.sh: RUSTFLAGS or CARGO_ENCODED_RUSTFLAGS is set. Unset it and run again: with it, the steps that use tools/cfg would test a plain build." >&2
  exit 2
fi

INVOKED_FROM="$(pwd -P)"
cd "$(dirname "$0")"

# A build directory for this checkout alone, whatever CARGO_TARGET_DIR says: checkouts that share one can test each
# other's programs. It lies in the user's cache directory, where no other user can put a program. DEVLOOP_TARGET_DIR overrides.
WS_HASH=$(pwd -P | sha256sum | cut -c1-16)
ISOLATED="${DEVLOOP_TARGET_DIR:-${XDG_CACHE_HOME:-${HOME}/.cache}/antt-devloop/${WS_HASH}}"
# (made absolute against the directory the script was invoked from: cargo resolves a relative
# target dir against each crate, and a relative ANTT_CACHE_DIR names no cache directory at all)
[[ "${ISOLATED}" = /* ]] || ISOLATED="${INVOKED_FROM}/${ISOLATED}"
export CARGO_TARGET_DIR="${ISOLATED}/target" CARGO_BUILD_BUILD_DIR="${ISOLATED}/build"
# the checked-module artifact cache (docs/packaging.md §4.3a) likewise isolated and emptied, so a
# gate never reads artifacts another build wrote nor litters ~/.cache/antt
export ANTT_CACHE_DIR="${ISOLATED}/antt-cache"
rm -rf "${ANTT_CACHE_DIR}"
echo "== build dirs: ${ISOLATED}"

LANDING=""
KERNEL=""
CRATE=""
for arg in "$@"; do
  case "$arg" in
    --landing) LANDING=1 ;;
    --kernel) KERNEL=1 ;;
    -*)
      echo "devloop.sh: unknown option $arg (there are two: --landing and --kernel)" >&2
      exit 2
      ;;
    *)
      if [[ -n "$CRATE" ]]; then
        echo "devloop.sh: at most one crate argument (got: $*)" >&2
        exit 2
      fi
      CRATE="$arg"
      ;;
  esac
done
if [[ -n "$CRATE" ]]; then SCOPE=(-p "$CRATE"); else SCOPE=(--workspace); fi

# The steps for a change to a kernel: the whole run has them, and a --landing run of the workspace when --kernel says so.
OF_A_KERNEL=""
[[ -z "$CRATE" && ( -z "$LANDING" || -n "$KERNEL" ) ]] && OF_A_KERNEL=1
# Among them are the tests of API misuse with debug assertions off, which the runs of antt-terms and antt-text have too.
API_MISUSE=""
[[ "$CRATE" == antt-terms || "$CRATE" == antt-text || -n "$OF_A_KERNEL" ]] && API_MISUSE=1
# The tests that tools/par-tests/landing-skip-tests.txt names, and the audit builds, are antt-elab's.
OF_THE_ELABORATOR=""
[[ -z "$CRATE" || "$CRATE" =~ ^antt-(elab|refiner|tactics|tree|values)$ ]] && OF_THE_ELABORATOR=1
ELAB_CUT=""
ELAB_LONG=""
if [[ -z "$CRATE" || "$CRATE" == antt-elab ]]; then
  if [[ -n "$LANDING" ]]; then ELAB_CUT=1; else ELAB_LONG=1; fi
fi

# Lanes. Each long step runs in the background, as a lane. Clippy, the audit builds, the release
# profile and the recursion audit start while the foreground builds the test programs; the tests
# start when those are built. With every lane running, a whole run peaked at 38 GB.
#   lane NAME FUNCTION   starts FUNCTION in a shell of its own and keeps what it prints
#   join NAME            waits for it, prints that where the step always stood in this log, and fails if it failed
# Where a lane does call cargo it may wait for the foreground's lock on the build directory, and the
# foreground for its: cargo says "Blocking waiting for file lock", and neither is harmed.
# If this script ends early, the lanes that still run are ended with it, each with all that it started. They
# stay in this script's process group, so whatever ends that group (timeout, for one) ends them too.
# DEVLOOP_SERIAL=1 runs each lane to its end where it starts, one at a time: slower, but within a 16 GB
# machine such as a free CI runner. The log reads the same either way.
declare -A LANE_PID=()
declare -A LANE_STATUS=()
lane() {
  mkdir -p "$ISOLATED"
  # shellcheck disable=SC2030 # LANE is meant for the lane's shell alone
  ( set -euo pipefail; LANE=$1; "$2" ) >"$ISOLATED/lane-$1.out" 2>&1 </dev/null &
  LANE_PID[$1]=$!
  if [[ -n "${DEVLOOP_SERIAL:-}" ]]; then
    # Started and then waited for, never `( … ) || status=$?`: bash ignores `set -e` in all that stands
    # left of an `||`, so there a step that fails before the lane's last one would be passed over.
    local status=0
    wait "${LANE_PID[$1]}" || status=$?
    unset "LANE_PID[$1]"
    LANE_STATUS[$1]=$status
  fi
}
# Called first in a lane: gives its cargo directories of its own, so that it waits for no other's lock.
apart() {
  # shellcheck disable=SC2031 # this runs in the lane's shell, where LANE is set
  export CARGO_TARGET_DIR="$ISOLATED/lanes/$LANE/target" CARGO_BUILD_BUILD_DIR="$ISOLATED/lanes/$LANE/build"
}
# The same with no incremental cache, which would take gigabytes of disk.
apart_and_small() {
  apart
  export CARGO_INCREMENTAL=0
}
join() {
  local status=0
  if [[ -n "${LANE_STATUS[$1]+x}" ]]; then
    status=${LANE_STATUS[$1]}
    unset "LANE_STATUS[$1]"
  else
    wait "${LANE_PID[$1]}" || status=$?
    unset "LANE_PID[$1]"
  fi
  cat "$ISOLATED/lane-$1.out"
  [[ "$status" == 0 ]] || echo "devloop.sh: the step above failed (lane $1, status $status)"
  return "$status"
}
# (the parent first, so that it starts nothing new while its children are being ended)
end_with_children() {
  local child children
  children=$(pgrep -P "$1" || true)
  kill -TERM "$1" 2>/dev/null || true
  for child in $children; do end_with_children "$child"; done
}
end_lanes() {
  local pid
  for pid in "${LANE_PID[@]}"; do end_with_children "$pid"; done
}
# shellcheck source=/dev/null
source tools/workspace/own-workspace.sh
trap 'end_lanes; leave_own_workspace' EXIT
own_workspace

if [[ -n "${FMT_CHECK:-}" ]]; then
  echo "== Cargo.lock fits the manifests"
  cargo fetch --locked
fi

echo "== fmt${FMT_CHECK:+ (check only)}"
FMT_ARGS=()
[[ -n "${FMT_CHECK:-}" ]] && FMT_ARGS=(--check)
if [[ -n "$CRATE" ]]; then
  cargo fmt -p "$CRATE" -- "${FMT_ARGS[@]}"
else
  cargo fmt --all -- "${FMT_ARGS[@]}"
fi

echo "== docs/debug-only-checks.md matches the debug_assert and debug_assertions lines in the crates' sources (tools/debug-only-places/places.py)"
# A check that runs only with debug assertions guards nothing in a release build, so
# docs/debug-only-checks.md gives each debug_assert! or cfg(debug_assertions) a reason to stay.
# It builds nothing, so it stands early. --cases tests the tool itself first.
python3 tools/debug-only-places/places.py --cases
python3 tools/debug-only-places/places.py --check

echo "== docs/elaborator/codes/ is what the sources declare (tools/codes-page/codes.py)"
# The catalog of the codes of antt's findings, and of the types of their fields, is made from the declarations, doc
# comments and all. A change that adds or rewords a finding, or a type that `shaped!` declares, makes it anew:
# python3 tools/codes-page/codes.py --write
# It builds nothing, so it stands early. --cases tests the tool itself first. (A unit test holds the findings'
# pages to the tables that the compiler makes of the same declarations.)
python3 tools/codes-page/codes.py --cases
python3 tools/codes-page/codes.py --check

echo "== the editor's grammar matches the table of words, and reads the table's samples as the lexer does (tools/words/words.py)"
# The Python tools read the same table, and a unit test checks it against the lexer. This step builds nothing, so it runs early.
python3 tools/words/words.py --check

echo "== the spelling is American (tools/american/american.py)"
python3 tools/american/american.py --check

echo "== the tool that holds a floor under how deep a text may nest passes its own cases (tools/nesting-floor/floor.py --cases)"
# Stand-ins for antt show that the tool tells an antt that ran out of stack from one that stopped for
# another reason, and from a program that is not antt. It builds nothing, so it stands early. The floor
# itself is asked among the tests (crates/antt/tests/nesting_floor_tool.rs), of the build under test.
python3 tools/nesting-floor/floor.py --cases

echo "== the tool that runs the test programs side by side passes its own cases (tools/par-tests/par_tests.py --cases)"
# Stand-ins for test programs show that a failure, a signal and a program that cannot be started each fail
# the run, and that the other programs still run. It builds nothing, so it stands early.
python3 tools/par-tests/par_tests.py --cases

echo "== the tool that pastes antt's prints back into the text passes its own cases (tools/paste-back/paste_back.py --cases)"
# Texts written into the tool show that it finds a file's definitions, clauses and places for holes. A stand-in for
# antt shows that it tells whose print a refusal is about. It builds nothing and runs no antt, so it stands early.
python3 tools/paste-back/paste_back.py --cases

echo "== the faults that tools/statement-faults plants still fit this tree, and its table is whole (tools/statement-faults/run.py --self-test)"
# A whole run of the tool, which is no part of this gate, plants faults in a copy of the elaborator, each at a line
# that it finds by the line's text. A change that rewords such a line hears of it here: the tool's README says what
# to do then. This step builds nothing and runs no antt, so it stands early.
python3 tools/statement-faults/run.py --self-test

echo "== the faults that tools/match-faults plants still fit this tree, and its table is whole (tools/match-faults/run.py --self-test)"
# As the step above, for the compiler of matches (crates/antt-matches and the part of antt-elab that calls it).
python3 tools/match-faults/run.py --self-test

echo "== the tool that compares two builds on sketches passes its own cases (tools/sketch-sweep/sweep.py --cases)"
# Texts written into the tool show that it finds a file's clauses and makes each a hole. Made-up reports and stand-ins
# for antt show that it sees and names each kind of difference. It builds nothing and runs no antt, so it stands early.
python3 tools/sketch-sweep/sweep.py --cases

echo "== the tool that makes long mismatches passes its own cases (tools/long-mismatches/long_mismatches.py --cases)"
# A text written into the tool shows that it plants each kind of slip. Made-up messages show that it tells a refusal that shows
# where its two sides differ from one that cuts the place away. It builds nothing and runs no antt, so it stands early.
python3 tools/long-mismatches/long_mismatches.py --cases

echo "== the tool that runs right texts under ladders of limits passes its own cases (tools/limit-ladder/limit_ladder.py --cases)"
# Stand-ins for antt show that it fails where a right text is called refused, and that each of its controls fails a sweep
# that checked nothing: a ladder that was never met, a wrong text that is not counted. It builds nothing and runs no antt, so it stands early.
python3 tools/limit-ladder/limit_ladder.py --cases

echo "== no \`use\` path below a library's root begins with a module of the library's top (tools/own-library-paths/own_library_paths.py)"
# A path's first name is to be looked up in the scope of the module that writes it, where a module at the top
# of the library is not in scope. The tool prints each line that is to change; without --check it rewrites them. It reads the texts of the
# libraries that project files declare, and no text inside a Rust test. It builds nothing, so it stands early. --cases tests the tool first.
python3 tools/own-library-paths/own_library_paths.py --cases
# (without mathlib/, the Mathlib library)
OURS=()
for it in */; do [[ $it == mathlib/ || $it == target/ ]] || OURS+=("$it"); done
python3 tools/own-library-paths/own_library_paths.py --check --beside port/cubical cubical port/cubical/overrides "${OURS[@]}"

# What the lanes do. The log reads as if they ran in a row.
# (what of LANDING_SKIP applies to this run: all of it, or the named crate's entries)
APPLIES=()
if [[ -n "$LANDING" ]]; then
  for s in "${LANDING_SKIP[@]}"; do
    [[ -z "$CRATE" || "$CRATE" == "${s%%:*}" ]] && APPLIES+=("$s")
  done
fi
the_tests() {
  echo "== test${APPLIES:+ (--landing: without ${APPLIES[*]})}"
  # A test that bears this reason and is missing from the list would run in no gate.
  local marked listed
  marked=$(grep -RF '#[ignore = "a minute or more: devloop.sh runs it without --landing"]' crates/antt-elab/src | wc -l) || true
  listed=$(grep -c '^[a-z]' tools/par-tests/landing-skip-tests.txt)
  if [[ "$marked" -ne "$listed" ]]; then
    echo "$marked tests of antt-elab are ignored as 'devloop.sh runs it without --landing', and tools/par-tests/landing-skip-tests.txt names $listed. Add the missing name or the missing #[ignore]."
    exit 1
  fi
  # At most sixteen programs at a time: several gates may share a machine. DEVLOOP_TEST_POOL overrides.
  python3 tools/par-tests/par_tests.py run "$ISOLATED/test-programs.json" ${DEVLOOP_TEST_POOL:+--pool "$DEVLOOP_TEST_POOL"} \
    ${ELAB_CUT:+--without tools/par-tests/landing-skip-tests.txt} \
    ${ELAB_LONG:+--ignored tools/par-tests/landing-skip-tests.txt}
}
the_recursion_audit() {
  echo "== every recursion checks the stack budget, is a loop, or is excused with a reason (tools/recursion-audit)"
  # A stack overflow aborts the process. The tool reads the call graph of the kernels that ship and of the crates
  # that read or elaborate what a user writes, as the compiler resolved it. It fails on a cycle that passes through no function that checks
  # the stack budget and none that tools/recursion-audit/allowed.txt excuses, on a function that checks only
  # after it may have gone back into its cycle, and on an entry that excuses nothing. Its README says what to do.
  tools/recursion-audit/audit.sh "${ISOLATED}/recursion-audit"
  echo "   ok"
}

clippy() {
  apart
  echo "== clippy (-D warnings)"
  cargo clippy "${SCOPE[@]}" --all-targets -- -D warnings
  if [[ -n "$OF_A_KERNEL" ]]; then
    echo "== the build in which the proved kernel checks again compiles (cargo clippy --config tools/cfg/recheck.toml)"
    cargo clippy -p antt-elab --config tools/cfg/recheck.toml --lib -- -D warnings
  fi
}
audit_of_comparisons() {
  apart_and_small
  echo "== clippy, the fixtures and the ports with the audit of comparisons (tools/cfg/audit-comparisons.toml)"
  cargo clippy -p antt-values -p antt-refiner -p antt-elab --config tools/cfg/audit-comparisons.toml --all-targets -- -D warnings
  cargo test -p antt --config tools/cfg/audit-comparisons.toml --test fixture_gate --test port_gate
}
audit_of_the_read_back() {
  apart_and_small
  echo "== clippy, the tests of the elaborator's crates, the fixtures and the ports with the audit of the read-back (tools/cfg/audit-read-back.toml)"
  cargo clippy -p antt-values -p antt-refiner -p antt-tactics -p antt-elab --config tools/cfg/audit-read-back.toml --all-targets -- -D warnings
  cargo test -p antt-values -p antt-refiner -p antt-tactics --config tools/cfg/audit-read-back.toml
  cargo test -p antt --config tools/cfg/audit-read-back.toml --test fixture_gate --test port_gate
}
the_second_reading() {
  apart_and_small
  echo "== clippy, and the controls of the second reading (tools/cfg/second-reading.toml)"
  cargo clippy -p antt-matches -p antt-elab --config tools/cfg/second-reading.toml --lib -- -D warnings
  cargo build -p antt --config tools/cfg/second-reading.toml
  python3 tools/second-reading/run.py "$CARGO_TARGET_DIR/debug/antt" "$CARGO_TARGET_DIR/second-reading"
  bash tools/second-reading/fresh.sh "$CARGO_TARGET_DIR/debug/antt" "$CARGO_TARGET_DIR/second-reading-fresh" lib
}
the_judges_builds() {
  apart_and_small
  for build in plain-way lower-at-once any-unix; do
    echo "== antt-judge's tests with tools/cfg/$build.toml (docs/kernel/judge.md)"
    cargo test -p antt-judge --config "tools/cfg/$build.toml"
  done
  echo "== antt-values' tests with tools/cfg/any-unix.toml"
  cargo test -p antt-values --config tools/cfg/any-unix.toml
}
# (in the main directories: cargo locks each profile by itself, and the foreground builds no release profile)
the_release_profile() {
  echo "== the release profile compiles (cargo check --release)"
  # clippy and the tests compile with debug assertions on, and what people run and time is a release build.
  cargo check "${SCOPE[@]}" --release

  if [[ -n "$OF_THE_ELABORATOR" ]]; then
    # Rattle's build compiles these libraries with the
    # release profile's debug assertions and overflow checks; -D warnings is antt's own.
    # No other step denies warnings with debug assertions off.
    AS_RATTLE=(cargo clippy --release -p antt-appendvec -p antt-bytes -p antt-formats -p antt-ide -p antt-judge -p antt-terms -p antt-matches -p antt-text
      -p antt-tree -p antt-values -p antt-refiner -p antt-tactics -p antt-elab --lib -- -D warnings)
    echo "== the crates that Rattle links compile as Rattle builds them, without a warning (${AS_RATTLE[*]})"
    "${AS_RATTLE[@]}"
  fi

  if [[ -n "$API_MISUSE" ]]; then
    echo "== the tests of API misuse again, with debug assertions off (cargo test --release)"
    cargo test --release -p antt-text --test antt_text_doors
  fi
}

# --landing leaves these out: four builds of antt-elab.
AUDITS=()
if [[ -z "$LANDING" && -n "$OF_THE_ELABORATOR" ]]; then
  AUDITS=(audit_of_comparisons audit_of_the_read_back the_second_reading)
fi
# And three of antt-judge.
if [[ -z "$LANDING" && ( -z "$CRATE" || "$CRATE" == antt-judge ) ]]; then
  AUDITS+=(the_judges_builds)
fi
lane clippy clippy
for l in "${AUDITS[@]}"; do lane "$l" "$l"; done
lane release the_release_profile
lane recursion-audit the_recursion_audit

echo "== the test programs are built (tools/par-tests/par_tests.py build); the long steps run in the background and are reported further down"
# Every target of the packages in scope but those that --landing leaves out, so that a test file added
# tomorrow runs without anyone listing it. An entry of LANDING_SKIP that names no test target (renamed,
# removed) fails here rather than quietly skipping nothing.
SKIPS=()
for s in "${APPLIES[@]}"; do SKIPS+=(--skip "$s"); done
python3 tools/par-tests/par_tests.py build "$ISOLATED/test-programs.json" "${SKIPS[@]}" -- "${SCOPE[@]}"
lane tests the_tests

join clippy
for l in "${AUDITS[@]}"; do join "$l"; done
join release

join tests
# Doc-tests are not programs, so cargo runs them. A package without a library has none, and cargo refuses to
# look for them there. (The answer is taken in an assignment and must be one of two words: were the question
# itself to fail inside an 'if', the doc-tests would be passed over and the run would still end green.)
HAS_LIB=yes
if [[ -n "$CRATE" ]]; then
  HAS_LIB=$(cargo metadata --no-deps --format-version 1 | python3 -c '
import json, sys
kinds = [k for p in json.load(sys.stdin)["packages"] if p["name"] == sys.argv[1] for t in p["targets"] for k in t["kind"]]
print("yes" if any(k.endswith("lib") or k == "proc-macro" for k in kinds) else "no" if kinds else "no such package")' "$CRATE")
fi
case "$HAS_LIB" in
  yes) cargo test "${SCOPE[@]}" --doc ;;
  no) ;;
  *)
    echo "devloop.sh: could not tell whether package $CRATE has a library, so whether it has doc-tests to run: $HAS_LIB" >&2
    exit 1
    ;;
esac

echo "== antt-appendvec, antt-judge's raw.rs and the proved kernel's heaps (unsafe code that verdicts rest on) are unchanged since Miri last passed them (miri-checked in each crate; docs/parallelism.md 'Tested how')"
# Miri is not run here: it needs the toolchain's rust-src component, and with that present rustc
# embeds other source paths in every crate it builds — not something to add to a toolchain whose
# binaries are timed. So the gate holds the crate to the state Miri last passed: miri.sh, run
# where the toolchain has the component, records the key of what it checked (the crate's files;
# the edition, profile settings and libc line of the workspace manifest; libc's locked version;
# the compiler's version), and a change to any of them without a new record fails here. The record
# is a claim by whoever ran the script: this checks it for staleness and cannot check it for
# truth — a tripwire against an unchecked change arriving.
# (each taken on its own, and the key required to look like one: were both files missing, two
# empty strings would otherwise compare equal)
# (the key is of a file without the license lines and the blank line at its top, or behind its `#!` line; under third_party these are its source's)
below_the_license() {
  [[ $# -gt 0 ]] || { command sha256sum; return; }
  # (not sed, whose -z and one-line blocks only GNU has)
  python3 -c '
import hashlib, re, sys
for path in sys.argv[1:]:
    with open(path, "rb") as f:
        text = f.read()
    text = re.sub(rb"\A([^\n]*\n)?(?://|#) Copyright [^\n]*\n(?://|#) SPDX-[^\n]*\n\n", rb"\1", text)
    text = re.sub(
        rb"\A(#![^\n]*\n)?(?:(?://|#)(?: [^\n]*)?\n)*(?://|#) Modified by Anthropic[^\n]*\n(?:(?://|#) See NOTICE[^\n]*\n)?\n",
        rb"\1",
        text,
    )
    print(hashlib.sha256(text).hexdigest() + "  " + path)' "$@"
}
for crate in crates/antt-appendvec kernels/judge kernels/proved; do
  MIRI_KEY=$(
    # shellcheck disable=SC2120,SC2317 # miri.sh calls it
    sha256sum() { below_the_license "$@"; }
    # shellcheck disable=SC2317 # as above
    xargs() { local it; while IFS= read -r -d '' it; do below_the_license "$it"; done; }
    export -f sha256sum xargs below_the_license
    bash "$crate/miri.sh" key
  ) || MIRI_KEY=""
  # (miri.sh run by itself counts the license lines too, and so does the key of a record that it wrote in this tree)
  MIRI_OWN_KEY=$(bash "$crate/miri.sh" key) || MIRI_OWN_KEY=""
  MIRI_RECORD=$(head -n 1 "$crate/miri-checked") || MIRI_RECORD=""
  if [[ ! "$MIRI_RECORD" =~ ^[0-9a-f]{64}$ || ("$MIRI_RECORD" != "$MIRI_KEY" && "$MIRI_RECORD" != "$MIRI_OWN_KEY") ]]; then
    echo "THE MIRI RECORD IS STALE — $crate/miri-checked, the record of the last Miri run over that crate, no longer matches this tree."
    echo "It covers: every file under crates/antt-appendvec but what Bazel alone reads (of antt-judge: src/raw.rs, its tests and miri.sh; of antt-proved: what its miri.sh names); the edition, the [profile.*] settings and the libc entry in Cargo.toml; libc's version in Cargo.lock; the compiler's version (rustc --version)."
    echo "If your change touches none of these, nothing is wrong with your change: the toolchain has moved since the record was made."
    echo "The remedy is the same either way. On a Linux machine whose toolchain has Miri (crates/antt-appendvec/miri.sh says how to get it), run"
    echo "    bash $crate/miri.sh"
    echo "(about four minutes), and land the two-line $crate/miri-checked it rewrites: with your change if it touched any of the above, as a change of its own otherwise."
    exit 1
  fi
  echo "   ok — $(sed -n 2p "$crate/miri-checked")"
done

echo "== antt-terms links antt-appendvec, and libc beneath it for mmap, and nothing else"
# Normal and build edges at ANY depth: what is compiled into, or generates, the crate that admits items —
# antt-appendvec (the arena's storage, the only unsafe code that it depends on) and, through it,
# libc (the calls crates/antt-appendvec/src/reserve.rs makes) are the recorded exceptions;
# anything else, at any depth, fails here. dev-dependencies (test-only) never enter the built
# library and are governed by the allowlist below instead.
KDEPS=$(cargo tree -p antt-terms -e normal,build --prefix none --target all \
  | awk 'NF { print $1 }' | sort -u | tr '\n' ' ')
if [[ "$KDEPS" != "antt-appendvec antt-terms libc " ]]; then
  echo "crates/antt-terms MAY DEPEND ON antt-appendvec ALONE, and that on libc alone, since verdicts rest on what it links. Changing that is a design decision, not an edit. Found:"
  echo "$KDEPS"
  exit 1
fi
echo "   ok"

echo "== antt-judge links no other crate of antt, and keeps no global state (docs/kernel/judge.md)"
JDEPS=$(cargo tree -p antt-judge -e normal,build --depth 1 --prefix none --target all | awk 'NF { print $1 }' | sort -u | tr '\n' ' ')
if [[ "$JDEPS" != "antt-judge libc num-bigint " ]]; then
  echo "kernels/judge MAY DEPEND ON libc AND num-bigint ALONE, so that it shares no code with the kernels that it is compared with. Found: $JDEPS"
  exit 1
fi
if grep -RnE '(^|[^'"'"'[:alnum:]_])static[[:space:]]+(mut[[:space:]]+)?[A-Z_]+[[:space:]]*:|thread_local!' kernels/judge/src; then
  echo "kernels/judge KEEPS NO GLOBAL STATE: sessions in one process must not see each other. Pass the state as an argument."
  exit 1
fi
echo "   ok"

echo "== the proved kernel links no other crate of antt, and keeps two global values, both of the process (docs/kernel/proved.md)"
PDEPS=$(cargo tree -p antt-proved -e normal,build --depth 2 --no-dedupe --prefix none --target all | awk 'NF { print $1 }' | LC_ALL=C sort -u | tr '\n' ' ')
if [[ "$PDEPS" != "antt-proved antt-proved-kernel antt-proved-store antt-proved-wide num-bigint " ]]; then
  echo "THE FOUR CRATES IN kernels/proved MAY DEPEND ON ONE ANOTHER AND ON num-bigint ALONE, since the proof trusts whatever they link. Found: $PDEPS"
  exit 1
fi
STATICS=$(grep -RhoE '^[[:space:]]*(pub[^ ]* )?static [^=]*|thread_local!' kernels/proved/{.,kernel,store,wide}/src | LC_ALL=C sort | tr -d '\n')
if [[ "$STATICS" != "pub(super) static MOVES: [bool; 256] static HEAPS: AtomicUsize static HOLDS: [bool; 256] static OVERFLOW_PANICS: LazyLock<bool> static RIGID: [bool; 256] " ]]; then
  echo "THE PROVED KERNEL KEEPS NO GLOBAL STATE but HEAPS and OVERFLOW_PANICS, beside the constant tables HOLDS, MOVES and RIGID. Pass the state as an argument. Found: $STATICS"
  exit 1
fi
echo "   ok"

echo "== antt-bytes, antt-formats and the elaborator's four crates link what their page says, and keep no global state (docs/elaborator/crates.md)"
while read -r crate may; do
  DEPS=$(cargo tree -p "$crate" -e normal,build --depth 1 --prefix none --target all | awk 'NR > 1 && NF { print $1 }' | LC_ALL=C sort -u | paste -sd ' ' -)
  if [[ "$DEPS" != "$may" ]]; then
    echo "crates/$crate MAY DEPEND ON THESE ALONE: $may. Found: $DEPS. To change that, change this list and docs/elaborator/crates.md."
    exit 1
  fi
  if grep -RnE '(^|[^'"'"'[:alnum:]_])static[[:space:]]+(mut[[:space:]]+)?[A-Z0-9_]+[[:space:]]*:|thread_local!|std::(\{.*\b)?(env|fs)\b|std::\{$|\b(option_)?env!' "crates/$crate/src"; then
    echo "crates/$crate KEEPS NO GLOBAL STATE AND READS NO FILE OR ENVIRONMENT: sessions in one process must not see each other. Pass the state as an argument. This check can't read a 'use std::{' that spans lines, so write one use for each."
    exit 1
  fi
done <<'CRATES'
antt-bytes antt-appendvec
antt-formats antt-bytes serde_json
antt-refiner antt-matches antt-tree antt-values
antt-tactics antt-refiner antt-tree antt-values num-bigint
antt-tree antt-matches
antt-values libc num-bigint
CRATES
echo "   ok"

echo "== no address is taken without a reason"
# (freed memory is used again, so a table that outlives what it points at finds another thing, in some runs; raw.rs holds the unsafe code)
mapfile -t KERNELS < <(find kernels -type d -name src)
TAKEN=$(grep -RnE -B1 --include='*.rs' 'as_ptr\(|\.addr\(\)|ptr::from_(ref|mut)|\*(const|mut) ' "${KERNELS[@]}" crates/antt-{matches,refiner,tactics,tree,values}/src)
UNEXPLAINED=$(awk '/[-:][0-9]+[-:] *\/\/ \(address: / { ok = 1; next } /^[^:]*:[0-9]+:/ && !ok && !/^[^:]*(\/raw\.rs|tests[^:]*):/ { print } { ok = 0 }' <<<"$TAKEN")
if [[ -n "$UNEXPLAINED" ]]; then
  echo "$UNEXPLAINED"
  echo "THESE LINES TAKE AN ADDRESS. Use a number that the code gives out itself. If what it points at outlives every use, say so on the line above: // (address: WHY)"
  exit 1
fi
echo "   ok"

echo "== antt-core links no elaborator (docs/core-checker.md)"
CORE_DEPS=$(cargo tree -p antt-core -e normal,build --prefix none --target all)
if grep -E '^antt-(elab|formats|matches|refiner|tactics|tree|values) ' <<<"$CORE_DEPS" || grep -RlE 'antt_(elab|matches|refiner|tactics|tree|values)' crates/antt-core/tests/core crates/antt-core/tests/common; then
  echo "crates/antt-core MAY NOT DEPEND ON THE ELABORATOR, other than in tests/with_elab: it exists so that a verdict need not rest on it (docs/core-checker.md)."
  exit 1
fi
echo "   ok"

echo "== each library and program forbids unsafe code, but for six"
MAY="crates/antt-appendvec/src/lib.rs kernels/judge/src/lib.rs crates/antt-process-sys/src/lib.rs crates/antt-values/src/lib.rs kernels/proved/src/lib.rs kernels/proved/store/src/lib.rs "
FORBID='^#!\[forbid(unsafe_code)\]$'
MAY=$(xargs -n 1 <<<"$MAY" | LC_ALL=C sort | tr '\n' ' ')
mapfile -t ROOTS < <(find crates kernels tools/agda2antt -path '*/src/lib.rs' -o -path '*/src/main.rs' -o -path '*/src/bin/*.rs')
LACK=$(grep -L "$FORBID" "${ROOTS[@]}" | LC_ALL=C sort | tr '\n' ' ')
NAME=$(grep -R unsafe_code --include='*.rs' crates kernels tools | grep -v -e ":${FORBID#^}" -e '^[^:]*:[[:space:]]*//' -e '^kernels/judge/src/term.rs:' | cut -d: -f1 | LC_ALL=C sort -u | tr '\n' ' ')
if [[ "$LACK" != "$MAY" || "$NAME" != "$MAY" ]]; then
  echo "UNSAFE CODE: only these files may allow it: $MAY"
  echo "These lack #![forbid(unsafe_code)]: $LACK"
  echo "These name the lint in another way: $NAME"
  echo "Put the attribute at the top of a new library or program, and move unsafe code into antt-appendvec or antt-process-sys."
  exit 1
fi
# (these two deny it at their roots and allow it for one module; four calls into the judge's stand in its term.rs)
if [[ "$(grep -cE '\bunsafe\b' kernels/judge/src/term.rs)" != 4 ]]; then
  echo "UNSAFE CODE IN kernels/judge/src/term.rs is four calls of src/raw.rs, and no more."
  exit 1
fi
for crate in kernels/judge crates/antt-values; do
  FOUND=$(grep -RnE 'unsafe_code|\bunsafe\b' "$crate" --include='*.rs' | grep -v -e "^$crate/src/raw.rs:" -e '^kernels/judge/src/term.rs:' | cut -d: -f1,3-)
  if [[ "$FOUND" != "$crate/src/lib.rs:#![deny(unsafe_code)]"$'\n'"$crate/src/lib.rs:#[allow(unsafe_code)]" ]] \
    || [[ "$(grep -A1 -F '#[allow(unsafe_code)]' "$crate/src/lib.rs" | tail -n 1)" != "mod raw;" ]]; then
    echo "UNSAFE CODE IN $crate belongs in src/raw.rs alone: lib.rs denies it, and allows it for 'mod raw;'. Found:"
    echo "$FOUND"
    exit 1
  fi
done
# (the proved kernel's: raw.rs, and the calls that make a heap)
FOUND=$(grep -RcE '\bunsafe\b' kernels/proved --include='*.rs' | grep -v -e ':0$' -e '^kernels/proved/store/src/raw' -e '^kernels/proved/store/src/life/tests\.rs:' | LC_ALL=C sort | tr '\n' ' ')
if [[ "$FOUND" != "kernels/proved/src/lib.rs:2 kernels/proved/store/src/life.rs:3 " ]]; then
  echo "UNSAFE CODE OF THE PROVED KERNEL belongs in kernels/proved/store/src/raw.rs, but for three lines of life.rs there and two of kernels/proved/src/lib.rs. Found, with counts of lines: $FOUND"
  exit 1
fi
echo "   ok"

echo "== dependency allowlist (Cargo.toml [workspace.dependencies] — additions are recorded decisions)"
# Direct dependencies (--depth 1) of every member, all edge kinds. Members and the keys of the
# root [workspace.dependencies] table pass; anything else fails. The table is read from
# Cargo.toml itself so there is no second list to keep in sync. --no-dedupe is load-bearing:
# without it a member that is also another member's dependency has its subtree printed as (*)
# and its own direct dependencies are never listed.
ALLOWED=$(awk '/^\[workspace\.dependencies\]/ { t = 1; next } /^\[/ { t = 0 }
               t && /^[A-Za-z0-9_-]+[[:space:]]*=/ { sub(/[[:space:]]*=.*/, ""); print }' Cargo.toml)
MEMBERS=$(cargo metadata --no-deps --format-version 1 \
  | python3 -c 'import json, sys; print("\n".join(p["name"] for p in json.load(sys.stdin)["packages"]))')
DIRECT=$(cargo tree --workspace --depth 1 --prefix none -e normal,build,dev --no-dedupe --target all \
  | awk 'NF && $1 !~ /^\[/ { print $1 }' | sort -u)
if [[ -z "$DIRECT" ]]; then
  echo "DEPENDENCY ALLOWLIST NOT CHECKED: cargo tree succeeded, but no package name could be read from its output. Run this step's cargo tree command by hand; if its output has changed form, update this step of devloop.sh."
  exit 1
fi
# (grep exits 1 when it prints nothing, which is the good case here; any other failure stops the run)
VIOLATIONS=$(grep -v -x -F -e "$MEMBERS" ${ALLOWED:+-e "$ALLOWED"} <<<"$DIRECT" || [[ $? -eq 1 ]])
if [[ -n "$VIOLATIONS" ]]; then
  echo "DEPENDENCY ALLOWLIST VIOLATION — not a member and not in [workspace.dependencies]:"
  echo "$VIOLATIONS"
  exit 1
fi
echo "   ok"

echo "== trusted admission is granted in three places (antt-terms trust.rs: under crates/ only antt-elab's cache_grant and session/kernel.rs, and antt-core's lib.rs, make the grant)"
# TrustedAdmission::granted_by_the_user() is the leave to put UNCHECKED items into a session
# (what antt check takes from its cache; docs/packaging.md §4.3a). Under crates/, tests aside, it is
# made in cache_grant of crates/antt-elab/src/artifact.rs, and in session/kernel.rs and antt-core's lib.rs to put a kernel behind a session; a fourth call site there
# would be a new way for unchecked items to enter the kernel — a design decision, not an edit.
# (comment lines and the constructor's own definition do not count; nothing outside crates/ is
# searched; a tripwire against an unreviewed call site, not a proof: an edit can evade a grep)
GRANTS=$(grep -Rn --include='*.rs' 'granted_by_the_user' crates \
  | grep -v -e '/tests/' -e '/tests\.rs:' -e 'fn granted_by_the_user' -e '^[^:]*:[0-9]*:[[:space:]]*//' || [[ $? -eq 1 ]])
if [[ $(printf '%s\n' "$GRANTS" | cut -d: -f1 | sort | tr '\n' ' ') != "crates/antt-core/src/lib.rs crates/antt-elab/src/artifact.rs crates/antt-elab/src/session/kernel.rs " ]]; then
  echo "TRUSTED ADMISSION must be granted once in crates/antt-elab/src/artifact.rs, once in session/kernel.rs there and once in crates/antt-core/src/lib.rs; found:"
  printf '%s\n' "${GRANTS:-  (no grant at all)}"
  exit 1
fi
echo "   ok"

echo "== orphan modules (a src/*.rs file that no 'mod' declares is silently not compiled)"
# For each src/**/X.rs under crates/ and kernels/ other than lib/main/mod and src/bin/*: some candidate parent
# — lib.rs, main.rs or mod.rs in the same directory, or <dir>.rs beside the directory (the
# non-mod.rs layout), or a file there that lib.rs takes by #[path] — must declare 'mod X;', or take the file in by include!. An undeclared file compiles to nothing and its
# tests never run, with no warning from cargo; that is the failure this step exists for.
fail=0
while IFS= read -r -d '' f; do
  base=$(basename "$f" .rs)
  dir=$(dirname "$f")
  case "$base" in lib|main|mod) continue ;; *) ;; esac
  [[ "$(basename "$dir")" == bin && "$(basename "$(dirname "$dir")")" == src ]] && continue
  # shellcheck disable=SC2046 # each file is a word
  if ! grep -qsE "^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?mod[[:space:]]+${base}[[:space:]]*;|^[[:space:]]*include!\\(\"([a-z_]+/)?${base}\\.rs\"\\);" \
       "$dir/lib.rs" "$dir/main.rs" "$dir/mod.rs" "${dir}.rs" $(sed -nE "s|^#\[path = \"([a-z_]+\.rs)\"\]$|$dir/\1|p" "$dir/lib.rs" 2>/dev/null); then
    echo "ORPHAN MODULE: $f — no 'mod ${base};' and no include! of it in $dir/{lib,main,mod}.rs or ${dir}.rs"
    fail=1
  fi
done < <(find crates kernels -path '*/src/*' -name '*.rs' -print0)
[[ $fail -eq 0 ]] || exit 1
echo "   ok"

echo "== the generators below join broken lines rightly (tools/unbroken/unbroken.py --cases)"
python3 tools/unbroken/unbroken.py --cases

echo "== lib/native's Laws.antt and Nat.antt are the tool's output (tools/carry-nat/carry_nat.py --check)"
# Both are written whole from the signatures of lib/src/Nat.antt (tools/carry-nat/README.md).
# The tool names the file that differs from what it would write.
python3 tools/carry-nat/carry_nat.py --check

echo "== lib/native-text's TextLaws.antt and TextLemmas.antt are the tool's output (tools/carry-text/carry_text.py --check)"
# Both are written whole from the signatures of lib/src/List.antt (tools/carry-text/README.md).
# The tool names the file that differs from what it would write.
python3 tools/carry-text/carry_text.py --check

echo "== the table of invisible characters is the tool's output (tools/invisible-characters/invisible_characters.py --check)"
# crates/antt-text/src/invisible_table.rs is generated from the Unicode data named in
# tools/invisible-characters/README.md. The tool says what to do if the table was edited by hand,
# or if this machine's Python carries another Unicode version.
python3 tools/invisible-characters/invisible_characters.py --check
echo "   ok"

join recursion-audit

echo "== private names in public signatures (tools/private-exposure; warn-only)"
# Why it matters and how it counts: the tool's docstring. Warn-only: what it finds never fails the
# gate (--strict is for after the ports are cleaned up); the self-test, and a crash of the tool, do
# fail it, being about the tool rather than the tree. The table lists the modules where a law
# record is exposed; --all lists every module with any exposure.
python3 tools/private-exposure/private_exposure.py --self-test
python3 tools/private-exposure/private_exposure.py lib/src port/seplogic/src port/collections/src

echo "== the tool that mends private names in public types (tools/shown-private): its self-test"
python3 tools/shown-private/migrate.py --self-test

GREEN="devloop green${CRATE:+ ($CRATE)}"
if [[ -n "$LANDING" ]]; then
  GREEN+=" — LANDING RUN"
  [[ ${#APPLIES[@]} -eq 0 ]] || GREEN+=": left out test target(s) ${APPLIES[*]}"
  if [[ -n "$ELAB_CUT" ]]; then
    GREEN+="; the tests that tools/par-tests/landing-skip-tests.txt names; antt-elab's two audit builds and its second reading"
  fi
  [[ -n "$CRATE" && "$CRATE" != antt-judge ]] || GREEN+="; without antt-judge's three test builds"
  if [[ -n "$API_MISUSE" ]]; then
    GREEN+="; with the tests of API misuse"
  else
    GREEN+="; WITHOUT the tests of API misuse, so not the gate of a change to antt-terms or to a kernel"
  fi
  [[ -n "$CRATE$OF_A_KERNEL" ]] || GREEN+="; without the build with a second kernel"
  GREEN+="; the whole run is the same command without --landing"
fi
echo "$GREEN"
