#!/usr/bin/env bash
# Measures hello world in Rattle. See ../../docs/hello-world-timing.md.
# Run it from the rattle/ folder:  examples/hello-world-timing/measure.sh SCENARIO [RUNS]
# It appends one line per run to $OUT (default /tmp/hw/results.tsv):
#   scenario  run  wall_s  user_s  sys_s  max_rss_kb  cgroup_peak_kb  load1
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
RATTLE_ROOT=$(cd "$HERE/../.." && pwd)
RATTLE=${RATTLE:-$RATTLE_ROOT/build/rattle}
OUT=${OUT:-/tmp/hw/results.tsv}
WORK=${WORK:-/tmp/hw}
LOCK=${BAZEL_LOCK:-$WORK/bazel.lock}   # set BAZEL_LOCK to share one lock with other Bazel jobs
LIBS=(core os access heap global alloc std)
mkdir -p "$WORK" "$(dirname "$OUT")"

# measure SCENARIO RUN COMMAND...   runs COMMAND in a fresh cgroup scope and records it.
measure() {
    local scenario=$1 run=$2; shift 2
    local load1; load1=$(cut -d' ' -f1 /proc/loadavg)
    local tmp; tmp=$(mktemp)
    systemd-run --user --scope --quiet -p MemoryAccounting=yes \
        bash -c 'python3 -B "$0/run_timed.py" "$1" "${@:2}" || exit 1
                 echo $(cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.peak) > "$1.peak"' "$HERE" "$tmp" "$@"
    local peak=$(( $(cat "$tmp.peak") / 1024 ))
    printf '%s\t%s\t%s\t%s\t%s\n' "$scenario" "$run" "$(cat "$tmp")" "$peak" "$load1" >> "$OUT"
    rm -f "$tmp" "$tmp.peak"
}

LIBS_LIST="${LIBS[*]}"; export LIBS_LIST
rattle_direct() {   # the program's crate, against built libraries
    local out=$1; shift
    "$RATTLE" build --unproved --crate-name hello --output "$out" "$@" \
        --library-crates core,os,access,heap,global,alloc,std \
        $(for c in $LIBS_LIST; do echo "$c=$RATTLE_ROOT/bazel-bin/library/$c/$c.rti"; done) \
        "hello=$HERE/rattle/src/main.rt,core,std"
}

export -f rattle_direct measure
export RATTLE RATTLE_ROOT HERE OUT

runs=${2:-5}
case $1 in
    rattle-libs-cold)      # fresh build of the seven library crates, no proofs ("code" output group)
        for i in $(seq "$runs"); do
            (cd "$RATTLE_ROOT" && flock -o "$LOCK" bash -c 'bazel --batch clean >/dev/null 2>&1
                measure "$@"' _ rattle-libs-cold-unproved "$i" bazel --batch build --jobs=6 --output_groups=code \
                //library/core //library/os //library/access //library/heap //library/global //library/alloc //library/std)
        done ;;
    rattle-unproved)       # the program alone, libraries already built
        for i in $(seq "$runs"); do measure rattle-hello-unproved "$i" bash -c 'rattle_direct "$@"' _ $WORK/hello-rattle; done ;;
    rattle-unproved-o3)
        for i in $(seq "$runs"); do measure rattle-hello-unproved-o3 "$i" bash -c 'rattle_direct "$@"' _ $WORK/hello-rattle-o3 -O3; done ;;
    rattle-proved-warm)    # the program's proof, after an edit, libraries already proved
        for i in $(seq "$runs"); do
            echo "// edit $i" >> "$HERE/rattle/src/main.rt"
            (cd "$RATTLE_ROOT" && flock -o "$LOCK" bash -c 'measure "$@"' _ rattle-hello-proved-warm "$i" bazel --batch build //examples/hello-world-timing/rattle)
        done
        sed -i '/^\/\/ edit [0-9]*$/d' "$HERE/rattle/src/main.rt" ;;
    rattle-proved-noop)    # nothing changed: what Bazel itself costs when every proof is already done
        for i in $(seq "$runs"); do
            (cd "$RATTLE_ROOT" && flock -o "$LOCK" bash -c 'measure "$@"' _ rattle-hello-proved-noop "$i" bazel --batch build //examples/hello-world-timing/rattle)
        done ;;
    rattle-libs-code)      # prepare: the library files that the direct compile reads (not timed)
        (cd "$RATTLE_ROOT" && flock -o "$LOCK" bazel --batch build --jobs=6 --output_groups=code \
            //library/core //library/os //library/access //library/heap //library/global //library/alloc //library/std) ;;
    rattle-proved-cold)    # libraries and program, proved, from nothing
        for i in $(seq "$runs"); do
            (cd "$RATTLE_ROOT" && flock -o "$LOCK" bash -c 'bazel --batch clean >/dev/null 2>&1
                measure "$@"' _ rattle-hello-proved-cold "$i" bazel --batch build --jobs=6 //examples/hello-world-timing/rattle)
        done ;;
    *) echo "unknown scenario $1" >&2; exit 2 ;;
esac
