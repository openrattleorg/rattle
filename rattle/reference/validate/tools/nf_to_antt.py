#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""usage: nf_to_antt.py NF_OUTPUT NAME OUT.antt

Writes what `antt nf` printed for `Grammar.file TEXT` as the AnTT definition NAME of the tree. Not trusted: the
check compares the normal form of NAME with the grammar's again."""
import re, sys
nf, name, out = sys.argv[1:4]
text = open(nf, encoding='utf-8').read().strip()
# `some TREE`: the file parsed
assert text.startswith('std.Option.some ') or text.startswith('some ')
tree = text.split(' ', 1)[1]
tree = re.sub(r' ?\{s = [^{}]*\}', '', tree)           # implicit sorts, which the constructor's type gives
tree = tree.replace('Rattle.syntax.specs.Ast.', 'Ast.')
tree = tree.replace('Rattle.syntax.types.', 'Types.')
tree = tree.replace('std.Bool.', 'Bool.').replace('std.Option.', 'Option.').replace('std.List.', '')
with open(out, 'w', encoding='utf-8', newline='\n') as f:
    f.write('-- Copyright 2026 Open Rattle contributors\n-- SPDX-License-Identifier: Apache-2.0\n\n')
    f.write('-- Written by tools/nf_to_antt.py from the normal form of `Grammar.file` on the text of the file.\n')
    f.write('from Rattle.syntax.specs.Ast use Ast, Sort\nuse Rattle.syntax.types as Types\nuse std.Bool as Bool\nuse std.Option as Option\nfrom std.List use [], ◌∷◌\n\n')
    f.write('abbrev pub %s : Ast (Sort.many Sort.item)\n%s = %s\n' % (name, name, tree))
