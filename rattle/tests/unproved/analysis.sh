#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# The two calls end one byte apart. Each must reach its own method in another file.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
mkdir -p "$1/src"
cd "$1"
cat > src/lib.rt <<'EOF'
mod types;
pub fn size(x: &types::A, y: &types::B) -> u8 {
    let a = x;
    /* 𝄞 */ a.len(y.len())
}
// Neither a trait call nor a free function gives a method target.
pub trait Measure { fn len(&self) -> u8; }
pub fn measure<T: Measure>(x: &T) -> u8 { x.len() }
pub fn other() -> u8 { 1 }
pub fn call() -> u8 { other() }
EOF
cat > src/types.rt <<'EOF'
pub struct A;
pub struct B;
impl A { pub fn len(&self, n: u8) -> u8 { n } }
impl B { pub fn len(&self) -> u8 { 1 } }
EOF

"$rattle" analysis src/lib.rt --crate-name sample --output analysis
printf 'method\tsrc/lib.rt\t95\t102\tsrc/types.rt\t92\t95\n' > expected
printf 'method\tsrc/lib.rt\t89\t103\tsrc/types.rt\t44\t47\n' >> expected
diff -u expected analysis

echo 'pub fn f() -> u8 { let x = 1u8 + 1; x }' > src/lib.rt
"$rattle" analysis src/lib.rt --crate-name sample --output analysis
printf 'binding\tsrc/lib.rt\t23\t24\tu8\n' > expected
diff -u expected analysis
