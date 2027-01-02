# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Tests of the build rules: which proofs a build would run, which steps a twin runs, and which twins it refuses. They read the action graph, and build nothing."""

load("@bazel_skylib//lib:unittest.bzl", "analysistest", "asserts")
load("//bazel:proofs.bzl", "ProofInfo")
load("//bazel:rules.bzl", "ProgramInfo")

_GraphInfo = provider(fields = {
    "actions": "A depset of a target's actions, and those of all the targets below it.",
    "own": "A list of the target's own actions.",
})

def _graph_impl(target, ctx):
    below = []
    for name in dir(ctx.rule.attr):
        value = getattr(ctx.rule.attr, name)
        for it in value if type(value) == "list" else [value]:
            if type(it) == "Target" and _GraphInfo in it:
                below.append(it[_GraphInfo].actions)
    return [_GraphInfo(actions = depset(target.actions, transitive = below), own = target.actions)]

_graph = aspect(implementation = _graph_impl, attr_aspects = ["*"])

def _needed_files(target):
    """Every file that Bazel needs to build the target."""
    makers = {file: action for action in target[_GraphInfo].actions.to_list() for file in action.outputs.to_list()}
    validations = getattr(target[OutputGroupInfo], "_validation", depset())
    pending = [target[DefaultInfo].files, target[DefaultInfo].default_runfiles.files, validations]

    needed = set()
    for _ in range(len(makers) + 1):
        found = set(depset(transitive = pending).to_list()) - needed
        needed |= found
        pending = [makers[file].inputs for file in found if file in makers]
    return needed

def _proves_test_impl(ctx):
    needed = _needed_files(ctx.attr.target)
    errors = ["doesn't prove %s" % crate.label for crate in ctx.attr.proves if crate[ProofInfo].theorem not in needed]

    # Every step of proving reads the checked logic.
    if not ctx.attr.proves and ctx.file._logic in needed:
        errors.append("runs a proof")

    script = ctx.actions.declare_file(ctx.label.name + ".sh")
    lines = ['echo "Building %s %s."\n' % (ctx.attr.target.label, error) for error in errors]
    ctx.actions.write(script, "#!/bin/sh\n%sexit %d\n" % ("".join(lines), 1 if errors else 0), is_executable = True)
    return [DefaultInfo(executable = script)]

_proves_test = rule(
    implementation = _proves_test_impl,
    # Bazel doesn't run a tool's validations.
    attrs = {
        "proves": attr.label_list(providers = [ProofInfo], cfg = "exec"),
        "target": attr.label(aspects = [_graph], cfg = "exec"),
        "_logic": attr.label(default = "//bazel:checked_logic", allow_single_file = True, cfg = "exec"),
    },
    test = True,
)

def proves_test(**kwargs):
    """Checks that building `target` proves the crates in `proves`, or with none, that it runs no proof."""
    _proves_test(**dict(kwargs, size = "small"))

def _twin_test_impl(ctx):
    errors, twin, first = [], ctx.attr.twin, ctx.attr.twin_of
    steps = sorted([action.mnemonic for action in twin[_GraphInfo].own if action.mnemonic.startswith("Rattle")])
    if steps != ctx.attr.steps:
        errors.append("runs the steps %s of its own" % steps)
    if ctx.attr.is_proved:
        needed = _needed_files(twin)
        errors += ["doesn't take the %s of %s" % (file.basename, first.label) for file in first[ProgramInfo].proof.theorems.to_list() if file not in needed]

    script = ctx.actions.declare_file(ctx.label.name + ".sh")
    lines = ["echo '%s %s.'\n" % (twin.label, error) for error in errors]
    ctx.actions.write(script, "#!/bin/sh\n%sexit %d\n" % ("".join(lines), 1 if errors else 0), is_executable = True)
    return [DefaultInfo(executable = script)]

_twin_test = rule(
    implementation = _twin_test_impl,
    attrs = {
        "is_proved": attr.bool(),
        "steps": attr.string_list(),
        "twin": attr.label(aspects = [_graph], cfg = "exec"),
        "twin_of": attr.label(providers = [ProgramInfo], cfg = "exec"),
    },
    test = True,
)

def twin_test(**kwargs):
    """Checks that `twin` runs only the compiler's steps in `steps`, and with `is_proved`, that it reads every theorem that `twin_of` does."""
    _twin_test(**dict(kwargs, size = "small"))

def _twin_refused_impl(ctx):
    env = analysistest.begin(ctx)
    asserts.expect_failure(env, ctx.attr.message)
    return analysistest.end(env)

_twin_refused_test = analysistest.make(
    _twin_refused_impl,
    expect_failure = True,
    attrs = {"message": attr.string(mandatory = True)},
)

def twin_refused_test(name, target, message, **kwargs):
    """Checks that `target` fails analysis with a message that contains `message`."""
    _twin_refused_test(name = name, target_under_test = target, message = message, size = "small", **kwargs)
