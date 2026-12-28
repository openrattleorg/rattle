#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Plants bugs in a copy of src/sql.rt, and looks that the proof refuses each: a proof that takes anything says nothing.

stack/controls.py does the same for the tests. This needs Bazel and a compiler in rattle/build/rattle, as the proof does.
It first proves the copy without a bug, so that a refusal has no other cause.

Usage: proof_controls.py [OPTION OF BAZEL...]
"""
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCE = "src/sql.rt"
# What stands in the file once, the bug in its place, and the function whose proof has to fail.
BUGS = [
    ("(None, Some(_)) => false,", "(None, Some(_)) => true,", "is_window"),
    ("name.len() <= 63", "name.len() <= 64", "is_name"),
    ("*b == b'(' && is_size(later)", "*b == b'(' || is_size(later)", "ends_type"),
    ("if has_column(later, cell.column) {", "if has_column(rest, cell.column) {", "are_different"),
    ("are_cells(cells) && are_different(cells) && filter_fits", "are_cells(cells) && filter_fits", "can_ask"),
    ('Places::Colon => out.push_str(":")', 'Places::Colon => out.push_str("$")', "mark"),
    ('Op::Lt => out.push_str(" < ")', 'Op::Lt => out.push_str(" > ")', "comparison"),
    ('out.push_str(" NULLS LAST")', 'out.push_str(" NULLS FIRST")', "direction"),
    ("filter.is_none() && dialect.needs_where", "dialect.needs_where", "where_changed"),
    ("where_filter(dialect, filter, out, values);\n    order_by(dialect, order, out);", "order_by(dialect, order, out);", "select_rows"),
    ("mark(dialect, values.len(), out);", "mark(dialect, 1, out);", "value"),
    ("Type::Int => dialect.int_type,", "Type::Int => dialect.bool_type,", "sql_type"),
    ("if same_type(*ty, T::ty()) { Some(None) } else { None }", "Some(None)", "impl-Field-for-Option-T-read"),
]


def prove(folder, options):
    command = ["bazel", "build", *options, "//:sql"]
    done = subprocess.run(command, cwd=folder, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return done.returncode, done.stdout


def main(options):
    text = (HERE / SOURCE).read_text()
    # Beside orm, since MODULE.bazel finds rattle/ from there.
    folder = Path(tempfile.mkdtemp(prefix=".orm-proof-", dir=HERE.parent))
    missed = 0
    try:
        shutil.copytree(HERE, folder, dirs_exist_ok=True, ignore=shutil.ignore_patterns("bazel-*"))
        status, output = prove(folder, options)
        if status:
            print(output)
            sys.exit("the proof fails without any bug, so nothing can be said of the bugs")
        for right, wrong, function in BUGS:
            if text.count(right) != 1:
                sys.exit(f"{SOURCE} has {text.count(right)} times: {right}")
            (folder / SOURCE).write_text(text.replace(right, wrong))
            status, output = prove(folder, options)
            refused = [name for name in re.findall(r"error: `([\w-]+)` has goals that its tactic doesn't prove", output)]
            if status == 1 and function in refused:
                print(f"ok   {function}: {wrong}")
            else:
                missed += 1
                print(f"FAIL {function}: {wrong}\n     Bazel ended with {status}, and refused {refused or 'nothing'}\n{output[-3000:]}")
    finally:
        subprocess.run(["bazel", "shutdown"], cwd=folder, capture_output=True)
        shutil.rmtree(folder)
    print(f"proof controls: {len(BUGS) - missed} of {len(BUGS)} refused")
    return 1 if missed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
