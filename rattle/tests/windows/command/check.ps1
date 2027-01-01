# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# check.ps1: builds src\main.rt with the Windows package and runs it on Windows. The program starts itself as its child, so that
# what each child received is seen exactly (arguments with quotes, spaces, %, ^, trailing backslashes and Unicode; .cmd and .bat
# files; a program found in the current folder; pipes that fill; exit codes; a missing program; a child that outlives its
# parent). expected.txt is what Rust's own std printed for the same source on the same machine (rustc 1.99.0-nightly).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File check.ps1 -Package DIR [-Work DIR]
#
# lists\main.rt is a second program, which passes random argument lists on; lists\expected.txt is what Rust printed for it.
#
# DIR is the unpacked package (rattle.exe, build.cmd and std\). Prints the lines that differ and, for each program, `command: N of
# M lines as Rust prints them`. The exit code is 0 if all are, 1 if a line differs, 2 if a program did not build or did not end.
param(
    [Parameter(Mandatory = $true)][string]$Package,
    [string]$Work = '.\work'
)
$ErrorActionPreference = 'Continue'
$pkg = (Resolve-Path $Package).Path
$work = (New-Item -ItemType Directory -Force -Path (Join-Path $Work ([IO.Path]::GetRandomFileName()))).FullName
$failed = 0
# name, source, expected output
foreach ($test in @(@('command', 'src\main.rt', 'expected.txt'), @('lists', 'lists\main.rt', 'lists\expected.txt'))) {
    $name = $test[0]
    $exe = "$work\$name.exe"
    $built = & cmd /c ('"{0}\build.cmd" "{1}\{2}" "{3}" 2>&1' -f $pkg, $PSScriptRoot, $test[1], $exe) | Out-String
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $exe)) { $built; "${name}: did not build"; $failed = 2; continue }
    $run = Start-Process -FilePath $exe -WorkingDirectory $work -RedirectStandardOutput "$work\$name.out" -RedirectStandardError "$work\$name.err" -NoNewWindow -PassThru
    $null = $run.Handle   # (without it, ExitCode stays empty)
    if (-not $run.WaitForExit(120000)) { $run.Kill(); "${name}: the program did not end in 120 seconds"; $failed = 2; continue }
    $want = [IO.File]::ReadAllText("$PSScriptRoot\$($test[2])").Replace("`r`n", "`n").TrimEnd("`n").Split("`n")
    $got = [IO.File]::ReadAllText("$work\$name.out").Replace("`r`n", "`n").TrimEnd("`n").Split("`n")
    $same = 0; $total = [Math]::Max($want.Length, $got.Length)
    for ($i = 0; $i -lt $total; $i++) {
        $a = if ($i -lt $want.Length) { $want[$i] } else { '<missing>' }
        $b = if ($i -lt $got.Length) { $got[$i] } else { '<missing>' }
        # (`-ceq` leaves out U+FFFD and zero characters, so `x` and U+FFFD would be `x`)
        if ([string]::Equals($a, $b, 'Ordinal')) { $same++ } else { "line $($i + 1)`n  rust: $a`n  ours: $b" }
    }
    if ($run.ExitCode -ne 0) { "exit code $($run.ExitCode); standard error:"; Get-Content "$work\$name.err" | Select-Object -First 5 }
    "${name}: $same of $total lines as Rust prints them"
    if (($same -ne $total -or $run.ExitCode -ne 0) -and $failed -eq 0) { $failed = 1 }
}
exit $failed
