#!/usr/bin/env python3
"""Negative controls for the CI automation: plant a bug, require its one test to fail.

    python3 -B .github/scripts/ci_controls.py           # run every control
    python3 -B .github/scripts/ci_controls.py --list    # name them
    python3 -B .github/scripts/ci_controls.py MODULE... # only those of these test modules
    python3 -B .github/scripts/ci_controls.py none      # none: the change touches nothing that a control reads
    python3 -B .github/scripts/ci_controls.py --stack   # plant nothing: does the list of stack/controls.py fit stack/?

Which modules a change can turn is said by repo_tests.py (scope): a control runs
in a copy that holds .github/ and the few other files of WORLD, so only a
change to one of those that its module reads can change what it finds. The
repo checks job runs those, and the whole run of main once a day runs all.

Each control is (file under .github/, exact text, replacement, test module,
the one test that must fail, or a tuple of the tests that must all fail when
one bug breaks a rule several tests guard). The text must occur exactly once, so a control
whose context moved is an error, never a silent pass. The bug is planted in a
copy of .github/ in a temporary folder; the test classes that hold the named
tests run there, and the control is caught only when exactly the named tests
fail in them and nothing errors. A test of another class that the bug breaks too
isn't seen. A row that names a class after the module (MODULE.CLASS, or
MODULE.CLASS.TEST) runs only that. The whole module runs in a copy with no bug first, and has to pass:
one that fails there, since the copy lacks a file it reads, would seem to catch
every bug. A name with "?" in front may fail too: whether it does hangs on which process is faster. Any other result (no failure, another test failing, an import error, a crash)
fails this script. Each bug is a plausible regression, never a raise or a
deleted body.

This is the negative-control harness of the REDTEST-CHECKLIST.yaml check
`ci-queue`; the repo checks job runs it.
"""

import ast
import concurrent.futures
import pathlib
import posixpath
import re
import shutil
import subprocess
import sys
import tempfile

import subjects

ROOT = pathlib.Path(__file__).resolve().parents[2]
AT_ONCE = 4  # each control is one Python process in a folder of its own; a runner has 4 processors

Q = "scripts/ci_queue.py"
G = "scripts/automerge_gate.py"
ANTT = "workflows/antt.yml"
REPO_TESTS = "scripts/repo_tests.py"
CLOSED = "workflows/pr-closed.yml"
CHECK = "../tools/check.py"
SWEEP = "workflows/ci-sweep.yml"
S = "scripts/ci_slots.py"
N = "scripts/nightly.py"

RC = "scripts/rattle_compiler.py"

CHECKER = "../docs/templates/project-yaml/check_project_yaml.py"

