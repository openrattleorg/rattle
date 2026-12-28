# SPDX-License-Identifier: Apache-2.0
"""Check the four reference runs of a single-declaration AnTT exercise."""

_CASES = {
    "starter": (1, "rejected:user"),
    "draft": (0, "accepted:with-holes"),
    "solution": (0, "accepted"),
    "wrong": (1, "rejected:user"),
}


def _expect(label, obj, **fields):
    if not isinstance(obj, dict) or not obj:
        raise ValueError(f"{label} must be a nonempty object")
    for key, expected in fields.items():
        if key not in obj:
            raise ValueError(f"missing {label}.{key}")
        actual = obj[key]
        # JSON booleans compare equal to 0 and 1 in Python.
        if type(actual) is not type(expected) or actual != expected:
            raise ValueError(f"{label}.{key} expected {expected!r}, got {actual!r}")


def _one(obj, key):
    items = obj.get(key)
    if not isinstance(items, list) or len(items) != 1:
        raise ValueError(f"expected exactly one entry in {key}")
    return items[0]


def check_report(report, status, case) -> None:
    """Raise ValueError if the process or its project report differs from the case."""
    if not isinstance(case, str) or case not in _CASES:
        raise ValueError(f"unknown case {case!r}")
    exit_status, verdict = _CASES[case]
    if type(status) is not int or status != exit_status:
        raise ValueError(f"expected exit {exit_status}, got {status!r}")
    _expect("report", report, exit_status=exit_status, verdict=verdict, caught=[])

    draft = case == "draft"
    solution = case == "solution"
    goals = int(case in ("starter", "draft"))
    refused = int(case in ("starter", "wrong"))
    _expect(
        "sums",
        report.get("sums"),
        libraries=1,
        modules=1,
        libraries_unchecked=0,
        files_that_are_no_modules=0,
        modules_stopped_early=0,
        modules_at_a_limit=0,
        modules_with_errors=refused,
        admitted=int(solution),
        not_admitted=refused,
    )
    library = _one(report, "libraries")
    _expect("library", library, not_checked=None, files_that_are_no_modules=[])
    module = _one(report, "modules")
    _expect(
        "module",
        module,
        verdict=verdict,
        stopped=None,
        elaborated_this_run=True,
        reused_declarations=0,
        kernel_checked=solution,
    )
    _expect("holes", module.get("holes"), declarations=goals, goals=goals)
    _expect(
        "counts",
        module.get("counts"),
        admitted=int(solution),
        admitted_by_signature=int(draft),
        with_holes=goals,
        rejected=int(case == "wrong"),
        undetermined=0,
        axioms=0,
        errors_outside=0,
    )

    if solution:
        _expect(
            "trust", report.get("trust"), clean=True, assumed=[], on_trust_by_module=[]
        )
        # AnTT omits admitted declarations with no notes.
        if module.get("declaration_reports") == []:
            return

    decl = _one(module, "declaration_reports")
    _expect("declaration", decl, assumed=draft, goal_count=goals, obligations=[])
    if goals:
        _expect("declaration", decl, status="has-holes", errors=[])
        _expect("goal", _one(decl, "goals"), name="answer")
    elif solution:
        _expect("declaration", decl, status="admitted", errors=[], goals=[])
    else:
        _expect("declaration", decl, status="rejected", goals=[])
        _expect("error", _one(decl, "errors"), kind="TypeMismatch")
