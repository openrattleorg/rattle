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

// Two bounds with one witness between them need a law each.
async fn pair<F: Fn(), G: Fn()>(f: F, g: G) { f(); g(); }
pub fn twice<T: Callback>(t: &T) -> impl Sized { pair(t, t) }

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

// No lifetime varies inside a pointer's type in the logic. So the future's type keeps it.
async fn store<T: Drop>(t: T) { let _ = t; }
pub fn stored<'a>(p: fn(&'a u8)) -> impl Future<Output = ()> + Drop + 'a { store(p) }
pub fn stored_again<'a>(p: fn(&'a u8)) -> impl Future<Output = ()> + 'a { store(stored(p)) }
pub fn stored_together<'a, 'b>(p: fn(&'a u8), q: fn(&'b mut u8)) -> impl Future<Output = ()> { store((p, q)) }

// The result could live for `'b`, but then the pointer's lifetime would have to vary. So it lives for `'a`.
fn mix<'m>(p: fn(&'m u8), x: &'m u8) -> &'m u8 { x }
pub fn linked<'a, 'b: 'a>(p: fn(&'a u8), x: &'b u8) -> impl Copy + 'a { mix(p, x) }

// The signature binds a lifetime, which the witness mentions too.
async fn test<F: Fn(&u8) -> bool + Drop>(f: F) { let _ = f; }
async fn change<F: FnMut(&mut u8, &str) + Drop>(f: F) { let _ = f; }
async fn give<F: FnOnce(&u8) + Drop>(f: F) { let _ = f; }
pub fn tested(p: fn(&u8) -> bool) -> impl Future<Output = ()> { test(p) }
pub fn changed(p: fn(&mut u8, &str)) -> impl Future<Output = ()> { change(p) }
pub fn given(p: fn(&u8)) -> impl Future<Output = ()> { give(p) }

// An argument lives as long as each lifetime and type variable in it, however often it has them.
async fn keep<T: Drop>(t: T) { let _ = t; }
pub fn takes<T: Drop>(p: fn(T)) -> impl Future<Output = ()> { keep(p) }
pub fn gives<T: Drop, U: Drop>(p: fn(&T) -> Option<U>) -> impl Future<Output = ()> { keep(p) }
pub fn object<'a, T: Drop>(f: &'a dyn Fn(T)) -> impl Future<Output = ()> + 'a where T: 'a { keep(f) }
pub fn both<'a>(t: &'a u8, u: &'a u8) -> impl Future<Output = ()> + 'a { keep((t, u)) }
pub fn longer<'a>(t: &'a u8, u: &'static u8) -> impl Future<Output = ()> + 'a { keep((t, u)) }

// The bound's `Output` is an argument too, and has the lifetime that the pointer binds.
async fn part<F: Fn(&u8) -> &u8 + Drop>(f: F) { let _ = f; }
async fn swap<F: for<'a, 'b> FnOnce(&'a u8, &'b u8) -> (&'b u8, &'a u8) + Drop>(f: F) { let _ = f; }
async fn hold<T, F: Fn(&T) -> &T + Drop>(f: F) { let _ = f; }
pub fn parted(p: fn(&u8) -> &u8) -> impl Future<Output = ()> { part(p) }
pub fn swapped(p: for<'a, 'b> fn(&'a u8, &'b u8) -> (&'b u8, &'a u8)) -> impl Future<Output = ()> { swap(p) }
pub fn held<T: Drop>(p: fn(&T) -> &T) -> impl Future<Output = ()> { hold(p) }