CONTROLS = [
    # What a crate keeps beside its code is read by nobody, so its planted bugs are never tried.
    ("../stack/controls.py", "CONTROLS += " "beside_the_crates(STACK)", "CONTROLS += []",
     "test_stack_controls", "test_a_crate_may_keep_its_planted_bugs_beside_its_code"),
    ("../stack/controls.py", "len(row) != 5 or " "row[0] != folder:", "len(row) != 5:",
     "test_stack_controls", "test_a_list_beside_a_crate_holds_rows_of_that_crate_as_plain_text"),
    ("scripts/ci_controls.py", "        rows = rows " "+ [row for row, fit in zip(own, fits) if fit]\n", "",
     "test_ci_controls", "test_the_rows_beside_a_crate_are_held_to_the_same"),
    ("../stack/controls.py", "not all(isinstance(text, str) " "for text in row[:4] + named)", "False",
     "test_stack_controls", "test_a_list_beside_a_crate_holds_rows_of_that_crate_as_plain_text"),
    # A planted bug that only names tests which may pass too is never planted, and the run passes.
    ("scripts/ci_controls.py", "if want and " "want <= fails <= " "want | may and", "if want <= fails <= " "want | may and",
     "test_ci_controls", "test_a_test_that_may_fail_too_catches_nothing_alone_and_no_other_may"),
    ("scripts/ci_controls.py", "want <= fails <= " "want | may and", "want <= fails and",
     "test_ci_controls", "test_a_test_that_may_fail_too_catches_nothing_alone_and_no_other_may"),
    ("scripts/ci_controls.py", "        if all(name.startswith(" '"?") for name in named):', "        if False:",
     "test_ci_controls", "test_a_planted_bug_of_the_stack_names_a_test_that_has_to_fail"),
    # A new row in the list of one crate runs the planted bugs of every crate built on it, or opens browsers.
    ("scripts/stack_scope.py", "            own.add(beside[1])\n", "            changed.add(beside[1])\n",
     "test_stack_scope", "test_a_row_beside_a_crate_runs_that_crate_alone_and_opens_no_browser"),
    ("scripts/stack_scope.py", " and not OWN_LIST.fullmatch(f)]", "]",
     "test_stack_scope", "test_a_row_beside_a_crate_runs_that_crate_alone_and_opens_no_browser"),
    # A planted bug that watched a rule is taken out, and nobody looks.
    (G, "if loses_a_row(f) if OWN_LIST", "if False if OWN_LIST",
     "test_automerge_gate", ("test_a_crates_list_is_compared_by_its_rows", "test_a_crates_list_that_loses_a_planted_bug_is_held")),
    (G, "MemoryError, RecursionError):\n        return True", "MemoryError, RecursionError):\n        return False",
     "test_automerge_gate", "test_a_crates_list_is_compared_by_its_rows"),
    # A planted bug of the stack may name a test that is gone, and an hour later CI says so.
    ("scripts/ci_controls.py", 'if name.split("::")[-1] ' "not in tests[crate]:", "if not tests[crate]:",
     "test_ci_controls", ("test_a_planted_bug_of_the_stack_names_a_test_of_its_crate", "test_the_rows_beside_a_crate_are_held_to_the_same")),
    ("scripts/ci_controls.py", 'elif "tests::" ' "in name:", "elif False:",
     "test_ci_controls", "test_a_planted_bug_of_the_stack_names_a_test_as_its_failure_is_told"),
    ("scripts/ci_controls.py", "        if found != 1:\n" "            slips", "        if found == 0:\n            slips",
     "test_ci_controls", "test_a_planted_bug_of_the_stack_changes_a_text_that_is_there_once"),
    # A pull request's own upload, named like main's, is taken for the compiler.
    (RC, 'and run.get("head_branch") == "main"', 'and run.get("head_branch")',
     "test_rattle_compiler", "test_only_an_artifact_of_a_run_on_main_of_this_repository_counts"),
    (RC, ' and run.get("head_repository_id") == run.get("repository_id")):', "):",
     "test_rattle_compiler", "test_only_an_artifact_of_a_run_on_main_of_this_repository_counts"),
    # Any bytes that came down are run.
    (RC, "if found != sha256:", "if not found:",
     "test_rattle_compiler", "test_other_bytes_than_the_named_ones_are_refused_before_anything_runs"),
    # A machine with no compiler of its own gets another system's.
    (RC, 'if (row["system"], row["machine"]) == (system, machine):', 'if row["system"] == system:',
     "test_rattle_compiler", "test_a_system_with_no_compiler_is_an_error_and_never_another_compiler"),
    # A row that still waits is asked of every merge.
    (RC, ' for row in data.get("targets", []) if row.get("state") == "required"]', ' for row in data.get("targets", [])]',
     "test_rattle_compiler", ("test_the_matrix_is_the_required_rows", "test_one_row_is_always_required")),
    # A required row may ask for a runner that no merge should wait for.
    (RC, 'if row.get("runner") not in data.get("merges_wait_for", []):', 'if not row.get("runner"):',
     "test_rattle_compiler", "test_a_required_row_has_a_compiler_and_a_runner_that_merges_wait_for"),
    # A workflow takes a compiler its own way, and nothing says so.
    (RC, "if path not in listed:", "if not found:",
     "test_rattle_compiler", "test_a_workflow_that_takes_a_compiler_by_itself_is_refused"),
    # A compiler that one build made, with nothing to compare it with, is pinned.
    (RC, '!= ["success"]:', '== ["failure"]:',
     "test_rattle_compiler", "test_a_run_that_did_not_compare_its_two_builds_gives_nothing"),
    # A branch's build of bootstrap.yml gives the compiler that everybody uses.
    (RC, ' or run.get("head_branch") != "main"', "",
     "test_rattle_compiler", "test_only_a_run_on_main_of_the_workflow_that_builds_from_source_counts"),
    # Of two artifacts of one name the first is taken.
    (RC, "if len(found) != 1:", "if not found:",
     "test_rattle_compiler", "test_a_run_that_lacks_a_compiler_moves_nothing"),
    # An older run that ends late moves the pin back.
    (RC, "commit]).returncode != 0:", "commit]).returncode == 2:",
     "test_rattle_compiler", "test_the_pin_never_moves_back"),
    # The tests of the pull request run on main, not on the new pin.
    (RC, 'ask("workflow", "run", "antt.yml", "--ref", BRANCH)', 'ask("workflow", "run", "antt.yml", "--ref", "main")',
     "test_rattle_compiler", "test_a_new_compiler_comes_as_a_pull_request_whose_tests_are_started"),
    # A compiler is offered before its two builds are compared.
    ("workflows/bootstrap.yml", "    needs: [same, programs]", "    needs: second",
     "test_rattle_compiler", "test_bootstrap_offers_what_it_built_on_main_and_compared"),
    # A job before it that is skipped in every build skips the offer too, so no build offers a compiler.
    ("workflows/bootstrap.yml", "!cancelled() && needs.same.result == 'success' && ", "needs.same.result == 'success' && ",
     "test_rattle_compiler", "test_bootstrap_offers_what_it_built_on_main_and_compared"),
    # A compiler whose test programs failed is offered.
    ("workflows/bootstrap.yml", " && needs.programs.result == 'success' && github.ref", " && github.ref",
     "test_rattle_compiler", "test_bootstrap_offers_what_it_built_on_main_and_compared"),
    # After a push to main the new compiler runs none of its test programs.
    ("workflows/bootstrap.yml", " || needs.last.result == 'success')", ")",
     "test_rattle_compiler", "test_the_programs_run_after_every_build_of_the_compiler"),
    # The path of a later step counts for a cache step.
    (RC, "(?:(?! *- ) [^", "(?: [^",
     "test_rattle_compiler", "test_the_path_of_the_next_step_is_not_this_step_s"),
    # The job gets its compiler some other way than the one script.
    (ANTT, 'run: python3 -B .github/scripts/rattle_compiler.py fetch "$RUNNER_TEMP/rattle"\n      # Nothing is proved here.',
     'run: stack/fetch.sh "$RUNNER_TEMP/rattle"\n      # Nothing is proved here.',
     "test_rattle_compiler", "test_the_job_gets_its_compiler_here_and_nowhere_else"),
    # A pull request that moves the pin does not try the new compiler on the stack.
    (ANTT, "|\\.github/rattle-compiler\\.json$|", "|",
     "test_stack_scope", "test_a_stack_change_must_build_and_pass_with_rattle_before_it_merges"),
    # Our own reminder mentions the holder, and GitHub lists that under their name: no claim ever lapses.
    ("scripts/stale_claims.py", 'elif kind in ("referenced", "cross-referenced"):', 'elif kind != "commented":',
     "test_stale_claims", "test_being_mentioned_is_no_sign_of_work"),
    # A claim is taken from somebody whose pull request waits for our review.
    ("scripts/stale_claims.py", '                    return None\n', '                    continue\n',
     "test_stale_claims", "test_an_open_pull_request_keeps_the_claim"),
    # An old claim is released in the same hour as its reminder.
    ("scripts/stale_claims.py", " and now - notice >= NOTICE", "",
     "test_stale_claims", "test_an_old_claim_is_reminded_first_and_has_a_day_to_answer"),
    # The first check that fails ends the run, and nobody hears of the rest.
    ("../stack/test.sh", '  failures+=("$1")\n', "  exit 1\n",
     "test_stack_driver", ("test_a_check_in_python_that_fails_does_not_hide_the_build", "test_a_failure_of_rattle_sh_fails_the_run")),
    # The failures are listed, and the run is green all the same.
    ("../stack/test.sh", "\"${failures[@]}\" >&2\n  exit 1\n", "\"${failures[@]}\" >&2\n",
     "test_stack_driver", ("test_a_check_in_python_that_fails_does_not_hide_the_build", "test_a_failure_of_rattle_sh_fails_the_run")),
    # A test program that was killed looks like one whose bug broke the module. (The text is in two parts,
    # because it stands in this file.)
    ("scripts/ci_controls.py", "out.returncode" " < 0", "out.returncode > 128",
     "test_ci_controls", "test_tests_ended_from_outside_give_no_verdict"),
    # A project that comes less far with the new compiler passes for the same.
    ("scripts/outside_projects.py", 'return "better" if new["passed"] > last["passed"] else "worse"', 'return "better" if new["passed"] > last["passed"] else "same"',
     "test_outside_projects", ("test_worse_holds_the_release", "test_somebody_who_looked_lets_this_compiler_go_on_and_no_other")),
    # A release goes on when no outside project ran at all.
    ("scripts/outside_projects.py", 'ran and not held', 'not held',
     "test_outside_projects", "test_when_nothing_ran_the_release_waits"),
    # A look at one compiler lets every later one pass.
    ("scripts/outside_projects.py", 'for line in data["looked_at"] if line["new"] == new}', 'for line in data["looked_at"]}',
     "test_outside_projects", "test_somebody_who_looked_lets_this_compiler_go_on_and_no_other"),
    # A run that left no compiler, or whose compiler is gone, is picked, and nothing can be fetched from it.
    ("scripts/source_build.py", ' if not it["expired"]}', '}',
     "test_source_build.Held", "test_what_is_gone_or_of_another_commit_is_not_there"),
    ("scripts/outside_projects.py", '"artifact": artifact}\n        return None', '"artifact": artifact}\n        return {"run": run["id"]}',
     "test_outside_projects.TheCompilers", ("test_a_run_that_holds_no_compiler_is_passed_over", "test_a_run_that_is_named_and_holds_no_compiler_is_refused")),
    # A fork's pull request gives the compiler that the outside projects are built with.
    ("scripts/outside_projects.py", '            and run["event"] in ("push", *source_build.STARTS)\n', "",
     "test_outside_projects.TheCompilers", "test_a_pull_request_from_a_branch_called_main_does_not_count"),
    # The compiler has another name in the workflow that keeps it than in the one that fetches it.
    ("workflows/last-compiler.yml", "          name: compiler\n", "          name: last\n",
     "test_source_build.Workflow", "test_the_workflows_keep_each_compiler_under_the_name_that_is_looked_for"),
    # The code of outside projects sees the job's environment.
    ("scripts/outside_projects.py", 'USER, "env", "-i", ', 'USER, "env", ',
     "test_outside_projects", "test_their_code_gets_another_user_and_an_empty_environment"),
    # The code of outside projects runs beside a token that can read the repository's runs.
    ("workflows/outside-projects.yml", "    permissions: {}\n", "    permissions:\n      actions: read\n",
     "test_outside_projects", "test_the_job_that_runs_their_code_has_no_right_and_no_secret"),
    # The question whether a change needs every platform crashes, and the builds are skipped with a green gate.
    ("workflows/platforms.yml", "        shell: bash   # with pipefail, so a crash of the question is red\n", "",
     "test_workflow_steps", "test_an_answer_that_goes_through_a_pipe_fails_with_its_program"),
    # A workflow that was taken from elsewhere runs an action of an account that is not ours.
    ("workflows/slow-kernel.yml", "uses: Swatinem/rust-cache@", "uses: someone/rust-cache@",
     "test_workflow_steps", "test_an_action_of_another_owner_is_not_used"),
    # Of two equal ids in a list the second goes unseen, or only the lists at the top are read.
    ("scripts/root_yaml.py", "            seen.add(one)", "            seen = {one}",
     "test_root_yaml", "test_an_id_used_twice_with_another_between_is_refused"),
    ("scripts/root_yaml.py", 'yield from lists(inner, f"{where}[{name}]")', "pass",
     "test_root_yaml", "test_an_id_used_twice_deep_in_a_document_is_refused"),
    # A field that is there but empty counts as filled in.
    ("scripts/root_yaml.py", 'row.get(f) in (None, "", [])', "f not in row",
     "test_root_yaml", "test_a_row_with_an_empty_field_is_refused"),
    # A new top-level folder goes without an audit lane.
    ("scripts/root_yaml.py", "sorted(folders - paths)", "sorted(folders - paths - folders)",
     "test_root_yaml", "test_a_folder_in_no_lane_is_refused"),
    # The second of two equal keys wins without a word.
    (CHECKER, "        if key in out:\n", "        if key in out and out[key] is None:\n",
     "test_root_yaml", "test_a_key_written_twice_is_refused"),
    # An apostrophe in plain text opens a quote and swallows the comment, or the lines after it.
    (CHECKER, 'if text[i] in "\\"\'" and (not before or (flow and before in "[{,:")):', 'if text[i] in "\\"\'":',
     "test_root_yaml", "test_an_apostrophe_in_plain_text_opens_no_quote"),
    # The second of two equal keys between braces wins without a word.
    (CHECKER, "            if name in out:\n", "            if name in out and out[name] is None:\n",
     "test_root_yaml", "test_a_key_written_twice_between_braces_is_refused"),
    # Block text at the start of a list row swallows the keys after it, and an id used twice with them.
    (CHECKER, "> indent + owner)", "> indent)",
     "test_root_yaml", "test_block_text_in_a_list_row_ends_at_the_next_key"),
    # A list that never closes counts as a filled-in field.
    (CHECKER, 'if text[0] in "[{" and not _is_closed(text):', 'if text[0] in "[{" and not _is_closed(text) and text[-1] in "]}":',
     "test_root_yaml", "test_brackets_that_do_not_match_are_refused"),
    # A changed row counts as an added one, so a landing keeps the old and the new text of it.
    ("scripts/keep_both.py", "if sides[BASE] is None or sides[BASE]:", "if sides[BASE] is None:",
     "test_keep_both", ("test_an_edit_of_the_same_row_is_left_as_a_conflict", "test_one_edit_among_additions_leaves_all_of_it",
                        "test_a_merge_with_a_changed_row_stays_stopped")),
    # A row that a stacked branch and main both bring stays twice.
    ("scripts/keep_both.py", "[line for line in theirs if line not in ours]", "[line for line in theirs]",
     "test_keep_both", "test_a_row_both_sides_added_stays_once"),
    # A build script's dependency is built into the program too.
    ("scripts/unsafe_owners.py", '= ("dependencies", "build-dependencies", "build_dependencies")', '= ("dependencies",)',
     "test_unsafe_owners", "test_a_build_scripts_dependency_counts"),
    # Only what a package names itself is looked at, so unsafe code two steps beneath the kernel goes unseen.
    ("scripts/unsafe_owners.py", "program = all_used(top, used)", "program = {top, *used[top]}",
     "test_unsafe_owners", "test_a_dependency_of_a_dependency_counts"),
    # A dependency that leads to no package of the tree is passed over, so nobody hears that it went unread.
    ("scripts/unsafe_owners.py", "                    lost.append(name)\n            elif", "                    pass\n            elif",
     "test_unsafe_owners", "test_what_cannot_be_followed_fails"),
    # A control whose bug fills the memory took the CI machine with it, and its log (HTTP/3, 23 Dec 2026).
    ("../stack/controls.py", "int(rss) * 1024 for", "int(rss) for",
     "test_stack_controls", ("test_a_program_that_fills_the_memory_is_stopped", "test_programs_that_fill_the_memory_together_are_stopped")),
    # A bug that no test sees passes.
    ("../stack/controls.py", 'return "undetected: every test passed" if built', "return None if built",
     "test_stack_controls", "test_a_bug_that_no_test_notices_is_not_caught"),
    # A test that never ended counts as one that saw the bug, and one that fills the memory runs on unseen (#2062).
    ("../stack/controls.py", " - HOW_A_TEST_FAILS:", " and False:",
     "test_stack_controls", ("test_a_test_that_came_to_no_verdict_catches_no_bug", "test_whatever_else_rattle_sh_says_catches_nothing")),
    # The stack is built with --panic unwind. A step that is not told so, or a panic that unwinds and is read as another end.
    ("../stack/rattle.sh", 'every_step=(--library-crates "$libraries" --panic unwind)', 'every_step=(--library-crates "$libraries")',
     "test_stack_programs", "test_a_program_is_built_on_the_named_crates_and_what_they_use"),
    # Without it the tests over crypto take three times as long, and the parts of the planted bugs run out of time.
    ("../stack/rattle.sh", "level=(-O3)", "level=()",
     "test_stack_programs", "test_a_program_is_built_on_the_named_crates_and_what_they_use"),
    ("../stack/rattle.sh", "    101 | 132) reason=panicked ;;", "    132) reason=panicked ;;",
     "test_stack_controls", ("test_a_test_that_came_to_no_verdict_catches_no_bug",
                             "test_a_test_that_should_panic_may_unwind_or_end_the_program")),
    ("../stack/rattle.sh", "timeout --foreground ", "timeout ",
     "test_stack_controls", "test_a_test_runs_in_the_process_group_of_its_run"),
    # The tests of a crate wait for each other, or a planted bug builds what nothing reads: 24 minutes for a part (#2062).
    ("../stack/rattle.sh", '"$(jobs -rp | wc -l)" -ge "$tests_limit"', '"$(jobs -rp | wc -l)" -ge 1',
     "test_stack_controls", "test_the_tests_of_a_crate_run_side_by_side_and_are_told_in_order"),
    ("../stack/rattle.sh", "only_tests=$STACK_DIRTY; fi", "only_tests=; fi",
     "test_stack_controls", "test_the_one_crate_that_changed_is_built_once_with_its_tests_and_without_its_program"),
    ("../stack/rattle.sh", "RANDOM % 12000", "RANDOM % 20000",
     "test_stack_controls", "test_notes_listens_below_the_ports_that_the_kernel_gives_out"),
    ("scripts/test_stack_controls.py", "missing.append(f", "missing.count(f",
     "test_stack_controls", "test_every_module_that_is_named_has_its_file"),
    ("../stack/controls.py", "    return package if there else None", "    return package",
     "test_stack_controls", "test_a_package_that_is_not_there_is_an_error"),
    (ANTT, "          STACK_RATTLE: ${{ runner.temp }}/rattle/package\n        run: |\n          # shellcheck disable=SC2086 # CRATES is split into words on purpose\n          python3 -B stack/controls.py",
     "        run: |\n          # shellcheck disable=SC2086 # CRATES is split into words on purpose\n          python3 -B stack/controls.py",
     "test_stack_controls", "test_every_part_of_ci_has_the_compiler_and_names_it"),
    ("../stack/controls.py", "            end_group(process.pid)\n", "            os.kill(process.pid, signal.SIGKILL)\n",
     "test_stack_controls", ("test_a_program_that_takes_too_long_is_stopped_with_what_it_started",
                             "test_a_program_that_the_first_end_missed_is_ended_too",
                             "test_a_signal_right_after_a_program_has_started_ends_it_too",
                             "test_a_stop_ends_the_wait_for_a_program_that_it_missed",
                             "?test_a_run_that_is_told_to_stop_ends_its_test_programs_and_leaves_no_folder",
                             "?test_a_run_that_is_told_to_stop_ends_the_build_of_the_clean_code")),
    ("../stack/controls.py", "results_of([pool.submit(build_clean, work, clean, package)])", "[build_clean(work, clean, package)]",
     "test_stack_controls", ("test_a_signal_that_another_thread_gets_ends_the_run_too",
                             "test_a_signal_right_after_a_program_has_started_ends_it_too")),
    ("../stack/controls.py", "    end_when_told()\n", "",
     "test_stack_controls", ("test_a_run_that_is_told_to_stop_ends_its_test_programs_and_leaves_no_folder",
                             "test_a_run_that_is_told_to_stop_ends_the_build_of_the_clean_code",
                             "test_a_signal_that_another_thread_gets_ends_the_run_too",
                             "test_a_signal_right_after_a_program_has_started_ends_it_too")),
    ("../stack/controls.py", "    for group in list(GROUPS):\n        end_group(group)\n",
     "    for group in list(GROUPS):\n        end_group(group)\n    raise SystemExit(128 + number)\n",
     "test_stack_controls", "test_a_signal_only_notes_that_the_run_has_to_stop"),
    ("../stack/controls.py", "        while process.returncode is None:", "        if process.returncode is None:",
     "test_stack_controls", "test_a_program_that_the_first_end_missed_is_ended_too"),
    ("../stack/controls.py", "            if STOPPED:\n                raise Stopped() from None\n", "",
     "test_stack_controls", "test_a_stop_ends_the_wait_for_a_program_that_it_missed"),
    ("../stack/controls.py", "concurrent.futures.wait([job], timeout=0.5)", "concurrent.futures.wait([job])",
     "test_stack_controls", "test_a_signal_that_another_thread_gets_ends_the_run_too"),
    # A planted bug that is built with Rattle rebuilt every library of the stack (7 seconds of each control, 24 Dec 2026).
    # test.sh and rattle.sh make one choice of what to build (stack/reach.sh), so a test of each watches it.
    ("CODEOWNERS", "/stack/test.sh                 @noler-projects @openrattleorg/core-maintainers\n", "",
     "test_trusted_base", "test_what_decides_which_tests_of_the_stack_run_is_trusted"),
    ("CODEOWNERS", "/stack/reach.sh                @noler-projects @openrattleorg/core-maintainers\n", "",
     "test_trusted_base", "test_what_decides_which_tests_of_the_stack_run_is_trusted"),
    ("../stack/reach.sh", 'if [ -z "${STACK_REUSE:-}" ] || [ "$folder" = "${STACK_DIRTY:-}" ]; then', "if true; then",
     "test_stack_controls", ("test_only_the_changed_crate_and_what_the_named_crate_uses_of_it_are_rebuilt",
                             "test_the_links_to_a_clean_build_hold_when_its_path_is_not_absolute",
                             "test_a_library_that_the_clean_build_could_not_build_is_as_it_was_there",
                             "test_a_folder_that_holds_no_clean_build_is_an_error",
                             "test_a_named_crate_that_the_change_cannot_reach_is_an_error_not_a_pass",
                             "test_a_reuse_without_a_changed_folder_is_an_error_for_the_named_crate",
                             "test_a_second_change_in_the_same_folder_leaves_the_clean_build_as_it_was")),
    ("../stack/reach.sh", 'if [[ $rebuilt == *" $dep "* ]]; then', "if false; then",
     "test_stack_controls", ("test_only_the_changed_crate_and_what_the_named_crate_uses_of_it_are_rebuilt",
                             "test_the_links_to_a_clean_build_hold_when_its_path_is_not_absolute",
                             "test_a_library_that_the_clean_build_could_not_build_is_as_it_was_there",
                             "test_a_second_change_in_the_same_folder_leaves_the_clean_build_as_it_was")),
    ("../stack/reach.sh", '  if [[ $want == *" $folder "* ]]; then', "  if false; then",
     "test_stack_controls", ("test_a_named_crate_that_the_change_cannot_reach_is_an_error_not_a_pass",
                             "test_a_reuse_without_a_changed_folder_is_an_error_for_the_named_crate")),
    ("../stack/reach.sh", 'needed+="$name ${deps//,/ } "', 'needed+="$name "',
     "test_stack_controls", ("test_only_the_changed_crate_and_what_the_named_crate_uses_of_it_are_rebuilt",
                             "test_the_links_to_a_clean_build_hold_when_its_path_is_not_absolute",
                             "test_a_library_that_the_clean_build_could_not_build_is_as_it_was_there",
                             "test_a_second_change_in_the_same_folder_leaves_the_clean_build_as_it_was")),
    ("../stack/rattle.sh", '[[ $needed != *" $name "* ]]; then continue; fi', "false; then continue; fi",
     "test_stack_controls", ("test_only_the_changed_crate_and_what_the_named_crate_uses_of_it_are_rebuilt",
                             "test_the_links_to_a_clean_build_hold_when_its_path_is_not_absolute",
                             "test_a_library_that_the_clean_build_could_not_build_is_as_it_was_there",
                             "test_a_second_change_in_the_same_folder_leaves_the_clean_build_as_it_was")),
    ("../stack/rattle.sh", '  rm -f "$out/lib/$name".rt?\n', "",
     "test_stack_controls", "test_a_second_change_in_the_same_folder_leaves_the_clean_build_as_it_was"),
    ("../stack/rattle.sh", 'selected() { [ -z "${STACK_BUILD_ONLY:-}" ] && {', "selected() { true && {",
     "test_stack_controls", "test_a_clean_build_is_what_the_stand_in_compiler_lets_it_be"),
    ("../stack/rattle.sh", 'cp "$reuse/log/$1.lib"* "$out/log/"', 'cp "$reuse/log/$1.lib" "$out/log/"',
     "test_stack_controls", "test_a_library_that_the_clean_build_could_not_build_is_as_it_was_there"),
    ("../stack/rattle.sh", 'if [ -n "${STACK_BUILD_ONLY:-}" ] && [ -n "${STACK_REUSE:-}" ]; then', "if false; then",
     "test_stack_controls", "test_a_clean_build_and_a_build_from_one_are_not_asked_for_at_once"),
    ("../stack/rattle.sh", '! reuse=$(cd "$STACK_REUSE/lib" 2> /dev/null && cd .. && pwd)', '! reuse=$STACK_REUSE',
     "test_stack_controls", "test_the_links_to_a_clean_build_hold_when_its_path_is_not_absolute"),
    # A script of the stack that wants a program of its own asks rattle.sh for it (STACK_PROGRAMS).
    ("../stack/reach.sh", '[[ "$crates${asked_names[*]-} " == *" $name "* ]]; then', "false; then",
     "test_stack_programs", ("test_a_line_that_names_no_program_ends_the_run_before_anything_is_built",
                             "test_a_program_may_have_the_name_of_a_crate_that_the_run_does_not_build")),
    ("../stack/reach.sh", 'if [ -z "${want// /}" ] || [[ $needed == *" $name "* ]]; then\n      crates+', "if true; then\n      crates+",
     "test_stack_programs", "test_a_program_may_have_the_name_of_a_crate_that_the_run_does_not_build"),
    ("../stack/reach.sh", '[[ ! $name =~ ^[A-Za-z_][A-Za-z0-9_]*$ ]] ||', "",
     "test_stack_programs", "test_a_line_that_names_no_program_ends_the_run_before_anything_is_built"),
    ("../stack/reach.sh", 'if [ ! -f "$source" ]; then', "if false; then",
     "test_stack_programs", "test_a_source_that_is_no_file_ends_the_run_before_anything_is_built"),
    ("../stack/rattle.sh", '  if [ -n "${asked_options[i]}" ]; then', "  if false; then",
     "test_stack_programs", "test_options_are_refused_before_anything_is_built"),
    ("../stack/rattle.sh", '    [[ $want == *" $folder "* ]] && direct+=" $name"', '    direct+=" $name"',
     "test_stack_programs", "test_a_program_is_built_on_the_named_crates_and_what_they_use"),
    ("../stack/rattle.sh", '[ "$(cat "$out/log/$name.asked")" = ok ] || problem', "true || problem",
     "test_stack_programs", "test_a_program_that_does_not_build_is_an_error_of_the_run"),
    # A program for a system without a compiler is tried all the same.
    ("../stack/programs.py", "    if system not in SYSTEMS:", "    if False:",
     "test_stack_programs", "test_a_system_that_rattle_does_not_build_for_is_refused_before_anything_runs"),
    # A folder that moved goes unseen in each mount of it.
    ("scripts/rattle_refs.py", "if not WRITTEN.search(path) and not tree.has(path):", "if not WRITTEN.search(path) and not path:",
     "test_rattle_refs", ("test_logic_a_mounted_folder_that_moved", "test_reference_a_mount_of_nothing",
                          "test_x86_model_a_mount_that_antt_does_not_have")),
    # A link counts as its own target, so none is ever broken.
    ("scripts/rattle_refs.py", "if link.startswith(FOLDERS) and not tree.has(link):", "if link.startswith(FOLDERS) and link not in tree.files:",
     "test_rattle_refs", ("test_antt_a_link_to_nothing", "test_bootstrap_a_link_to_nothing")),
    # A label of a package that is gone is passed over like one of Bazel's own.
    ("scripts/rattle_refs.py", "if any(p.fullmatch(name) for p in computed.get(folder, ())):",
     "if any(p.fullmatch(name) for p in computed.get(folder, ())) or folder not in packages:",
     "test_rattle_refs", ("test_compiler_a_label_of_a_package_that_is_gone", "test_examples_a_label_of_nothing",
                          "test_manifests_a_label_in_the_top_build_file")),
    # One computed name excuses every label in its package, including ones it could never make.
    ("scripts/rattle_refs.py", "if any(p.fullmatch(name) for p in computed.get(folder, ())):",
     "if folder in computed:",
     "test_rattle_refs", ("test_a_computed_name_does_not_excuse_an_unrelated_label_in_its_package",
                          "test_a_computed_name_does_not_excuse_a_missing_file_in_its_package",
                          "test_only_the_names_the_computed_expression_can_make_are_skipped",
                          "test_a_derived_target_outside_a_computed_pattern_is_refused")),
    # A derived target of a computed name is refused, though its rule makes it.
    ("scripts/rattle_refs.py",
     "                    and (name[:-len(end)] in names or any(p.fullmatch(name[:-len(end)]) for p in patterns))",
     "                    and name[:-len(end)] in names",
     "test_rattle_refs", ("test_a_derived_target_of_a_computed_name_is_skipped",
                          "test_a_derived_target_outside_a_computed_pattern_is_refused")),
    # Only .rt modules are looked up, so the logic and the lemmas can lose a file.
    ("scripts/rattle_refs.py", 'if end not in (".rt", ".antt") or', 'if end not in (".rt",) or',
     "test_rattle_refs", ("test_compiler_a_lemma_module_in_neither_folder", "test_logic_a_module_whose_file_is_gone")),
    # A listener with a name that is dropped lines later goes unseen, as it did in four tests of stack/.
    ("scripts/free_ports.py", "in sorted(numbers.union(dropped_later(text), pair_dropped(text))):",
     "in sorted(numbers.union(pair_dropped(text))):",
     "test_free_ports", ("test_bind_then_drop_on_later_lines_is_refused", "test_a_block_whose_value_is_the_port_is_refused")),
    # So does one that a helper made, as in two tests of stack/.
    ("scripts/free_ports.py", "dropped_later(text), pair_dropped(text))", "dropped_later(text))",
     "test_free_ports", "test_a_listener_from_a_helper_that_is_dropped_is_refused"),
    # A bound kept in a variable goes unseen.
    ("scripts/flaky_tests.py", "if not elapsed and not re.search(", "if not elapsed or not re.search(",
     "test_flaky_tests", ("test_a_tight_elapsed_bound_is_refused", "test_a_new_file_ends_in_rt_and_is_read_too")),
    # Every function counts as a test, so a helper that several tests call may share its folder.
    ("scripts/flaky_tests.py", 'if line == "#[test]":', 'if line.startswith("#["):',
     "test_flaky_tests", "test_a_helper_with_only_the_process_id_is_refused"),
    # Executables pass up to the huge-file limit, so a 56 MB build output slips in.
    ("scripts/tracked_binaries.py", "if what and size > EXECUTABLE:", "if what and size > LARGEST:",
     "test_tracked_binaries", ("test_a_large_executable_is_refused", "test_a_staged_build_output_fails_and_is_named",
                                "test_one_git_process_reads_every_large_file")),
    # The tracked-binary check leaves the one list of quick checks, so a build output
    # committed with --no-verify lands unnoticed (MISTAKES.yaml build-output-committed).
    ("scripts/tree_checks.py", '    Check("no build output or huge file is tracked", script("tracked_binaries.py")),  # MISTAKES.yaml build-output-committed\n', "",
     "test_tracked_binaries", "test_the_repo_checks_run_it"),
    # ... or leaves the landing, so it reaches main.
    ("../tools/maintainer/land-pr.sh", '"$sb" python3 -B .github/scripts/tree_checks.py --base origin/main --upstream refs/upstream/main\n', "",
     "test_tracked_binaries", "test_the_landing_runs_it_before_the_push"),
    # Only direct dependents count, so a change two crates down skips controls it can break.
    ("scripts/stack_scope.py", "if folder not in reach and deps & reach:", "if folder not in reach and deps & changed:",
     "test_stack_scope", ("test_a_crate_change_reaches_every_crate_built_on_it", "test_parts_follow_the_number_of_controls",
                          "test_a_control_adds_its_crate_and_a_crate_row_adds_its_dependents",
                          "test_a_new_host_image_reaches_what_is_built_on_the_crate",
                          "test_a_browser_test_runs_for_its_crate_and_all_that_it_builds_on",
                          "test_embedded_ptx_reaches_gpu_and_every_crate_built_on_it")),
    # A file outside stack/ that a crate embeds changes, and the crate's tests stay out.
    ("scripts/stack_scope.py", "            changed.add(EXTERNAL_INPUTS[f])\n", "",
     "test_stack_scope", "test_embedded_ptx_reaches_gpu_and_every_crate_built_on_it"),
    # A file that a crate embeds through a link is missing in the table, so a change to it runs no test of the crate.
    ("scripts/stack_scope.py", '"ptx-model/emitted/matmul.ptx": "gpu", ', "",
     "test_stack_scope", "test_the_links_out_of_stack_are_the_external_inputs"),
    # A new control is not seen as a change, so the pull request that brings it never runs it.
    ("scripts/stack_scope.py", "rows_of(old) ^ rows_of(new)}", "rows_of(old) - rows_of(new)}",
     "test_stack_scope", "test_only_the_crates_of_changed_controls_count"),
    # A name that goes from the list of host images is not seen, so no program without its image is tested.
    ("scripts/stack_scope.py", "for name in before ^ after}", "for name in after - before}",
     "test_stack_scope", ("test_only_the_changed_names_of_the_host_images_count", "test_the_real_files_can_be_compared")),
    # A change to rattle.sh beside a new name in the list no longer counts, so a broken runner runs for one crate only.
    ("scripts/stack_scope.py", ' or HOST_IMAGE.sub("HOST_IMAGE", old) != HOST_IMAGE.sub("HOST_IMAGE", new):', ":",
     "test_stack_scope", "test_only_the_changed_names_of_the_host_images_count"),
    # The list may move to another empty line, behind the code that reads it, and no planted fault runs.
    ("scripts/stack_scope.py", 'HOST_IMAGE.sub("HOST_IMAGE", old) != HOST_IMAGE.sub("HOST_IMAGE", new)',
     'HOST_IMAGE.sub("", old) != HOST_IMAGE.sub("", new)',
     "test_stack_scope", "test_only_the_changed_names_of_the_host_images_count"),
    # A name that no crate has is overlooked when both lists have it.
    ("scripts/stack_scope.py", "if before | after <= set(folder_of)", "if before ^ after <= set(folder_of)",
     "test_stack_scope", "test_only_the_changed_names_of_the_host_images_count"),
    # A file moved out of a crate counts only at its new path, so the old crate's controls are skipped.
    (ANTT, 'files=$(git diff --name-only --no-renames "$BASE" "$tree")', 'files=$(git diff --name-only "$BASE" "$tree")',
     "test_ci_queue", "test_a_file_moved_out_of_a_crate_still_counts_there"),
    (ANTT, 'files=$(git diff --name-only --no-renames "$BASE" HEAD)', 'files=$(git diff --name-only "$BASE" HEAD)',
     "test_ci_queue", "test_a_file_moved_out_of_antt_on_main_still_counts_there"),
    # The code that runs the controls no longer counts, so a runner that catches nothing passes unseen.
    ("scripts/stack_scope.py", "if without_controls(old) != without_controls(new):", "if False:",
     "test_stack_scope", "test_a_change_to_the_runner_beside_a_new_control_runs_everything"),
    # Only a test's own crate counts, so a change to the server never opens the page that the server streams.
    ("scripts/stack_scope.py", "if reach is None or uses & reach]", 'if reach is None or name.split("/")[0] in reach]',
     "test_stack_scope", "test_a_browser_test_runs_for_its_crate_and_all_that_it_builds_on"),
    # Every pull request that only adds a control opens browsers.
    ("scripts/stack_scope.py", 'f != "stack/controls.py" and not OWN', "not OWN",
     "test_stack_scope", "test_a_new_control_opens_no_browser"),
    # A test with its own way to find Chrome is never picked, and nothing says so.
    ("scripts/stack_scope.py", '|\\bbrowser\\(\\)", re.M)', '", re.M)',
     "test_stack_scope", ("test_the_browser_tests_are_found_by_what_they_say",
                          "test_no_script_that_speaks_of_chrome_is_overlooked")),
    # A changed runner of the browser tests is not tried out by its own pull request.
    ("scripts/stack_scope.py", ', ".github/scripts/stack_browser.py",', ",",
     "test_stack_scope", "test_shared_files_and_the_runner_run_everything"),
    (ANTT, "stack_(scope|browser)", "stack_(scope)",
     "test_ci_queue", "test_a_pull_request_opens_a_browser_only_for_the_crates_it_reaches"),
    # Every push to main runs every planted bug again: three machine-hours a merge.
    (ANTT, """          printf '%s\\n' "$files" | python3 -B .github/scripts/stack_scope.py --base "$BASE" ${passed:+--passed $passed} >> "$GITHUB_OUTPUT"\n""",
     """          all=; if [ "$EVENT" != pull_request ] && [ "$REF" = main ]; then all=--all; fi\n"""
     """          printf '%s\\n' "$files" | python3 -B .github/scripts/stack_scope.py --base "$BASE" $all >> "$GITHUB_OUTPUT"\n""",
     "test_ci_queue", ("test_a_merge_that_git_does_not_know_proves_nothing", "test_a_push_to_main_runs_only_its_scope",
                       "test_main_plants_no_bug_again_that_a_merged_pull_request_caught",
                       "test_what_changed_beside_the_tested_commit_is_planted_again",
                       "test_what_the_merge_changes_and_the_run_did_not_is_planted")),
    # Main plants again every bug that the merged pull requests' own runs caught.
    (ANTT, 'ci_queue.py passed-merges antt.yml "$BASE") || passed=', 'ci_queue.py passed-merges antt.yml "$BASE" > /dev/null) || passed=',
     "test_ci_queue", ("test_main_plants_no_bug_again_that_a_merged_pull_request_caught",
                       "test_what_changed_beside_the_tested_commit_is_planted_again")),
    # A pull request's run counts for a crate that main has changed since, or that builds on one.
    ("scripts/stack_scope.py", "(set(graph) if ran is None else ran) - differs", "(set(graph) if ran is None else ran)",
     "test_ci_queue", "test_what_changed_beside_the_tested_commit_is_planted_again"),
    # A green run started by hand, on a branch whose workflow says what it likes, counts as the pull request's.
    ("scripts/ci_queue.py", 'for run in runs_of(tested) if run.get("event") == event\n                        and run', 'for run in runs_of(tested) if run',
     "test_ci_queue", "test_only_the_run_that_let_a_merge_in_counts"),
    # The run no longer says which main it was tested on, so everything that landed beside it is planted again.
    (ANTT, "[tested as {1}]", "[{1}]",
     "test_ci_queue", "test_a_pull_request_counts_as_it_was_merged_for_its_test"),
    # The run of a pull request counts for its head where nobody knows what was tested, so what main misses is skipped.
    ("scripts/ci_queue.py", "name and tested_as(name[1], tested)", "(name and tested_as(name[1], tested) or (parents[0], tested))",
     "test_ci_queue", "test_a_pull_request_counts_as_it_was_merged_for_its_test"),
    # The merge of another push of the branch stands in for the one that this run tested.
    ("scripts/ci_queue.py", "if len(parents) != 2 or parents[1] != head:", "if len(parents) != 2:",
     "test_ci_queue", "test_the_tested_merge_counts_only_when_it_is_the_one_that_git_makes"),
    # What the merge changed counts as tested, though the pull request's run started from another main.
    ("scripts/stack_scope.py", "reach(base, tested, graph)", 'reach(f"{base}^1", tested, graph)',
     "test_ci_queue", ("test_main_plants_no_bug_again_that_a_merged_pull_request_caught",
                       "test_what_changed_beside_the_tested_commit_is_planted_again",
                       "test_what_the_merge_changes_and_the_run_did_not_is_planted")),
    # Another compiler, or another program that runs the tests, is believed on the word of the one before.
    ("scripts/stack_scope.py", ".github/rattle-compiler.json\", \".github/scripts/subjects.py\"}", ".github/scripts/subjects.py\"}",
     "test_ci_queue", "test_another_compiler_or_harness_plants_everything_again"),
    ("scripts/stack_scope.py", " or f.startswith(HARNESS)", "",
     "test_ci_queue", "test_another_compiler_or_harness_plants_everything_again"),
    # The tests of a crate are left out on main together with its planted bugs.
    ("scripts/stack_scope.py", "names, _, _ = plan(files, graph, per_crate, everything, shared=shared)",
     "names, _, _ = plan(files, graph, per_crate, everything, shared=shared, done=done)",
     "test_ci_queue", "test_main_plants_no_bug_again_that_a_merged_pull_request_caught"),
    # Four tests side by side fill the machine, each of them within the limit.
    ("../stack/controls.py", "return sum(int(rss) * 1024 for pgid, rss in rows if int(pgid) == group)",
     "return max([int(rss) * 1024 for pgid, rss in rows if int(pgid) == group], default=0)",
     "test_stack_controls", "test_programs_that_fill_the_memory_together_are_stopped"),
    # The second try reads what the first said of a test.
    ("../stack/controls.py", "            shutil.rmtree(out, ignore_errors=True)  # (nothing that the try before said may count)\n", "",
     "test_stack_controls", "test_a_second_try_sees_nothing_of_the_first"),
    # The run of a day is judged by its files like any other, so nothing ever runs every planted bug.
    (ANTT, '          if [ "$WHOLE" = true ]; then everything; fi\n', "",
     "test_ci_queue", ("test_a_run_asked_to_be_whole_runs_everything",
                       "test_main_plants_no_bug_again_that_a_merged_pull_request_caught")),
    # A run that was not asked to be whole is one too: GitHub writes `false` for the input, which is not empty.
    (ANTT, 'if [ "$WHOLE" = true ]; then everything; fi', 'if [ -n "$WHOLE" ]; then everything; fi',
     "test_ci_queue", "test_a_run_asked_to_be_whole_runs_everything"),
    # The timer starts a run of main like any other, and the scope step never hears that it should be whole.
    ("workflows/main-whole.yml", "gh workflow run antt.yml --ref main -f whole=true", "gh workflow run antt.yml --ref main",
     "test_stack_scope", "test_the_timed_run_is_whole"),
    # The upstream sync drops the required landing gate when its tree needs it.
    ("workflows/upstream-sync.yml", "gh workflow run landing.yml --ref upstream-sync", "true",
     "test_upstream_sync", "test_it_dispatches_landing_for_antt_code"),
    # The sync misreads a renamed AnTT source path as the excluded destination.
    ("workflows/upstream-sync.yml", "git diff -z --no-renames --name-only main upstream-sync",
     "git diff --name-only main upstream-sync", "test_upstream_sync", "test_it_dispatches_landing_for_antt_code"),
    (ANTT, "          WHOLE: ${{ inputs.whole }}\n", "",
     "test_stack_scope", "test_the_timed_run_is_whole"),
    # The whole run waits in the group of the runs started by hand, and the next of them takes its place.
    (ANTT, " || inputs.whole && format('{0}-whole', github.ref) || github.ref }}", " || github.ref }}",
     "test_stack_scope", "test_the_timed_run_is_whole"),
    # The step reads an output the job never sets, so it is skipped every time and the job stays green.
    (ANTT, "      stack_browser: ${{ steps.diff.outputs.stack_browser }}\n", "",
     "test_stack_scope", "test_antt_yml_feeds_the_stack_job_from_the_scope"),
    # The first broken browser test hides the ones after it.
    ("scripts/stack_browser.py", "            bad.append(test)", "            return 1",
     "test_stack_browser", "test_a_failed_test_is_red_and_the_ones_after_it_still_run"),
    # A browser test that breaks for any reason counts as one that caught the planted bug.
    ("scripts/stack_browser.py", "    if reason not in said:", "    if not said:",
     "test_stack_browser", "test_a_failure_for_another_reason_does_not_count_as_caught"),
    # A browser test that cannot fail is reported, but the job stays green.
    ("scripts/stack_browser.py", "return 1 if bad else 0", "return 1 if set(bad) & set(tests) else 0",
     "test_stack_browser", ("test_a_test_that_misses_the_planted_bug_is_red", "test_a_failure_for_another_reason_does_not_count_as_caught",
                            "test_a_planted_bug_that_no_longer_fits_is_red")),
    # A step that --before-ci leaves to CI is gone from CI, so nothing runs it (MISTAKES.yaml tests-that-no-job-runs).
    (ANTT, "        run: python3 -B -m unittest discover -s stack/cargo-rattle/tests\n", "        run: 'true'\n",
     "test_check.SameAsCi", ("test_ci_runs_what_check_runs", "test_every_folder_of_python_tests_in_stack_has_a_step")),
    (ANTT, "          python3 -B .github/scripts/stack_browser.py $TESTS\n", "          echo $TESTS\n",
     "test_check.SameAsCi", "test_the_browser_tests_of_ci_run_here"),
    # A failure of a step that is left to CI no longer counts there.
    (ANTT, "        run: python3 -B ../.github/scripts/first_proof.py target/release/antt\n",
     "        run: python3 -B ../.github/scripts/first_proof.py target/release/antt || true\n",
     "test_check.SameAsCi", "test_ci_runs_what_check_runs"),
    # The job that runs them can be red and ci-ok still green.
    (ANTT, "needs: [changes, antt, stack, stack-rattle, repo]", "needs: [changes, antt, stack-rattle, repo]",
     "test_check.SameAsCi", "test_ci_runs_what_check_runs"),
    # The Rust code is scanned each night: without its line, or without the schedule, nothing scans it.
    ("workflows/codeql-rust.yml", "language: [rust]", "language: [python]", "test_workflow_limits", "test_the_repository_follows_the_rule"),
    ("workflows/codeql-rust.yml", "  schedule:\n    - cron: \"23 2 * * *\"\n", "", "test_workflow_limits", "test_the_repository_follows_the_rule"),
    # A change of AnTT's code starts its other platforms, here and after a merge by the bot.
    ("workflows/platforms.yml", "    paths: [\"antt/**\", \"!antt/docs/**\", \"!antt/**/*.md\", \"!antt/*.md\", \".github/workflows/platforms.yml\"]",
     "    paths: [\"antt/docs/**\", \".github/workflows/platforms.yml\"]", "test_automerge_bot.MainGateDispatch", "test_platforms_starts_for_the_files_that_the_bot_starts_it_for"),
    # --before-ci leaves out a step that no job of CI runs.
    (CHECK, 'script("no_secrets.py", base, "HEAD"))', 'script("no_secrets.py", base, "HEAD"), job="repo")',
     "test_check.SameAsCi", "test_ci_runs_what_check_runs"),
    (CHECK, '"--all", "--check"], "antt", cargo)', '"--all", "--check"], "antt", cargo, job="antt")',
     "test_check.SameAsCi", "test_ci_runs_what_check_runs"),
    # --before-ci also skips the merge with main, which CI needs before it can start.
    (CHECK, "if not base or tree.returncode:", "if not base or (tree.returncode and not args.before_ci):",
     "test_check.Report", "test_a_branch_that_conflicts_with_main_gets_no_line"),
    # The line of the lighter run says that the whole check ran.
    (CHECK, "pr_box.receipt(head, args.before_ci, merged)", "pr_box.receipt(head, main=merged)",
     "test_check.Report", "test_before_ci_runs_no_stack_step"),
    # A branch checked merged with main: the line takes over whatever commit it is told,
    # a merge that is not what git makes of the two, or one with a commit that never was main.
    (CHECK, "if len(parents) != 2 or len(others) != 1:", "if len(parents) != 2:",
     "test_check.MergeOf", "test_a_commit_that_is_no_parent_is_refused"),
    (CHECK, "return others[0] if same else None", "return others[0]",
     "test_check.MergeOf", "test_a_merge_that_changes_something_by_itself_is_refused"),
    (CHECK, '"rev-list", "--first-parent", main_ref', '"rev-list", main_ref',
     "test_check.MergeOf", "test_a_merge_with_something_else_than_main_is_refused"),
    # The line names the merge, which exists nowhere but on the runner.
    (CHECK, "(args.merge_of or current)[:12]", 'git("rev-parse", "HEAD").stdout.strip()[:12]',
     "test_check.Report", "test_a_merge_with_main_names_the_branch_and_not_the_merge"),
    # A runner of CI that lacks a tool skips the step and stays green.
    (CHECK, "lacks = equipped and not step.left_out", "lacks = False",
     "test_check.Report", ("test_a_step_that_a_runner_of_ci_could_not_start_fails_there",
                           "test_the_workflow_that_installs_the_tools_says_so")),
    # Every step that lacks its tool counts as left out by choice.
    (CHECK, "left_out=bool(long)", "left_out=True",
     "test_check.Report", "test_only_the_long_tests_are_left_out_by_choice"),
    # A script that names its shell in a less common way is passed over.
    (CHECK, "(?:-S[ \\t]*)?)(bash|sh)", ")(bash|sh)",
     "test_check.ShellSyntax", "test_every_way_to_name_the_shell_counts"),
    (CHECK, "(?:(?:/usr|/usr/local)?/bin/|", "(?:/bin/|",
     "test_check.ShellSyntax", "test_every_way_to_name_the_shell_counts"),
    # The runner that checks a branch gets another actionlint than the repo job, unchecked.
    ("workflows/check-branch.yml", "          SHA256: 8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8\n", "",
     "test_check_branch", "test_the_runner_has_the_tools_that_the_repo_checks_need"),
    # The list in stack/rattle.sh of the tests that no Rattle build has names three, and the sources hide more.
    ("scripts/source_language.py", "for crate in sorted(marked - listed)]", "for crate in ()]",
     "test_source_language.LeftOut", "test_a_crate_with_a_mark_that_the_list_does_not_name_is_refused"),
    ("scripts/source_language.py", "for crate in sorted(listed - marked)]", "for crate in ()]",
     "test_source_language.LeftOut", "test_a_listed_crate_with_no_mark_is_refused"),
    # The tests that no Rattle build has are looked for in .rs files alone: renamed, each counts as one that a planted bug must fail.
    ("../stack/controls.py", '"src", "**", "*.r[st]"', '"src", "**", "*.rs"',
     "test_source_language", "test_controls_py_reads_the_files_of_rattle_as_those_of_rust"),
    # A new program in Python or a shell comes in.
    ("scripts/source_language.py", "elif f.endswith(OTHER) and not kept(f, KEPT):", "elif False:",
     "test_source_language.Ban", ("test_no_new_file_of_another_language_comes_in",
                                  "test_a_file_kept_in_another_language_with_a_reason_comes_in")),
    # A line of KEPT with no reason lets a file in.
    ("scripts/source_language.py", "if why.strip())", ")",
     "test_source_language.Ban", "test_a_file_kept_in_another_language_with_a_reason_comes_in"),
    # With no planted fault left in the table, "0 of 0 caught" is green.
    ("scripts/ci_controls.py", 'subjects.some("ci-controls", "planted faults ' '(rows of CONTROLS)", CONTROLS)', "CONTROLS",
     "test_ci_controls", "test_a_table_with_no_planted_fault_fails"),
    # A check whose subjects were all renamed or moved away judges nothing and prints ok (subjects.py).
    ("scripts/subjects.py", "if len(found) < fewest:", "if False:", "test_subjects.Some",
     ("test_an_empty_list_ends_the_check_with_a_failure", "test_fewer_than_asked_for_fails_too")),
    # The pull request of an upstream merge names the paths that are not trusted, and leaves out those that are.
    ("scripts/trusted_base.py", "            if trusted(p, pats):\n                print(p)", "            if not trusted(p, pats):\n                print(p)",
     "test_trusted_base", "test_the_list_for_an_upstream_merge_names_the_trusted_paths_and_no_other"),
    # The problems of the YAML documents are printed and the check passes all the same.
    ("scripts/root_yaml.py", "    if found:\n        return 1", "    if False:\n        return 1",
     "test_root_yaml.Verdict", "test_a_problem_fails_the_check_and_is_said_as_an_error"),
    # A head that a maintainer read is checked without the base, so nothing of it is compared.
    ("scripts/tree_checks.py", "        if reviewed:\n            cmd +=", "        if not reviewed:\n            cmd +=",
     "test_tree_checks.Merged", "test_a_reviewed_head_is_compared_with_the_base_and_another_runs_only_the_scripts_of_the_base"),
    # The files of a head that was pushed during the read are judged as if the checks had run on them.
    ("scripts/automerge_bot.py", 'if head_sha is not None and git("rev-parse", ref).stdout.strip() != head_sha:', "if False:",
     "test_automerge_bot.HeadAndCaps", "test_files_are_judged_only_at_the_commit_the_checks_ran_on"),
    # A comment of anyone that holds the mark counts as a start of CI.
    ("scripts/automerge_bot.py", 'if (c.get("user") or {}).get("login") == "github-actions[bot]" and CI_MARK in body:', "if CI_MARK in body:",
     "test_automerge_bot.HeadAndCaps", "test_only_the_bots_own_comments_count_as_ci_starts_of_an_author"),
    # One waiting run that GitHub refuses to start ends the step, and with it every merge (#2301).
    ("scripts/automerge_bot.py", "            except subprocess.CalledProcessError as e:\n                reason",
     "            except ZeroDivisionError as e:\n                reason",
     "test_automerge_bot.HeadAndCaps", "test_a_run_that_github_refuses_to_start_holds_up_no_other"),
    # Claims of documentation use up the ten of the other issues.
    ("scripts/claim.py", " and (DOCS in _labels(item)) == docs:", ":",
     "test_claim", "test_documentation_issues_have_a_larger_limit_and_are_counted_apart"),
    # Every claim is read each day, also the ones that somebody wrote on an hour ago.
    ("scripts/stale_claims.py", 'when(issue["updated_at"]) >= NOTICE', 'when(issue["updated_at"]) >= NOTICE * 0',
     "test_stale_claims", "test_only_an_issue_left_alone_is_read"),
    # What others write on an issue holds a quiet claim for ever.
    ("scripts/stale_claims.py", "return now.weekday() == 0 or now", "return now",
     "test_stale_claims", "test_what_others_write_holds_a_quiet_claim_for_a_week_at_most"),
    # The code's limit of claims moves and the documents keep the old one.
    ("scripts/claim.py", "DOCS_LIMIT = 300 ", "DOCS_LIMIT = 30 ",
     "test_claim", "test_the_documents_name_the_limits_that_hold"),
    # /claim releases and /release claims.
    ("scripts/claim.py", '    if first == "/claim":\n        return claim(', '    if first == "/release":\n        return claim(',
     "test_claim.Commands", "test_each_command_does_its_own_work_and_other_text_does_none"),
    # A merge that GitHub tested on a commit that main does not hold counts as a test of main.
    ("scripts/ci_queue.py", 'if subprocess.run(["git", "merge-base", "--is-ancestor", base, "HEAD"], capture_output=True).returncode:', "if False:",
     "test_ci_queue.MergedTree", "test_only_a_base_that_the_checkout_holds_gives_a_tree"),
    # A check started in a folder of the repository reads that folder alone.
    ("scripts/subjects.py", 'return done.stdout.strip()', 'return "."', "test_subjects.Top", "test_a_folder_of_a_repository_gives_its_root"),
    ("scripts/rustc_uses.py", '"-C", subjects.top("rustc_uses"), ', "", "test_rustc_uses", "test_the_whole_commit_is_read_wherever_the_check_is_started"),
    ("scripts/source_language.py", 'return subprocess.run(["git", "-C", subjects.top("source_language"), ', 'return subprocess.run(["git", ',
     "test_source_language.Verdict", "test_the_whole_commit_is_read_wherever_the_check_is_started"),
    # A search of the commit that finds no file at all prints ok; a git that fails is read as no file.
    ("scripts/rustc_uses.py", "[name for name in named if name])", '[name for name in named if name] or [""])',
     "test_rustc_uses", "test_a_search_that_finds_no_file_at_all_has_not_passed"),
    ("scripts/rustc_uses.py", "if done.returncode not in ok:", "if False:", "test_rustc_uses", "test_a_git_that_fails_is_not_read_as_a_commit_without_calls"),
    # The problems are printed and the check passes all the same.
    ("scripts/source_language.py", "    if problems:\n        print(f\"source_language: {len(problems)}", "    if False:\n        print(f\"source_language: {len(problems)}",
     "test_source_language.Verdict", "test_a_tree_with_no_problem_passes_and_one_problem_of_any_part_fails"),
    ("scripts/model_declaration.py", "return 1 if bad else 0", "return 0", "test_model_declaration.Verdict", "test_a_problem_fails_the_check_and_is_said_as_an_error"),
    ("scripts/flaky_tests.py", 'subjects.some(\n        "flaky-tests", "tracked source files of stack/ (.rs or .rt)", subjects.tracked(ROOT, *SOURCES))',
     "subjects.tracked(ROOT, *SOURCES)", "test_subjects.Checks", "test_flaky_tests_with_no_source_file"),
    ("scripts/free_ports.py", 'subjects.some(\n        "free-ports", "tracked source files (.rs anywhere, .rt in stack/)", subjects.tracked(ROOT, *SOURCES))',
     "subjects.tracked(ROOT, *SOURCES)", "test_subjects.Checks", "test_free_ports_with_no_source_file"),
    ("scripts/functionality_checklist.py", '    subjects.some(NAME, "rows", rows)\n', "",
     "test_subjects.Checks", "test_functionality_checklist_with_no_rows"),
    ("scripts/unsafe_owners.py", '    subjects.some("unsafe-owners", "Cargo packages", [r for r in rows if r[1] != "UNREAD"])\n', "",
     "test_subjects.Checks", "test_unsafe_owners_with_no_package"),
    ("scripts/naming.py", '    subjects.some("naming", "names of stack/ folders and rattle/bazel files", names_to_check(files))\n', "",
     "test_subjects.Checks", "test_naming_with_no_name"),
    ("scripts/rattle_refs.py", 'if f.startswith("rattle/") and posixpath.basename(f) == "BUILD.bazel"])', "] or [1])",
     "test_subjects.Checks", "test_rattle_refs_with_no_build_file"),
    ("scripts/md_links.py", 'subjects.some("md-links", "tracked .md files and YAML documents of the root", tracked_markdown())',
     "tracked_markdown()", "test_subjects.Checks", "test_md_links_with_no_document"),
    ("scripts/site_assets.py", 'subjects.some("site-assets", "pages (site/*.html)", sorted(SITE.glob("*.html")))',
     'sorted(SITE.glob("*.html"))', "test_subjects.Checks", "test_site_assets_with_no_page"),
    ("scripts/workflow_limits.py", '    subjects.some("workflow limits", "workflows (.github/workflows/*.yml)", workflows(ROOT))\n', "",
     "test_subjects.Checks", "test_workflow_limits_with_no_workflow"),
    ("scripts/tracked_binaries.py", "subjects.some(\"tracked-binaries\", \"files in git's index\", staged())", "staged()",
     "test_subjects.Checks", "test_tracked_binaries_with_an_empty_index"),
    # All branches checked from main share one run, and each new one cancels the last.
    ("workflows/check-branch.yml", "  group: check-branch-${{ inputs.branch && format('refs/heads/{0}', inputs.branch) || github.ref }}",
     "  group: check-branch-${{ github.ref }}", "test_check_branch", "test_one_checked_branch_does_not_cancel_another"),
    # A branch check runs for hours what the pull request's CI runs too, and is stopped before it ends.
    ("workflows/check-branch.yml", "        default: before-ci", "        default: whole",
     "test_check_branch", "test_a_branch_check_ends_within_its_time_unless_the_whole_is_asked_for"),
    # The run checks whatever the branch's head is by then, under the name of another commit.
    ("workflows/check-branch.yml", 'if [ "$head" != "$COMMIT" ]; then', 'if [ -z "$head" ]; then',
     "test_check_branch.Merge", "test_only_the_named_head_of_a_branch_is_checked"),
    # A run of the quick checks alone counts as the whole check.
    ("scripts/pr_box.py", '(?!{BEFORE_CI[2:]}\\b)[a-z]', '(?!{BEFORE_CI[2:]}\\b)[A-Z]',
     "test_pr_box", "test_a_run_of_only_a_part_does_not_count"),
    # A true line is sent back for an option of another command in the author's own words after it.
    ("scripts/pr_box.py", '(?![^\\n`]*\\s--', '(?![^\\n]*\\s--',
     "test_pr_box", "test_the_author_may_add_what_else_ran"),
    # A cfg(windows) change no longer counts, so a pull request that can break Windows skips the lane.
    ("scripts/platform_lanes.py", "(windows|unix|target_os", "(unix|target_os",
     "test_platform_lanes", "test_a_changed_line_that_names_a_platform_builds"),
    # Pull requests wait for a Mac to test the macOS port.
    ("workflows/macos.yml", "needs.gate.outputs.build == 'true' && (github.event_name == 'schedule' || github.event_name == 'workflow_dispatch')",
     "needs.gate.outputs.build == 'true'", "test_platform_lanes", "test_no_pull_request_and_no_push_asks_for_a_mac"),
    # A rule with no check slips through: only refs that are listed get looked at.
    ("scripts/floor_docs.py", "        for k in sorted(body - set(enforcement)):\n", "        for k in sorted(set()):\n",
     "test_floor_docs", "test_a_rule_with_no_check_is_refused"),
    # A lesson that only our own reader can read passes.
    ("scripts/mistakes.py", "order_problems(text) + yaml_problems(text)", "order_problems(text)",
     "test_mistakes", "test_text_another_yaml_reader_refuses_is_named"),
    # A Rust file in a new folder passes.
    ("scripts/source_language.py", "        if f.endswith(\".rs\") and not f.startswith(RUST_ROOTS):\n",
     "        if f.endswith(\".rs\") and not f:\n",
     "test_source_language", "test_a_rust_file_in_a_new_place_is_refused"),
    # Cargo may build a crate of the stack.
    ("scripts/source_language.py", "name in (\"Cargo.toml\", \"Cargo.lock\", \"build.rs\"):",
     "name in ():",
     "test_source_language", "test_cargo_never_builds_the_stack"),
    # A new Cargo crate passes.
    ("scripts/source_language.py", "elif name == \"Cargo.toml\" and not",
     "elif not name and not",
     "test_source_language", "test_a_new_cargo_crate_is_refused_and_upstreams_are_not"),
    # The proof checker, which is Rust, is refused.
    ("scripts/source_language.py", "CARGO = (\"antt/\", ",
     "CARGO = (",
     "test_source_language", ("test_a_crate_that_rattle_would_never_build_is_refused", "test_a_module_with_two_files_is_refused", "test_a_new_cargo_crate_is_refused_and_upstreams_are_not", "test_a_rust_file_in_a_new_place_is_refused", "test_a_rust_file_that_nothing_builds_is_refused", "test_cargo_never_builds_the_stack", "test_upstreams_rust_and_the_stack_of_today_pass")),
    # A crate that Rattle never builds passes.
    ("scripts/source_language.py", "if rest in ROOTS and crate not in built and crate not in PROVED_ALONE:",
     "if rest in ROOTS and not crate:",
     "test_source_language", ("test_a_crate_that_rattle_would_never_build_is_refused",
                              "test_a_crate_whose_root_is_rattle_has_to_be_built_too")),
    # A Rust file that nothing builds passes.
    ("scripts/source_language.py", "if f.endswith(\".rs\") and name != \"build.rs\" and not rest",
     "if not f and not rest",
     "test_source_language", "test_a_rust_file_that_nothing_builds_is_refused"),
    # The browser examples, which Rattle has no target for, are refused.
    ("scripts/source_language.py", "WAITING = (\"stack/ui-web/examples/\", ",
     "WAITING = (",
     "test_source_language", ("test_a_crate_that_rattle_would_never_build_is_refused", "test_a_module_with_two_files_is_refused", "test_a_new_cargo_crate_is_refused_and_upstreams_are_not", "test_a_rust_file_in_a_new_place_is_refused", "test_a_rust_file_that_nothing_builds_is_refused", "test_cargo_never_builds_the_stack", "test_upstreams_rust_and_the_stack_of_today_pass")),
    # A module with two files passes.
    ("scripts/source_language.py", "if f.endswith(\".rt\") and (f[:-3]",
     "if not f and (f[:-3]",
     "test_source_language", "test_a_module_with_two_files_is_refused"),
    # NAME/mod.rs is not seen as the second file.
    ("scripts/source_language.py", " or f[:-3] + \"/mod.rs\" in have)",
     ")",
     "test_source_language", "test_a_module_with_two_files_is_refused"),
    # One more test may be hidden from Rattle.
    ("scripts/source_language.py", "        if now > was:\n",
     "        if now > was + 1:\n",
     "test_source_language", ("test_a_new_crate_may_not_start_with_a_hidden_test", "test_one_more_test_hidden_from_rattle_is_refused")),
    # The same number of hidden tests is refused.
    ("scripts/source_language.py", "        if now > was:\n",
     "        if now >= was:\n",
     "test_source_language", ("test_a_mark_that_moves_inside_its_crate_is_no_news", "test_one_more_test_hidden_from_rattle_is_refused")),
    # The hidden tests are counted for each file, so moving one is refused.
    ("scripts/source_language.py", "            count[crate_of(path)] = count.get(crate_of(path), 0) + len(HIDES.findall(text))\n",
     "            count[path] = len(HIDES.findall(text))\n",
     "test_source_language", ("test_a_mark_that_moves_inside_its_crate_is_no_news",
                              "test_a_file_of_rattle_is_counted_like_one_of_rust",
                              "test_controls_py_and_this_check_find_the_same_marks",
                              "test_every_spelling_of_the_mark_is_counted", "test_the_marks_are_read_from_a_commit",
                              "test_a_crate_with_a_mark_that_the_list_does_not_name_is_refused",
                              "test_a_listed_crate_with_no_mark_is_refused", "test_the_list_and_the_marks_that_agree_pass")),
    # Only one spelling of the mark is counted.
    ("scripts/source_language.py", "len(HIDES.findall(text))", "text.count(HIDDEN)",
     "test_source_language", ("test_controls_py_and_this_check_find_the_same_marks",
                              "test_every_spelling_of_the_mark_is_counted", "test_the_marks_are_read_from_a_commit")),
    # A mark in a Rattle file is not counted.
    ("scripts/source_language.py", 'if path.endswith((".rs", ".rt")) and crate_of(path)', 'if path.endswith(".rs") and crate_of(path)',
     "test_source_language", ("test_a_file_of_rattle_is_counted_like_one_of_rust", "test_the_marks_are_read_from_a_commit")),
    ("scripts/source_language.py", '"stack/*.rs", "stack/*.rt")', '"stack/*.rs")',
     "test_source_language", "test_the_marks_are_read_from_a_commit"),
    # A proved file may lose its contracts.
    ("scripts/source_language.py", "and f[:-3] + \".rs\" in new:",
     "and f in new:",
     "test_source_language", "test_a_proved_file_renamed_to_rs_is_refused"),
    # The crates are read from all of test.sh.
    ("scripts/source_language.py", "block.group(1), re.M)",
     "test_sh, re.M)",
     "test_source_language", "test_the_crates_are_read_from_test_sh"),
    # A pull request that brings another branch up to date is blamed for what main has.
    ("scripts/source_language.py", "    return said(\"merge-base\", \"HEAD\", main) or \"\"\n", "    return \"\"\n",
     "test_source_language", ("test_what_main_already_has_is_not_new_in_another_branch", "test_what_the_change_itself_adds_is_still_refused",
                              "test_a_change_into_main_gets_no_second_list", "test_what_both_sides_hid_is_added_up")),
    # Main's hidden tests are counted against it.
    ("scripts/source_language.py", "old_hidden.get(crate, 0) + (main_gained or {}).get(crate, 0)", "old_hidden.get(crate, 0)",
     "test_source_language", ("test_tests_hidden_in_main_are_not_counted_against_the_branch", "test_what_both_sides_hid_is_added_up")),
    # Only the larger of the two sides counts.
    ("scripts/source_language.py", "old_hidden.get(crate, 0) + (main_gained or {}).get(crate, 0)", "max(old_hidden.get(crate, 0), (main_gained or {}).get(crate, 0))",
     "test_source_language", ("test_tests_hidden_in_main_are_not_counted_against_the_branch", "test_what_both_sides_hid_is_added_up")),
    # An item that the branch and main both have excuses a second one.
    ("scripts/source_language.py", " - undocumented(path, (parted or {}).get(path, \"\"))", "",
     "test_source_language", "test_a_bare_item_that_both_have_excuses_no_second_one"),
    # One file in the Rust dialect that main has opens the crate for others.
    ("scripts/source_language.py", "had = {folder(f) for f in old_files if f.endswith(\".rs\")} | {folder(f) for f in old_marked}",
     "had = {folder(f) for f in old_files if f.endswith(\".rs\")} | {folder(f) for f in [*old_marked, *main_marked]}",
     "test_source_language", "test_a_file_in_the_dialect_that_main_has_excuses_no_other"),
    # An item that upstream and main both have excuses two.
    ("scripts/source_language.py", "theirs[path] |= undocumented", "theirs[path] += undocumented",
     "test_source_language", "test_an_item_that_upstream_and_main_both_have_excuses_one"),
    # A pull request into main itself is measured with main too.
    ("scripts/source_language.py", " or said(\"merge-base\", \"--is-ancestor\", base, main) is not None:", ":",
     "test_source_language", "test_a_change_into_main_gets_no_second_list"),
    # A new Rust file comes in.
    ("scripts/source_language.py", "    for f in sorted(set(new_files) - known):\n", "    for f in ():\n",
     "test_source_language", ("test_no_new_rust_file_comes_in", "test_a_rust_file_that_moves_is_new",
                              "test_no_new_settings_of_a_rust_tool_come_in", "test_no_new_file_of_another_language_comes_in",
                              "test_a_file_kept_in_another_language_with_a_reason_comes_in")),
    # The weekly merge of upstream is refused for upstream's own files.
    ("scripts/source_language.py", "{*old_files, *upstream, *BEFORE_THE_BAN, ", "{*old_files, *BEFORE_THE_BAN, ",
     "test_source_language", ("test_upstreams_files_and_the_open_pull_requests_of_that_day_come_in",
                              "test_no_new_file_of_another_language_comes_in")),
    # The settings of a Rust tool come in, or its dialect into a crate of plain Rattle.
    ("scripts/source_language.py", "elif f.rsplit(\"/\", 1)[-1] in TOOL_FILES or f.endswith(CARGO_CONFIG):",
     "elif f.rsplit(\"/\", 1)[-1] == \"Cargo.toml\":",
     "test_source_language", "test_no_new_settings_of_a_rust_tool_come_in"),
    ("scripts/source_language.py", "if folder(f) in plain]", "if folder(f) in ()]",
     "test_source_language", ("test_a_crate_of_plain_rattle_stays_plain", "test_a_file_in_the_dialect_that_main_has_excuses_no_other")),
    # A Soundness section that gives no reason passes.
    ("scripts/trusted_base.py", "- NO_REASON else \"\"", "else \"\"",
     "test_trusted_base", "test_a_section_that_gives_no_reason_does_not_count"),
    # A call of rustc or cargo is found, and the check is green all the same.
    ("scripts/rustc_uses.py", "    if wrong:\n", "    if False:\n",
     "test_rustc_uses", "test_one_call_anywhere_fails_and_is_named"),
    # A listed file starts a Rust tool once more, or keeps a place it no longer needs.
    ("scripts/rustc_uses.py", "if len(here) > left:", "if len(here) > left and not left:",
     "test_rustc_uses", "test_a_listed_file_may_have_exactly_its_calls"),
    ("scripts/rustc_uses.py", "elif len(here) < left:", "elif False:",
     "test_rustc_uses", "test_a_listed_file_may_have_exactly_its_calls"),
    # Installing a toolchain is no call.
    ("scripts/rustc_uses.py", "|\" + INSTALLS)", "\")",
     "test_rustc_uses", ("test_a_call_is_found_in_each_kind_of_file", "test_every_rust_tool_is_a_call_and_so_is_installing_one")),
    # The text of a document counts as well as its code blocks.
    ("scripts/rustc_uses.py", "code = not path.endswith(\".md\")", "code = True",
     "test_rustc_uses", ("test_a_document_counts_by_its_code_blocks", "test_what_starts_no_program_is_no_call",
                          "test_a_translation_may_repeat_the_lines_of_its_english_page_and_no_others")),
    # Shipped text that is no longer the proved one passes.
    ("scripts/proved_text.py", '        if a != b and declared(a) != b:\n', "        if False:\n",
     "test_proved_text", ("test_a_changed_line_is_named", "test_a_shipped_file_of_rattle_is_read_too",
                          "test_the_shipped_function_may_be_private_to_its_crate")),
    # A clause or a model, which only a proof reads, counts as shipped text.
    ("scripts/proved_text.py", "(?:requires|ensures|total_if|panics_only_if) ", "(?:requires|ensures) ",
     "test_proved_text", ("test_the_same_text_passes", "test_the_shipped_function_may_be_private_to_its_crate",
                          "test_a_missing_line_fails", "test_a_changed_line_is_named",
                          "test_a_shipped_file_of_rattle_is_read_too")),
    # A line that changes a variable with the name of a clause is passed over like a contract.
    ("scripts/proved_text.py", "(?:\\|[^|]*\\| )?\\{", "",
     "test_proved_text", "test_a_variable_with_the_name_of_a_clause_is_kept"),
    ("scripts/proved_text.py", "elif MODEL.match(text)", "elif False",
     "test_proved_text", ("test_the_same_text_passes", "test_the_shipped_function_may_be_private_to_its_crate",
                          "test_a_brace_in_a_comment_or_a_text_is_no_brace", "test_code_after_a_model_on_its_line_is_kept")),
    # A line inside a text of the program is passed over like a contract.
    ("scripts/proved_text.py", """if '"' in bare(line)""", "if False",
     "test_proved_text", "test_a_text_over_several_lines_is_refused_in_both_files"),
    # A function of one crate only, whose proved text is public, counts as changed.
    ("scripts/proved_text.py", "KEYED.fullmatch(text)", "KEYED.match(text)",
     "test_proved_text", "test_what_follows_an_attribute_on_its_line_is_kept"),
    ("scripts/proved_text.py", "if HINT.fullmatch(text) and depth == deeper == 0 and not rest:", "if False:",
     "test_proved_text", "test_a_hint_on_its_line_goes_and_what_runs_beside_it_stays"),
    ("scripts/proved_text.py", "if HINT.fullmatch(text) and depth == deeper == 0 and not rest:", "if HINT.fullmatch(text):",
     "test_proved_text", "test_a_hint_on_its_line_goes_and_what_runs_beside_it_stays"),
    ("scripts/proved_text.py", r"(?:(?!/\*|\{-).)*", ".*",
     "test_proved_text", "test_a_hint_on_its_line_goes_and_what_runs_beside_it_stays"),
    ("scripts/proved_text.py", "if rest and (", "if False and (",
     "test_proved_text", "test_code_after_a_model_on_its_line_is_kept"),
    ("scripts/proved_text.py", 'code = bare(line)', "code = line",
     "test_proved_text", "test_a_brace_in_a_comment_or_a_text_is_no_brace"),
    ("scripts/proved_text.py", " and out and not out[-1].endswith(NO_SIGNATURE)", "",
     "test_proved_text", "test_a_value_named_like_a_clause_is_kept"),
    # A raw text with a pair of quotation marks on its first line counts as closed there.
    ("scripts/proved_text.py", '\'"\' if found[2] is not None else ""', '""',
     "test_proved_text", "test_a_text_over_several_lines_is_refused_in_both_files"),
    ("scripts/proved_text.py", r"|/\*.*?\*/", "",
     "test_proved_text", ("test_a_text_over_several_lines_is_refused_in_both_files", "test_a_brace_in_a_comment_or_a_text_is_no_brace")),
    ("scripts/proved_text.py", ' and declared(a) != b', "",
     "test_proved_text", "test_the_shipped_function_may_be_private_to_its_crate"),
    # The words of a declaration are passed over in the middle of a line too, such as in a text of the program.
    ("scripts/proved_text.py", "OWN.sub(r\"\\1pub \", line, count=1) if OWN.match(line) else line", 'line.replace("pub(crate) ", "pub ")',
     "test_proved_text", "test_the_shipped_function_may_be_private_to_its_crate"),
    # A method without a body is another text than one whose body is to come.
    ("scripts/proved_text.py", 'if after_clause and text == "};":', "if False:",
     "test_proved_text", "test_a_method_without_a_body_keeps_its_semicolon"),
    # Only the Rust files are read, though new ones are .rt files.
    ("scripts/proved_text.py", "**/*.r[st]", "**/*.rs",
     "test_proved_text", "test_a_shipped_file_of_rattle_is_read_too"),
    (G, 'path.endswith((".rs", ".rt")) and any(UNSAFE', 'path.endswith(".rs") and any(UNSAFE',
     "test_automerge_gate", "test_a_file_of_rattle_is_read_like_one_of_rust"),
    # Browser tests are planned before Rattle builds for the browser.
    ("scripts/stack_scope.py", '    browser = [] if browser_waits(rows) else ', "    browser = ",
     "test_stack_scope", "test_main_prints_the_five_outputs"),
    # The name of a CI job in a script counts as a call.
    ("scripts/rustc_uses.py", r'r")\b(?! \())))")', r'r")\b)))")',
     "test_rustc_uses", "test_what_starts_no_program_is_no_call"),
    # Any folder named antt is exempt.
    ("scripts/rustc_uses.py", "path.startswith(EXEMPT + COMPARES) else kind", "any(e in path for e in EXEMPT) else kind",
     "test_rustc_uses", ("test_antt_is_exempt_and_nothing_else", "test_what_compares_with_rust_is_not_read")),
    # A required document that is missing passes.
    ("scripts/floor_docs.py", "            problems.append(f\"{name}.yaml: missing, and every checkout holds it\")\n",
     "            pass\n",
     "test_floor_docs", "test_a_missing_required_document_is_refused"),
    # Any `document:` line passes, even one naming another document.
    ("scripts/floor_docs.py", 'rf"^document: {re.escape(name)}$"', 'r"^document: "',
     "test_floor_docs", "test_a_required_document_that_names_another_is_refused"),
    # A ref that names a missing file is taken on trust.
    ("scripts/floor_docs.py", "                p = resolve(r, root)\n", "                p = None if r else resolve(r, root)\n",
     "test_floor_docs", "test_a_ref_that_does_not_resolve_is_refused"),
    ("scripts/floor_docs.py", 'for n in sorted(real - listed)]', 'for n in sorted(set())]',
     "test_floor_docs", "test_a_check_script_missing_from_the_list_is_refused"),
    # A new root document nobody lists, and one listed twice, of which a YAML loader keeps the last.
    ("scripts/floor_docs.py", 'for n in sorted(real - set(listed))]', 'for n in sorted(set())]',
     "test_floor_docs", "test_a_root_document_missing_from_the_list_is_refused"),
    ("scripts/floor_docs.py", 'if listed.count(n) > 1', 'if listed.count(n) > 2',
     "test_floor_docs", "test_a_document_listed_twice_or_gone_is_refused"),
    ("scripts/floor_docs.py", "for n in sorted(listed - real)]", "for n in sorted(set())]",
     "test_floor_docs", "test_a_listed_script_that_is_gone_is_refused"),
    # A commit's message may close the issue of an open row.
    ("scripts/plan.py", ' | closes(messages(args.commits) if args.commits else "")', "",
     "test_plan.Plan.test_the_command_reads_the_commits_it_is_given", "test_the_command_reads_the_commits_it_is_given"),
    # A sentence that says "not yet" because of a closed issue is not read.
    ("scripts/plan.py", "& closed) if NOT_YET.search(sentence) else []", "& closed) if False else []",
     "test_plan.Plan.test_a_sentence_that_waits_on_a_closed_issue_is_found", "test_a_sentence_that_waits_on_a_closed_issue_is_found"),
    # Every sentence that names a closed issue is called stale.
    ("scripts/plan.py", "if NOT_YET.search(sentence) else []", "if sentence else []",
     "test_plan.Plan.test_a_sentence_that_only_names_a_closed_issue_is_fine",
     "test_a_sentence_that_only_names_a_closed_issue_is_fine"),
    # A ruling that waits keeps its closed issue.
    ("scripts/plan.py", 'finding.get("status") == "pending-implementation"', 'finding.get("status") == "pending"',
     "test_plan.Plan.test_a_ruling_that_waits_points_at_its_issue",
     "test_a_ruling_that_waits_points_at_its_issue"),
    # The release notes may name a tag that is not there.
    ("scripts/plan.py", "sorted(noted - tags)", "sorted(noted - noted)", "test_plan.Plan.test_the_release_notes_are_the_tags",
     "test_the_release_notes_are_the_tags"),
    # A pointer to a number that is no issue passes.
    ("scripts/plan.py", "elif known is not None and issue not in known", "elif False and issue not in known",
     "test_plan.Plan.test_a_pointer_to_a_number_that_is_no_issue_is_refused",
     "test_a_pointer_to_a_number_that_is_no_issue_is_refused"),
    # A snapshot that lacks the oldest issues calls them missing.
    ("scripts/plan.py", "if len(rows) < ISSUES_READ else None", "if rows else None",
     "test_plan.Plan.test_a_full_snapshot_of_the_issues_proves_no_number_missing",
     "test_a_full_snapshot_of_the_issues_proves_no_number_missing"),
    # A link to another repository's issue counts as ours.
    ("scripts/plan.py", 'OTHER_LINK.sub("", sentence)', "sentence",
     "test_plan.Plan.test_a_sentence_that_only_names_a_closed_issue_is_fine",
     "test_a_sentence_that_only_names_a_closed_issue_is_fine"),
    # A secret given to the whole job is not seen.
    ("scripts/floor_docs.py", "given = env_names(top, 0) | env_names(head, 4)", "given = env_names(top, 0)",
     "test_floor_docs", ("test_a_secret_from_the_env_of_the_job_or_the_workflow_counts",
                         "test_the_nearest_env_decides_and_an_input_of_the_step_is_none")),
    # An input of an action hides a secret of the same name.
    ("scripts/floor_docs.py", 'env_names(step.replace("      - ", "        ", 1), 8)', 'env_names(step.replace("with:", "env:"), 8)',
     "test_floor_docs", "test_the_nearest_env_decides_and_an_input_of_the_step_is_none"),
    # What a maintainer added after the refresh's own paragraph is dropped with it.
    ("scripts/kept_soundness.py", "split(WRITTEN_BY_THE_REFRESH, 1)", "split(WRITTEN_BY_THE_REFRESH, 1)[:1]",
     "test_kept_soundness", "test_a_note_after_the_paragraph_of_the_refresh_is_kept"),
    # A command of several lines is joined to one, which is another command, and is run.
    ("scripts/plan.py", 'command:\\s*[|>]"', 'command:\\s*[>]"',
     "test_plan.Plan.test_a_probe_of_several_lines_is_refused", "test_a_probe_of_several_lines_is_refused"),
    # A refresh drops what a maintainer checked before.
    ("scripts/kept_soundness.py", 'return f"\\n{KEPT}\\n\\n{text}\\n" if text else ""', 'return ""',
     "test_kept_soundness", ("test_what_a_maintainer_wrote_is_kept_apart_from_soundness", "test_a_second_refresh_keeps_both",
                              "test_a_note_after_the_paragraph_of_the_refresh_is_kept")),
    # The job with the token runs the commands of TODO.yaml itself.
    ("workflows/plan-drift.yml", '--check --probed "$PROBED"', '--check --probed "$(python3 -B .github/scripts/plan.py --probes)"',
     "test_plan.Plan.test_a_command_of_the_tree_runs_where_no_token_is", "test_a_command_of_the_tree_runs_where_no_token_is"),
    # The probes did not run, and the day looks clean.
    ("scripts/plan.py", 'return out if words[-1:] == ["ran"] else', "return out if True else",
     "test_plan.Plan.test_the_words_of_the_probes_say_only_which_items_pass",
     "test_the_words_of_the_probes_say_only_which_items_pass"),
    # What a probe started goes on after its time.
    ("scripts/plan.py", "os.killpg(ran.pid, signal.SIGKILL)", "ran.kill()",
     "test_plan.Plan.test_a_probe_that_does_not_end_is_told_and_the_next_one_runs", "test_a_probe_that_does_not_end_is_told_and_the_next_one_runs"),
    # Another ruling's id, or one that is nowhere, counts as the check of a ruling.
    ("scripts/root_yaml.py", 'if re.match("(RT|OPT)-", ref) else', "if False else",
     "test_root_yaml", "test_an_implemented_ruling_names_a_check_that_exists"),
    # A ruling waits with no issue, so nobody hears when the work is done or dropped.
    ("scripts/root_yaml.py", 'not re.fullmatch(r"[1-9]\\d*", str(finding.get("issue")))', "False",
     "test_root_yaml", "test_a_ruling_that_waits_names_its_issue"),
    # An implemented ruling with an empty list of checks passes.
    ("scripts/root_yaml.py", "if isinstance(refs, list) and refs else", "if isinstance(refs, list) else",
     "test_root_yaml", "test_an_implemented_ruling_with_an_empty_list_of_checks_is_refused"),
    # An implemented ruling names a check that does not exist.
    ("scripts/root_yaml.py", "for ref in refs if isinstance(refs, list)", "for ref in refs[:1] if isinstance(refs, list)",
     "test_root_yaml", "test_an_implemented_ruling_names_a_check_that_exists"),
    # A ruling may have any status at all.
    ("scripts/root_yaml.py", "if status not in STATUSES:", "if status is None:",
     "test_root_yaml", "test_a_ruling_with_an_unknown_status_is_refused"),
    # Opinions may stand in any order.
    ("scripts/root_yaml.py", "elif one[:10] < last:", 'elif one[:10] < "":',
     "test_root_yaml", "test_an_opinion_out_of_order_or_without_a_date_is_refused"),
    # A report that was never written may be named.
    ("scripts/root_yaml.py", "sorted(reports - there)", "sorted(reports - reports)",
     "test_root_yaml", "test_a_report_that_is_not_there_is_refused"),
    # A rule may rest on a step that is skipped where its secret is not set.
    ("scripts/floor_docs.py", "if refs and all(needs_a_secret(r, root) for r in refs):", "if not refs:",
     "test_floor_docs",
     ("test_a_rule_held_only_by_a_step_that_needs_a_secret_is_refused",
      "test_a_secret_from_the_env_of_the_job_or_the_workflow_counts",
      "test_the_nearest_env_decides_and_an_input_of_the_step_is_none")),
    # A not-planned cell shows a count, as if the work were coming.
    ("scripts/support_matrix.py", "cells.append([status, note, issue, NOT_PLANNED])", 'cells.append([status, note, issue, "0/0 features"])',
     "test_support_matrix", "test_a_not_planned_cell_says_so_and_counts_nothing"),
    # A README cell shows a row of squares for one status.
    ("scripts/support_matrix.py", 'for w in (icons.get(state, ""), text', 'for w in (icons.get(state, "") * 2, text',
     "test_support_matrix", ("test_a_readme_cell_has_one_coloured_square", "test_each_grid_is_one_table_like_a_spreadsheet",
                             "test_the_page_and_the_readme_get_text_of_the_same_table")),
    # Only the English home page gets the tables, and 98 others stay empty.
    ("scripts/support_matrix.py", "for page in args.page:", "for page in args.page[:1]:",
     "test_support_matrix", "test_each_page_named_gets_both_tables"),
    ("scripts/build_site.sh", '"$out/index.html" $translated', '"$out/index.html"',
     "test_build_site", "test_the_home_page_of_every_language_gets_the_tables"),
    # Our own work is counted as the original Rattle's.
    ("scripts/support_matrix.py", 'r["origin"] == "upstream" for r in done', 'r["origin"] != "" for r in done',
     "test_support_matrix", "test_the_original_rattle_is_counted_by_origin_in_a_table_of_its_own"),
    # A yellow cell says a word again instead of how many checkpoints are done.
    ("scripts/support_matrix.py", 'CARRIED = "2/3 checkpoints"', 'CARRIED = "In dev"',
     "test_support_matrix", "test_the_ui_table_says_where_each_feature_works"),
    # A run whose commit is an open pull request's head is cancelled anyway
    # when that commit also headed a pull request that closed.
    (Q, "            if sha in heads:\n                continue\n",
        "            if sha in heads and sha not in closed:\n                continue\n",
     "test_ci_queue", "test_an_open_pull_requests_head_is_never_cancelled"),
    # A closed pull request's run is cancelled even when it was made after the close.
    (Q, "if sha in closed and made <= closed[sha]:", "if sha in closed:",
     "test_ci_queue", "test_a_run_made_after_the_close_is_not_taken_for_the_closed_one"),
    # A job that finished counts as not started, so a half-done run looks idle.
    (Q, '        if job.get("status") == "completed" and job.get("conclusion") not in ("skipped", "cancelled"):\n            return True\n',
        '',
     "test_ci_queue", "test_queued_does_not_mean_not_started"),
    # The sweep trusts the job read alone and cancels a run of main that is in progress.
    (Q, 'if newest[run.get("workflow_id")] is run or run.get("status") == "in_progress":',
        'if newest[run.get("workflow_id")] is run:',
     "test_ci_queue", "test_a_started_run_on_main_is_never_cancelled"),
    # The merge bot's dispatched run on main is treated as a push.
    (Q, 'return None if event == "workflow_dispatch" else "main"', 'return "main"',
     "test_ci_queue", "test_other_runs_on_main_are_left_alone"),
    # The merge queue: a review of the pull request cancels the queue's own run of its gate.
    ("workflows/trusted-base.yml", "startsWith(github.ref, 'refs/heads/gh-readonly-queue/') && github.ref || ", "",
     "test_merge_queue", "test_each_entry_has_a_group_of_its_own"),
    # The queue merges a head that nobody judged.
    ("workflows/trusted-base.yml", "EVENT=workflow_dispatch; QUEUED=1 ;;\n", "QUEUED=1 ;;\n",
     "test_merge_queue", "test_an_entry_for_an_older_head_is_refused"),
    # A red gate tells the queue that it passed.
    ("workflows/antt.yml", "needs.ci-ok.result == 'success' && 'success' || 'failure'", "'success'",
     "test_merge_queue", "test_a_run_the_bot_started_tells_the_queue_its_verdict"),
    # The queue tests everything for a change of one crate, on machines that all pull requests share.
    ("workflows/antt.yml", "gh-readonly-queue/*) BASE=${REF: -40}; HEAD", "no-such-queue/*) BASE=${REF: -40}; HEAD",
     "test_ci_queue", "test_the_merge_queue_runs_what_its_pull_request_ran"),
    # The runs for a commit the queue dropped go on.
    (Q, 'run.get("head_sha") not in queued:', 'False:',
     "test_ci_queue", "test_a_run_for_a_commit_the_merge_queue_dropped_is_cancelled"),
    # A commit that fails in the queue is queued again on every pass of the bot.
    ("scripts/automerge_bot.py", '    if merge_queue.tried(bodies).get(facts["head_sha"], 0) >= merge_queue.TRIES:\n', "    if False:\n",
     "test_merge_queue", "test_a_commit_that_failed_in_the_queue_is_not_queued_for_ever"),
    # Going back to an older commit gives it new tries: the comment holds only the newest.
    ("scripts/merge_queue.py", "    counts = tried(bodies)\n", "    counts = {s: n for s, n in tried(bodies).items() if s == sha}\n",
     "test_merge_queue", "test_the_tries_of_one_commit_are_counted"),
    # A gate that could not be started is never tried again: the thanks said that nothing is owed.
    ("scripts/automerge_bot.py", "    if owed:\n        dispatch_main_gates(", "    if owed and [thank(i[\"number\"], \"x\", \"x\") for i in owed]:\n        dispatch_main_gates(",
     "test_merge_queue", ("test_the_thanks_wait_until_mains_gates_have_started",
                          "test_what_the_queue_merged_is_thanked_and_starts_mains_gates")),
    # What waits in the queue is not in the day's allowance.
    ("scripts/automerge_bot.py", "    for number in by_bot:\n", "    for number in []:\n",
     "test_merge_queue", ("test_what_waits_in_the_queue_is_in_the_days_allowance",
                          "test_what_merges_while_the_bot_counts_is_in_the_days_allowance")),
    # A hold that a person has just taken off still takes the pull request out of the queue.
    ("scripts/automerge_bot.py", "if not on_hold(gh(", "if False and not on_hold(gh(",
     "test_merge_queue", "test_a_hold_taken_off_since_the_list_was_read_takes_nothing_out"),
    # A hold does not stop what the bot has queued.
    ("scripts/automerge_bot.py", "if not (number in held and acting()):", "if True:",
     "test_merge_queue", ("test_a_hold_takes_what_the_bot_queued_out_again",
                          "test_a_hold_takes_out_what_anyone_queued_as_soon_as_it_is_put_on")),
    # A hold stops only what the bot has queued.
    ("scripts/automerge_bot.py", "if not (number in held and acting()):", "if not (entry[\"by_bot\"] and number in held and acting()):",
     "test_merge_queue", "test_a_hold_takes_out_what_anyone_queued_as_soon_as_it_is_put_on"),
    # A hold put on after the pass of the bot does not stop the merge.
    ("workflows/trusted-base.yml", "if [ -n \"${QUEUED:-}\" ] && jq", "if false && jq",
     "test_merge_queue", "test_a_hold_put_on_in_the_queue_fails_the_required_check"),
    ("workflows/antt.yml", '.name | ascii_downcase != "hold")', '.name | ascii_downcase != "held")',
     "test_merge_queue", "test_a_hold_put_on_while_the_checks_run_fails_the_last_of_them"),
    # The verdict that the queue merges on says nothing of a hold put on since the check.
    ("workflows/antt.yml", '(.name | ascii_downcase) != "hold")', '(.name | ascii_downcase) != "held")',
     "test_merge_queue", "test_a_hold_put_on_after_the_checks_is_in_the_verdict"),
    ("workflows/trusted-base.yml", '(.name | ascii_downcase) != "hold")', '(.name | ascii_downcase) != "held")',
     "test_merge_queue", "test_a_hold_put_on_after_the_checks_is_in_the_verdict"),
    # A gate of main that can't be started keeps those of the queue from starting.
    ("scripts/automerge_bot.py", "    start_queued(entries)\n    # Last", "    finish(owed)\n    start_queued(entries)\n    # Last",
     "test_merge_queue", ("test_the_thanks_wait_until_mains_gates_have_started",
                          "test_what_the_queue_merged_is_thanked_and_starts_mains_gates")),
    # A hold waits for the next pass of the bot.
    ("workflows/automerge.yml", "    workflows: [antt, trusted-base, queue-hold]\n", "    workflows: [antt, trusted-base]\n",
     "test_merge_queue", "test_the_label_hold_starts_the_job_that_takes_it_out"),
    # One that merges while the bot counts is in no count.
    ("scripts/automerge_bot.py", "    total += len(by_bot)\n", "    total += len({p[\"number\"] for p in prs} & by_bot)\n",
     "test_merge_queue", "test_what_merges_while_the_bot_counts_is_in_the_days_allowance"),
    # A change that undoes the owner's change ahead of it looks as if it touched nothing.
    ("scripts/trusted_base.py", "filter(None, (base, os.environ.get(\"AHEAD\")))", "(base,)",
     "test_trusted_base", ("test_a_change_that_undoes_the_one_ahead_in_the_queue_is_seen",
                           "test_the_owners_paths_are_judged_on_what_is_ahead")),
    ("scripts/trusted_base.py", "files = files_to_judge(argv[0], argv[1])", "files = changed_files(argv[0], argv[1])",
     "test_trusted_base", "test_the_owners_paths_are_judged_on_what_is_ahead"),
    # A theorem that the change ahead adds is dropped unseen.
    ("scripts/trusted_base.py", "    base = os.environ.get(\"AHEAD\") or base\n", "",
     "test_trusted_base", "test_the_proofs_are_judged_on_top_of_what_is_ahead"),
    ("workflows/trusted-base.yml", """          AHEAD: ${{ steps.pr.outputs.ahead }}
          GH_TOKEN: ${{ github.token }}
""", "          GH_TOKEN: ${{ github.token }}\n",
     "test_merge_queue", "test_what_the_change_ahead_changed_is_judged_too"),
    # A check that someone started by hand on a queue branch is cancelled.
    (Q, ' and (event != "workflow_dispatch" or path in BRANCH_GATES):', ":",
     "test_ci_queue", "test_a_run_for_a_commit_the_merge_queue_dropped_is_cancelled"),
    # The checks of the tree have no base in a run that the bot started.
    ("workflows/antt.yml", 'case "$REF" in gh-readonly-queue/*) BASE=${REF: -40} ;; esac', "true",
     "test_merge_queue", "test_the_checks_of_the_tree_know_what_the_queue_built_on"),
    # A path that a change ahead gives an owner is judged as if it had none.
    ("workflows/trusted-base.yml", "for f in .github/CODEOWNERS MAINTAINERS; do", "for f in MAINTAINERS; do",
     "test_merge_queue", "test_the_owners_are_those_of_the_change_ahead"),
    # A pass after a gate run reads every open pull request again, whatever its checks say.
    ("scripts/automerge_bot.py", "            if quick and G.checks_reasons(", "            if False and G.checks_reasons(",
     "test_automerge_bot", "test_only_those_with_green_checks_are_read"),
    # A landing gate that antt code alone needs keeps every other pull request from being judged.
    ("scripts/automerge_bot.py", 'G.checks_reasons(head_checks(raw["head"]["sha"]), [])', 'G.checks_reasons(head_checks(raw["head"]["sha"]))',
     "test_automerge_bot", "test_only_those_with_green_checks_are_read"),
    # A whole pass that was cancelled while it waited counts as done, so the authors are told nothing for hours.
    ("scripts/automerge_bot.py", 'run["conclusion"] not in ("cancelled", "skipped")', 'True',
     "test_automerge_bot", "test_a_whole_pass_is_started_when_an_hour_had_none"),
    # A merge that GitHub names nobody for, as it does for the bot's own, counts as a person's.
    ("scripts/automerge_bot.py", '.get("__typename") == "User"}', '.get("__typename") != "Bot"}',
     "test_automerge_bot", "test_only_the_comments_of_what_no_person_merged_are_read"),
    # What the queue merged starts no gate of main and thanks nobody.
    ("scripts/automerge_bot.py", "                owed.append(item)\n", "                pass\n",
     "test_merge_queue", "test_a_merge_of_the_queue_is_owed_until_it_is_thanked"),
    # A person's merge counts as the queue's, because the note of an earlier try still stands.
    ("scripts/automerge_bot.py", "    return by_bot and any(", "    return any(",
     "test_merge_queue", "test_a_merge_of_the_queue_is_owed_until_it_is_thanked"),
    ("scripts/automerge_bot.py", "    return by_bot and any(merge_queue.tried([b]).get(pr[\"head\"][\"sha\"]) for b in notes)", "    return by_bot",
     "test_merge_queue", "test_a_merge_of_the_queue_is_owed_until_it_is_thanked"),
    # A branch run is cancelled with no grace period.
    (Q, "if run[\"head_branch\"] not in branches and now - made > BRANCH_GRACE:",
        "if run[\"head_branch\"] not in branches:",
     "test_ci_queue", "test_a_branch_without_an_open_pull_request_runs_nothing"),
    # A run started by hand is cancelled because its branch has no pull request, before it can finish.
    (Q, 'and path not in BRANCH_GATES:', 'and path is None:',
     "test_ci_queue", "test_a_run_started_by_hand_on_a_branch_is_never_cancelled"),
    # A gate whose branch lost its pull request runs on.
    (Q, 'and path not in BRANCH_GATES:', 'and path:',
     "test_ci_queue", "test_a_branch_without_an_open_pull_request_runs_nothing"),
    # A push to main is judged from a commit whose run was red, so what broke there is not run again.
    (Q, 'return sha if said == "green" else None', 'return sha',
     "test_ci_queue", ("test_the_newest_finished_run_decides", "test_only_runs_of_main_in_this_repo_count",
                       "test_passed_base_and_the_merge_bot_agree")),
    # A lesson's guard is a workflow file that exists, whatever step went from it.
    ("scripts/mistakes.py", "return None if name in named else", "return None if named else",
     "test_mistakes", "test_a_workflow_ref_names_a_step_or_a_job_that_is_there"),
    # A `hold` label stands for ever without a reason, a stranger gives it one, or the owner never hears of it.
    ("scripts/holds.py", "        return None  # the event", "        return ''  # the event", "test_holds.Note", "test_the_label_is_told_from_others"),
    ("scripts/holds.py", 'and reason(c["body"])\n            and (', 'and reason(c["body"])\n            or (', "test_holds.Note", ("test_the_bots_own_note_is_no_reason", "test_what_is_no_reason")),
    ("scripts/holds.py", "HOURS = 48", "HOURS = 480", "test_holds.Note", "test_the_owner_is_told_after_two_days_without_news"),
    ("scripts/holds.py", "dt.timedelta(hours=1)\n", "dt.timedelta(hours=99)\n", "test_holds.Note", "test_what_is_no_reason"),
    ("scripts/holds.py", "if not ours(c) and reason(", "if reason(", "test_holds.Note", "test_the_bots_own_note_is_no_reason"),
    ("scripts/holds.py", 'r"^[ \\t]*(?:[-*][ \\t]+)', 'r"^\\s*(?:[-*]\\s+)', "test_holds.Note", "test_a_long_comment_takes_no_long_reading"),
    ("scripts/holds.py", "and said(pr) not in (None, GONE)]", "and False]", "test_holds.Told", "test_the_note_goes_when_the_label_goes"),
    ("scripts/holds.py", '    if pr["comments"]["pageInfo"]["hasPreviousPage"]:\n', "    if False:\n", "test_holds.Told", "test_a_long_history_is_read_in_full"),
    ("scripts/automerge_bot.py", "            if text and text != before:\n", "            if text:\n", "test_holds.Told", "test_a_note_is_written_once_and_taken_back"),
    # The merge bot looks at a pull request's own tree, not at what the merge would make.
    ("scripts/automerge_bot.py", '    return not passed\n', '    return False\n',
     "test_automerge_bot", "test_two_changes_that_only_break_together_are_held"),
    # The quick checks run on the pull request alone and not on what the merge makes (MISTAKES.yaml green-apart-red-together).
    ("scripts/tree_checks.py", 'tree = git("merge-tree", "--write-tree", "--name-only", "--no-messages", base, head, cwd=root).split()[0]',
     'tree = git("rev-parse", head + "^{tree}", cwd=root)', "test_tree_checks.Merged",
     ("test_two_changes_that_are_green_apart_fail_together", "test_a_conflict_is_no_pass")),
    # An old pull request is compared with the main it last saw (MISTAKES.yaml old-base-blamed-the-change-for-main).
    ("scripts/tree_checks.py", '    return parents[0] if older.returncode == 0 else base\n', '    return base\n',
     "test_tree_checks.Merged", "test_a_pull_request_is_compared_with_the_main_it_is_merged_with"),
    # A head that nobody reviewed runs its own scripts in the merge bot.
    ("scripts/tree_checks.py", '        if not reviewed:\n', '        if False:\n',
     "test_tree_checks.Merged", ("test_only_a_reviewed_head_runs_its_own_scripts", "test_only_a_reviewed_head_brings_the_code_its_scripts_load")),
    # It loads the YAML reader that the head brings.
    ("scripts/tree_checks.py", 'CODE = (SCRIPTS, "docs/templates/project-yaml/check_project_yaml.py")', 'CODE = (SCRIPTS, "docs/templates/project-yaml/no.py")',
     "test_tree_checks.Code", "test_the_scripts_load_no_code_from_elsewhere"),
    ("scripts/tree_checks.py", 'base, "--", *CODE, cwd=root)', 'base, "--", SCRIPTS, cwd=root)',
     "test_tree_checks.Merged", "test_only_a_reviewed_head_brings_the_code_its_scripts_load"),
    # A check leaves the list, and its step in the workflow is still there.
    ("scripts/tree_checks.py", '    Check("names follow Rust", script("naming.py", "--check")),\n', "",
     "test_tree_checks.OneList.test_a_lesson_that_names_the_step_has_its_program_in_the_list",
     "test_a_lesson_that_names_the_step_has_its_program_in_the_list"),
    # The page is published inside the lock, and every other landing waits for it.
    ("../tools/maintainer/land-pr.sh", 'if [ -n "${LAND_SITE_LATER:-}" ]; then', "if false; then",
     "test_land_pr.Landing.test_the_page_is_published_at_once_or_left_to_the_caller",
     "test_the_page_is_published_at_once_or_left_to_the_caller"),
    # The landing asks nothing when main moved while it waited for the checks.
    ("../tools/maintainer/land-pr.sh", 'if [ "$(git rev-parse origin/main)" != "$main_before" ]; then\n  # The merge is made here', "if false; then\n  # The merge is made here",
     "test_land_pr.Landing.test_main_that_moved_while_the_checks_ran_is_checked_with_the_pull_request",
     "test_main_that_moved_while_the_checks_ran_is_checked_with_the_pull_request"),
    # A refused checklist pull request leaves the bot's run green, so nobody hears of it.
    ("scripts/automerge_bot.py", "    return 1 if refused else 0\n", "    return 0\n",
     "test_automerge_bot", ("test_a_refused_checklist_fails_the_run_after_the_merging",
                            "test_a_refused_checklist_still_starts_main_gates_and_is_reported")),
    # An approval of an older commit lets a newer one merge.
    (G, ' and r.get("commit_id") == head:', ':',
     "test_automerge_gate", "test_an_approval_of_an_older_commit_does_not_free_an_owned_path"),
    # An author who is a core maintainer approves their own work.
    (G, "if who in core - author_side and", "if who in core and",
     "test_automerge_gate", "test_nobody_approves_their_own_work"),
    # A core maintainer's approval opens the paths that are the owner's alone.
    (G, 'for f in files) and not pr.get("approved_by_owner"):', "for f in files) and False:",
     "test_automerge_gate", "test_the_owners_own_paths_need_the_owner_too"),
    # The bot merges proved Rattle code that no proof run has read.
    (G, '        reasons.add("unproved")\n', "        pass\n",
     "test_automerge_gate", ("test_proved_code_waits_for_its_proof_run_whoever_approved",
                             "test_a_proved_crate_is_proved_code_wherever_it_lies")),
    # Only the compiler and the library count as proved code.
    (G, '    return packages.get(folder, False) and "tests" not in path.split("/")\n', "    return False\n",
     "test_automerge_gate", "test_a_proved_crate_is_proved_code_wherever_it_lies"),
    # A lesson loses the test that guards it, and nobody looks.
    (G, "else path in SHARED_LISTS and", "else False and",
     "test_automerge_gate", "test_a_lesson_that_loses_its_guard_is_held"),
    # The gate holds only the dot names of git.
    (G, 'low.startswith(".") and path.split("/")[0] != ".github"', 'low.startswith(".git") and low != ".github"',
     "test_automerge_gate", ("test_bad_path_names_are_held", "test_each_build_file_name_is_held")),
    # A file of instructions below the root is not held.
    (G, '        out.add("guidance")\n', "        pass\n",
     "test_automerge_gate", "test_a_file_of_instructions_is_held_below_the_root"),
    # A check that passed hides the failure of another run of the same name.
    (G, 'return [c for c in checks if c.get("conclusion") != "cancelled"', 'return [c for c in checks if c.get("conclusion") == "success"',
     "test_automerge_gate", "test_a_newer_run_of_that_name_does_not_hide_a_failure"),
    # GitHub lists only some of the commits, and one of their authors approves.
    ("scripts/automerge_bot.py", "    if count != len(commits):\n", "    if False:\n",
     "test_automerge_bot", "test_an_incomplete_list_of_commits_approves_nothing"),
    # The comment promises that an approval is enough where a proof run is missing.
    ("scripts/automerge_bot.py", "if set(reasons) <= G.BY_APPROVAL else", "if True else",
     "test_automerge_bot", "test_the_comment_offers_an_approval_only_where_one_is_enough"),
    # The merge bot merges unsafe Rust that a crate's own ban on it does not see.
    (G, '    if path.endswith((".rs", ".rt")) and any(', '    if False and any(',
     "test_automerge_gate", ("test_a_line_of_rust_that_a_ban_on_unsafe_code_does_not_see_is_held",
                             "test_a_file_of_rattle_is_read_like_one_of_rust",
                             "test_a_crate_that_no_longer_forbids_unsafe_code_is_held")),
    # It reads only the lines a pull request adds, so the ban itself can go.
    (G, "for line in added_lines(f) + removed_lines(f))", "for line in added_lines(f))",
     "test_automerge_gate", "test_a_crate_that_no_longer_forbids_unsafe_code_is_held"),
    # The author of a pull request that conflicts in code is told to wait for a maintainer.
    (G, "    if all(f in SELF_MERGING for f in files):\n", "    if files:\n",
     "test_automerge_gate", ("test_a_conflict_in_code_is_the_authors_move",
                             "test_a_file_name_that_is_not_plain_is_counted_and_not_shown")),
    # A file name the author chose is written into the bot's comment as it is.
    (G, "shown = [f for f in files if PLAIN_PATH.match(f)][:CONFLICTS_SHOWN]", "shown = list(files)[:CONFLICTS_SHOWN]",
     "test_automerge_gate", "test_a_file_name_that_is_not_plain_is_counted_and_not_shown"),
    # A commit git cannot find reads as a pull request with no conflict.
    (G, '    if done.returncode != 1 or not re.fullmatch(rb"[0-9a-f]{40,64}", fields[0]):\n', "    if done.returncode != 1:\n",
     "test_automerge_gate", "test_a_commit_that_is_not_there_is_an_error_not_a_clean_merge"),
    # A conflict is still called unreadable, with nothing for its author to do.
    ("scripts/automerge_bot.py", ' and not (conflicting and r == "unreadable")]', "]",
     "test_automerge_bot", "test_a_conflict_is_not_also_called_unreadable_with_nothing_to_do"),
    # The conflict comment stays after the conflict is gone.
    ("scripts/automerge_bot.py", "        clear(number, CONFLICT_MARK, CONFLICT_GONE)\n", "        clear(number)\n",
     "test_automerge_bot", "test_it_is_taken_back_once_the_pull_request_merges_cleanly"),
    # The sweep force-cancels every run it cancelled, runs of main included.
    (Q, "forced = {run_id for run_id, _, force in todo if force is True}",
        "forced = {run_id for run_id, _, _ in todo}",
     "test_ci_queue", "test_a_run_on_main_is_never_force_cancelled"),
    # A run with no job at all counts as one that waits for a machine, so the sweep says nothing for a day.
    (Q, '.get("total_count") == 0]', '.get("total_count") is None]',
     "test_ci_queue", "test_a_run_queued_for_an_hour_with_no_jobs_fails_the_sweep"),
    # The runs of 20 December 2026 are excused for ever.
    (Q, " < LOST_KNOWN_BEFORE and now < LOST_KNOWN_UNTIL]", " < LOST_KNOWN_BEFORE]",
     "test_ci_queue", "test_the_known_batch_fails_the_sweep_after_its_end_date"),
    # The list for GitHub Support lacks the check suites, which are what it can end.
    (Q, 'str(r.get("check_suite_id"))', 'str(r.get("workflow_id"))',
     "test_ci_queue", "test_the_report_lists_each_lost_run_with_its_check_suite"),
    # The merge bot inlines its run filter and forgets that a cancelled run
    # tested nothing, so a cancelled run decides whether main is red.
    (G, "    for run in runs:\n        if not says_something(run, repo):\n",
        "    for run in runs:\n        if run.get(\"event\") != \"push\" or run.get(\"head_branch\") != \"main\" "
        "or (run.get(\"head_repository\") or {}).get(\"full_name\") != repo:\n",
     "test_automerge_gate", ("test_cancelled_runs_are_skipped", "test_only_cancelled_or_no_runs_is_red",
                             "test_a_page_of_cancelled_runs_is_read_past", "test_a_dispatched_run_of_main_counts",
                             "test_a_page_of_runs_without_a_verdict_is_read_past")),
    # A job no machine ever took turns main red again and stops every merge
    # (MISTAKES.yaml missing-machine-turns-main-red).
    (G, "            no_machine = True\n", "            return \"red\"\n",
     "test_automerge_gate", ("test_a_job_that_got_no_machine_says_nothing", "test_an_advisory_job_never_makes_main_red",
                             "test_a_page_of_runs_without_a_verdict_is_read_past",
                             "test_a_real_failure_after_a_run_without_a_verdict_is_red",
                             "test_pages_stop_after_the_jobs_read_limit")),
    # A job cut off by its own time limit passes for one that got no machine.
    (G, "            if had_a_machine(j):\n                return \"red\"\n", "",
     "test_automerge_gate", "test_a_job_cut_off_by_its_time_limit_is_red"),
    # The bot tells its own checklist branch that a first contribution waits for a maintainer
    # (MISTAKES.yaml bot-greets-its-own-branch).
    ("scripts/automerge_bot.py", "        if own_branch(raw):\n", "        if False:\n",
     "test_automerge_gate", "test_the_bots_own_branch_gets_no_first_contribution_note"),
    # A review shares the head of a pull request and is sent for approval too.
    ("scripts/automerge_bot.py", 'if run.get("event") == "pull_request"]', 'if run.get("event")]',
     "test_automerge_bot.ApproveCi", "test_a_review_on_the_same_head_is_left_alone"),
    # Giving up on one approval gives up on all the runs behind it.
    ("scripts/automerge_bot.py", 'refused by GitHub: {reason}")\n                continue',
     'refused by GitHub: {reason}")\n                break',
     "test_automerge_bot.ApproveCi", "test_a_refusal_takes_no_slot_and_the_next_run_starts"),
    # One pusher may fill every slot (MISTAKES.yaml own-pushes-crowd-out-contributors).
    (S, 'if own >= limits["author_runs"]:', 'if own > limits["pr_runs"]:',
     "test_ci_slots", "test_one_pusher_starts_no_more_than_their_share"),
    # Maintainers' pushes take the slot kept for everyone else.
    (S, 'room = limits["pr_runs"] - (limits["contributor_runs"] if core else 0)', 'room = limits["pr_runs"]',
     "test_ci_slots", "test_maintainers_leave_a_slot_for_everyone_else"),
    # The pump gives maintainers' waiting runs the last slot too.
    (S, 'core_going >= limits["pr_runs"] - limits["contributor_runs"])]', 'core_going >= limits["pr_runs"])]',
     "test_ci_slots", "test_maintainers_never_take_the_last_slot"),
    # The pump spends the hour's last API requests, and trusted-base is red without an answer.
    (S, 'if core.get("remaining", 0) >= limits["spare_requests"]:', 'if True:',
     "test_ci_slots", "test_the_pump_leaves_requests_to_the_checks_a_merge_waits_for"),
    # The pump reads every waiting pull request's files, also of one that is red anyway.
    (S, "        if code:\n            return code\n        if number not in needed:", "        if number not in needed:",
     "test_ci_slots", "test_the_pump_reads_no_files_of_a_head_that_something_else_holds"),
    # The pump starts the longest wait first, whoever it is.
    (S, 'c["core"],\n                                      count[c["who"]], c["since"]', 'count[c["who"]], c["since"]',
     "test_ci_slots", "test_people_who_are_not_maintainers_go_first"),
    # A run over its pusher's share is cancelled only past the whole budget.
    (S, 'if seen[pusher(run)] > limits["author_runs"] and', 'if seen[pusher(run)] > limits["slots"] and',
     "test_ci_slots", ("test_a_pusher_over_their_share_is_cancelled",
                       "test_the_sweep_leaves_a_run_with_machines_while_no_contributor_waits")),
    # The sweep cancels a run that holds machines though no contributor waits for one.
    (S, 'if not holds_a_machine(jobs_of(r["id"])) or contributor_waits(pusher(r))', 'if True',
     "test_ci_slots", ("test_a_run_that_holds_a_machine_ends_only_for_a_contributor_who_waits",
                       "test_the_sweep_leaves_a_run_with_machines_while_no_contributor_waits")),
    # A run that only waits for a Mac lets the next one in, and the sweep then cancels that one.
    (S, 'over = over_share(going, now, limits)', 'over = over_share(tests, now, limits)',
     "test_ci_slots", "test_the_sweep_leaves_a_run_with_machines_while_no_contributor_waits"),
    # A run with only a Mac job left keeps a slot as soon as the Mac starts, though it uses none of our machines.
    (S, 'left = [j for j in jobs if j.get("status") != "completed"]\n    return bool(left) and all(',
     'left = [j for j in jobs if j.get("status") != "completed"]\n'
     '    return bool(left) and all(j.get("status") == "queued" for j in left) and all(',
     "test_ci_slots", ("test_a_run_with_only_mac_jobs_left_takes_no_slot",
                       "test_the_pump_fills_the_slot_of_a_run_with_only_a_mac_left",
                       "test_the_sweep_leaves_a_run_with_machines_while_no_contributor_waits")),
    # One Mac job gives a run its slot back while its Linux jobs still hold machines.
    (S, 'return bool(left) and all(', 'return bool(left) and any(',
     "test_ci_slots", ("test_a_mac_job_beside_a_linux_job_takes_a_slot",
                       "test_the_pump_fills_the_slot_of_a_run_with_only_a_mac_left")),
    # A run whose jobs GitHub does not tell passes for one that takes no slot.
    (S, 'return bool(left) and all(', 'return all(',
     "test_ci_slots", ("test_a_run_whose_jobs_cannot_be_read_takes_a_slot",
                       "test_a_mac_job_beside_a_linux_job_takes_a_slot",
                       "test_the_pump_fills_the_slot_of_a_run_with_only_a_mac_left",
                       "test_failed_tests_do_not_hold_back_long_jobs")),
    # The admit step counts by a rule of its own.
    (S, 'in_the_way(runs["workflow_runs"], jobs_of), limits)', 'runs["workflow_runs"], limits)',
     "test_ci_slots", "test_a_run_with_only_mac_jobs_left_takes_no_slot"),
    # A cancelled job beside a failed one makes the pump start failed tests again, for ever.
    (S, 'return "no-machine" if cancelled and not failed else "real"', 'return "no-machine" if cancelled else "real"',
     "test_ci_slots", "test_a_run_that_waits_is_told_from_one_that_failed"),
    # The hour-long landing gate starts before the tests passed (MISTAKES.yaml long-job-holds-ci-slots).
    (S, 'if run is None or parked(pr) or pr["head"]["sha"] not in passed or run.get("status") != "completed":',
        'if run is None or parked(pr) or run.get("status") != "completed":',
     "test_ci_slots", "test_a_long_job_starts_only_after_the_tests_passed"),
    # The label `hold` parks a pull request's tests and landing gate too, and nothing says so on it.
    (S, 'if run is None or parked(pr) or pr["head"]["sha"] not in passed or run.get("status") != "completed":',
        'if run is None or held(pr) or pr["head"]["sha"] not in passed or run.get("status") != "completed":',
     "test_ci_slots", "test_the_hold_label_stops_merging_and_nothing_else"),
    # Two long jobs run while test runs wait for a machine.
    (S, '(limits["long_jobs"] if tests_wait else limits["long_jobs_idle"])', 'limits["long_jobs_idle"]',
     "test_ci_slots", ("test_one_long_job_while_tests_wait", "test_failed_tests_do_not_hold_back_long_jobs")),
    # A run of main that got no machine is taken for a verdict, so main waits for the next merge.
    (S, 'verdict(jobs_of(newest["id"])) is not None or', 'verdict(jobs_of(newest["id"])) is None or',
     "test_ci_slots", "test_main_gets_a_run_when_its_newest_commit_has_no_verdict"),
    # A run GitHub refuses to start keeps the slot (MISTAKES.yaml refused-rerun-holds-the-line).
    (S, 'api(path, "-X", "POST", check=False) is None:', 'api(path, "-X", "POST", check=False) is False:',
     "test_ci_slots", "test_a_run_github_refuses_to_start_takes_no_slot"),
    # A pull request with conflicts keeps the first place, though GitHub starts nothing for it.
    (S, '.get("mergeable") is False:', '.get("mergeable") is None:',
     "test_ci_slots", "test_a_pull_request_with_conflicts_takes_no_slot"),
    # The alarm forgets to look at when main last moved (MISTAKES.yaml stalled-merging-unnoticed).
    (S, "    if now - last_merge < limit:\n        return []\n", "    if not prs:\n        return []\n",
     "test_ci_slots", ("test_green_pull_requests_and_no_merge_is_a_stall", "test_the_alarm_is_one_issue_that_opens_and_closes")),
    # A required job is named only once it reaches its limit, when it is already cut off
    # (MISTAKES.yaml time-limit-at-observed-time).
    (S, 'if took * 100 > limit * limits["near_limit_percent"])', "if took >= limit)",
     "test_ci_slots", ("test_a_required_job_over_half_its_limit_is_named", "test_the_report_opens_one_issue_for_it")),
    # A job that its time limit ended is left out with the failed ones.
    (S, '(j.get("conclusion") == "success" or minutes(j)[0] >= limit)', 'j.get("conclusion") == "success"',
     "test_ci_slots", "test_a_job_its_limit_ended_counts_and_one_that_failed_does_not"),
    # A workflow that also passed now and then is called broken, so the alarm cries wolf
    # (MISTAKES.yaml a-workflow-failed-every-run-unseen).
    (S, 'if c["failure"] >= limits["broken_after_failures"] and not c["success"])',
     'if c["failure"] >= limits["broken_after_failures"])',
     "test_ci_slots", ("test_a_workflow_that_failed_every_time_is_named", "test_the_report_opens_and_closes_the_issue")),
    # A pull request's red runs count as a broken workflow.
    (S, 'if run.get("event") in ("pull_request", "pull_request_target", "dynamic"):', 'if run.get("event") in ("dynamic",):',
     "test_ci_slots", "test_a_workflow_that_failed_every_time_is_named"),
    # A trial that fails on its branch counts as a broken workflow, so the alarm cries wolf.
    (S, 'if run.get("head_branch") != "main":', 'if run.get("head_branch") is None:',
     "test_ci_slots", "test_a_trial_on_a_branch_says_nothing_about_the_workflow"),
    # The first pages of failed runs fill up with the trials of branches.
    (S, "runs?status=failure&branch=main&created=", "runs?status=failure&created=",
     "test_ci_slots", "test_the_report_opens_and_closes_the_issue"),
    # All new issues share one line again, so the second cancels the first one's greeting.
    ("workflows/welcome.yml", "  group: welcome-${{ github.event_name }}-${{ github.event.issue.number }}\n",
     "  group: welcome-${{ github.event_name }}\n",
     "test_ci_slots", "test_each_issue_is_greeted_in_its_own_line_by_a_step_of_ours"),
    # A matrix takes a machine for every part at once again.
    (ANTT, "      max-parallel: 2   # .github/ci-budget.yaml matrix_parallel\n      matrix:\n        part:", "      matrix:\n        part:",
     "test_ci_slots", "test_the_tree_keeps_to_its_budget"),
    # The repo checks start beside the slot step, on a run that is sent back.
    (ANTT, "    needs: changes\n    if: ${{ !cancelled() && (github.event_name != 'pull_request' || needs.changes.result == 'success') }}\n", "",
     "test_ci_slots", "test_the_tree_keeps_to_its_budget"),
    # Every push starts the landing gate again.
    ("workflows/landing.yml", "    if: github.event_name != 'pull_request' || github.triggering_actor == 'github-actions[bot]'\n", "",
     "test_ci_slots", ("test_the_tree_keeps_to_its_budget", "test_the_landing_gate_is_the_long_job_the_bot_waits_for")),
    # A job of a pull request workflow gets three hours.
    ("workflows/slow-kernel.yml", "    timeout-minutes: 60\n", "    timeout-minutes: 180\n",
     "test_ci_slots", "test_the_tree_keeps_to_its_budget"),
    # A workflow is in no budget.
    ("ci-budget.yaml", "  stack-cloud.yml: light\n", "",
     "test_ci_slots", "test_the_tree_keeps_to_its_budget"),
    # The sweep stops starting the runs that wait.
    (SWEEP, "ci_slots.py pump\n", "ci_slots.py check\n",
     "test_ci_slots", "test_the_sweep_pumps_and_watches_from_main"),
    # Any commit will do, so one line can be copied from pull request to pull request.
    ("scripts/pr_box.py", "if len(commits) < LISTED and not any(", "if not commits and not any(",
     "test_pr_box", ("test_a_commit_of_another_pull_request_is_sent_back", "test_the_line_of_a_run_before_ci_counts")),
    # The box alone counts, so a tick with no run behind it starts CI.
    ("scripts/pr_box.py", 'return ("The description does not say', 'return None and ("The description does not say',
     "test_pr_box", ("test_a_tick_without_a_commit_is_sent_back", "test_the_line_of_a_run_before_ci_counts",
                     "test_a_run_of_only_a_part_does_not_count",
                     "test_the_template_asks_for_the_line_and_does_not_pass_as_it_stands",
                     "test_who_says_the_checks_are_red_is_told_to_make_them_green_first")),
    # Anyone's /ci starts a change to protected files.
    ("scripts/pr_box.py", '*pr["started_by"]]} & may:', '*pr["started_by"]]}:',
     "test_pr_box", ("test_a_word_from_anyone_else_starts_nothing", "test_a_file_list_github_cut_short_waits",
                     "test_it_waits_for_the_owner_or_a_core_maintainer",
                     "test_the_line_is_asked_for_first_and_trusted_base_asks_for_nothing_else")),
    # A long job starts though a quick check already failed.
    (ANTT, "needs.changes.outputs.antt == 'true' && (github.event_name != 'pull_request' || needs.repo.result == 'success')",
     "needs.changes.outputs.antt == 'true'",
     "test_pr_box", "test_the_long_jobs_of_a_pull_request_wait_for_the_quick_checks"),
    # Every merge waits for a Mac again.
    (ANTT, "    name: release build (Linux x86-64)\n    needs: [changes, repo]\n", "    name: release build (Linux x86-64)\n    runs-on: macos-latest\n    needs: [changes, repo]\n",
     "test_ci_queue", "test_no_merge_waits_for_a_mac"),
    # The Mac build checks less than the Linux one.
    ("workflows/macos-build.yml", "        run: python3 -B ../.github/scripts/first_proof.py target/release/antt\n", "        run: true\n",
     "test_ci_queue", "test_no_merge_waits_for_a_mac"),
    # A std cache that checks some modules again passes.
    ("scripts/antt_std_check.py", "if m is None or m[1] != m[2]:", "if m is None:",
     "test_antt_std_check", "test_a_module_checked_again_is_told"),
    # The first run is judged, not the second.
    ("scripts/antt_std_check.py", "        said = run.stdout\n", "        said = said or run.stdout\n",
     "test_antt_std_check", "test_the_second_run_is_the_one_that_must_use_the_cache"),
    # The agent that sends a pull request need not declare that the checks passed.
    ("scripts/pr_box.py", "if NO_LLM.search(text) and not LLM.search(text):", "if True:",
     "test_pr_box", ("test_the_agent_declares_it_too", "test_an_agent_that_does_not_say_green_or_who_it_is_is_sent_back",
                     "test_who_is_sent_back_reads_how_an_agent_helps_its_owner",
                     "test_the_template_asks_for_the_line_and_does_not_pass_as_it_stands")),
    # The bot starts any failed run again, whatever failed in it.
    ("scripts/automerge_bot.py", 's["name"] == BOX_STEP and s["conclusion"] == "failure"', 's["name"] == BOX_STEP',
     "test_automerge_bot", "test_a_run_that_failed_for_another_reason_is_left_alone"),
    # The pump starts a run the box holds, line or no line.
    (S, 'return pr_box.problem(pr) is None and pr_box.waits(pr) is None', 'return True',
     "test_ci_slots", "test_a_run_held_by_the_box_starts_once_the_description_is_right"),
    # The runs of other workflows that the box stopped wait for the merge bot's pass on the clock, which may be hours away.
    (S, "boxed(prs, runs, limits)", "[]",
     "test_ci_slots", ("test_the_pump_starts_the_runs_of_other_workflows_that_the_box_stopped",
                       "test_a_skipped_run_does_not_hide_the_one_the_box_stopped",
                       "test_a_held_run_stays_while_a_newer_one_of_its_workflow_goes")),
    # A run that a label started and that skipped every job hides the one the box stopped.
    (S, 'if run["conclusion"] != "skipped" and key[1] not in REQUIRED', "if key[1] not in REQUIRED",
     "test_ci_slots", "test_a_skipped_run_does_not_hide_the_one_the_box_stopped"),
    # The pump sees finished runs only, and an old run cancels the newer one that goes in its group.
    (S, 'listed("runs?event=pull_request")', 'listed("runs?event=pull_request&status=completed")',
     "test_ci_slots", "test_a_held_run_stays_while_a_newer_one_of_its_workflow_goes"),
    # The pump reads the jobs of every held run on each pass, line or no line, and spends the requests of the checks.
    (S, 'and box_is_right(c["pr"], c["run"].get("created_at")) \\\n                and why_stopped(jobs_of(c["run"]["id"])) == "box" and start(c)',
     'and why_stopped(jobs_of(c["run"]["id"])) == "box" \\\n                and box_is_right(c["pr"], c["run"].get("created_at")) and start(c)',
     "test_ci_slots", "test_a_held_run_that_has_to_wait_costs_no_request_beyond_its_description"),
    # The pump starts a run of another workflow again whatever failed in it.
    (S, 'and why_stopped(jobs_of(c["run"]["id"])) == "box" and start(c)', "and start(c)",
     "test_ci_slots", "test_the_pump_starts_the_runs_of_other_workflows_that_the_box_stopped"),
    # A run of the old head is started again, and cancels the one of the new head.
    (S, 'if (fresh.get("head") or {}).get("sha") != c["run"]["head_sha"]:', "if not fresh:",
     "test_ci_slots", "test_no_run_is_started_unless_its_pull_request_is_read_and_still_there"),
    # GitHub does not say where the pull request is, and its run is started all the same.
    (S, 'if (fresh.get("head") or {}).get("sha") != c["run"]["head_sha"]:',
     'if (fresh.get("head") or {}).get("sha", c["run"]["head_sha"]) != c["run"]["head_sha"]:',
     "test_ci_slots", "test_no_run_is_started_unless_its_pull_request_is_read_and_still_there"),
    # A held run that the pump started first ends the bot's step, and with it every merge.
    ("scripts/automerge_bot.py", "except subprocess.CalledProcessError as e:  # the pump or a person was first",
     "except ZeroDivisionError as e:",
     "test_automerge_bot", "test_a_held_run_that_was_started_already_holds_up_no_other"),
    # The merge bot's own reading of CODEOWNERS knows fewer forms than trusted_base.py's.
    ("scripts/trusted_base.py", "return any(form.match(pat) for form in FORMS) and",
     "return any(form.match(pat) for form in FORMS[:-1]) and",
     "test_automerge_gate", "test_the_licence_files_never_count_as_ownerless"),
    # A licence file is the owner's only where its name is LICENSE and nothing more.
    ("scripts/trusted_base.py", 'if ("/" + path).find("/" + part[:-1]) >= 0:', 'if path.endswith("/" + part[:-1]):',
     "test_trusted_base", "test_the_licence_files_are_the_owners_everywhere"),
    # Anyone's owner-approved status opens the owner's paths.
    ("scripts/trusted_base.py", 's.get("context") == APPROVAL and (s.get("creator") or {}).get("id") == owner',
     's.get("context") == APPROVAL',
     "test_trusted_base", ("test_an_approval_by_anyone_but_the_owner_counts_for_nothing",
                           "test_the_owner_takes_an_approval_back_with_a_newer_status")),
    # The owner's paths need no approval at all.
    ("scripts/trusted_base.py", "if not approved(statuses(head)):", "if False:",
     "test_trusted_base", ("test_the_owners_paths_fail_whoever_wrote_the_pr",
                           "test_an_approval_by_anyone_but_the_owner_counts_for_nothing",
                           "test_the_owner_takes_an_approval_back_with_a_newer_status",
                           "test_the_owners_paths_are_judged_on_what_is_ahead")),
    # The owner's approval stands in for the reason the rest of the trusted base needs.
    ("scripts/trusted_base.py", "trusted(f, pats) and f not in alone]", "trusted(f, pats) and not alone]",
     "test_trusted_base", "test_an_approval_does_not_excuse_the_rest_of_the_trusted_base"),
    # A new commit ends a request for changes.
    ("scripts/review_hold.py", "    held = []\n    for who, r in", '    held = []\n    reviews = [r for r in reviews if r.get("commit_id") == head]\n    for who, r in',
     "test_review_hold.Request.test_request_survives_a_new_head", "test_request_survives_a_new_head"),
    # Anyone's dismissal ends it, the author's own too.
    ("scripts/review_hold.py", 'review["state"] == "DISMISSED" and by in may', 'review["state"] == "DISMISSED"',
     "test_review_hold", ("test_dismissal_by_author_side_is_ignored", "test_dismissal_by_owner_on_owner_authored_pr_is_ignored",
                          "test_dismissal_by_login_without_that_right_is_ignored", "test_the_commits_are_part_of_the_authors_side")),
    # A merge of main with something added by hand keeps the substitute's approval.
    ("scripts/review_hold.py", "if now != (their if our in (was, their) else our):", "if False:",
     "test_review_hold", ("test_a_merge_with_a_hand_in_it_is_not_clean", "test_the_head_before_a_clean_merge_of_the_base_counts_too",
                          "test_a_substitutes_approval_outlives_a_clean_merge_of_the_base",
                          "test_a_hand_in_a_folder_that_the_caller_leaves_out_does_not_count")),
    # Another reviewer may stand in at once.
    ("scripts/review_hold.py", "WAIT_DAYS = 7 ", "WAIT_DAYS = 0 ",
     "test_review_hold", "test_substitute_before_seven_days_does_not_count"),
    # The landing merges on green checks alone.
    ("../tools/maintainer/land-pr.sh", 'if ! python3 -I -B "$aside/review_hold.py" "$repo" "$pr" "$head" "$roles" >&2; then', "if false; then",
     "test_land_pr.Landing.test_standing_request_stops_the_merge_call", "test_standing_request_stops_the_merge_call"),
    # A pull request that takes a reviewer off MAINTAINERS is free of that reviewer's request.
    ("../tools/maintainer/land-pr.sh", 'git show "$main_before:MAINTAINERS" >"$roles"',
     'git show "refs/remotes/origin/topic:MAINTAINERS" >"$roles"',
     "test_land_pr.Landing.test_roles_are_read_from_main_and_not_from_the_pull_request",
     "test_roles_are_read_from_main_and_not_from_the_pull_request"),
    # The required check leaves the reviews out.
    ("scripts/trusted_base.py", "max(code, holds(head), proofs(argv[0], head), runs(head, files))",
     "max(code, proofs(argv[0], head), runs(head, files))",
     "test_trusted_base", "test_standing_request_fails_the_required_check"),
    # The required check judges by main as it was at the last push, and a proof from a newer main never counts.
    ("workflows/trusted-base.yml", 'echo "base=$base"', 'echo "base=$(jq -r .base.sha "$RUNNER_TEMP/pr.json")"',
     "test_trusted_base", "test_the_pull_request_is_judged_by_the_base_branch_as_it_is_now"),
    # A landing goes round land-pr.sh.
    ("../tools/maintainer/land-queue.py", '"tools/maintainer/land-pr.sh", str(pull["number"])', '"-c", "gh pr merge", str(pull["number"])',
     "test_land_queue", "test_every_landing_goes_through_land_pr"),
    # A proof run of one crate stands for all of them, and the rest are never started.
    ("scripts/landing_proofs.py", "unstarted = [crate for crate in lacking if lacking[crate] is None]",
     "unstarted = [] if any(lacking.values()) else list(lacking)",
     "test_land_queue", ("test_a_run_of_only_some_of_the_crates_does_not_stand_for_the_rest",
                         "test_no_run_starts_beside_one_that_goes_on_under_another_list_of_crates",
                         "test_the_queue_asks_github_for_no_list_of_runs_of_its_own")),
    # A second proof run starts beside one that still goes on, when the two name other lists of crates.
    ("scripts/landing_proofs.py", "unstarted = [crate for crate in lacking if lacking[crate] is None]",
     "unstarted = list(lacking)",
     "test_land_queue", ("test_a_missing_proof_is_started_once", "test_a_run_of_only_some_of_the_crates_does_not_stand_for_the_rest",
                         "test_no_run_starts_beside_one_that_goes_on_under_another_list_of_crates")),
    # An older run that failed hides the newer one of the same crate that goes on, or a run of another commit counts.
    ("scripts/landing_proofs.py", 'key=lambda it: it[0].get("created_at", ""), reverse=True):',
     'key=lambda it: it[0].get("created_at", "")):',
     "test_land_queue", "test_the_newest_run_of_a_crate_at_this_commit_counts_and_no_other"),
    ("scripts/landing_proofs.py", "        if commit == head:\n            for crate in crates & set(needed):",
     "        if True:\n            for crate in crates & set(needed):",
     "test_land_queue", "test_the_newest_run_of_a_crate_at_this_commit_counts_and_no_other"),
    # The queue starts the command and never says that a run goes on, or says so of a run that failed.
    ("../tools/maintainer/land-queue.py", "met = {state for state in STATES for line in lines if line.startswith(state)}",
     "met = set()", "test_land_queue", ("test_a_missing_proof_is_started_once", "test_a_run_of_only_some_of_the_crates_does_not_stand_for_the_rest",
                         "test_no_run_starts_beside_one_that_goes_on_under_another_list_of_crates")),
    ("../tools/maintainer/land-queue.py", 'STATES = {"failed: ": "a proof run failed; read it", "going: ": "a proof run is going",',
     'STATES = {"going: ": "a proof run is going", "failed: ": "a proof run failed; read it",',
     "test_land_queue", "test_a_run_of_only_some_of_the_crates_does_not_stand_for_the_rest"),
    # A branch left by an earlier pass stops the proof run for good.
    ("../tools/maintainer/land-queue.py", '"already exists" in str(error)', "False",
     "test_land_queue", "test_a_branch_that_is_already_there_does_not_stop_its_run"),
    # A fork's commit is stored as if a branch of this repository held it.
    ("../tools/maintainer/land-queue.py", "head:refs/pull/{number}/head", "head:refs/remotes/origin/pull/{number}",
     "test_land_queue", "test_a_forks_commit_is_never_stored_as_a_branch_of_ours"),
    # One landing that waits for a check keeps every later pull request waiting.
    ("../tools/maintainer/land-queue.py", "limit=LANDING)", "limit=None)",
     "test_land_queue", ("test_a_landing_that_waits_too_long_is_left_for_the_next_pass",
                         "test_a_landing_stopped_after_its_merge_still_publishes_the_site")),
    # A report without --land starts proof runs, or calls an unproved change ready.
    ("../tools/maintainer/land-queue.py", "if wanted and not start:", "if False:",
     "test_land_queue", "test_a_missing_proof_is_named_without_land_and_not_started"),
    # A pull request that waits for its checks is landed all the same.
    ("../tools/maintainer/land-queue.py", 'waits_for_a_person(pull) or waits_for_ci(runs)', "waits_for_a_person(pull)",
     "test_land_queue", "test_a_pull_request_that_waits_never_holds_a_ready_one"),
    # An old red run beside a newer green one is left, and GitHub refuses the merge.
    ("../tools/maintainer/ci_ok.py", 'if now == "passed" and old:', "if False:",
     "test_land_pr", ("test_an_old_red_run_beside_a_green_one_judges_again",
                      "test_a_run_that_never_starts_is_started_again",
                      "test_an_older_run_that_github_lost_holds_nothing",
                      "test_a_rerun_that_github_refused_is_asked_for_again")),
    # An old red run whose second start GitHub refused is never asked for again.
    ("../tools/maintainer/ci_ok.py", "                refused += 1\n", '                judged.add(old[0]["check_suite"]["id"])\n',
     "test_land_pr", "test_a_rerun_that_github_refused_is_asked_for_again"),
    # A run that GitHub failed to start is waited for until the landing's time is over.
    ("../tools/maintainer/ci_ok.py", "elif lost and tries < 2:", "elif False:",
     "test_land_pr", "test_a_run_that_never_starts_is_started_again"),
    # An older run that GitHub lost holds a landing for six hours.
    ("../tools/maintainer/ci_ok.py", "if lost and green and", "if False and",
     "test_land_pr", "test_an_older_run_that_github_lost_holds_nothing"),
    # The newest run is taken for green while an older one is still red.
    ("../tools/maintainer/ci_ok.py", "green and not old_red(runs, check) and", "green and",
     "test_land_pr", ("test_an_older_run_that_github_lost_holds_nothing", "test_a_run_that_never_starts_is_started_again")),
    # A run that the landing started itself is asked about once a minute again, though it ends in half of one.
    ("../tools/maintainer/ci_ok.py", "return SOON if started is not None " "and waited < SOON_FOR else EVERY", "return EVERY",
     "test_land_pr", "test_a_run_that_the_landing_started_is_asked_about_sooner"),
    # A refused landing says that something is red, and not what.
    ("../tools/maintainer/land-pr.sh", 'is not green: $(python3 -I -B "$aside/why_red.py" "$head"', 'is not green: $(true',
     "test_land_pr", "test_a_refused_landing_ends_with_the_reason"),
    # A status that anybody set counts as the owner's approval.
    ("../tools/maintainer/land-queue.py", 'return (status.get("creator") or {}).get("login") == OWNER', "return True",
     "test_land_queue", "test_the_approval_of_a_commit_that_the_landing_pushed_counts"),
    # What a killed landing left stops every pass after it.
    ("../tools/maintainer/land-queue.py", "        self.recover()\n", "",
     "test_land_queue", "test_a_killed_landing_leaves_nothing_in_the_way_of_the_next"),
    # A landing that merged and was then stopped never publishes the page.
    ("../tools/maintainer/land-queue.py", "return self.publish()", "return None",
     "test_land_queue", "test_a_landing_stopped_after_its_merge_still_publishes_the_site"),
    # A stopped command leaves what it started running, in a clone that the next landing uses.
    ("../tools/maintainer/land-queue.py", "os.killpg(going.pid, signal.SIGKILL)", "going.kill()",
     "test_land_queue", ("test_a_stopped_command_ends_with_all_it_started", "test_no_command_can_hold_the_pass")),
    # A command without a limit holds the pass.
    ("../tools/maintainer/land-queue.py", "limit=QUICK", "limit=None", "test_land_queue", "test_no_command_can_hold_the_pass"),
    # A report judges proofs against an old main.
    ("../tools/maintainer/land-queue.py", "if args.land else clone.base()", "if args.land else None",
     "test_land_queue", "test_a_report_knows_main_as_it_is_now"),
    # A check that ended in some other way than failure passes for a green one.
    ("../tools/maintainer/land-queue.py", 'run["conclusion"] not in red_runs.PASSING', 'run["conclusion"] == "failure"',
     "test_land_queue", "test_a_check_that_neither_passed_nor_failed_by_name_is_red"),
    # The required check leaves the proof runs out.
    ("scripts/trusted_base.py", "max(code, holds(head), proofs(argv[0], head), runs(head, files))",
     "max(code, holds(head), runs(head, files))",
     "test_trusted_base", "test_a_missing_proof_run_fails_the_required_check"),
    # The required check leaves the runs of the other workflows out.
    ("scripts/trusted_base.py", "proofs(argv[0], head), runs(head, files))", "proofs(argv[0], head))",
     "test_trusted_base", ("test_a_red_run_of_another_workflow_fails_the_required_check",
                           "test_the_other_runs_see_the_changed_files")),
    # The required check reads the changed files but never asks for the landing gate.
    ("scripts/trusted_base.py", "require_landing=red_runs.needs_landing(files)", "require_landing=False",
     "test_trusted_base", ("test_the_other_runs_of_the_pull_request_in_the_environment_are_read",
                           "test_the_landing_gate_is_asked_by_the_other_runs_only_for_antt_code")),
    # The landing gate's name is put back among the advisory jobs.
    ("scripts/red_runs.py", 'ADVISORY = {"release build (Windows x86-64)", "release build (Windows arm64)"}',
     'ADVISORY = {"release build (Windows x86-64)", "release build (Windows arm64)", "devloop --landing (Linux x86-64)"}',
     "test_red_runs", "test_the_landing_gate_is_required_for_antt_code"),
    # A landing gate that was cancelled before a machine, or skipped, is taken for a pass.
    ("scripts/red_runs.py", "            if said == NO_MACHINE:\n                said = GOING\n",
     "            if False:\n                said = GOING\n",
     "test_red_runs", "test_the_landing_gate_is_required_for_antt_code"),
    # The landing gate is never required because its missing run is not a going gate.
    ("scripts/red_runs.py", "    if require_landing:\n        last = list(newest_jobs(landing_runs, jobs_of))\n",
     "    if False:\n        last = list(newest_jobs(landing_runs, jobs_of))\n",
     "test_red_runs", ("test_the_landing_gate_is_required_for_antt_code",
                       "test_the_landing_gate_requires_its_named_job")),
    # A passing job beside the named landing job stands in for the gate.
    ("scripts/red_runs.py", '        gate = [job for job in last if job["name"] == LANDING]\n', "        gate = last\n",
     "test_red_runs", "test_the_landing_gate_requires_its_named_job"),
    # A run that is still going passes for one that passed.
    ("scripts/red_runs.py", "return NO_MACHINE if waits_for_a_mac(job) else GOING", "return None",
     "test_red_runs", ("test_a_run_that_is_still_going_is_waited_for", "test_it_waits_until_the_last_one_has_ended",
                       "test_the_landing_gate_is_required_for_antt_code")),
    # A job that no machine took is red.
    ("scripts/red_runs.py", 'if job["conclusion"] == "cancelled" and not had_a_machine(job) else RED', "if False else RED",
     "test_red_runs", ("test_a_job_without_a_machine_is_named_and_holds_nothing",
                       "test_the_landing_gate_is_required_for_antt_code")),
    # A run started by hand that skipped the red job, or found no machine for it, hides it.
    ("scripts/red_runs.py", 'if job["conclusion"] != "skipped" and not (says(job) == NO_MACHINE and job["name"] in last):', "if True:",
     "test_red_runs", "test_a_job_that_passed_in_a_run_started_by_hand_counts"),
    # Nobody starts the required check again, and a finished pull request stays red.
    ("scripts/ci_slots.py", "(1 if run[\"conclusion\"] == \"success\" else 0)", "None",
     "test_ci_slots", ("test_trusted_base_is_asked_again_when_the_other_runs_have_ended",
                       "test_one_pass_of_the_pump_starts_trusted_base_again",
                       "test_a_skipped_landing_run_does_not_ask_trusted_base_again",
                       "test_the_pump_rechecks_when_the_paths_no_longer_need_landing",
                       "test_trusted_base_asks_again_for_stale_duplicate_red_runs")),
    # A missing landing run at a head that no longer needs the gate keeps trusted-base red.
    ("scripts/ci_slots.py", "require_landing=True) if needed[number] else 0", "require_landing=True)",
     "test_ci_slots", ("test_one_pass_of_the_pump_starts_trusted_base_again",
                       "test_the_pump_rechecks_when_the_paths_no_longer_need_landing")),
    # The landing by hand does not look at the other workflows.
    ("../tools/maintainer/land-pr.sh", ' || ! python3 -I -B "$aside/red_runs.py" "$repo" "$head" --wait --landing-paths "$landing_paths" >&2 ||\n', " ||\n",
     "test_land_pr.Landing", ("test_a_red_run_of_another_workflow_stops_the_landing",
                              "test_the_other_runs_are_waited_for_before_trusted_base_is_asked")),
    # A change to antt asks for no proof.
    ("scripts/landing_proofs.py", "        if ANTT.match(path):\n            return {STD}\n", "",
     "test_landing_proofs.Needed", "test_antt_needs_the_proof_of_the_standard_library"),
    # The libraries of rattle/logic ask for none.
    ("scripts/landing_proofs.py", "found[0] in self.lemmas:", "False:",
     "test_landing_proofs.Needed", "test_a_shared_library_needs_a_crate_that_is_proved_with_it"),
    # A file for Windows asks for a proof that never reads it.
    ("scripts/landing_proofs.py", " and not OTHER_PLATFORM.search(path)", "",
     "test_landing_proofs.Needed", "test_a_file_for_another_platform_is_read_by_no_proof"),
    # Nobody asks for the crates that use a changed contract.
    ("scripts/landing_proofs.py", "(own | users, 0)", "(own, 0)",
     "test_landing_proofs.Users", ("test_a_changed_contract_needs_the_crates_that_use_it",
                                   "test_too_many_users_are_counted_and_left_for_the_night")),
    # The night forgets them too.
    ("scripts/landing_proofs.py", "if crate in self.users(files) or any(", "if any(",
     "test_landing_proofs.Night", ("test_a_crate_is_due_when_its_own_or_a_used_contract_changed",
                                   "test_a_crate_that_passed_since_is_not_due")),
    # A machine that failed counts.
    ("scripts/landing_proofs.py", 'job["conclusion"] == "success")', "True)",
     "test_landing_proofs.Runs", ("test_a_crate_of_the_compiler_counts_only_with_the_library_that_it_rests_on",
                                  "test_a_machine_that_passed_counts_before_its_run_has_ended_and_when_another_failed",
                                  "test_a_run_without_a_machine_for_the_library_checks_it_beside_every_crate",
                                  "test_the_library_may_be_split_between_two_machines",
                                  "test_the_library_may_have_passed_in_another_run_that_counts")),
    # A commit that changes proved code keeps the proof run of before it.
    ("scripts/landing_proofs.py", "return changed is not None and not tree.needs(with_code(changed, tree_of(parent), tree_of(commit)))[0]", "return True",
     "test_landing_proofs.Verdict", ("test_a_proof_from_before_a_commit_that_a_proof_reads_does_not_count",
                                     "test_a_proof_from_before_a_commit_of_comments_alone_counts",
                                     "test_a_proof_from_before_a_commit_that_no_proof_reads_counts")),
    ("scripts/review_hold.py", "if len(parents) == 1 and untouched and untouched(parents[0], heads[-1]):",
     "if len(parents) == 1 and untouched:",
     "test_review_hold.Merged", "test_a_commit_of_its_own_counts_only_when_the_caller_says_it_matters_not"),
    # A line in a string is taken for a comment, so a change of what a program says would ask for no proof.
    ("scripts/landing_proofs.py", '|"(?:[^"\\\\]|\\\\.)*"|', '|"|',
     "test_landing_proofs.Comments", "test_what_only_looks_like_a_comment_is_code"),
    ("scripts/landing_proofs.py", "code_of(before) == code_of(after)", "True",
     "test_landing_proofs.Verdict", ("test_a_change_of_comments_alone_asks_for_no_proof",
                                     "test_a_proof_from_before_a_commit_of_comments_alone_counts")),
    # The command for a fork's commit is one that the workflow refuses.
    ("scripts/landing_proofs.py", "    if not is_fork:\n", "    if True:\n",
     "test_landing_proofs.Verdict", "test_a_forks_commit_gets_commands_that_do_not_run_on_main"),
    # A command asks for more crates than a run may name.
    ("scripts/landing_proofs.py", "    if len(asked) <= LONGEST or len(needed) == 1:\n", "    if True:\n",
     "test_landing_proofs.Verdict", "test_crates_too_long_for_one_run_are_split_between_runs"),
    # A night names its concurrency group after all of its crates, and GitHub starts no such run.
    ("workflows/prove-main.yml", "      group: night-${{ github.sha }}\n", "",
     "test_landing_proofs.Night", "test_github_starts_a_full_night"),
    ("workflows/prove-crates.yml", "inputs.group || format(", "format(",
     "test_landing_proofs.Night", "test_github_starts_a_full_night"),
    # A run that proved another commit counts.
    ("scripts/landing_proofs.py", "        if commit in heads:\n", "        if True:\n",
     "test_landing_proofs.Runs", ("test_a_run_of_another_commit_does_not_count",
                                  "test_the_library_may_have_passed_in_another_run_that_counts")),
    # A run that failed counts.
    ("scripts/landing_proofs.py", '(crates if run["conclusion"] == "success" else set())', "crates",
     "test_landing_proofs.Runs", ("test_a_run_that_did_not_pass_does_not_count",
                                  "test_a_crate_of_the_compiler_counts_only_with_the_library_that_it_rests_on",
                                  "test_a_machine_that_passed_counts_before_its_run_has_ended_and_when_another_failed",
                                  "test_a_run_without_a_machine_for_the_library_checks_it_beside_every_crate",
                                  "test_the_library_may_have_passed_in_another_run_that_counts")),
    # A crate of the compiler counts though the library that it rests on failed beside it.
    ("scripts/landing_proofs.py", "set() if below <= green else", "set() if True else",
     "test_landing_proofs.Runs", ("test_a_crate_of_the_compiler_counts_only_with_the_library_that_it_rests_on",
                                  "test_the_library_may_be_split_between_two_machines",
                                  "test_the_library_may_have_passed_in_another_run_that_counts")),
    # A crate that doesn't tell whether it has a theorem lands without a word.
    ("scripts/landing_proofs.py", "return 1 if unstated or unnamed else 0", "return 1 if unnamed else 0",
     "test_landing_proofs.Verdict", "test_a_crate_without_a_theorem_lands_only_if_it_says_so"),
    # A proof is dropped, and nobody has to say so.
    ("scripts/landing_proofs.py", "if not is_named(crate, soundness)]", "if False]",
     "test_landing_proofs.Verdict", "test_a_dropped_proof_lands_only_if_the_soundness_section_names_its_crate"),
    # A run whose scripts the pull request changed counts.
    ("scripts/landing_proofs.py", ' and ours(run["head_sha"])', "",
     "test_landing_proofs.Runs", "test_a_run_with_scripts_that_are_not_mains_does_not_count"),
    # GitHub does not answer, and the change lands.
    ("scripts/landing_proofs.py", "so it is not free to land: {error!r}\")\n        return 2", "so it is not free to land: {error!r}\")\n        return 0",
     "test_landing_proofs.Verdict", "test_runs_that_cannot_be_read_hold_the_landing"),
    # The verdict gives a command for a crate whose run at this commit goes on or failed, and a second run starts.
    ("scripts/landing_proofs.py", "unstarted = [crate for crate in lacking if lacking[crate] is None]", "unstarted = sorted(lacking)",
     "test_landing_proofs.Verdict", ("test_no_command_starts_a_crate_whose_run_still_goes_on",
                                     "test_a_run_that_failed_or_does_not_count_gets_no_command_either")),
    # A run that has not ended is read as one that failed.
    ("scripts/landing_proofs.py", '"going" if not run["conclusion"] else', '"failed" if not run["conclusion"] else',
     "test_landing_proofs.Verdict", ("test_no_command_starts_a_crate_whose_run_still_goes_on",
                                     "test_the_newest_run_of_a_crate_at_the_commit_says_how_it_stands")),
    # A hand in proved code during a merge keeps the proof run of before it.
    ("scripts/review_hold.py", "if not all(only_merged(*side, read, merge) for side in sides):", "if not folders and not all(only_merged(*side, read, merge) for side in sides):",
     "test_review_hold.Merged", "test_a_hand_in_a_folder_that_the_caller_leaves_out_does_not_count"),
    # Pushes to main cancel the run in progress.
    (ANTT, "  cancel-in-progress: ${{ github.event_name == 'pull_request' }}\n",
        "  cancel-in-progress: true\n",
     "test_ci_queue", "test_main_pushes_share_one_group_and_are_never_cancelled"),
    # The closed event's group is named by the ref, which is the base branch
    # on a merge, so it never reaches the pull request's run.
    (CLOSED, "  group: antt-pr-${{ github.event.pull_request.number }}\n",
        "  group: antt-${{ github.ref }}\n",
     "test_pr_closed", "test_each_group_is_stopped"),
    # ci-ok stops reporting on a cancelled or failed run.
    (ANTT, "    name: ci-ok\n    if: always()\n", "    name: ci-ok\n",
     "test_ci_queue", "test_the_required_checks_always_report"),
    # The files of fork-changes/ are not read, so a row in one counts for nothing.
    ("scripts/fork_changes.py", '(sorted(folder.glob("*.yaml")) if folder.is_dir() else [])', "[]",
     "test_fork_changes_parts", ("test_a_row_in_a_file_of_the_folder_counts_like_a_row_of_the_list",
                                 "test_a_row_for_a_file_that_no_longer_differs_is_refused_in_the_folder_too",
                                 "test_a_reason_the_list_already_gives_is_refused_and_the_message_names_the_file",
                                 "test_a_line_the_reader_would_skip_is_refused",
                                 "test_tidy_takes_a_repeated_reason_out_of_the_file_that_said_it_second",
                                 "test_two_pull_requests_with_a_file_each_merge_where_two_that_add_to_the_list_conflict")),
    # A line of such a file that is no row is skipped in silence.
    ("scripts/fork_changes.py", "for name, part in found[1:] for m in part_problems(name, part)]",
        "for name, part in found[:0] for m in part_problems(name, part)]",
     "test_fork_changes_parts", "test_a_line_the_reader_would_skip_is_refused"),
    # A scheduled run that a person stopped is taken for a red one, so an issue opens for nothing.
    (N, 'if said == "cancelled" and S.ended_by_limit(text, jobs_of(run["id"])):', 'if said == "cancelled":',
     "test_nightly", ("test_a_cancelled_run_opens_nothing_and_closes_nothing",
                      "test_a_cancelled_run_counts_only_if_it_hit_its_time_limit",
                      "test_a_cancelled_run_is_retried_if_github_cannot_list_its_jobs")),
    # A job that its time limit ended is taken for one that a person stopped, so nobody hears of it.
    (S, "and minutes(job)[0] >= limit\n", "and minutes(job)[0] > limit\n",
     "test_nightly", ("test_a_run_its_time_limit_ended_is_red",
                      "test_a_cancelled_run_counts_only_if_it_hit_its_time_limit")),
    # Runs without an answer count as green, so a stopped run closes the issue.
    (N, "return bool(red), red", "return True, red",
     "test_nightly", "test_a_cancelled_run_opens_nothing_and_closes_nothing"),
    # A red commit is not tried again, and its skipped run closes the issue as if it were green.
    (N, 'return said != GREEN or run["head_sha"] != commit', 'return run["head_sha"] != commit',
     "test_nightly", ("test_a_new_commit_a_red_one_and_an_unknown_one_run",
                      "test_a_newer_failure_overrides_a_pass_of_the_same_commit",
                      "test_a_timeout_or_a_failed_start_overrides_a_pass",
                      "test_a_cancelled_run_counts_only_if_it_hit_its_time_limit",
                      "test_a_skipped_run_gives_no_answer")),
    # Looking only for a pass hides a newer failure of the same commit.
    (N, "if said is not None:", "if said == GREEN:",
     "test_nightly", ("test_a_newer_failure_overrides_a_pass_of_the_same_commit",
                      "test_a_timeout_or_a_failed_start_overrides_a_pass",
                      "test_a_cancelled_run_counts_only_if_it_hit_its_time_limit",
                      "test_a_skipped_run_gives_no_answer")),
    # One run cannot tell us what happened before a cancellation, or how long a job has been red.
    (N, "status=completed&per_page={READ}", "status=completed&per_page=1",
     "test_nightly", ("test_a_cancelled_run_counts_only_if_it_hit_its_time_limit",
                      "test_a_cancelled_run_is_retried_if_github_cannot_list_its_jobs",
                      "test_a_skipped_run_gives_no_answer",
                      "test_red_days_have_one_issue_and_no_comment")),
    # An unreadable job list is mistaken for a cancellation that tells us nothing.
    (N, "S.jobs_reader(read_jobs, repo)", "S.jobs_reader(api, repo)",
     "test_nightly", "test_a_cancelled_run_is_retried_if_github_cannot_list_its_jobs"),
    # A run started by hand or on another branch decides whether the daily job runs.
    (N, "event=schedule&branch=main&status=completed", "status=completed",
     "test_nightly", "test_only_completed_scheduled_runs_of_main_are_read"),
    # A workflow that the clock starts is on nobody's list.
    ("workflows/nightly.yml", "slow-kernel, ", "", "test_nightly", "test_every_workflow_that_runs_by_the_clock_is_watched"),
    # The long daily job runs whatever the question's answer is.
    ("workflows/windows-tests.yml", " && needs.ready.outputs.go != 'false')", ")",
     "test_nightly", "test_a_long_daily_job_asks_whether_it_is_needed"),
    # No answer skips the long job, and the scheduled run is green.
    ("workflows/windows-tests.yml", "needs.ready.outputs.go != 'false'", "needs.ready.outputs.go == 'true'",
     "test_nightly", "test_a_question_that_crashes_is_red_and_only_a_no_skips_the_job"),
    # A crash of the question is hidden by the program that prints its answer.
    ("workflows/crypto-proofs.yml", "        shell: bash   # with pipefail, so a crash of the question is red\n", "",
     "test_nightly", "test_a_question_that_crashes_is_red_and_only_a_no_skips_the_job"),
    # A proof of stack/ is checked by no job: its step is gone, or a change of it starts nothing.
    ("workflows/crypto-proofs.yml", '      - "stack/playground/**"\n', '      - "stack/playground/**"\n      - "!stack/http/**"\n',
     "test_crypto_proofs.EveryProof", "test_each_proof_of_the_stack_is_checked_here"),
    ("workflows/crypto-proofs.yml",
     "if: steps.compiler_state.outputs.cold != 'true' && steps.proofs.outputs.covered == ''\n        working-directory: stack/http",
     "if: false && steps.compiler_state.outputs.cold != 'true' && steps.proofs.outputs.covered == ''\n        working-directory: stack/http",
     "test_crypto_proofs.EveryProof", "test_each_proof_of_the_stack_is_checked_here"),
    ("workflows/crypto-proofs.yml", "        working-directory: stack/http\n", "",
     "test_crypto_proofs.EveryProof", "test_each_proof_of_the_stack_is_checked_here"),
    ("workflows/crypto-proofs.yml", '      - "stack/http/**"\n', "",
     "test_crypto_proofs.EveryProof", "test_each_proof_of_the_stack_is_checked_here"),
    # The same with the folder still named: no change of it starts the run, or its step proves nothing.
    ("workflows/crypto-proofs.yml", "  pull_request:\n    paths:\n", "  pull_request:\n    paths-ignore:\n",
     "test_crypto_proofs.EveryProof", "test_each_proof_of_the_stack_is_checked_here"),
    ("workflows/crypto-proofs.yml", " --jobs=3 //:head\n", " --jobs=3 --version\n",
     "test_crypto_proofs.EveryProof", "test_each_proof_of_the_stack_is_checked_here"),
    # A test that is red without any bug seems to catch each one.
    ("scripts/ci_controls.py", "        if " "red:\n", "        if False:\n",
     "test_ci_controls", "test_a_module_that_is_red_without_a_bug_catches_none"),
    # That is said, and the run is green all the same.
    ("scripts/ci_controls.py", "            return 1\n        for control, (fails, errors)", "            return 0\n        for control, (fails, errors)",
     "test_ci_controls", "test_a_module_that_is_red_without_a_bug_catches_none"),
    # A compiler is found under sources that it was not built from.
    ("scripts/compiler_key.py", 'FOLDERS = ("antt", "rattle", "x86-model")', 'FOLDERS = ("antt", "rattle")',
     "test_compiler_key.Key", "test_the_key_changes_with_a_source_and_not_with_a_page"),
    ("workflows/crypto-proofs.yml", "key: ${{ steps.sources.outputs.key }}",
     "key: compiler-Linux-${{ hashFiles('rattle/**', 'x86-model/**') }}",
     "test_compiler_key.Workflows", "test_every_compiler_in_the_cache_has_this_key"),
    # Every run saves the cache of the proofs.
    ("workflows/crypto-proofs.yml", "github.ref == 'refs/heads/main' && steps.disk", "steps.disk",
     "test_compiler_key.Workflows", "test_the_cache_of_the_proofs_is_saved_on_main_right_after_them"),
    # A push that changes antt leaves main without a compiler of its own.
    ("workflows/bootstrap.yml", '      - "antt/**"\n', "",
     "test_compiler_key.Workflows", "test_a_push_starts_the_build_for_exactly_the_sources"),
    # A unit test of a crate that fails leaves the job green.
    ("../rattle/tests/checks/run.py", "    if run.returncode:\n        raise Failure(\"", "    if run.returncode > 1:\n        raise Failure(\"",
     "test_crate_checks", "test_a_failed_function_is_named_and_fails_the_run"),
    # A script that fails leaves the job green.
    ("../rattle/tests/checks/run.py", '    if run.returncode:\n        raise Failure(f"the script', '    if run.returncode > 3:\n        raise Failure(f"the script',
     "test_crate_checks", "test_a_script_that_fails_fails_the_run"),
    # A misspelled file in a test's arguments is a test that is left out, and nobody sees it.
    ("../rattle/tests/checks/run.py", "if not graph.is_named(label):", "if False:",
     "test_crate_checks", "test_a_script_that_names_what_no_rule_makes_fails_the_run"),
    # A script that hangs leaves its programs running.
    ("../rattle/tests/checks/run.py", "output open.\n            os.killpg(run.pid, signal.SIGKILL)", "output open.\n            run.kill()",
     "test_crate_checks", "test_a_script_that_hangs_ends_with_all_that_it_started"),
    # What a script starts and leaves behind goes on until the job ends, beside the tests after it.
    ("../rattle/tests/checks/run.py", "(ProcessLookupError):\n                os.killpg(run.pid, signal.SIGKILL)", "(ProcessLookupError):\n                pass",
     "test_crate_checks", "test_what_a_script_leaves_running_ends_with_it"),
    # A thread that needs a package which another one still reads finds no crate there, and leaves its test out.
    ("../rattle/tests/checks/graph.py", "        with self.reads:\n", "        if True:\n",
     "test_crate_checks", "test_a_package_that_another_thread_reads_is_waited_for"),
    # A job that is cancelled leaves its scripts running.
    ("../rattle/tests/checks/run.py", "for group in list(RUNNING):", "for group in []:",
     "test_crate_checks", "test_a_run_that_is_stopped_ends_its_scripts_too"),
    # A test that only Bazel can run is left out, and no lane is asked for it.
    ("../rattle/tests/checks/run.py", "if linked is not None and test.label not in linked:", "if False:",
     "test_crate_checks", "test_what_no_lane_runs_fails_the_run"),
    # A compiler that prints more than it should passes an errors_test.
    ("../rattle/tests/checks/run.py", "if run.stderr != expected:", "if expected not in run.stderr:",
     "test_crate_checks", "test_a_message_with_a_line_too_many_fails_the_run"),
    # Without the computed sources, the tests of 30 crates of the compiler are left out and nobody sees it.
    ("../rattle/tests/checks/builder.py", 'raise Failure(f"its source', 'raise Unsupported(f"its source',
     "test_crate_checks", "test_a_computed_source_that_is_not_there_fails_the_run"),
    # A program is built from its source's full path, which its panics print and no expected text has.
    ("../rattle/tests/checks/builder.py", "        if root.is_relative_to(self.graph.rattle):", "        if False:",
     "test_crate_checks", "test_a_script_gets_its_programs_and_files_and_a_folder_of_its_own"),
    # The programs are built with whatever compiler is in the cache, and fail for want of a newer one.
    ("workflows/rattle-programs.yml", "          fail-on-cache-miss: true\n", "          restore-keys: compiler-Linux-\n",
     "test_compiler_key.Workflows", "test_the_programs_run_only_with_the_compiler_of_these_sources"),
    # With an empty cache the job would build from source until its time is up.
    ("scripts/bootstrap_half.py", "elif compiler.is_file():", "elif True:",
     "test_bootstrap_half.Given", "test_without_a_compiler_nothing_is_built"),
    # A compiler of a commit that is not on main is found as main's.
    ("workflows/prove-crates.yml", "      name: trial\n", "      name: key\n",
     "test_compiler_key.Workflows", "test_main_keeps_its_own_compiler_and_no_trial"),
    # A machine that died, or a crate it never reached, is not in the report.
    ("scripts/prove_crates.py", "return {crate: found.get(crate, nothing) for group in machines(crates) for crate in group}",
     "return found",
     "test_prove_crates.Report", "test_a_machine_that_died_is_listed_and_red"),
    # A run that no landing will count looks like one that it will.
    ("scripts/prove_crates.py", "if not counts(", "if False and not counts(",
     "test_prove_crates.Plan", "test_a_run_that_no_landing_counts_says_so"),
    # The proofs of another commit count.
    ("scripts/prove_crates.py", 'if file["commit"] != commit:', "if False:",
     "test_prove_crates.Report", "test_a_result_of_another_commit_is_none"),
    # A proof that Bazel never ran counts as passed.
    ("scripts/prove_crates.py", "    if status == 0:\n", "    if status not in (1, 3):\n",
     "test_prove_crates.Prove", "test_only_a_proof_that_ran_and_held_has_passed"),
    # A crate with `proved = False` is given to Bazel as if it had a theorem, and is called failed.
    ("scripts/prove_crates.py", 'if ask(bazel, workspace, crate, f"attr(proved, 0, {label})").strip():', "if False:",
     "test_prove_crates.Prove", "test_a_crate_without_proofs_is_not_called_failed"),
    # A test program beside a library counts as a second crate, so the library's proof can't start.
    ("scripts/prove_crates.py", 'if kind == "_library" or label not in run]', "]",
     "test_prove_crates.Target", "test_a_test_program_beside_a_library_is_not_the_crate"),
    # A program that stands alone is taken for a test of nothing, so its own proof can't start.
    ("scripts/prove_crates.py", 'if any(kind == "_library" for kind, _ in found):', "if True:",
     "test_prove_crates.Target", "test_a_test_program_beside_a_library_is_not_the_crate"),
    # A program is given to a theorem_test, which takes only a library, so its proof is never tried.
    ("scripts/prove_crates.py", 'if kind == "_binary":', "if False:",
     "test_prove_crates.Prove", "test_a_program_is_proved_by_its_verdict"),
    # Whatever stops Bazel before the crate's own proof is called a failed proof.
    ("scripts/prove_crates.py", "if status == 3 or re.search(", "if status in (1, 3) or re.search(",
     "test_prove_crates.Prove", "test_a_proof_that_was_not_tried_is_not_called_failed"),
    # Runs that no landing asks for hold the machines that others wait for.
    ("scripts/prove_crates.py", "if leaves_proofs_alone(commit):", "if False:",
     "test_prove_crates.Plan", ("test_a_commit_that_only_adds_comments_gets_no_machine",
                                "test_the_whole_change_of_a_forks_commit_is_looked_at")),
    # A change of code is taken for one of comments, so nobody can start its proof.
    ("scripts/prove_crates.py", 'changed = landing_proofs.with_code(files, landing_proofs.tree_of("origin/main"), landing_proofs.tree_of(merged))', "changed = []",
     "test_prove_crates.Plan", ("test_a_commit_that_only_adds_comments_gets_no_machine",
                                "test_the_whole_change_of_a_forks_commit_is_looked_at")),
    # What main got since the branch left it counts as a change of the branch.
    ("scripts/prove_crates.py", "merged = said.stdout.strip()", "merged = commit",
     "test_prove_crates.Plan", "test_the_whole_change_of_a_forks_commit_is_looked_at"),
    # Main stopped proving a crate, and a branch that the landing asks for its proof gets no run.
    ("scripts/prove_crates.py", "tree = landing_proofs.tree_of(commit)", "tree = landing_proofs.tree_of(merged)",
     "test_prove_crates.Plan", "test_the_whole_change_of_a_forks_commit_is_looked_at"),
    # A fork's commit comes without those before it, so nobody can tell what it changes, and its proof starts.
    ("scripts/prove_crates.py", 'git("fetch", "-q", "--filter=blob:none", "origin", commit)',
     'git("fetch", "-q", "--depth=1", "--filter=blob:none", "origin", commit)',
     "test_prove_crates.Plan", "test_the_whole_change_of_a_forks_commit_is_looked_at"),
    # A fork's commit writes the cache that every branch reads.
    ("scripts/prove_crates.py", "if ref == MAIN and not git(", "if False and not git(",
     "test_prove_crates.Plan", "test_a_forks_commit_never_runs_on_main"),
    # A proof run fails because GitHub says once that the repository asked too much.
    ("scripts/source_build.py", "if not left or ", "if True or ",
     "test_source_build.Ask", ("test_a_repository_that_asked_too_much_waits_and_asks_again",
                               "test_another_refusal_is_not_waited_out_and_the_wait_ends")),
    # A file that a fork's pull request made is taken for the commit's compiler.
    ("scripts/source_build.py", "if not own or run", "if run",
     "test_source_build.Find", "test_a_run_that_does_not_count_is_passed_over"),
    # The compiler that was found is built over by the last one's.
    ("workflows/last-compiler.yml", "        if: steps.source.outputs.run == ''\n", "",
     "test_source_build.Workflow", "test_the_cache_and_the_build_are_only_for_a_commit_without_one"),
    # The owned reason of a file is dropped again, so a first-time contributor's CI run is approved
    # for a workflow or another owned path.
    (G, 'reasons |= r & {"owned", "mode", "binary", "invisible", "opaque", "path", "size"}',
        'reasons |= r & {"mode", "binary", "invisible", "opaque", "path", "size"}',
     "test_automerge_gate", ("test_ci_approval_refused_for_a_workflow_edit",
                             "test_ci_approval_refused_for_every_owned_path")),
    # A row that names a class after its module is left out when the module is asked for.
    ("scripts/ci_controls.py", "return [row for row in controls if module_of(row)" " in words]", "return [row for row in controls if row[3] in words]",
     "test_ci_controls", "test_the_named_modules_get_their_controls_no_name_gets_all_and_the_word_none_gets_none"),
    # A run for no module says nothing of it: "0 of 0 caught" reads like a run that planted its bugs.
    ("scripts/ci_controls.py", "    controls = asked(controls, argv)\n    if not " "controls:", "    controls = asked(controls, argv)\n    if False:",
     "test_ci_controls", "test_a_run_for_no_module_plants_nothing_and_passes"),
    # The scope takes a file for outside the copy that the copy holds: its change plants no bug.
    ("scripts/ci_controls.py", "return path.startswith(WORLD_FOLDERS) or path in " "WORLD_FILES or", "return path.startswith(WORLD_FOLDERS) or",
     "test_ci_controls", ("test_the_copy_of_a_control_holds_no_file_that_the_scope_does_not_know",
                          "test_every_planted_bug_is_in_a_file_of_the_copy_and_names_a_module_that_is_there")),
    # A row for one file names every file that begins like it; then it is no longer known what a module reads.
    (REPO_TESTS, 'row == "*" or path ' '== row or', 'row == "*" or path.startswith(row) or',
     "test_repo_tests", "test_a_row_for_a_file_names_that_file_alone"),
    # Planted bugs run for a file that their copy does not hold: every page of docs/ plants bugs again.
    (REPO_TESTS, "tests_for([f for f in files " "if in_world(f)], known, reads)", "tests_for(files, known, reads)",
     "test_repo_tests", ("test_planted_bugs_run_only_for_a_change_inside_their_copy",
                         "test_a_page_of_docs_runs_the_few_modules_that_read_the_whole_tree_and_no_planted_bug")),
    # No changed file is said with no word, and no word runs everything.
    (REPO_TESTS, '" ".join(found) ' 'or NONE', '" ".join(found)',
     "test_repo_tests", ("test_no_change_at_all_is_said_with_a_word",
                         "test_a_page_of_docs_runs_the_few_modules_that_read_the_whole_tree_and_no_planted_bug")),
    # What a module reads is no longer held against READS: a new read goes unnamed and its change runs no test.
    (REPO_TESTS, "        elif " "passed:\n            extra = unnamed(", "        elif False:\n            extra = unnamed(",
     "test_repo_tests", ("test_a_file_that_no_row_names_fails_the_module_and_is_named",
                         "test_a_folder_that_is_listed_needs_a_row_for_all_of_it",
                         "test_a_python_that_the_module_starts_is_watched_too",
                         "test_a_program_is_seen_by_its_words_and_by_the_folder_it_starts_in")),
    # A file of helpers named like a test passes with no test in it.
    (REPO_TESTS, 'if "\\nRan 0 tests in " ' 'in f"\\n{said}":', "if False:",
     "test_repo_tests", "test_a_module_without_a_test_has_not_passed"),
    # The word none is taken for a module, and no word for none.
    (REPO_TESTS, "asked = [] if argv[1:] == [NONE] " "else argv[1:] or known", "asked = argv[1:]",
     "test_repo_tests", ("test_no_name_runs_every_module_and_the_word_none_runs_none",
                         "test_a_failed_module_and_a_name_of_no_module_are_no_pass")),
    # One module waits for the one before it again.
    (REPO_TESTS, "with ThreadPoolExecutor(" "AT_ONCE) as pool:", "with ThreadPoolExecutor(1) as pool:",
     "test_repo_tests", "test_modules_run_side_by_side_and_are_told_in_order"),
    # The job that reads what changed no longer asks which unit tests it runs: the repo checks get no word
    # and run everything again, 13 to 18 minutes on every pull request.
    (ANTT, """            printf '%s\\n' "$files" | python3 -B .github/scripts/repo_tests.py """ """scope\n""", "",
     "test_repo_tests", "test_the_scope_is_asked_for_what_changed_and_for_a_whole_run"),
    # The repo checks job runs every module whatever the scope says.
    (ANTT, "          python3 -B .github/scripts/repo_tests.py run " "$MODULES\n", "          python3 -B .github/scripts/repo_tests.py run\n",
     "test_repo_tests", "test_the_repo_checks_job_runs_what_the_scope_names"),
    # A whole run asks for the stack's scope alone; the unit tests get no word. (Seen by the run of the step itself.)
    (ANTT, "echo stack=true; python3 -B .github/scripts/repo_tests.py scope " "--all; }", "echo stack=true; }",
     "test_ci_queue.WhatAPushToMainStarts", "test_the_unit_tests_of_the_repo_checks_are_scoped_by_the_files_of_the_change"),
    # Each bug runs all tests of its module again, and the job outgrows its time.
    ("scripts/ci_controls.py", "return [module] if wanted " "else found", "return [module]",
     "test_ci_controls", "test_a_planted_bug_runs_the_classes_of_its_tests"),
    # A test that is in no class of the file is taken for one that passes.
    ("scripts/ci_controls.py", "return [module] if wanted " "else found", "return found",
     "test_ci_controls", "test_a_planted_bug_runs_the_classes_of_its_tests"),
    # One control waits for the one before it again, and the job outgrows its time.
    ("scripts/ci_controls.py", "AT_ONCE = 4" "  #", "AT_ONCE = 1  #",
     "test_ci_controls", "test_controls_run_beside_each_other_and_are_told_in_order"),
    # An error in another folder of the same name is taken for the planted file, and dropped.
    ("scripts/model_checks.py",
     "    found = {posixpath.normpath(f) for f in ERROR.findall(said)}\n"
     "    return sorted(f for f in found if f != planted)",
     "    found = {posixpath.basename(f) for f in ERROR.findall(said)}\n"
     "    return sorted(f for f in found if not f.endswith(planted) and not planted.endswith(f))",
     "test_model_checks", "test_an_error_in_another_folder_with_the_same_name_is_seen"),
    # A pull request assigned to a person counts as one of their open claims.
    ("scripts/claim.py", 'if item.get("pull_request") is None and', 'if',
     "test_claim", "test_open_claims_counts_only_open_claimed_issues_for_the_person"),
    # Scoring a review bot (tools/maintainer/review-score).
    # The findings in a renamed file's old text are refused, and the whole review with them.
    ("../tools/maintainer/review-score/make_real.py", 'file.get("previous_filename", name)', "name",
     "test_review_score", "test_a_renamed_file_has_its_old_name_on_main"),
    # The hashes of the files stay in the diff, and lead a reviewer to the pull request.
    ("../tools/maintainer/review-score/make_real.py", r'return re.sub(r"(?m)^index [0-9a-f]+\.\.[0-9a-f]+( \d+)?\n", "", diff)', "return diff",
     "test_review_score", "test_a_case"),
    # A head that nobody merged, or one from before the repair, passes for a clean one.
    ("../tools/maintainer/review-score/make_real.py", 'if not defects and not (pull["merged_at"] and pull["head"]["sha"] == head):', 'if not defects and not pull["merged_at"]:',
     "test_review_score", "test_wrong_entries"),
    # A repair that also renames the file isn't taken for one.
    ("../tools/maintainer/review-score/make_real.py", 'for name in ("filename", "previous_filename")}', 'for name in ("filename",)}',
     "test_review_score", "test_a_repair_may_rename_the_file"),
    # The answers are written among the cases that a reviewer gets.
    ("../tools/maintainer/review-score/make_cases.py", "if os.path.commonpath([out, answers]) in (out, answers):", "if False:",
     "test_review_score", "test_the_answers_stay_apart"),
    # The answers of one set are taken for those of another.
    ("../tools/maintainer/review-score/score.py", 'if about.get("set") != check_form.set_of(args.cases, answers):', "if False:",
     "test_review_score", "test_from_a_set_to_a_score"),
    # The name of a set leaves out what its cases show.
    ("../tools/maintainer/review-score/check_form.py", 'for file in (f"check/{case}.json", f"review/{case}.md"):', 'for file in (f"check/{case}.json",):',
     "test_review_score", "test_from_a_set_to_a_score"),
    # A folder counts as a file of a few lines.
    ("../tools/maintainer/review-score/make_real.py", 'if accept.endswith("raw") and got[0] == "application/json":', "if False:",
     "test_review_score", "test_a_folder_has_no_lines"),
    # Two rows for one file make it count twice.
    ("../tools/maintainer/review-score/make_cases.py", """if any(item["file"] == f"stack/{entry[0]}" for item in pool):""", "if False:",
     "test_review_score", "test_a_file_has_one_row_in_the_pool"),
    # A review of another commit counts.
    ("../tools/maintainer/review-score/check_form.py", "if review.commit and review.commit != head:", "if False:",
     "test_review_score", ("test_commit", "test_the_form_with_nothing_in_it", "test_wrong_forms_earn_nothing")),
    # A review that names every line finds every defect.
    ("../tools/maintainer/review-score/score.py", "if is_near(finding, places) and not flood:", "if is_near(finding, places):",
     "test_review_score", "test_a_review_that_names_every_line"),
    # A judge's reply to one finding counts for another.
    ("../tools/maintainer/review-score/score.py", "json.dumps(pair, sort_keys=True)", "json.dumps(bug, sort_keys=True)",
     "test_review_score", "test_a_reply_doesnt_fit_another_text"),
    # A defect that a reviewer would let through counts as found blocking.
    ("../tools/maintainer/review-score/score.py", "blocks, own = finding.section == check_form.BLOCKS, []", "blocks, own = True, []",
     "test_review_score", ("test_a_broken_form_does_not_look_like_few_false_alarms", "test_findings_on_a_clean_case", "test_found_as_blocking")),
]


