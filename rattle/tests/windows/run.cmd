@echo off
rem Copyright 2026 Open Rattle contributors
rem SPDX-License-Identifier: Apache-2.0
rem run.cmd FOLDER: runs each NAME.exe of FOLDER that build.sh wrote, and prints for each its standard output and error and its exit
rem code, as `cmd` prints it. The text, with its carriage returns removed, is expected.txt. The exit codes are Windows' own:
rem panic -1073741795 is 0xC000001D (the panic's `ud2`), overflow -2147483645 is 0x80000003 (the stack check's `int3`, which is not
rem the 0xC00000FD of a real stack overflow).
setlocal enabledelayedexpansion
for %%p in (exit_code hello heap panic overflow memory unmap_parts exact threads pingpong exit_threads overflow_thread threadlocals park_timeout main_threads stack_size small_stack) do (
  echo == %%p
  "%~1\%%p.exe" 2>&1
  echo exit=!errorlevel!
)
