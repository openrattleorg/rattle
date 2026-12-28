#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Compares two kernel terms as `antt print` writes them for cached modules (.oantt).

usage: compare_terms.py THEIRS_FILE THEIRS_NAME MINE_FILE MINE_NAME

Each file holds `antt print` output; the line `"NAME" = TERM` is read from it. The terms are compared after
two rewrites, and no other: a list is the same list whether the compiler's `RattleGenerated.Terms.cons` or
`std.List`'s `∷` builds it, and the type argument that a list constructor carries is dropped. A literal is
read as a number. Exit status 0 if equal, 1 if not (and the first difference is printed), 2 if no line.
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

def term_of(path, name):
    for line in open(path, encoding='utf-8'):
        if line.startswith('"%s" = ' % name):
            return parse(tokens(line.split(' = ', 1)[1]))
    sys.exit(2)

def lit(tok):
    return int.from_bytes(bytes(int(h, 16) for h in tok.strip('[]').split()), 'little')

def canon(x):
    if isinstance(x, str):
        return x
    if x and x[0] == 'rec':
        return ('rec',) + tuple((f[0], canon(f[1])) for f in x[1:])
    if x and x[0] == 'con':
        # (con "T" . "Ns.ctor" args...) as the tokens split it, or (con "T"."Ns.ctor" args...) when joined
        rest = x[1:]
        if rest[1:2] == ['.']:
            name, args = rest[2], rest[3:]
        else:
            name, args = rest[0], rest[1:]
        short = name.strip('"').split('.')[-1] if '.' in name.strip('"') else name
        if name.strip('"').endswith('.[]'):
            return 'nil'
        if name.strip('"').endswith('.◌∷◌'):
            return ('cons',) + tuple(canon(a) for a in args)
        return ('con', name.strip('"')) + tuple(canon(a) for a in args)
    if x and x[0] == 'lit':
        return ('lit', lit(x[2]))
    if len(x) == 2 and isinstance(x[0], list) and x[0][:1] == ['def'] and x[0][1].endswith('.nil"'):
        return 'nil'
    if (len(x) == 2 and isinstance(x[0], list) and len(x[0]) == 2 and isinstance(x[0][0], list)
            and x[0][0][:1] == ['def'] and x[0][0][1].endswith('.cons"') is False):
        pass
    if (len(x) == 2 and isinstance(x[0], list) and len(x[0]) == 2 and isinstance(x[0][0], list)
            and x[0][0] and x[0][0][0] and x[0][0][0][:1] == ['def'] and x[0][0][0][1].endswith('.cons"')):
        return ('cons', canon(x[0][1]), canon(x[1]))
    return tuple(canon(a) for a in x)

def first_difference(a, b, path='$'):
    if type(a) != type(b) or (not isinstance(a, tuple) and a != b):
        return '%s: %r vs %r' % (path, a, b)
    if isinstance(a, tuple):
        if len(a) != len(b):
            return '%s: lengths %d vs %d' % (path, len(a), len(b))
        for i, (p, q) in enumerate(zip(a, b)):
            d = first_difference(p, q, '%s/%d' % (path, i))
            if d:
                return d
    return None

theirs = canon(term_of(sys.argv[1], sys.argv[2]))
mine = canon(term_of(sys.argv[3], sys.argv[4]))
d = first_difference(theirs, mine)
if d:
    print('DIFFERENT', d)
    sys.exit(1)
print('SAME')