// The function has a lifetime of its own, which its other arguments may have too.
async fn join<'a, T: Drop>(t: T, u: &'a u8) { let _ = t; let _ = u; }
async fn drain<'a, I: Iterator<Item = &'a u8> + Drop>(i: I, u: &'a u8) { let _ = i; let _ = u; }
pub fn joined<'a>(t: &'a u8, u: &'a u8) -> impl Future<Output = ()> + 'a { join(t, u) }
pub fn drained<'a>(i: core::slice::Iter<'a, u8>, u: &'a u8) -> impl Future<Output = ()> + 'a { drain(i, u) }

// The impl that an argument is passed with has the argument's lifetimes, and so has each type that it gives.
async fn list<I: Iterator + Drop>(i: I) { let _ = i; }
async fn last<I: DoubleEndedIterator + Drop>(i: I) -> Option<I::Item> where I::Item: Drop { let _ = i; None }
async fn wait<F: Future + Drop>(f: F) where F::Output: Drop { let _ = f; }
pub fn listed<'a>(i: core::slice::Iter<'a, u8>) -> impl Future<Output = ()> + 'a { list(i) }
pub fn counted<'a>(i: core::slice::Iter<'a, u8>) -> impl Future<Output = ()> + 'a { list(i.enumerate()) }
pub fn ended<'a>(i: core::slice::Iter<'a, u8>) -> impl Future<Output = Option<&'a u8>> + 'a { last(i) }
pub fn waited<'a>(i: core::slice::Iter<'a, u8>) -> impl Future<Output = ()> + 'a { wait(last(i)) }

// Two of them side by side each keep their own.
async fn pull<I: Iterator + Drop>(i: I) -> Option<I::Item> where I::Item: Drop { let _ = i; None }
pub fn separate<'a, 'b: 'a>(x: core::slice::Iter<'a, u8>, y: core::slice::Iter<'b, u16>)
    -> impl Future<Output = Option<(&'a u8, &'b u16)>> + 'a { pull(x.zip(y)) }
pub fn reversed<'a, 'b: 'a>(x: core::slice::Iter<'a, u8>, y: core::slice::Iter<'b, u16>)
    -> impl Future<Output = Option<(&'b u16, &'a u8)>> + 'a { pull(y.zip(x)) }

// A bound's trait may have a generic associated type, also the hidden one of a method.
pub trait Lend { type First; type Of<'a>: Drop where Self: 'a; type Last: Drop; }
impl Lend for u8 { type First = u16; type Of<'a> = &'a u8; type Last = u32; }
impl<'x, T: Lend> Lend for &'x T { type First = T; type Of<'a> = (&'a u8, &'x T) where Self: 'a; type Last = T::Last; }
pub trait Work { async fn wait(&self); fn make(&self) -> impl Drop; }
async fn borrow<T: Lend + Drop>(t: T) { let _ = t; }
async fn employ<T: Work + Drop>(t: T) { let _ = t; }
pub fn borrowed<T: Lend + Drop>(t: T) -> impl Future<Output = ()> { borrow(t) }
pub fn known(t: u8) -> impl Future<Output = ()> { borrow(t) }
pub fn lent<'x, T: Lend>(t: &'x T) -> impl Future<Output = ()> + 'x where T: 'x { borrow(t) }
pub fn employed<T: Work + Drop>(t: T) -> impl Future<Output = ()> { employ(t) }

// Such a type's own bound may leave another type open, and so may a bound for all lifetimes.
pub trait Rows { type Of<'a>: Iterator where Self: 'a; }
pub trait Takes<A> { type Out; }
async fn count<R: Rows + Drop>(r: R) { let _ = r; }
async fn accept<S: for<'x> Takes<&'x u8> + Drop>(s: S) { let _ = s; }
pub fn rows<R: Rows + Drop>(r: R) -> impl Future<Output = ()> { count(r) }
pub fn inside<R: Rows + Drop>(r: R) -> impl Future<Output = ()> { async move { count(r).await } }
pub fn accepted<S: for<'x> Takes<&'x u8> + Drop>(s: S) -> impl Future<Output = ()> { accept(s) }

