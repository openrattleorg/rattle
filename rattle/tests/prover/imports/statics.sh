#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# A crate's theorem may assume of another crate's static only what that crate proves.
source "$(dirname "$0")/../steps.sh"
library=lib

proving_step() {
  step "$@" "$work/$2.rt" "${logic[@]}" --checked-logic "$work/lib.logic" --untracked
}

# refused MESSAGE COMMAND...
refused() {
  if ! fails "${@:2}" || ! grep -qF -- "$1" "$work/errors"; then
    echo "expected the refusal: $1"
    cat "$work/errors"
    exit 1
  fi
}

cat > "$work/specs.antt" << END
mod specs {𝓁} where
from RattleOwnership.Formula {𝓁} use Definition, ftrue
from std.Option use none
abbrev pub owns_nothing : Definition
owns_nothing = record { owned = λ _ _. ftrue; lent = λ _ _ _. ftrue; pinned = none }
END

# state_lib LENGTH VISIBILITY [MORE_SOURCE]
state_lib() {
  cat > "$work/lib.rt" << END
#[lang = "prelude"] pub mod prelude {}
#[lang = "copy"] pub trait Copy {}
#[lang = "unsafe_cell"] pub struct UnsafeCell<T>(T);
#[lang = "owns"] pub unsafe trait Owns {}
pub struct Token(UnsafeCell<u8>);
unsafe impl<level l> Owns for Token logic l {
    ghost Value = { ℕ }; ghost decode = { λ _ _. 0 }; ghost definition = { specs.owns_nothing };
}
pub struct Impossible { pub value: u8, pub ghost never: { ⊥ } }
pub struct Table { pub token: Token, pub part: Impossible, pub bytes: [u8; $1] }
$2 static TABLE: Table = {
    let mut bytes = [0; $1];
    bytes[1] = 1;
    Table { token: Token(UnsafeCell(0)), part: Impossible { value: 200 }, bytes }
};
${3-}
END
  step interface lib "$work/lib.rt"
  step codegen-interface lib "$work/lib.rt"
  proving_step contracts lib --antt "Lib.antt=$work/specs.antt"
}

# Takes the theorem step's options.
prove_app() {
  local below=(--interface "$work/lib.interface" --codegen-interface "$work/lib.codegen-interface"
    --contracts "$work/lib.contracts")
  proving_step contracts app "${below[@]}" &&
    proving_step theorem app "${below[@]}" --contracts "$work/app.contracts" "$@"
}

step logic lib "${logic[@]}"

# It says that the static is a valid `Table`, though none is.
cat > "$work/Invariants.antt" << END
from RattleGenerated.Prelude use ThisTarget
mod invariants {𝓁} ⦃this_target : ThisTarget⦄ where
from Rattle.lib.mir use TABLE as its_mir
use Rattle.lib.types {𝓁} as types
from RattleDescriptions.Crate {𝓁} use StaticItem
from RattleOwnership.Model use nil
from std.Option use none
abbrev pub TABLE : StaticItem
TABLE = record { mir = its_mir; type = λ _. types.Table-name; model = nil; value = none }
END
echo 'mod proofs {𝓁} where' > "$work/Lib.antt"
described=(--antt "Lib.antt=$work/Lib.antt" --antt "Invariants.antt=$work/Invariants.antt")

# Its own crate leaves out a static of this size, so nothing shows its invariant.
state_lib 1048577 pub
proving_step theorem lib --contracts "$work/lib.contracts"
echo "pub fn part() -> &'static lib::Impossible { &lib::TABLE.part }" > "$work/app.rt"
refused 'so long a string, constant or static' prove_app "${described[@]}"

echo 'pub fn part(table: &lib::Table) -> &lib::Impossible { &table.part }' > "$work/app.rt"
prove_app "${described[@]}"

# Nor may its own crate describe one that others can borrow.
state_lib 2 pub
refused "can't describe it" proving_step theorem lib --contracts "$work/lib.contracts" "${described[@]}"

# A trait's constant may point to one that changes, so other crates get nothing of it.
state_lib 2 '' "pub trait HasTable { const IT: &'static Table; }
impl HasTable for u8 { const IT: &'static Table = &TABLE; }"
refused 'has no `TABLE`' prove_app "${described[@]}"

# Its own crate has to describe it at its written type.
state_lib 2 ''
sed -i 's/types.Table-name/types.Token-name/; s/lib.mir/lib.crate.src/' "$work/Invariants.antt"
refused 'at the type that is written here' \
  proving_step theorem lib --contracts "$work/lib.contracts" "${described[@]}"