def apply(base, rel, old, new):
    path = base / ".github" / rel
    try:
        path.write_text(subjects.replace_once(path.read_text(), old, new, rel))
    except ValueError as error:
        raise SystemExit(f"ci-controls: {error}; repair the control") from None


RESULT = re.compile(r"^(FAIL|ERROR): (\w+) \(", re.M)


# What a control's copy of the repository holds: these folders and files, every Python file of stack/, and the
# Node.js tests of its crates (test_check.py asks that each command which names test files finds one).
# A control can read nothing else, so a change to anything else turns none of them (repo_tests.py scope).
WORLD_FOLDERS = (
    ".github/",
    "docs/templates/",        # root_yaml.py reads with its reader
    "rattle/tests/checks/",   # test_crate_checks.py runs it
    "tools/maintainer/",      # test_land_pr.py runs the landing script
)
WORLD_FILES = (
    "GC.yaml",        # ci_queue.py reads its limits there
    "MAINTAINERS",    # pr_box.py asks who is a core maintainer
    "MISTAKES.yaml",  # test_mistakes.py reads the real file
    "AGENTS.md",      # test_check_branch.py reads the rules for maintainers
    "CONTRIBUTING.yaml",  # test_claim.py compares its limits with those of AGENTS.md
    "LICENSE",  # test_trusted_base.py asks that its text is the whole of Apache 2.0
    "stack/test.sh", "stack/compiler.sh", "stack/reach.sh", "stack/rattle.sh",  # stack_scope.py, test_stack_controls.py and test_rustc_uses.py read them
    "stack/ui-web/examples/settings.rt",  # test_stack_browser.py plants its bug there
    "tools/check.py",  # test_check.py and test_tracked_binaries.py read it
)


