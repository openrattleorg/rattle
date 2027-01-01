#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# A goal's text doesn't apply an `async fn`'s clauses to its future.
source "$(dirname "$0")/steps.sh"
library=core

proving_step() {
  step "$@" "${logic[@]}" --checked-logic "$work/core.logic"
}

core=$(dirname "$0")/../../library/core
step logic core "${logic[@]}"
step interface core "$core/src/lib.rt"
proving_step contracts core "$core/src/lib.rt" $(find -L "$core/specs" -name '*.antt' -printf '--antt %P=%p\n') \
  $(find -L "$core/proofs" -path '*/proofs/Impls*.antt' -printf '--antt ../proofs/%P=%p\n')

cat > "$work/app.rt" << 'END'
async fn same(n: u8) -> u8 ensures { result ≡ n } { n }

async fn user() -> u8 ensures { result ≡ 3 } {
    let first = same(1);
    let second = same(2);
    first.await
}
END
source=(--interface "$work/core.interface" --contracts "$work/core.contracts" "$work/app.rt")
proving_step contracts app "${source[@]}"
fails proving_step theorem app "${source[@]}" --contracts "$work/app.contracts" --only user

if ! grep -qF 'Promises same-first.result (λ result. ⟦result ≡ n⟧ where n = 1)' "$work/errors" ||
  ! grep -qF 'drop-second : ' "$work/errors" || grep -qF 'drop-second : ⟦result' "$work/errors"; then
  cat "$work/errors"
  exit 1
fi

# A returned future takes the laws of the async function's bounds (#1097).
cat > "$work/app.rs" << 'END'
async fn wrap<F: Fn()>(f: F) { let _ = f; }
fn one() {}
pub fn read() -> impl Sized { wrap(one) }
pub fn closure() -> impl Sized { wrap(|| {}) }
pub fn pass<F: Fn()>(f: F) -> impl Sized { wrap(f) }

pub trait Callback: Fn() {}
async fn through<F: Callback>(f: F) { f() }
pub fn indirect<T: Callback>(t: T) -> impl Sized { through(t) }

// Different order, one bound twice, and a call through a reference.
async fn both<F: FnOnce(), G: FnMut(u8) + FnMut(u8)>(f: F, mut g: G) {
    f();
    g(2);
}
pub fn swapped<T: FnMut(u8), U: Fn()>(t: T, u: &U) -> impl Sized { both(u, t) }
END
rust=(--interface "$work/core.interface" --contracts "$work/core.contracts" "$work/app.rs")
proving_step contracts app "${rust[@]}"
proving_step theorem app "${rust[@]}" --contracts "$work/app.contracts"
proving_step typing app --contracts "$work/core.contracts" "$work/app.theorem"

# The Clone law comes after the call law, even when Clone was written first.
cat > "$work/app.rt" << 'END'
use core::clone::ExactClone;
use core::marker::Unconditional;
#[derive(Clone, Drop)]
struct Wrapped<T>(T);
async fn both<T: Clone + ExactClone + Drop, F: Fn() + Unconditional + Drop>(t: T, f: F) {
    let _ = t;
    f()
}
pub fn pass<F: Fn() + Unconditional + Drop, T: Clone + ExactClone + Drop>(f: F, t: T)
    -> impl core::future::Future<Output = ()> { both(Wrapped(t), f) }
END
proving_step contracts app "${source[@]}"
proving_step theorem app "${source[@]}" --contracts "$work/app.contracts"
proving_step typing app --contracts "$work/core.contracts" "$work/app.theorem"

# A Rattle bound without Unconditional gives no such law.
cat > "$work/app.rt" << 'END'
use core::marker::Unconditional;
async fn wrap<F: Fn() + Drop + Unconditional>(f: F) { f(); }
pub fn needs<F: Fn() + Drop>(f: F) -> impl core::future::Future<Output = ()> { wrap(f) }
END
fails proving_step contracts app "${source[@]}"
grep -qF 'F-Fn.pre' "$work/errors"

# Deriving Clone needs the law of the field's type.
cat > "$work/app.rt" << 'END'
use core::clone::ExactClone;
#[derive(Clone, Drop)]
struct Wrapped<T>(T);
async fn wrap<T: Clone + ExactClone + Drop>(t: T) { let _ = t; }
pub fn needs<T: Clone + Drop>(t: T) -> impl core::future::Future<Output = ()> { wrap(Wrapped(t)) }
END
fails proving_step contracts app "${source[@]}"
grep -qF 'Clones.IsKnown' "$work/errors"

