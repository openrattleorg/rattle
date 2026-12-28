#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Writes the MIR `Function` that `antt print` shows for a compiled function as AnTT source.

usage: kernel_to_antt.py KERNEL_TEXT_FILE NAME OUT.antt

KERNEL_TEXT_FILE holds the line `"Crate-src.NAME" = (rec ...)` as `antt print` writes it for the cached module
`crate-src` of a theorem. The script knows only what a MIR `Function` is made of; any other form stops it. It is not
trusted: `check_loop.sh` prints the result again and compares it with the compiler's line.
"""
import re, sys

def tokens(text):
    for m in re.finditer(r'"[^"]*"|\(|\)|\[[^\]]*\]|[^\s()\[\]"]+', text):
        yield m.group(0)

def parse(ts):
    t = next(ts)
    if t == '(':
        out = []
        while True:
            x = parse(ts)
            if x == ')':
                return out
            out.append(x)
    return t

def is_list_nil(x):
    return isinstance(x, list) and len(x) == 2 and isinstance(x[0], list) and x[0][:1] == ['def'] and x[0][1].endswith('.nil"')

def is_list_cons(x):
    # ((((def "..cons" 0) (data T)) head) tail)
    return (isinstance(x, list) and len(x) == 2 and isinstance(x[0], list) and len(x[0]) == 2
            and isinstance(x[0][0], list) and x[0][0][:1] == ['def'] and x[0][0][1].endswith('.cons"')
            or False)

def cons_parts(x):
    # x = [[[def cons 0] [data T]] head] tail  -> the shape is ((F head) tail) with F = ((def cons 0) (data T))
    return x[0][1], x[1]

def nat(tok):
    hexes = tok.strip('[]').split()
    return str(sum(int(h, 16) << (8 * i) for i, h in enumerate(hexes)))

def ctor(name):
    return 'Mir.' + name.strip('"').split('.')[-1]

def conv(x, top=False):
    if isinstance(x, str):
        return x
    if x[0] == 'rec':
        fields = []
        for f in x[1:]:
            fields.append('%s = %s' % (f[0], conv(f[1])))
        return 'record { ' + '; '.join(fields) + ' }'
    if x[0] == 'con':
        args = [conv(a) for a in x[4:]]
        head = ctor(x[3])
        return head if not args else '(' + head + ' ' + ' '.join(args) + ')'
    if x[0] == 'lit' and x[1] == 'nat':
        return nat(x[2])
    if is_list_nil(x):
        return '[]'
    if (len(x) == 2 and isinstance(x[0], list) and len(x[0]) == 2 and isinstance(x[0][0], list)
            and x[0][0][0] and x[0][0][0][0] == 'def' and '.cons"' in x[0][0][0][1]):
        return '(' + conv(x[0][1]) + ' ∷ ' + conv(x[1]) + ')'
    raise SystemExit('unknown form: %r' % (x,))

def main():
    src, name, out = sys.argv[1:4]
    line = [l for l in open(src, encoding='utf-8') if l.startswith('"') and (' = (rec' in l)][0]
    value = line.split(' = ', 1)[1]
    tree = parse(tokens(value))
    body = conv(tree)
    with open(out, 'w', encoding='utf-8', newline='\n') as f:
        f.write('-- Copyright 2026 Open Rattle contributors\n-- SPDX-License-Identifier: Apache-2.0\n\n')
        f.write('-- Written by tools/kernel_to_antt.py from the compiler\'s own term. `tools/check_loop.sh` compares it again.\n')
        f.write('use RattleLanguage.Syntax as Mir\nfrom std.List use List, [], ◌∷◌\n\n')
        f.write('abbrev pub %s : Mir.Function\n%s = %s\n' % (name, name, body))

main()