NODE_TEST = re.compile(r"stack/[^/]+/test_[^/]+\.mjs")
WORKSPACE = re.compile(r"stack/[^/]+/MODULE\.bazel")  # test_crypto_proofs.py asks that each such folder is checked
PTX_LINK = re.compile(r"stack/[^/]+/src/[^/]+\.ptx")  # test_stack_scope.py reads where each of these links points
OWN_LIST = re.compile(r"stack/[^/]+/controls\.txt")  # stack/controls.py reads the rows that a crate keeps beside its code


def in_world(path):
    """Whether a control's copy holds the file of this path in the repository."""
    return path.startswith(WORLD_FOLDERS) or path in WORLD_FILES or (
        path.startswith("stack/") and path.endswith(".py")) or bool(
            NODE_TEST.fullmatch(path) or WORKSPACE.fullmatch(path) or PTX_LINK.fullmatch(path) or OWN_LIST.fullmatch(path))


def world(base, root=ROOT):
    """Makes the copy in the folder base: every file of root that in_world names, and no other."""
    root = pathlib.Path(root)
    for folder in WORLD_FOLDERS:
        subjects.copy_tree(root / folder, base / folder, ("__pycache__",))
    for source in [root / name for name in WORLD_FILES] + sorted(
            [*(root / "stack").rglob("*.py"), *(root / "stack").glob("*/test_*.mjs"), *(root / "stack").glob("*/MODULE.bazel"), *(root / "stack").glob("*/controls.txt"),
             *(root / "stack").glob("*/src/*.ptx")]):
        copy = base / source.relative_to(root)
        copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, copy, follow_symlinks=source.suffix != ".ptx")


