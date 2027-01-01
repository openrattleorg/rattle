# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# check.ps1: builds src\main.rt with the Windows package, runs it and compares what it prints with expected.txt. With -Rustc it
# also builds it with that rustc and compares that with rust.txt, to see whether the list still holds for a newer Rust.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File check.ps1 -Package DIR [-Rustc rustc] [-Work DIR]
#
# DIR is the unpacked package (rattle.exe, build.cmd and std\). It prints each line that differs. The exit code is 0 if none does,
# 1 if one does, 2 if a program did not build or did not end.
param(
    [Parameter(Mandatory = $true)][string]$Package,
    [string]$Rustc = '',
    [string]$Work = '.\work'
)
$ErrorActionPreference = 'Continue'
$pkg = (Resolve-Path $Package).Path
$work = (New-Item -ItemType Directory -Force -Path (Join-Path $Work ([IO.Path]::GetRandomFileName()))).FullName

function Get-Lines([string]$Path) { , [IO.File]::ReadAllText($Path).Replace("`r`n", "`n").TrimEnd("`n").Split("`n") }

# Runs $work\$Name.exe and compares it with the file $Expected. Returns the exit code of this script for it.
function Test-Program([string]$Name, [string]$Expected, [string]$Built) {
    $exe = "$work\$Name.exe"
    if (-not (Test-Path $exe)) { Write-Host $Built; Write-Host "${Name}: did not build"; return 2 }
    $run = Start-Process -FilePath $exe -RedirectStandardOutput "$work\$Name.txt" -RedirectStandardError "$work\$Name.err" -NoNewWindow -PassThru
    $null = $run.Handle   # (without it, ExitCode stays empty)
    if (-not $run.WaitForExit(120000)) { $run.Kill(); Write-Host "${Name}: did not end in 120 seconds"; return 2 }
    $want = Get-Lines "$PSScriptRoot\$Expected"
    $got = Get-Lines "$work\$Name.txt"
    $same = 0; $total = [Math]::Max($want.Length, $got.Length)
    for ($i = 0; $i -lt $total; $i++) {
        $a = if ($i -lt $want.Length) { $want[$i] } else { '<missing>' }
        $b = if ($i -lt $got.Length) { $got[$i] } else { '<missing>' }
        # (`-ceq` leaves out U+FFFD and zero characters, so `x` and U+FFFD would be `x`)
        if ([string]::Equals($a, $b, 'Ordinal')) { $same++ } else { Write-Host "$Expected line $($i + 1)`n  expected: $a`n  printed:  $b" }
    }
    if ($run.ExitCode -ne 0) { Write-Host "exit code $($run.ExitCode); standard error:"; Get-Content "$work\$Name.err" | Select-Object -First 5 | Write-Host }
    Write-Host "${Name}: $same of $total lines as in $Expected"
    if ($same -eq $total -and $run.ExitCode -eq 0) { return 0 } else { return 1 }
}

$built = & cmd /c ('"{0}\build.cmd" "{1}\src\main.rt" "{2}\rattle.exe" 2>&1' -f $pkg, $PSScriptRoot, $work) | Out-String
$code = Test-Program 'rattle' 'expected.txt' $built
if ($Rustc) {
    # rustc doesn't know the line that names the dialect, so it gets the program without it
    $text = [IO.File]::ReadAllText("$PSScriptRoot\src\main.rt").Replace('#![dialect(Rust)]', '')
    [IO.File]::WriteAllText("$work\main.rs", $text)
    $built = & cmd /c ('"{0}" --edition 2024 "{1}\main.rs" -o "{1}\rust.exe" 2>&1' -f $Rustc, $work) | Out-String
    $code = [Math]::Max($code, (Test-Program 'rust' 'rust.txt' $built))
}
exit $code
