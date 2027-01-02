#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# The invariants may import a module of proofs/, unless it leads to a goal or back to them.
source "$(dirname "$0")/steps.sh"

step() {
  "$RATTLE" "$1" --crate-name app --library-crates app --threads 8 --output "$work/$1" "${logic[@]}" --untracked "${@:2}"
}

# Takes each module of proofs/ and its text.
prove() {
  local files=()
  while (($#)); do
    echo "$2" > "$work/${1//\//-}.antt"
    files+=(--antt "$1.antt=$work/${1//\//-}.antt")
    shift 2
  done
  step theorem --contracts "$work/contracts" "${files[@]}" "$work/lib.rt"
}

# Takes the file at fault, the words that the error has, and then those.
refused() {
  if ! fails prove "${@:3}" || ! grep -qF "/$1.antt" "$work/errors" || ! grep -qF "$2" "$work/errors"; then
    echo "expected an error in $1 with: $2"
    cat "$work/errors"
    exit 1
  fi
}

echo 'pub struct Unused;' > "$work/lib.rt"
step contracts "$work/lib.rt"
use='use Rattle.app.crate'
both=$'pub mod A\npub mod B'

prove Invariants "$use.proofs.A.Inner" Lib "$both" A $'pub mod Inner\n'"$use.needs" A/Inner "$use.proofs.B" B "$use.given"
prove Invariants "$use.proofs.A.Inner"$'\n'"$use.proofs.B" Lib "$both" A 'pub mod Inner' A/Inner '' B "$use.proofs.A"
for name in "Mid'dle" "End'"; do
  prove Invariants "$use.proofs.$name" Lib "pub mod $name" "$name" ''
done

refused Invariants 'cites no goal' Invariants "$use.needs"
refused B 'cites no goal' Invariants "$use.proofs.A" Lib "$both" A "$use.proofs.B" B "$use.goals"
refused A-Inner 'cites no goal' Invariants "$use.proofs.A" Lib 'pub mod A' A 'pub mod Inner' A/Inner "$use.needs"
refused A 'cites no goal' Invariants "$use.proofs.A" Lib 'pub mod A' A "$use.invariants"
refused Invariants 'is in none of them' Invariants "$use.proofs" Lib ''
refused Invariants 'import each other' Invariants "$use.proofs.A" Lib "$both" \
  A $'pub mod Inner\n'"$use.proofs.B" A/Inner '' B "$use.proofs.A.Inner"

# ---- What a proof knows of a type's invariant after a loop that changes the value

cat > "$work/lib.rt" << 'END'
struct Shelf { total: u8, ghost within: { total ≤ 100 } }
impl Shelf {
    fn in_the_loop(&mut self, mut n: u8) {
        while n > 0 {
            n -= 1;
            if self.total < 100 { self.total += 1; }
        }
    }
    fn in_a_variable(&mut self, mut n: u8) {
        let mut total = self.total;
        while n > 0 {
            n -= 1;
            if total < 100 { total += 1; }
        }
        if total <= 100 { self.total = total; }
    }
    fn mended_after(&mut self, mut n: u8) {
        while n > 0 {
            n -= 1;
            if self.total < 200 { self.total += 1; }
        }
        if self.total > 100 { self.total = 100; }
    }
    fn never_mended(&mut self, mut n: u8) {
        while n > 0 {
            n -= 1;
            if self.total < 200 { self.total += 1; }
        }
    }
}
END
echo 'pub from native.List use lengths as default_tactic' > "$work/tactic.antt"
cat > "$work/loops.antt" << 'END'
from RattleGenerated.Prelude use ThisTarget
mod invariants ⦃this_target : ThisTarget⦄ where
from Prim.Native.Nat use ◌≤◌
from Rattle.app.crate.given use impl-Shelf-in_the_loop-given, impl-Shelf-never_mended-given

abbrev pub impl-Shelf-in_the_loop {𝓁} : impl-Shelf-in_the_loop-given {𝓁, _}
impl-Shelf-in_the_loop = record { loop-n = λ now. now.self.old.total ≤ 100 }

abbrev pub impl-Shelf-never_mended {𝓁} : impl-Shelf-never_mended-given {𝓁, _}
impl-Shelf-never_mended = record { loop-n = λ now. now.self.old.total ≤ 100 }
END
invariants=(--antt "Invariants.antt=$work/loops.antt")

# shelf FUNCTION OPTION...: proves that function.
shelf() {
  step theorem --contracts "$work/contracts" --antt "Lib.antt=$work/tactic.antt" --only "impl-Shelf-$1" "${@:2}" "$work/lib.rt"
}

# left_open GOAL FUNCTION OPTION...: this goal is open, and no other.
left_open() {
  if ! fails shelf "${@:2}" || [ "$(sed -n 's/^ *goal \([^, ]*\).*/\1/p' "$work/errors")" != "$1" ]; then
    echo "expected only the open goal: $1"
    cat "$work/errors"
    exit 1
  fi
}

step contracts "$work/lib.rt"

# Every turn keeps the invariant, but of the field the proof knows only what the loop's own invariant says: nothing,
# until Invariants.antt gives it. If a step learns to find it by itself, this refusal goes with the line after it, and
# the rest has to stay.
left_open invariant_of-self in_the_loop
grep -qF "each loop's invariant is ⊤ until Invariants.antt gives these" "$work/errors"
# Behind a `&mut`, `old` is the value at this point of the loop.
shelf in_the_loop "${invariants[@]}"

# A loop that changes a variable loses nothing of `self`, and the `if` after it says what the variable has to be.
shelf in_a_variable

# A loop may break the type's invariant if what follows mends it, so the invariant can't be asked of every loop.
shelf mended_after

# If nothing mends it, `total` can end at 200, so this has to stay refused whatever `prove` learns.
left_open invariant_of-self never_mended
left_open loop-n-preserved never_mended "${invariants[@]}"
