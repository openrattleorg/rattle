#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Tests cargo rattle on copies of this folder: it takes the package here, and refuses each thing that a package can't have.
# It analyzes rules and runs none of them, so it needs no built compiler. $BAZEL is the command, `bazel` by default.
set -euo pipefail

here=$(realpath "$(dirname "$0")")
rattle=$(realpath "$here/../..")
work=$(mktemp -d)
bazel() { command "${BAZEL:-bazel}" "$@"; }
trap 'cd "$work/copy" && bazel clean --expunge 2> /dev/null; rm -rf "$work"' EXIT
mkdir "$work/copy"
cd "$work/copy"
failed=0 refused=0

# again: a fresh copy of this folder
again() {
  find . -mindepth 1 -delete
  cp -r "$here/." .
  sed -i "s|path = \"../..\"|path = \"$rattle\"|" MODULE.bazel
  name=larger
}

# takes WHAT COMMAND..: it succeeds and prints the line WHAT.
takes() {
  "${@:2}" > "$work/out" 2> "$work/errors" && grep -qxF -- "$1" "$work/out" ||
    { echo "should print: $1"; cat "$work/out"; grep -E '^(ERROR|Error)|Error in' "$work/errors" || true; failed=1; }
}

# refuses MESSAGE EDIT: after this edit to a copy, reading the package fails and says so.
refuses() {
  again
  eval "$2"
  refused=$((refused + 1))
  ! bazel query "@$name//..." > "$work/out" 2> "$work/errors" && grep -qF -- "$1" "$work/errors" ||
    { echo "after: $2"; echo "should say: $1"; cat "$work/out"; grep -E '^ERROR|Error in' "$work/errors" || true; failed=1; }
}

