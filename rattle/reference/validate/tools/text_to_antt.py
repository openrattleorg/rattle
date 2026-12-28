#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""usage: text_to_antt.py FILE.rt NAME OUT.antt

Writes the bytes of FILE.rt as the AnTT definition `NAME : Text` (a list of bytes, which is what the grammar reads)."""
import sys
src, name, out = sys.argv[1:4]
data = open(src, 'rb').read()
assert b'\r' not in data, 'the compiler reads LF files'
with open(out, 'w', encoding='utf-8', newline='\n') as f:
    f.write('-- Copyright 2026 Open Rattle contributors\n-- SPDX-License-Identifier: Apache-2.0\n\n')
    f.write('-- Written by tools/text_to_antt.py from %s.\n' % src)
    f.write('from Rattle.base.specs.Text use Text\nfrom std.List use [], ◌∷◌\n\n')
    f.write('abbrev pub %s : Text\n%s =\n' % (name, name))
    for i in range(0, len(data), 24):
        chunk = ' ∷ '.join(str(b) for b in data[i:i + 24])
        f.write('    %s ∷\n' % chunk)
    f.write('    []\n')
