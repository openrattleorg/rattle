@echo off
rem Copyright 2026 Open Rattle contributors
rem SPDX-License-Identifier: Apache-2.0
rem run.cmd FOLDER: runs each NAME.exe of FOLDER that build.sh wrote, in a scratch folder of its own that it is given as its argument,
rem and prints for each its standard output and error and its exit code. The text, with its carriage returns removed, is expected.txt.
setlocal enabledelayedexpansion
for %%p in (clone copy dups access socket_clone main_name main_clause first_asked unnamed_panic locked socket_file pipes deep_name canonicalize child_folder console) do (
  echo == %%p
  set "scratch=%TEMP%\gaps-%%p"
  if exist "!scratch!" rmdir /s /q "!scratch!"
  mkdir "!scratch!"
  "%~1\%%p.exe" "!scratch!" 2>&1
  echo exit=!errorlevel!
)
