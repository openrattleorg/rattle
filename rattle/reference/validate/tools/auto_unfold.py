#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""usage: auto_unfold.py FILE DECL

Helper for writing the `unfolding` line of a proof that the kernel checks by running the grammar: it adds, one by one,
the names that `antt check` says a refusal waits on, until DECL is admitted. It edits FILE (the last `unfolding` line);
the result is read and checked by `antt check`, nothing here is trusted."""
import re, subprocess, sys
path, decl = sys.argv[1:3]
for it in range(400):
    s = open(path, encoding='utf-8').read()
    out = subprocess.run(['/work/antt', 'check', '--allow-holes', path], capture_output=True, text=True).stdout
    if ('in `%s`' % decl) not in out or ('TypeMismatch: in `%s`' % decl) not in out:
        print('DONE after', it); break
    seg = out[out.index('in `%s`' % decl):]
    k = s.rindex('  unfolding ')
    line = re.search(r"write the line `unfolding ([^`]+)`", seg)
    if line:
        end = s.index('\n', k)
        s = s[:k] + '  unfolding ' + line.group(1) + s[end:]
    else:
        w = re.search(r"may wait on `([^`]+)`", seg)
        if not w:
            print('no hint'); print(seg[:600]); break
        n = w.group(1)
        if n in s[k:s.index('\n', k)].split():
            print('already', n); break
        s = s[:k] + '  unfolding ' + n + ' ' + s[k + len('  unfolding '):]
        print('add', n)
    open(path, 'w', encoding='utf-8', newline='').write(s)
