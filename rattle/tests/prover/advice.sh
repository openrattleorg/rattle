#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
# Modified by the Open Rattle contributors.

# Checks that an error advises only what applies, and that following its advice works.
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

# Takes a crate's source.
proofs=()
proved() {
  echo "$1" > "$work/app.rt"
  proving_step theorem app --interface "$work/core.interface" --contracts "$work/core.contracts" "${proofs[@]}" "$work/app.rt"
}

unexpected() {
  echo "expected $1"
  cat "$work/errors"
  exit 1
}

# Takes a crate's source, and then words that its errors have.
told() {
  fails proved "$1" || unexpected "a refusal of: $1"
  for words in "${@:2}"; do
    grep -qF -- "$words" "$work/errors" || unexpected "an error with: $words"
  done
}

but_not() {
  for words; do
    ! grep -qF -- "$words" "$work/errors" || unexpected "no error with: $words"
  done
}

# ---- A goal that needs a mark

cell='#[derive(Clone, Copy, PartialEq)] enum Cell { Wall, Open }
  #[never_panics] fn is_wall(it: Cell) -> bool { it == Cell::Wall }
  #[total] fn are_same(a: Option<Cell>, b: Option<Cell>) -> bool { a == b }'
told "$cell" 'the derived `Cell::eq` lets it panic' 'goal eq-allowed is false' "only what its bounds' methods do" \
  'mark `Cell` `#[total]`, or start the crate with `#![total(derives)]`' 'remove its `#[never_panics]`'
but_not 'answer each'
proved "#[total] $cell"
proved "#![total(derives)] $cell"

told '#![total] #[partial] fn g() {} fn f(a: u8) -> u8 { g(); a + 1 }' 'lets it run forever or panic' \
  'remove `#[partial]` from `g`' 'mark it `#[partial]`' 'answer each other goal' 'pub f-overflow_add-result'
proved '#![total] #[partial] fn g() {} #[partial] fn f() { g() }'

told '#![total] #[derive(Clone, Copy, PartialEq)] #[partial] struct A(u8); #[derive(Clone, Copy, PartialEq)] struct B(A);' \
  'remove `#[partial]` from `A`'
but_not 'to let `eq`'

# A derived drop needs no mark of its own.
told 'struct A; impl Drop for A { fn drop(&mut self) {} } #[derive(Drop)] struct B(A); #[total] fn f(it: B) {}' 'the derived `B::drop`'
but_not 'mark `B`'

# A clause of the caller's or the callee's may make the goal true.
told 'fn g() {} fn some(a: u8) total_if { a ≡ 0 } panics_only_if { a ≡ 1 } { if a == 1 { g() } }
  #[total] fn f(a: Option<u8>) { some(0); a.unwrap(); }' 'goal g-ends' 'goal some-allowed' 'goal unwrap-allowed' 'answer each goal'
but_not 'lets it' 'to let'

# A derived comparison that ends by default leaves no goal, even without a tactic.
proved '#![total] fn nested<T: PartialEq>(a: &Result<Option<T>, Option<T>>, b: &Result<Option<T>, Option<T>>) -> bool { *a == *b }'
proved '#![total] use core::task::Poll; fn same<T: PartialEq>(a: &Poll<T>, b: &Poll<T>) -> bool { *a == *b }'
proved '#![total] use core::ops::ControlFlow; fn same<B: PartialEq, C: PartialEq>(a: &ControlFlow<B, C>, b: &ControlFlow<B, C>) -> bool { *a == *b }'

range_eq() {
  echo "#![total] use core::ops::$1;
    fn same<T: PartialEq>(a: &$1<T>, b: &$1<T>) -> bool"
}

for ty in Range RangeInclusive RangeFrom RangeTo RangeToInclusive Bound; do
  proved "$(range_eq "$ty") { *a == *b }"
done

wrapped='#![total] use core::mem::ManuallyDrop;
  fn same<T: PartialEq>(a: &ManuallyDrop<T>, b: &ManuallyDrop<T>) -> bool'
proved "$wrapped { *a == *b }"

# ---- The default tactic

halve='fn f(a: u8) -> u8 { a / 2 + 1 }'
told "$halve" 'to have the default tactic try every goal' 'or answer each goal'
sed -n 's/^ *\(.* as default_tactic\)$/\1/p' "$work/errors" > "$work/Lib.antt"
proofs=(--antt "Lib.antt=$work/Lib.antt")
proved "$halve"

told 'fn f(a: u8) -> u8 { a + 1 } #[total] fn g(a: &u8) { while *a > 9 {} }' "its tactic doesn't prove" "proofs/ doesn't answer"
but_not 'default_tactic'

# Each matching Result variant needs its own equality guarantee.
ok='((x y : T) → left.now ≡ Ok x → right.now ≡ Ok y →
    T-PartialEq.eq-total_if this-call (record { now = x }) (record { now = y }))'
err='((x y : E) → left.now ≡ Err x → right.now ≡ Err y →
    E-PartialEq.eq-total_if this-call (record { now = x }) (record { now = y }))'
same='#![total]
  fn same<T: PartialEq, E: PartialEq>(left: &Result<T, E>, right: &Result<T, E>) -> bool'
told "$same total_if {
    $ok
  } { *left == *right }" 'goal eq-ends'
told "$same total_if {
    $err
  } { *left == *right }" 'goal eq-ends'
proved "$same total_if {
    $ok × $err
  } { *left == *right }"

# The payloads are compared in the order of the operands, so the reverse is no help.
told '#![total] use core::task::Poll;
  fn same<T: PartialEq>(left: &Poll<T>, right: &Poll<T>) -> bool total_if {
    (x y : T) → left.now ≡ Poll.Ready x → right.now ≡ Poll.Ready y →
    T-PartialEq.eq-total_if this-call (record { now = y }) (record { now = x })
  } { *left == *right }' 'goal eq-ends'

