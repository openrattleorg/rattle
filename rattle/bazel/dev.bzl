# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Rechecks one crate as its author edits it: `bazel run //PACKAGE:NAME.dev`.

A build proves a crate afresh after any edit. This keeps antt's cache between runs, so antt skips most of
what hasn't changed. No build reads what it writes, so no verdict rests on that cache.
It is a trial, so it doesn't link the proofs, check the starts of statics or assemble machine code.
Its arguments go to the theorem step, such as `--only PREFIX`.
"""

load(":proofs.bzl", "ProofInfo", "antt_word", "axiom_words", "contracts_below", "crate_name", "crate_words", "limits_for", "logic_for", "read_by_contracts", "selection")

# The state lies beside the script, so `bazel clean` removes it. Only one check may use a cache at a time.
_SCRIPT = """#!/bin/bash
set -eu
state=${{RATTLE_DEV_STATE:-$0.state}}
mkdir -p "$state"
exec 9> "$state/lock"
flock 9

# A step with an axiom refuses its own file of a module that the logic has now.
cmp -s {hashes} "$state/logic" || {{ rm -rf "$state/theorem.cache"; cat {hashes} > "$state/logic"; }}

./{rattle} theorem --threads "$(nproc)" "$@" --untracked --output "$state/theorem" {common} {specs} {proofs} {root}

# A trial writes nothing, unless it ends before it begins.
[ ! -e "$state/theorem" ] || exec echo "{name} has no tests to prove."
echo "{name} passes its trial${{1:+, given $*}}. Only a build checks the rest, and gives a verdict."
"""

def _quoted(words):
    return " ".join(["'%s'" % word.replace("'", "'\\''") for word in words])

def _each(option, files):
    return [word for file in files for word in [option, file.short_path]]

def _antt_files(ctx, option, folder, files):
    pairs = [antt_word(ctx, folder, file, file.short_path) for file in files]
    return _quoted([word for pair in pairs for word in [option, pair]])

def dev_script(ctx, interfaces, codegen_interfaces):
    """Returns the DefaultInfo of a script that checks the crate's contracts and its theorem, in one step."""
    contracts = contracts_below(ctx)
    records = depset(transitive = [dep[ProofInfo].all_records for dep in ctx.attr.deps]).to_list()
    logic = logic_for(ctx, "theorem")

    common = ["--trial"] + crate_words(ctx) + limits_for(ctx, "theorem") + axiom_words(ctx)
    common += _each("--logic-hashes", [logic.hashes]) + _each("--checked-logic", [logic.checked])
    for name, root in logic.roots.items():
        common += ["--logic", "%s=%s" % (name, root.short_path.rpartition("/")[0])]
    common += _each("--interface", interfaces) + _each("--codegen-interface", codegen_interfaces)
    common += _each("--contracts", contracts.keys()) + _each("--records", records)

    script = ctx.actions.declare_file(ctx.label.name)
    text = _SCRIPT.format(
        common = _quoted(common),
        hashes = _quoted([logic.hashes.short_path]),
        name = crate_name(ctx),
        proofs = _quoted(selection(ctx)) + " " + _antt_files(ctx, "--antt", "proofs", ctx.files.proofs),
        rattle = ctx.executable._rattle.short_path,
        root = _quoted([ctx.file.root.short_path]),
        specs = _antt_files(ctx, "--spec", "specs", read_by_contracts(ctx)),
    )
    ctx.actions.write(script, text, is_executable = True)

    files = [ctx.executable._rattle, logic.checked, ctx.file.root, logic.hashes]
    files += ctx.files.srcs + ctx.files.specs + ctx.files.proofs
    files += interfaces + codegen_interfaces + contracts.keys() + contracts.values() + records
    return DefaultInfo(executable = script, runfiles = ctx.runfiles(files, transitive_files = logic.sources))
