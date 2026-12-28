@echo off
rem Copyright 2026 Open Rattle contributors
rem SPDX-License-Identifier: Apache-2.0
rem run.cmd FOLDER: runs each NAME.exe of FOLDER that build.sh wrote, and prints for each its standard output and error and its
rem exit code, as `cmd` prints it. The text, with its carriage returns removed, is expected.txt. The exit codes are Windows' own:
rem panic -1073741795 is 0xC000001D (the panic's `ud2`), overflow -2147483645 is 0x80000003 (the stack check's `int3`).
setlocal enabledelayedexpansion
for %%p in (pointer self_call nested thread system panic overflow overflow_small) do (
  echo == %%p
  "%~1\%%p.exe" 2>&1
  echo exit=!errorlevel!
)
rem Ctrl+C goes to every program on the console, so ctrl.exe gets one of its own, and says its result with its exit code.
echo == ctrl
start "" /wait "%~1\ctrl.exe"
echo exit=!errorlevel!
