# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
# shellcheck shell=bash
#
# What a run builds of the crates of stack/: test.sh (rustc) and rattle.sh (Rattle) both read this file with
# `source`, so the two make one choice. They give it CRATES (the rows "folder:crate_name:dependencies" in build
# order) and want (the folders named on the command line, with a space on each side of every one).
#
# controls.py tests one planted change at a time, with a clean build to take from:
#   STACK_REUSE=DIR      take a library from DIR, a clean build, unless its
#                        folder is STACK_DIRTY or it depends on a rebuilt one
#   STACK_DIRTY=FOLDER   the folder that holds the change

# needed_crates: the crates that the named ones are built from, by name: they, and, walking back through the
# list, whatever each of them uses.
needed_crates() {
  local needed=" " i folder name deps
  for ((i = ${#CRATES[@]} - 1; i >= 0; i--)); do
    IFS=: read -r folder name deps <<< "${CRATES[i]}"
    if [[ $want == *" $folder "* || $needed == *" $name "* ]]; then
      needed+="$name ${deps//,/ } "
    fi
  done
  echo "$needed"
}

# must_rebuild SCRIPT FOLDER NAME DEPS, called for each crate in build order: whether its library is built in this
# run. Without STACK_REUSE every library is; with it, only those the change reaches, and status 1 says to take
# this one from the clean build. A crate named on the command line must be rebuilt: when the change cannot reach
# it, the run ends here instead of testing the clean code.
rebuilt=" "
must_rebuild() {
  local script=$1 folder=$2 name=$3 deps=$4 dep stale=
  if [ -z "${STACK_REUSE:-}" ] || [ "$folder" = "${STACK_DIRTY:-}" ]; then
    stale=1
  fi
  for dep in ${deps//,/ }; do
    if [[ $rebuilt == *" $dep "* ]]; then
      stale=1
    fi
  done
  if [ -n "$stale" ]; then
    rebuilt+="$name "
    return 0
  fi
  if [[ $want == *" $folder "* ]]; then
    printf '%s: STACK_DIRTY=%q does not reach %s, so its tests would run on the clean code\n' "$script" "${STACK_DIRTY:-}" "$folder" >&2
    exit 2
  fi
  return 1
}
