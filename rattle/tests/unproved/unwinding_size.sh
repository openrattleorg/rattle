#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks that `--panic unwind` stays cheap: the optimized program may be at most 1.3 times as large as the one that ends
# on a panic. The way out after each call that may panic once made it nearly twice as large, and an optimized program three
# times as slow, since functions with such code were no longer inlined. The size shows that and is the same in each run, unlike a time.
# This builds the standard library from its sources twice and runs the programs, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
library=$(realpath -s "$(dirname "$0")/../../library")
mkdir -p "$1"
cd "$1"

cat > app.rt << 'END'
#![dialect(Rust)]

use std::collections::HashMap;

fn main() {
    let mut words: Vec<String> = Vec::new();
    for i in 0..2000u64 {
        let mut word = String::new();
        let mut n = i * 7919 % 5003;
        while n > 0 {
            word.push((b'a' + (n % 26) as u8) as char);
            n /= 7;
        }
        words.push(word);
    }
    let mut map: HashMap<String, usize> = HashMap::new();
    for word in &words {
        *map.entry(word.clone()).or_insert(0) += word.as_str().len();
    }
    let mut sorted: Vec<(&String, &usize)> = map.iter().collect();
    sorted.sort();
    let mut total = 0;
    for (word, count) in &sorted {
        if word.starts_with("ab") {
            total += 1;
        }
        total += **count;
    }
    println!("{}", total);
}
END

for panic in abort unwind; do
    "$rattle" build --unproved -O3 --whole-program --panic $panic \
        --library-crates core,os,access,heap,global,alloc,std \
        --crate-name app --output $panic core="$library/core/src/lib.rt" os="$library/os/src/lib.rt,core" \
        access="$library/access/src/lib.rt,core,os" heap="$library/heap/src/lib.rt,core,access,os" \
        global="$library/global/src/lib.rt,core" alloc="$library/alloc/src/lib.rt,core,global" \
        std="$library/std/src/lib.rt,core,access,alloc,global,heap,os" app=app.rt,core,std
    ./$panic > $panic.out
done

cmp abort.out unwind.out
abort=$(wc -c < abort)
unwind=$(wc -c < unwind)
echo "abort: $abort bytes, unwind: $unwind bytes"
if ((unwind * 10 > abort * 13)); then
    echo "a build with --panic unwind is more than 1.3 times as large as one without"
    exit 1
fi
