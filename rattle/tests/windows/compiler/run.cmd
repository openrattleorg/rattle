@echo off
rem Runs compiler_check.ps1 with Windows PowerShell 5.1. Arguments are passed on: run.cmd -Build C:\x\build\windows -Reference C:\x\reference
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0compiler_check.ps1" %*
exit /b %ERRORLEVEL%
