@echo off
rem Copyright 2026 Open Rattle contributors
rem SPDX-License-Identifier: Apache-2.0
rem run.cmd FOLDER: runs each NAME.exe of FOLDER that build.sh wrote, in a console of its own, and prints its exit code. The
rem programs send themselves Ctrl+Break, which goes to every program on the console, so each gets a console with `start /wait`
rem (`/wait` gives the exit code back) and says its result with the code. The text, with its carriage returns removed, is
rem expected.txt.
setlocal enabledelayedexpansion
for %%p in (quit unsubscribed) do (
  echo == %%p
  start "" /wait "%~1\%%p.exe"
  echo exit=!errorlevel!
)