# crate KEY JSON, package KEY JSON, program KEY JSON: sets a key of a manifest. Without JSON, the key goes.
set_key() { python3 -c '
import json, sys
file, path, key, *value = sys.argv[1:]
manifest = there = json.load(open(file))
for step in path.split(): there = there[step]
if value: there[key] = json.loads(value[0])
else: del there[key]
json.dump(manifest, open(file, "w"))' "$@"; }
crate() { set_key larger/Rattle.json "crates larger" "$@"; }
package() { set_key larger/Rattle.json "" "$@"; }
program() { set_key Rattle.json "packages larger" "$@"; }
rename() { name=$1; sed -i "s/\"larger\"/\"$name\"/" Rattle.json MODULE.bazel; }

# pack OUT FOLDER ENTRY...: zips larger/ as FOLDER/, with its links as links, and adds each ENTRY: NAME=TEXT, or NAME->TARGET for a link.
pack() { python3 -c '
import os, sys, zipfile
out, folder, *more = sys.argv[1:]
def link(z, name, target):
    info = zipfile.ZipInfo(name)
    info.external_attr = 0o120777 << 16
    z.writestr(info, target)
with zipfile.ZipFile(out, "w") as z:
    for here, dirs, files in os.walk("larger"):
        for name in dirs + files:
            path = os.path.join(here, name)
            entry = folder + "/" + path[len("larger/"):]
            if os.path.islink(path): link(z, entry, os.readlink(path))
            elif os.path.isfile(path): z.write(path, entry)
    for it in more:
        if "->" in it: link(z, *it.split("->", 1))
        else: z.writestr(*it.split("=", 1))' "$@"; }
# zipped FILE: the program takes the package from FILE by a `file:` URL, with its sum, and its folder goes.
zipped() { sum=$(sha256sum "$1" | cut -d' ' -f1); rm -r larger; program path; program url "\"file://$1\""; program sha256 "\"$sum\""; }
# by_url ENTRY...: zipped, from larger/ as larger-0.1.0/ and these entries.
by_url() { pack "$work/larger.zip" larger-0.1.0 "$@"; zipped "$work/larger.zip"; }
zeros=$(printf '%064d' 0)

again
takes '@larger//larger:larger' bazel query @larger//...
takes '@larger//larger_again:larger_again' bazel query @larger//...
takes '  deps = ["@rattle//library/core:core", "@rattle//library/std:std", "@larger//larger:larger", "@smaller//smaller:smaller"],' \
  bazel query --output=build @larger//larger_again
bazel build --nobuild :program 2> "$work/errors" || { echo 'should analyze :program'; tail -20 "$work/errors"; failed=1; }

# An edit in a local package is seen, and so is a new file. A file that isn't a source isn't there.
echo '// edited' >> larger/src/lib.rt
bazel build :seen 2> /dev/null
takes '// edited' cat bazel-bin/seen.txt
echo '// new' > larger/src/new.rt
echo '// text' > larger/src/new.txt
bazel build :seen 2> /dev/null
takes '// new' cat bazel-bin/seen.txt
mkdir larger/lemmas
echo '-- new folder' > larger/lemmas/New.antt
bazel build :seen 2> /dev/null
takes '-- new folder' cat bazel-bin/seen.txt
! grep -qF '// text' bazel-bin/seen.txt || { echo 'should not see new.txt'; failed=1; }

# The same package as a zip, with a `file:` URL, gives the same targets and sources.
again
bazel query --output=build @larger//... > "$work/folder.build" 2> /dev/null
bazel build :seen 2> /dev/null && cp bazel-bin/seen.txt "$work/folder.seen"
again
by_url
takes '@larger//larger:larger' bazel query @larger//...
bazel query --output=build @larger//... > "$work/zip.build" 2> /dev/null
bazel build --nobuild :program 2> "$work/errors" || { echo 'should analyze :program from a zip'; tail -20 "$work/errors"; failed=1; }
bazel build :seen 2> /dev/null
cmp -s "$work/folder.build" "$work/zip.build" || { echo 'a zip should give the targets of the folder'; diff "$work/folder.build" "$work/zip.build" || true; failed=1; }
cmp -s "$work/folder.seen" bazel-bin/seen.txt || { echo 'a zip should give the sources of the folder'; failed=1; }
! grep -qF -e "$sum" -e "$work/larger.zip" MODULE.bazel.lock || { echo 'the lock file should not have what the program says'; failed=1; }

# An entry outside the package's folder is skipped, whatever its name, and nothing outside of the crates' folders is loaded.
again
by_url '../escaped1.txt=x' 'larger-0.1.0/../../escaped2.txt=x' 'larger-0.1.0/../../../../../../../../../../../../tmp/escaped3.txt=x' '/escaped4.txt=x' \
  'other/BUILD.bazel=x' 'larger-0.1.0/BUILD.bazel=load("//:no.bzl", "x")' 'larger-0.1.0/deep/BUILD=load("//:no.bzl", "x")' 'larger-0.1.0/rules.bzl=oops'
takes '@larger//larger:larger' bazel query @larger//...
landed=$(find / /tmp "$work" "$(bazel info output_base 2> /dev/null)/external" -maxdepth 6 -name 'escaped?.txt' 2> /dev/null || true)
[ -z "$landed" ] || { echo "no entry should land outside, but: $landed"; failed=1; }

# Files
refuses 'src/BUILD.bazel is a file for Bazel' 'touch larger/src/BUILD.bazel'
refuses 'specs/deep/BUILD is a file for Bazel' 'mkdir larger/specs/deep; touch larger/specs/deep/BUILD'
refuses 'src/Build.Bazel is a file for Bazel' 'touch larger/src/Build.Bazel'
refuses 'proofs/rules.bzl is a file for Bazel' 'touch larger/proofs/rules.bzl'
refuses 'src/link.rt is a symbolic link' 'ln -s /etc/hostname larger/src/link.rt'
refuses 'src/link.rt is a symbolic link' 'ln -s lib.rt larger/src/link.rt'
refuses 'src/link.rt is missing, or is a symbolic link to nothing' 'ln -s nowhere larger/src/link.rt'
refuses 'src/more is a symbolic link' 'ln -s ../specs larger/src/more'
refuses 'lemmas is a symbolic link' 'ln -s specs larger/lemmas'
refuses 'lemmas is missing, or is a symbolic link to nothing' 'ln -s nowhere larger/lemmas'
refuses 'again is a symbolic link' 'mv larger/again moved; ln -s ../moved larger/again'
refuses 'Rattle.json is a symbolic link' 'mv larger/Rattle.json moved.json; ln -s ../moved.json larger/Rattle.json'
refuses 'has no Rattle.json' 'rm larger/Rattle.json'

# Paths
refuses 'needs a `path` in its package' 'crate path '\''"../src"'\'
refuses 'needs a `path` in its package' 'crate path '\''"/tmp"'\'
refuses 'needs a `path` in its package' 'crate path '\''"again/../again"'\'
refuses 'needs a `path` in its package' 'crate path 1'
refuses 'nowhere is missing' 'crate path '\''"nowhere"'\'
refuses 'which is no folder' 'crate path '\''"src/lib.rt"'\'

# Keys and their values
refuses 'is not valid JSON' 'echo "{" > larger/Rattle.json'
refuses 'unknown key `proved`' 'crate proved false'
refuses 'unknown key `cc_deps`' 'crate cc_deps "[]"'
refuses 'unknown key `rust_deps`' 'crate rust_deps "[]"'
refuses 'unknown key `packages`' 'package packages "{}"'
refuses 'unknown key `requires`' 'crate requires "{}"'
refuses 'unknown key `url`' 'package url '\''"https://example.com/larger.zip"'\'
refuses 'unknown key `sha256`' 'package sha256 '\''"'"$zeros"'"'\'
refuses 'needs `path`' 'crate path'
refuses 'needs `version`' 'package version'
refuses '`threads` of the crate `larger`' 'crate threads '\''"1"'\'
refuses '`threads` of the crate `larger`' 'crate threads 0'
refuses '`threads` of the crate `larger`' 'crate threads 1.5'
refuses '`threads` of the crate `larger`' 'crate threads 9999999999'
refuses '`const_eval` of the crate `larger`' 'crate const_eval 1'
refuses '`axioms` of the crate `larger`' 'crate axioms '\''"Prim.Axiom.lem"'\'
refuses 'text without quotes' 'crate axioms '\''["a\"], proved = False, unproved = [\"b"]'\'
refuses 'text without quotes' 'crate unproved '\''["a\\"]'\'
refuses 'text without quotes' 'crate unproved '\''["a\nb"]'\'
refuses 'text without quotes' 'crate unproved "[1]"'
refuses 'text without quotes' 'crate deps "[[]]"'
refuses 'text without quotes' 'package rattle '\''"a\"b"'\'
refuses '`crates` of' 'package crates "{}"'

# Archives
refuses 'could not be downloaded' 'by_url; program sha256 "\"$zeros\""'
refuses 'could not be downloaded' 'by_url; program url '\''"file:///nowhere/larger.zip"'\'
refuses 'needs a `sha256`, with its `url`' 'by_url; program sha256'
refuses '64 lowercase hex digits' 'by_url; program sha256 "\"$(tr a-f A-F <<< "$sum")\""'
refuses '64 lowercase hex digits' 'by_url; program sha256 "\"${sum:0:63}\""'
refuses '64 lowercase hex digits' 'by_url; program sha256 "\"${sum}0\""'
refuses '64 lowercase hex digits' 'by_url; program sha256 1'
refuses 'has a `path` and a `url`' 'by_url; program path '\''"larger"'\'
refuses 'needs a `path` or a `url`' 'by_url; program url'
refuses 'has a `sha256`, which goes with a `url`' 'program sha256 "\"$zeros\""'
refuses 'has to start with https://' 'by_url; program url '\''"http://example.com/larger.zip"'\'
refuses 'has to start with https://' 'by_url; program url '\''"ftp://example.com/larger.zip"'\'
refuses 'has to start with https://' 'by_url; program url '\''"file:larger.zip"'\'
refuses 'text without quotes' 'by_url; program url 1'
refuses 'has no Rattle.json' 'rm larger/Rattle.json; by_url'
refuses 'asks for larger' 'package name '\''"other"'\''; by_url'
refuses 'was given, but not found' 'pack "$work/other.zip" other-0.1.0; zipped "$work/other.zip"'
refuses 'was given, but not found' 'pack "$work/other.zip" ../larger-0.1.0; zipped "$work/other.zip"'
refuses 'Error extracting' 'echo junk > "$work/junk.zip"; zipped "$work/junk.zip"'
refuses 'Error extracting' 'tar czf "$work/larger.zip" larger; zipped "$work/larger.zip"'
refuses 'a package can have' 'head -c 33554433 /dev/zero > "$work/big.zip"; zipped "$work/big.zip"'
refuses 'src/BUILD.bazel is a file for Bazel' 'touch larger/src/BUILD.bazel; by_url'
refuses 'proofs/rules.bzl is a file for Bazel' 'touch larger/proofs/rules.bzl; by_url'
refuses 'src/Build.Bazel is a file for Bazel' 'touch larger/src/Build.Bazel; by_url'
refuses 'specs/deep/BUILD is a file for Bazel' 'mkdir larger/specs/deep; touch larger/specs/deep/BUILD; by_url'
refuses 'src/BUILD is a file for Bazel' 'by_url larger-0.1.0/src/BUILD=x'
refuses 'src/link.rt is a symbolic link' 'ln -s lib.rt larger/src/link.rt; by_url'
refuses 'src/link.rt is missing, or is a symbolic link to nothing' 'ln -s /etc/hostname larger/src/link.rt; by_url'
refuses 'src/link.rt is missing, or is a symbolic link to nothing' 'by_url larger-0.1.0/src/link.rt-\>/etc/hostname'
refuses 'src/link.rt is missing, or is a symbolic link to nothing' 'by_url larger-0.1.0/src/link.rt-\>nowhere'
refuses 'Zip entries cannot refer to files outside of their directory' 'ln -s ../../../../etc/hostname larger/src/link.rt; by_url'
refuses 'src/more is a symbolic link' 'ln -s ../specs larger/src/more; by_url'
refuses 'lemmas is a symbolic link' 'ln -s specs larger/lemmas; by_url'
refuses 'Rattle.json is a symbolic link' 'mv larger/Rattle.json larger/moved.json; ln -s moved.json larger/Rattle.json; by_url'
refuses 'needs a `path` in its package' 'crate path '\''"../src"'\''; by_url'
refuses 'again is a symbolic link' 'mv larger/again larger/moved; ln -s moved larger/again; by_url'

# Packages that a package, or the program, requires
refuses 'names `smaller`, which is no crate of its package' 'package requires "{}"'
refuses 'which is no crate of its package' 'crate deps '\''["smaller_/x"]'\'
refuses 'has to be an object' 'package requires "[]"'
refuses "a package's name is lowercase" 'package requires '\''{"Smaller": "0.2.0"}'\'
refuses 'a version of three numbers' 'package requires '\''{"smaller": "0.2"}'\'
refuses 'requires its own package' 'package requires '\''{"larger": "0.1.0", "smaller": "0.2.0"}'\'
refuses 'add `other` to `packages`' 'package requires '\''{"smaller": "0.2.0", "other": "1.0.0"}'\'
refuses 'requires smaller 0.2.2, and' 'package requires '\''{"smaller": "0.2.2"}'\'
refuses 'requires smaller 0.1.0, and' 'package requires '\''{"smaller": "0.1.0"}'\'
refuses 'add `smaller` to `packages`' 'set_key Rattle.json packages smaller; sed -i "s/, \"smaller\")/)/" MODULE.bazel'
refuses 'the program requires larger 0.2.0, and' 'set_key Rattle.json "" requires '\''{"larger": "0.2.0"}'\'
refuses 'the program requires other 1.0.0: add' 'set_key Rattle.json "" requires '\''{"other": "1.0.0"}'\'

# Names and versions
refuses 'which is no crate of its package' 'crate deps '\''["@evil//:x"]'\'
refuses 'which is no crate of its package' 'crate test_deps '\''["compiler"]'\'
refuses 'has to be named `larger`' 'package crates '\''{"other": {"path": "."}}'\'
refuses 'has to be named `larger`' 'package crates '\''{"larger2": {"path": "."}}'\'
refuses 'has to be named `larger`' 'package crates '\''{"larger_/../../x": {"path": "."}}'\'
refuses 'before `___`' 'package crates '\''{"larger_http___codec": {"path": "."}}'\'
refuses 'before `___`' 'package crates '\''{"larger___": {"path": "."}}'\'
refuses 'before `___`' 'package crates '\''{"larger____codec": {"path": "."}}'\'
refuses 'before `___`' 'package crates '\''{"larger___a___b": {"path": "."}}'\'
refuses 'before `___`' 'package crates '\''{"larger___a__b": {"path": "."}}'\'
refuses 'before `___`' 'package crates '\''{"larger___a_": {"path": "."}}'\'
# A crate may be named after its package and `___`.
again
package crates '{"larger": {"path": ".", "deps": ["std"]}, "larger___codec": {"path": "again", "deps": ["std", "larger"]}}'
takes '@larger//larger___codec:larger___codec' bazel query @larger//...
# A package whose normalized name contains `___` can still declare its own and qualified crates.
again
rename owner---parser
package name '"owner---parser"'
package crates '{"owner___parser": {"path": ".", "deps": ["std"]}, "owner___parser___codec": {"path": "again", "deps": ["std", "owner___parser"]}}'
takes '@owner---parser//owner___parser:owner___parser' bazel query @owner---parser//...
takes '@owner---parser//owner___parser___codec:owner___parser___codec' bazel query @owner---parser//...
refuses 'before `___`' 'rename owner---parser; package name '\''"owner---parser"'\''; package crates '\''{"owner___other": {"path": "."}}'\'
refuses 'asks for larger' 'package name '\''"other"'\'
refuses 'asks for 0.1.1' 'program version '\''"0.1.1"'\'
refuses 'a version of three numbers' 'program version '\''"0.1"'\'
refuses 'a version of three numbers' 'program version '\''"0.01.0"'\'
refuses 'a version of three numbers' 'program version 1'
refuses 'a name of lowercase letters and digits' 'rename larger_one'
refuses 'a name of lowercase letters and digits' 'rename Larger'
refuses 'a name of lowercase letters and digits' 'rename 2larger'
refuses "has the name of a crate in Rattle's library" 'rename core'
refuses 'so use `crates.from_file` once' 'echo '\''crates.from_file(file = "//:Rattle.json")'\'' >> MODULE.bazel'
refuses 'the module `other` uses cargo rattle' 'mkdir other
  sed "s/^\"\"\".*/module(name = \"other\")/; /^use_repo/d" MODULE.bazel > other/MODULE.bazel
  cp BUILD.bazel Rattle.json other
  printf "bazel_dep(name = \"other\")\nlocal_path_override(module_name = \"other\", path = \"other\")\n" >> MODULE.bazel'

[ "$failed" = 0 ]
echo "cargo rattle takes the package, and refused $refused others."