// The impl that meets one of these has the lifetime that the bound or the type takes.
pub trait TakesAll: for<'x> Takes<&'x u8> {}
impl<'x> Takes<&'x u8> for u8 { type Out = &'x u8; }
impl TakesAll for u8 {}
impl Rows for u8 { type Of<'a> = core::slice::Iter<'a, u8>; }
#[derive(Drop)] pub struct Wrap<T>(T);
impl<T: Rows> Rows for Wrap<T> { type Of<'a> = T::Of<'a> where Self: 'a; }
async fn accept_all<S: TakesAll + Drop>(s: S) { let _ = s; }
pub fn taken(s: u8) -> impl Future<Output = ()> { accept(s) }
pub fn above(s: u8) -> impl Future<Output = ()> { accept_all(s) }
pub fn sliced(r: u8) -> impl Future<Output = ()> { count(r) }
pub fn wrapped<R: Rows + Drop>(r: R) -> impl Future<Output = ()> { count(Wrap(r)) }

// The second bound names a type that the first one leaves open.
async fn relay<S, U>(s: S, u: U) where S: for<'x> Takes<&'x u8> + Drop, U: for<'x> Takes<<S as Takes<&'x u8>>::Out> + Drop { let _ = (s, u); }
pub fn relayed(s: u8, u: u8) -> impl Future<Output = ()> { relay(s, u) }

// A bound that leaves a type open may have a lifetime of the `async fn`, which that type lives for.
async fn visit<'a, C>(c: &'a C) where &'a C: IntoIterator { let _ = c; }
async fn add<'a, T: core::ops::Add<&'a T> + Drop>(t: T, u: &'a T) { let _ = t; let _ = u; }
async fn pick<'a, 'b, S: Takes<&'b u8> + Drop>(s: S, a: &'a u8, b: &'b u8) { let _ = s; let _ = a; let _ = b; }
pub fn visited<'a, C>(c: &'a C) -> impl Future<Output = ()> + 'a where &'a C: IntoIterator { visit(c) }
pub fn added<'a, T: core::ops::Add<&'a T> + Drop>(t: T, u: &'a T) -> impl Future<Output = ()> + 'a { add(t, u) }
pub fn array<'a>(c: &'a [u8; 3]) -> impl Future<Output = ()> + 'a { visit(c) }
pub fn picked<'a, 'b: 'a>(s: u8, a: &'a u8, b: &'b u8) -> impl Future<Output = ()> + 'a { pick(s, a, b) }

// The lifetime has another place in the caller's list than in that of the `async fn`.
async fn choose<'b, S: Takes<&'b u8> + Drop>(s: S, b: &'b u8) { let _ = s; let _ = b; }
pub fn chosen<'a, 'b: 'a>(a: &'a u8, b: &'b u8) -> impl Future<Output = ()> + 'a { let _ = a; choose(1u8, b) }
// The bound has it as the trait's own, and not in a type.
pub trait Reads<'r> { type Out; }
async fn look<'b, S: Reads<'b> + Drop>(s: S, b: &'b u8) { let _ = s; let _ = b; }
pub fn looked<'a, S: Reads<'a> + Drop + 'a>(s: S, b: &'a u8) -> impl Future<Output = ()> + 'a { look(s, b) }

// An argument whose type has a generic associated type in it lives for that one's lifetimes, and its trait's.
pub trait Source { type Of<'a>: Iterator + Drop where Self: 'a; fn read(&mut self) -> Self::Of<'_>; }
pub fn opened<'a, R: Source>(r: R::Of<'a>) -> impl Future<Output = ()> + 'a where R: 'a { list(r) }
pub fn read<'a, R: Source>(r: &'a mut R) -> impl Future<Output = ()> + 'a { list(r.read().enumerate()) }
pub fn crossed<'a, 'b, R: Source, S: Source>(r: (S::Of<'a>, &'b u8, R::Of<'b>)) -> impl Future<Output = ()>
where R: 'b, S: 'a { keep(r) }
pub fn listener<'a, R: Source>(f: &'a dyn Fn(R::Of<'_>)) -> impl Future<Output = ()> + 'a where R: 'a { keep(f) }

// A bound for all lifetimes may name one of the `async fn` too, and so may the type that it leaves open.
pub trait Pair<A, B> { type Out; }
impl<'x, 'y> Pair<&'x u8, &'y u8> for u8 { type Out = (&'x u8, &'y u8); }
async fn couple<'a, 'b, S: for<'x> Pair<&'x u8, &'b u8> + Drop>(s: S, a: &'a u8, b: &'b u8) { let _ = s; let _ = a; let _ = b; }
pub fn coupled<'a, 'b: 'a>(s: u8, a: &'a u8, b: &'b u8) -> impl Future<Output = ()> + 'a { couple(s, a, b) }

// The caller's own bound is for all lifetimes, and the `async fn` wants it for one.
pub trait TakesMore<A>: Takes<A> {}
#[derive(Drop)] pub struct Held<'h>(&'h u8);
async fn carry<'a, S: Takes<(u8, Held<'a>)> + Drop>(s: S, a: &'a u8) { let _ = s; let _ = a; }
async fn meet<'a, 'b, S: Pair<&'a u8, &'b u8> + Drop>(s: S, a: &'a u8, b: &'b u8) { let _ = s; let _ = a; let _ = b; }
pub fn iterated<'a, C>(c: &'a C) -> impl Future<Output = ()> + 'a where for<'x> &'x C: IntoIterator { visit(c) }
pub fn offered<'a, S: for<'x> Takes<&'x u8> + Drop + 'a>(s: S, b: &'a u8) -> impl Future<Output = ()> + 'a { choose(s, b) }
pub fn from_above<'a, S: for<'x> TakesMore<&'x u8> + Drop + 'a>(s: S, b: &'a u8) -> impl Future<Output = ()> + 'a { choose(s, b) }
pub fn carried<'a, S: for<'x> Takes<(u8, Held<'x>)> + Drop + 'a>(s: S, a: &'a u8) -> impl Future<Output = ()> + 'a { carry(s, a) }
pub fn met<'a, 'b: 'a, S: for<'x, 'y> Pair<&'x u8, &'y u8> + Drop + 'a>(s: S, a: &'a u8, b: &'b u8) -> impl Future<Output = ()> + 'a { meet(s, a, b) }

// It wants the caller's in another order, or the same one twice.
async fn turn<S: for<'x, 'y> Pair<&'y u8, &'x u8> + Drop>(s: S) { let _ = s; }
async fn match_up<S: for<'x> Pair<&'x u8, &'x u8> + Drop>(s: S) { let _ = s; }
pub fn turned<S: for<'x, 'y> Pair<&'x u8, &'y u8> + Drop>(s: S) -> impl Future<Output = ()> { turn(s) }
pub fn matched<S: for<'x, 'y> Pair<&'x u8, &'y u8> + Drop>(s: S) -> impl Future<Output = ()> { match_up(s) }
END
proving_step contracts app "${source[@]}"
proving_step theorem app "${source[@]}" --contracts "$work/app.contracts"
proving_step typing app --contracts "$work/core.contracts" "$work/app.theorem"

# With a false promise, these are refused for that and nothing else.
cat > "$work/app.rt" << 'END'
use core::future::Future;
async fn keep<T: Drop>(t: T) { let _ = t; }
async fn part<F: Fn(&u8) -> &u8 + Drop>(f: F) { let _ = f; }
async fn join<'a, T: Drop>(t: T, u: &'a u8) { let _ = t; let _ = u; }
async fn last<I: DoubleEndedIterator + Drop>(i: I) -> Option<I::Item> where I::Item: Drop { let _ = i; None }
async fn wait<F: Future + Drop>(f: F) where F::Output: Drop { let _ = f; }
async fn store<T: Drop>(t: T) { let _ = t; }
pub trait Lend { type First; type Of<'a>: Drop where Self: 'a; type Last: Drop; }
impl<'x, T: Lend> Lend for &'x T { type First = T; type Of<'a> = (&'a u8, &'x T) where Self: 'a; type Last = T::Last; }
pub trait Takes<A> { type Out; }
impl<'x> Takes<&'x u8> for u8 { type Out = &'x u8; }
async fn borrow<T: Lend + Drop>(t: T) { let _ = t; }
async fn accept<S: for<'x> Takes<&'x u8> + Drop>(s: S) { let _ = s; }
async fn relay<S, U>(s: S, u: U) where S: for<'x> Takes<&'x u8> + Drop, U: for<'x> Takes<<S as Takes<&'x u8>>::Out> + Drop { let _ = (s, u); }
async fn visit<'a, C>(c: &'a C) where &'a C: IntoIterator { let _ = c; }
async fn pick<'a, 'b, S: Takes<&'b u8> + Drop>(s: S, a: &'a u8, b: &'b u8) { let _ = s; let _ = a; let _ = b; }
async fn list<I: Iterator + Drop>(i: I) { let _ = i; }
pub trait Source { type Of<'a>: Iterator + Drop where Self: 'a; fn read(&mut self) -> Self::Of<'_>; }
pub trait Pair<A, B> { type Out; }
impl<'x, 'y> Pair<&'x u8, &'y u8> for u8 { type Out = (&'x u8, &'y u8); }
async fn couple<'a, 'b, S: for<'x> Pair<&'x u8, &'b u8> + Drop>(s: S, a: &'a u8, b: &'b u8) { let _ = s; let _ = a; let _ = b; }
async fn turn<S: for<'x, 'y> Pair<&'y u8, &'x u8> + Drop>(s: S) { let _ = s; }
pub fn both<'a>(t: &'a u8, u: &'a u8) -> impl Future<Output = ()> + 'a ensures { ⊥ } { keep((t, u)) }
pub fn parted(p: fn(&u8) -> &u8) -> impl Future<Output = ()> ensures { ⊥ } { part(p) }
pub fn joined<'a>(t: &'a u8, u: &'a u8) -> impl Future<Output = ()> + 'a ensures { ⊥ } { join(t, u) }
pub fn waited<'a>(i: core::slice::Iter<'a, u8>) -> impl Future<Output = ()> + 'a ensures { ⊥ } { wait(last(i)) }
pub fn lent<'x, T: Lend>(t: &'x T) -> impl Future<Output = ()> + 'x where T: 'x ensures { ⊥ } { borrow(t) }
pub fn taken(s: u8) -> impl Future<Output = ()> ensures { ⊥ } { accept(s) }
pub fn relayed(s: u8, u: u8) -> impl Future<Output = ()> ensures { ⊥ } { relay(s, u) }
pub fn visited<'a, C>(c: &'a C) -> impl Future<Output = ()> + 'a where &'a C: IntoIterator ensures { ⊥ } { visit(c) }
pub fn picked<'a, 'b: 'a>(s: u8, a: &'a u8, b: &'b u8) -> impl Future<Output = ()> + 'a ensures { ⊥ } { pick(s, a, b) }
pub fn crossed<'a, 'b, R: Source, S: Source>(r: (S::Of<'a>, &'b u8, R::Of<'b>)) -> impl Future<Output = ()>
where R: 'b, S: 'a ensures { ⊥ } { keep(r) }
pub fn read<'a, R: Source>(r: &'a mut R) -> impl Future<Output = ()> + 'a ensures { ⊥ } { list(r.read().enumerate()) }
pub fn coupled<'a, 'b: 'a>(s: u8, a: &'a u8, b: &'b u8) -> impl Future<Output = ()> + 'a ensures { ⊥ } { couple(s, a, b) }
pub fn iterated<'a, C>(c: &'a C) -> impl Future<Output = ()> + 'a where for<'x> &'x C: IntoIterator ensures { ⊥ } { visit(c) }
pub fn turned<S: for<'x, 'y> Pair<&'x u8, &'y u8> + Drop>(s: S) -> impl Future<Output = ()> ensures { ⊥ } { turn(s) }

// `stored` keeps its promise. With a false one, `stored_again` could be proved from it.
pub fn stored<'a>(p: fn(&'a u8)) -> impl Future<Output = ()> + Drop + 'a { store(p) }
pub fn stored_again<'a>(p: fn(&'a u8)) -> impl Future<Output = ()> + 'a ensures { ⊥ } { store(stored(p)) }
END
proving_step contracts app "${source[@]}"
echo 'pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic' > "$work/Lib.antt"
fails proving_step theorem app "${source[@]}" --contracts "$work/app.contracts" --antt "Lib.antt=$work/Lib.antt"
if [ "$(grep -c 'error: ' "$work/errors")" != 15 ] || [ "$(grep -c 'goal returns, line .*⟦⊥⟧' "$work/errors")" != 15 ]; then
  cat "$work/errors"
  exit 1
fi
for name in both parted joined waited lent taken relayed visited picked crossed read coupled iterated turned stored_again; do
  grep -qF "error: \`$name\` has goals" "$work/errors" || { cat "$work/errors"; exit 1; }
done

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