def classes_of(module, test, scripts=ROOT / ".github/scripts"):
    """The classes of a module that hold the named tests, as MODULE.CLASS, or the module itself if a name is in none.

    A planted bug runs only these. With each bug the whole module ran, and the 29 bugs of test_stack_controls.py took
    half of the 20 minutes that the job has (1 January 2027)."""
    if "." in module:
        return [module]
    found, wanted = [], set.union(*named(test))
    for node in ast.parse((scripts / f"{module}.py").read_text("utf-8")).body:
        held = {it.name for it in node.body if isinstance(it, ast.FunctionDef)} & wanted if isinstance(node, ast.ClassDef) else ()
        if held:
            found.append(f"{module}.{node.name}")
            wanted -= held
    return [module] if wanted else found


def run(control):
    rel, old, new, module, test = control
    return tested(module, lambda base: apply(base, rel, old, new), classes_of(module, test))


def tested(module, plant=lambda base: None, parts=None):
    """The verdict on a module's tests, or on those of some of its classes, in a copy of its own, which plant may change first."""
    with tempfile.TemporaryDirectory(prefix="ci-controls-") as tmp:
        base = pathlib.Path(tmp)
        world(base)
        plant(base)
        out = subprocess.run(
            [sys.executable, "-B", "-m", "unittest", *(parts or [module])],
            cwd=base / ".github" / "scripts", capture_output=True, text=True, timeout=600,
        )
    return verdict(module, out)


