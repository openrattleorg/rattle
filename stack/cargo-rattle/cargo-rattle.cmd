@echo off
rem Copyright 2026 Open Rattle contributors
rem SPDX-License-Identifier: Apache-2.0
rem cargo-rattle.cmd: runs the Python program beside it from a Command Prompt, as `cargo-rattle new hello`.
rem (`cargo rattle ...` cannot start it: Cargo finds no .cmd.)
rem
rem Python is looked for in `python\` beside this file, then py.exe, then python.exe, in the folders of PATH
rem only. `where` and a bare name also look in the current folder first, which would let a project that
rem you have cloned supply the program: a program under the current folder is not taken.
setlocal
set "HERE=%~dp0"
if exist "%HERE%python\python.exe" (
  "%HERE%python\python.exe" "%HERE%cargo-rattle" %*
  exit /b %ERRORLEVEL%
)
set "PY="
for %%P in (py.exe) do set "PY=%%~$PATH:P"
if defined PY call set "UNDER=%%PY:%CD%\=%%"
if defined PY if /i not "%UNDER%"=="%PY%" set "PY="
if defined PY (
  "%PY%" -3 "%HERE%cargo-rattle" %*
  exit /b %ERRORLEVEL%
)
set "PY="
for %%P in (python.exe) do set "PY=%%~$PATH:P"
if defined PY call set "UNDER=%%PY:%CD%\=%%"
if defined PY if /i not "%UNDER%"=="%PY%" set "PY="
if defined PY (
  "%PY%" "%HERE%cargo-rattle" %*
  exit /b %ERRORLEVEL%
)
echo cargo-rattle: this needs Python 3.11 or later: install it from https://www.python.org/downloads/ 1>&2
exit /b 1