# A comparison always needs the starts, and needs the ends when the starts match.
starts='T-PartialEq.eq-total_if this-call (record { now = a.now.start }) (record { now = b.now.start })'
ends='T-PartialEq.eq-total_if this-call (record { now = a.now.end }) (record { now = b.now.end })'
for ty in Range RangeInclusive; do
  range=$(range_eq "$ty")
  told "$range total_if { $starts } { *a == *b }" 'goal eq-ends'
  told "$range total_if { $ends } { *a == *b }" 'goal eq-ends'
  proved "$range total_if {
      $starts × (T-PartialEq.eq a.now.start b.now.start ≡ true → $ends)
    } { *a == *b }"
  proved "$range total_if {
      $starts × (T-PartialEq.eq a.now.start b.now.start ≡ false)
    } { *a == *b }"
done

# Exhaustion is compared after the endpoints, so it cannot excuse either call.
told "$(range_eq RangeInclusive) total_if {
    a.now.is_exhausted ≡ false →
      $starts × (T-PartialEq.eq a.now.start b.now.start ≡ true → $ends)
  } { *a == *b }" 'goal eq-ends'

# A single endpoint still needs the comparison in the caller's order.
for ty in RangeFrom RangeTo RangeToInclusive; do
  field=end
  if [[ $ty == RangeFrom ]]; then field=start; fi
  told "$(range_eq "$ty") total_if {
      T-PartialEq.eq-total_if this-call (record { now = b.now.$field }) (record { now = a.now.$field })
    } { *a == *b }" 'goal eq-ends'
done

# The wrapper compares the two stored values in operand order.
told "$wrapped total_if { ⊤ } { *a == *b }" 'goal eq-ends'
told "$wrapped total_if {
    T-PartialEq.eq-total_if this-call (record { now = b.now.value }) (record { now = a.now.value })
  } { *a == *b }" 'goal eq-ends'

# Both payload variants of Bound use the same witness, in operand order.
for variant in Included Excluded; do
  compare="#![total] use core::ops::Bound;
    fn same<T: PartialEq + Copy>(x: T, y: T) -> bool"
  body="{ Bound::$variant(x) == Bound::$variant(y) }"
  told "$compare total_if { ⊤ } $body" 'goal eq-ends'
  told "$compare total_if {
      T-PartialEq.eq-total_if this-call (record { now = y }) (record { now = x })
    } $body" 'goal eq-ends'
done

# The name alone does not give a user type the library model.
proved '#![total] #[derive(Clone, Copy, PartialEq)] struct Bound<T>(T, T);
  fn same<T: PartialEq + Copy>(a: &Bound<T>, b: &Bound<T>) -> bool { *a == *b }'

# ---- Just the measure of a loop

give() {
  cat > "$work/Invariants.antt" <<END
from RattleGenerated.Prelude use ThisTarget, length
mod invariants ⦃this_target : ThisTarget⦄ where
from Prim.Native.Nat use ◌≤◌
from Rattle.app.crate.given use f-given
abbrev pub f {𝓁} : f-given {$1}
f = record { $2 }
END
}

proofs+=(--antt "Invariants.antt=$work/Invariants.antt")
down_by_one='#[total] fn f(mut index: usize) { while index > 0 { index -= 1; } }'
size='loop-index-measure = λ now. now.index'
give '𝓁' "$size"
proved "$down_by_one"
told "${down_by_one/ -= 1/ -= 0}" 'loop-index-smaller'

# Without the invariant the head has lost the bound on the index. Follow the advice.
read_back='#[total] fn f(xs: &[u32], mut index: usize) requires { index ≤ length xs.now }
  { while index > 0 { index -= 1; let _ = xs[index]; } }'
told "$read_back" 'in_bounds' 'give `loop-index = λ now.' 'beside `loop-index-measure`' '`{𝓁}` becomes `{𝓁, _}`'
give '𝓁, _' "loop-index = λ now. now.index ≤ length now.xs.now; $size"
proved "$read_back"

give '𝓁, _' "$size; loop-count = λ now. now.count ≤ now.args.count; loop-count-measure = λ now. now.count"
proved '#[total] fn f(mut index: usize, mut count: usize) {
  while index > 0 { index -= 1; }
  while count > 0 { count -= 1; }
}'

give '𝓁' "loop-indx = λ _. Unit; $size"
told "$down_by_one" '`loop-indx` is not a field of record'

# ---- A refused function's goals aren't also reported as missing

printf '%s\n' 'from RattleGenerated.Prelude use ThisTarget' 'mod invariants ⦃this_target : ThisTarget⦄ where' \
  'from Rattle.app.crate.given use f-given' > "$work/Invariants.antt"
proofs=(--antt "Invariants.antt=$work/Invariants.antt")
told '#[unconfined] fn io() {} fn f() { io() }' 'mark the function `#[unconfined]`' 'found 1 error'
told '#[unconfined] fn io() {} fn g() { io() }' 'mark the function `#[unconfined]`' 'has no `f-given`'

# ---- A recursion's size can be pasted

proofs=(--antt "Lib.antt=$work/Lib.antt")
down='#[total] fn f<level m, T>(it: &T, n: u8) { if n > 0 { f(it, n - 1) } }'
told "$down" 'needs a size'
sed -n '/define it in.*like this:/,/ = /s/^      //p' "$work/errors" | sed 's/= \.\./= n/' > "$work/Invariants.antt"
proofs+=(--antt "Invariants.antt=$work/Invariants.antt")
proved "$down"