def verdict(module, out):
    """The tests of module that failed and those that errored, from the finished process out.

    Tests that something ended from outside, such as a Mac short of memory,
    say nothing about any planted bug, so the script stops there.
    """
    if out.returncode < 0:
        raise SystemExit(f"ci-controls: {module} was ended from outside by signal {-out.returncode}, "
                         "so this run says nothing about the planted bugs; run it again")
    found = RESULT.findall(out.stderr)
    fails = {name for what, name in found if what == "FAIL"}
    errors = {name for what, name in found if what == "ERROR"}
    if out.returncode != 0 and not found:
        errors = {"(the module did not run: " + (out.stderr.strip().splitlines() or ["?"])[-1] + ")"}
    return fails, errors


def named(test):
    """The tests that have to fail with a planted bug, and those that may fail too: they have a "?" in front."""
    test = test if isinstance(test, tuple) else (test,)
    return {name for name in test if name[0] != "?"}, {name[1:] for name in test if name[0] == "?"}


def names(test):
    return "+".join(test) if isinstance(test, tuple) else test


def module_of(control):
    """The test module of a control, without the class that some rows name after it."""
    return control[3].split(".")[0]


def asked(controls, words):
    """The controls of the named modules: all of them with no name, none for the one word "none"."""
    if not words:
        return controls
    known = {module_of(row) for row in controls} | {path.stem for path in (ROOT / ".github/scripts").glob("test_*.py")}
    unknown = sorted(set(words) - known - {"none"})
    if unknown or ("none" in words and len(words) > 1):
        raise SystemExit(f"ci-controls: {' '.join(words)} names no test module, or more than none: {', '.join(unknown) or 'none'}")
    return [row for row in controls if module_of(row) in words]


