@echo off
rem Copyright 2026 Open Rattle contributors
rem SPDX-License-Identifier: Apache-2.0
rem run.cmd FOLDER: runs each NAME.exe of FOLDER that build.sh wrote, and prints for each its standard output and
rem error and its exit code, as `cmd` prints it. First it asks Windows whether each function of the closed list is
rem exported by its DLL (imports.txt, which build.sh wrote, and exports.ps1). The text, with its carriage returns
rem removed, is expected.txt.
setlocal enabledelayedexpansion
echo == exports
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0exports.ps1" "%~1\imports.txt"
echo exit=!errorlevel!
for %%p in (each_dll args std_use unused pointer table declared_unknown system) do (
  echo == %%p
  "%~1\%%p.exe" 2>&1
  echo exit=!errorlevel!
)
