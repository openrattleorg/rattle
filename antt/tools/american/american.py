#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Keeps the spelling American, in prose, comments, messages, names and file names.

  american.py --check [PATH…]   print each line and file name that is spelled otherwise, and exit 1 if there is one
  american.py --write [PATH…]   rewrite them, and print each file that was renamed as OLD<tab>NEW
  american.py --patch           rewrite a unified diff, from standard input to standard output

With no PATH it reads all of antt but the files in LEFT. It can't tell the verb "analyses" from the noun, so change the verb by hand.
To keep a quotation, an outside name or the verb "forwards", add it to STAYS.
"""

import functools
import os
import re
import sys

ROOT = os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
)
END = "(?![a-z])"
IZE = (
    "amort apolog author axiomat canonical capital categor central character coequal critic defunctional dual emphas equal factor final formal general "
    "global hypothes ideal initial internal item legal linear local material maxim mechan memo memor minim modular monomorph normal optim organ "
    "parallel parameter parametr parenthes penal polar priorit quant random raster real recogn regular relativ sanit serial special stabil standard summar "
    "symmetr synchron synthes token total util vector visual"
).replace(" ", "|")
RULES = [
    (rf"({IZE})is(e|ed|es|ing|ers?|ations?|able|ably|ability){END}", r"\1iz\2"),
    (rf"(anal|paral|catal)ys(e|ed|ing|ers?){END}", r"\1yz\2"),
    (
        rf"(neighb|behavi|col|fav|hon|lab|flav|hum|rum|arm|harb|endeav|rig|vig|sav|vap)our(?=s|ed|ing|er|abl|al|ful|less|hood|ite|y|{END})",
        r"\1or",
    ),
    (
        rf"(lab|lev|canc|mod|trav|fu|funn|tunn|chann|marv|couns)ell(ed|ing|ers?|ous){END}",
        r"\1el\2",
    ),
    (rf"(equ|sign|tri|tot|di|marsh|riv)all(ed|ing|ers?){END}", r"\1al\2"),
    (rf"(cent|fib)r(ed|ing){END}", r"\1er\2"),
    (r"(cent|fib|calib|theat|somb|meag)re", r"\1er"),
    (rf"^(kilo|centi|milli|)(met|lit)re(s?){END}", r"\1\2er\3"),
    (rf"(lic|off|def|pret)ence(?=s|d|less|{END})", r"\1ense"),
    (r"(judg|abridg|acknowledg)ement", r"\1ment"),
    (rf"(program)me(s?){END}|(catalog|analog|dialog)ue(s?){END}", r"\1\2\3\4"),
    (r"^(to|after|back|for|up|down|in|out|on|left|right)wards$", r"\1ward"),
    (rf"^(re|un|)spelt(s?){END}", r"\1spelled\2"),
    ("^miss?pelt$", "misspelled"),
    (rf"^enrol(s|ment|){END}", r"enroll\1"),
    (rf"^storey(s?){END}", lambda m: "stories" if m[1] else "story"),
    (rf"^(un|)(learn|spoil|lean|burn|dream)t{END}", r"\1\2ed"),
    (rf"^fulfil(s|ment|){END}", r"fulfill\1"),
    (rf"^practis(e|ed|es|ing){END}", r"practic\1"),
    (r"focuss(ed|ing)", r"focus\1"),
    ("catalogued", "cataloged"),
    ("artefact", "artifact"),
    ("^grey", "gray"),
    ("^dependant", "dependent"),
    ("sceptic", "skeptic"),
    ("manoeuvre", "maneuver"),
    ("ageing", "aging"),
    ("^mould", "mold"),
    ("^nought", "naught"),
    ("^enquir", "inquir"),
    ("^fulness$", "fullness"),
    ("sizeable", "sizable"),
    ("chequered", "checkered"),
    ("anticlockwise", "counterclockwise"),
    ("^whilst$", "while"),
    ("^amongst$", "among"),
]
# What each rule looks for, wherever it stands: no word without it is turned.
MAY_TURN = re.compile(
    "|".join(british.replace(END, "").strip("^$") for british, _ in RULES)
)
RULES = [(re.compile(british), american) for british, american in RULES]
# What must match something outside: a link, a name of mathlib's or Agda's, a word that a test measures, a quotation.
STAYS = (
    rf"\[\"[^\]\n]*\"\]\((?=https?://)|(?:https?|gs)://[^\s)>\"]+|Nat\.stabilises_of_(?:monotone|antitone)|Finset\.image_iterate_stabilises_\w+|reflection(?:'s)? ['`]?normalise|normalise t >>=|\"Learnt\", 1"
    "|judgemental equality as an equivalence|specialisation by unification|same behaviour can be obtained|for the elaboration judgement"
    "|and asks the same judgements|this generalisation is not always|app::neighbours|filter_upwards|backwards_(?:(?:cons_|concat_)?induction|`)"
    "|agda-stdlib/LICENCE|Towards a practical programming|Dependant(?:-managed| requests)|through Dependant|-failed-judgements|30-levelled-pretypes"
    # `forwards` as a verb
    "|(?:[Ee]vacuat(?:or|ion)|collector|visits or|only|call that) forwards|forwards them"
)
# Files that keep their spelling: others' texts, and this tool.
KEPT = "third_party/|tools/american/"
# (mathlib/ is the Mathlib library, with its authors' names and spelling)
LEFT = re.compile(
    rf"({KEPT}|mathlib/|target/|Cargo\.lock$)|.*(/target/|LICEN[SC]E|COPYING)"
)
# A word. Each part of a name counts alone, and the letter of an escape such as \n isn't part of the next word.
WORD = re.compile(rf"({STAYS}|\\[nt])|[A-Z]?[a-z]+|[A-Z]+(?![a-z])")


@functools.cache
def word(it):
    turned = it.lower()
    for british, american in RULES:
        turned = british.sub(american, turned)
    if turned == it.lower():
        return it
    return (
        turned.upper()
        if it.isupper()
        else turned.capitalize()
        if it[0].isupper()
        else turned
    )


@functools.cache
def may_turn(letters):
    return bool(MAY_TURN.search(letters.lower()))


def turn(text):
    if not any(map(may_turn, set(re.findall("[A-Za-z]+", text)))):
        return text
    return WORD.sub(lambda m: m.group() if m.group(1) else word(m.group()), text)


def files(paths):
    for path in paths:
        if not os.path.exists(path):
            sys.exit(f"{path}: no such file or folder")
        found = [path] if os.path.isfile(path) else []
        for at, folders, fs in os.walk(path):
            folders[:] = [
                f
                for f in folders
                if not LEFT.match(os.path.relpath(os.path.join(at, f), ROOT) + "/")
            ]
            found += [os.path.join(at, f) for f in fs]
        for it in sorted(found):
            if not LEFT.match(os.path.relpath(it, ROOT)) and os.path.isfile(it):
                yield it


def main(how, *paths):
    if how == "--patch":
        for part in re.split(r"(?m)^(?=diff --git )", sys.stdin.read()):
            at = re.match(r"diff --git a/(?:\S*?\bantt/)?(\S+)", part)
            sys.stdout.write(part if at and re.match(KEPT, at[1]) else turn(part))
        return 0
    found = 0
    for path in files(paths or [ROOT]):
        try:
            with open(path, encoding="utf-8", newline="") as f:
                text = f.read()
        except UnicodeDecodeError:
            continue
        name = os.path.relpath(path, ROOT)
        if how == "--check":
            lines = [(0, name)] + list(enumerate(text.split("\n"), 1)) * (
                turn(text) != text
            )
            for n, line in lines:
                for was, now in zip(line.split(), turn(line).split(), strict=False):
                    if was != now:
                        found += 1
                        print(
                            f"{name}:{n}: write {now} for {was}"
                            if n
                            else f"{name}: rename to {now}"
                        )
            continue
        if turn(text) != text:
            with open(path, "w", encoding="utf-8", newline="") as f:
                f.write(turn(text))
        if turn(name) != name:
            if os.path.exists(os.path.join(ROOT, turn(name))):
                sys.exit(f"{name}: {turn(name)} already exists, so it was not renamed")
            os.renames(path, os.path.join(ROOT, turn(name)))
            print(f"{name}\t{turn(name)}")
    if found:
        print(
            "To keep a quotation or an outside name, add it to STAYS in tools/american/american.py."
        )
    return 1 if found else 0


if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in ("--check", "--write", "--patch"):
        sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))