def stack_rows(text):
    """The rows of CONTROLS in stack/controls.py, which is read and never run: a row may only hold text, tuples and
    the names of tuples that stand above it."""
    known = {}

    def value(node):
        if isinstance(node, ast.Name) and node.id in known:
            return known[node.id]
        if isinstance(node, ast.Tuple):
            parts = []
            for one in node.elts:
                parts.extend(value(one.value) if isinstance(one, ast.Starred) else [value(one)])
            return tuple(parts)
        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
            return value(node.left) + value(node.right)
        return ast.literal_eval(node)

    for node in ast.parse(text).body:
        if not (isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name)):
            continue
        if node.targets[0].id == "CONTROLS":
            return [value(row) for row in node.value.elts]
        if isinstance(node.value, ast.Tuple):
            known[node.targets[0].id] = value(node.value)
    return []


def stack_slips(root=ROOT):
    """What no longer fits between the planted bugs of stack/ and its files. A run of the bugs finds the same, but
    takes an hour, and a landing waits for it."""
    stack, slips, texts, tests = root / "stack", [], {}, {}
    rows = stack_rows((stack / "controls.py").read_text("utf-8"))
    for path in sorted(stack.glob("*/controls.txt")):  # (what a crate keeps beside its code; controls.py reads it alike)
        own = ast.literal_eval(f"[\n{path.read_text('utf-8')}\n]")
        fits = [isinstance(row, tuple) and len(row) == 5 and row[0] == path.parent.name
                and isinstance(row[4], (str, tuple)) and all(isinstance(text, str) for text in (*row[:4], *row[4])) for row in own]
        slips += [f"stack/{path.parent.name}/controls.txt has a row that is not one of this crate: {str(row)[:100]}"
                  for row, fit in zip(own, fits) if not fit]
        rows = rows + [row for row, fit in zip(own, fits) if fit]
    for crate, path, old, _, named in subjects.some("ci-controls", "planted bugs of the stack", rows):
        if path not in texts:
            texts[path] = (stack / path).read_text("utf-8") if (stack / path).is_file() else ""
        found = texts[path].count(old)
        if found != 1:
            slips.append(f"stack/{path} has this text {found} times, not once: {old.strip()[:100]!r}")
        if crate not in tests:
            tests[crate] = {name for kind in ("*.rt", "*.rs") for file in (stack / crate).rglob(kind)
                            for name in re.findall(r"\bfn\s+(\w+)", file.read_text("utf-8"))}
        named = (named,) if isinstance(named, str) else named
        if all(name.startswith("?") for name in named):  # (controls.py would take it for one that waits for Rattle)
            slips.append(f"a planted bug of stack/{path} names no test that has to fail: {old.strip()[:100]!r}")
        for name in named:
            name = name.removeprefix("?")
            if name.split("::")[-1] not in tests[crate]:
                slips.append(f"stack/{crate} has no test {name}, which a planted bug of {path} names")
            elif "tests::" in name:
                slips.append(f"a planted bug of stack/{path} names {name}: a failure is told without its module of tests")
    return slips