# A trait's generic method can have a future as its bound only if no impl can replace it.
extension='use core::future::Future;
pub trait Pairs: Future { METHOD pair<B: Future>(self, other: B) -> (Self, B) { (self, other) } }'
echo "${extension/METHOD/fn}" > "$work/app.rt"
fails proving_step contracts app "${source[@]}"
grep -qF 'or write `final fn`' "$work/errors"

echo "${extension/METHOD/final fn}" > "$work/app.rt"
proving_step contracts app "${source[@]}"
proving_step theorem app "${source[@]}" --contracts "$work/app.contracts"

# The pointer's Fn witness in a returned future has the impl and members of the call.
cat > "$work/app.rt" << 'END'
use core::future::Future;
async fn take<F: Fn() + Drop>(f: F) { let _ = f; }
async fn take_mut<F: FnMut(u8) -> u8 + Drop>(f: F) { let _ = f; }
async fn take_once<F: FnOnce(u8, u8) + Drop>(f: F) { let _ = f; }
pub fn shared(p: fn()) -> impl Future<Output = ()> { take(p) }
pub fn unique(p: fn(u8) -> u8) -> impl Future<Output = ()> { take_mut(p) }
pub fn once(p: fn(u8, u8)) -> impl Future<Output = ()> { take_once(p) }
END
proving_step contracts app "${source[@]}"
proving_step theorem app "${source[@]}" --contracts "$work/app.contracts"
proving_step typing app --contracts "$work/core.contracts" "$work/app.theorem"

echo 'use core::future::Future;
pub trait Pairs<B: Future>: Future { fn pair(self, other: B) -> (Self, B) { (self, other) } }' > "$work/app.rt"
proving_step contracts app "${source[@]}"
proving_step theorem app "${source[@]}" --contracts "$work/app.contracts"

# Cross-crate async fn holding an Fn/FnMut/FnOnce-bounded future.
cat > "$work/dep.rs" << 'END'
async fn id_fn<F: Fn()>(f: F) -> u32 {
    let _ = f;
    1
}
async fn id_fn_mut<F: FnMut()>(f: F) -> u32 {
    let _ = f;
    2
}
async fn id_fn_once<F: FnOnce()>(f: F) -> u32 {
    let _ = f;
    3
}
pub fn one() {}
pub async fn read(x: u32) -> u32 {
    x + id_fn(one).await
}
pub async fn read_closure(x: u32) -> u32 {
    let y = x;
    x + id_fn_mut(move || { let _ = y; }).await + id_fn_once(|| {}).await
}

// Reader and Writer reach the same associated types. Only the first route binds them.
pub trait Family { type Value<'a> where Self: 'a; type Plain; }
pub trait Reader: Family {}
pub trait Writer: Family {}
pub async fn keep<T: Reader + Writer>(x: T) { let _ = x; }
END
cat > "$work/caller.rs" << 'END'
// Here Writer is the first route.
pub async fn use_keep<T: dep::Writer + dep::Reader>(x: T) {
    dep::keep(x).await
}

pub fn f() {
    let _made = dep::read(1);
    let _made_closure = dep::read_closure(2);
}
END
step interface dep --interface "$work/core.interface" "$work/dep.rs"
proving_step contracts dep --interface "$work/core.interface" --contracts "$work/core.contracts" "$work/dep.rs"
proving_step theorem dep --interface "$work/core.interface" --contracts "$work/core.contracts" --contracts "$work/dep.contracts" "$work/dep.rs"
proving_step contracts caller --interface "$work/core.interface" --interface "$work/dep.interface" --contracts "$work/core.contracts" --contracts "$work/dep.contracts" "$work/caller.rs"
proving_step theorem caller --interface "$work/core.interface" --interface "$work/dep.interface" --contracts "$work/core.contracts" --contracts "$work/dep.contracts" --contracts "$work/caller.contracts" "$work/caller.rs"
proving_step typing dep --contracts "$work/core.contracts" "$work/dep.theorem"
proving_step typing caller --contracts "$work/core.contracts" --contracts "$work/dep.contracts" "$work/caller.theorem"