def main(argv):
    if "--stack" in argv:
        slips = stack_slips()
        print("\n".join(f"stack/controls.py: {slip}" for slip in slips) or "stack/controls.py: every planted bug fits")
        return 1 if slips else 0
    controls = subjects.some("ci-controls", "planted faults (rows of CONTROLS)", CONTROLS)
    if "--list" in argv:
        for rel, _, _, module, test in CONTROLS:
            print(f"{rel}: {module}.{names(test)}")
        return 0
    controls = asked(controls, argv)
    if not controls:
        print("ci-controls: the change touches nothing that a planted bug of these modules reads; none run")
        return 0
    bad = 0
    pool = concurrent.futures.ThreadPoolExecutor(AT_ONCE)
    try:
        modules = sorted({control[3] for control in controls})
        red = {module: fails | errors for module, (fails, errors) in zip(modules, pool.map(tested, modules)) if fails or errors}
        for module, said in red.items():
            print(f"RED     {module}: {sorted(said)} without any planted bug, so its planted bugs say nothing", flush=True)
        if red:
            return 1
        for control, (fails, errors) in zip(controls, pool.map(run, controls)):
            rel, _, _, module, test = control
            want, may = named(test)
            if want and want <= fails <= want | may and not errors:
                print(f"caught  {module}.{names(test)}", flush=True)
                continue
            bad += 1
            why = "no test failed" if not fails and not errors else \
                f"failed {sorted(fails)}, errored {sorted(errors)}"
            print(f"MISSED  {module}.{names(test)} ({rel}): {why}", flush=True)
    finally:
        pool.shutdown(cancel_futures=True)  # after an error no other control starts
    print(f"ci-controls: {len(controls) - bad} of {len(controls)} caught")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
