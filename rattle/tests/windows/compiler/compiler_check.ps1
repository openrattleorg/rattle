# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# compiler_check.ps1: tests rattle.exe on Windows against what the Linux compiler made. Windows PowerShell 5.1.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File compiler_check.ps1 [-Build DIR] [-Reference DIR] [-Work DIR] [-Plant NAME]
#
# DIR of -Build holds rattle.exe, rattle_host.dll and std\ (what bootstrap/windows.sh writes in build/windows). DIR of -Reference is
# what reference.sh wrote on Linux. Each step prints one line. The exit code is the number of the first step that failed, 0 if none.
# Each run keeps its results in a fresh directory under -Work.
# -Plant NAME breaks the test on purpose, so that a step that stays green is seen: byte (one byte of a library file in the list
# differs: step 2), expected (a wrong expected.txt: step 3), claim (the false claim is made true, so rattle accepts it: step 6).
param(
    [string]$Build = '.',
    [string]$Reference = '.\reference',
    [string]$Work = '.\work',
    [string]$Plant = ''
)
$ErrorActionPreference = 'Continue'
$rattle = (Resolve-Path (Join-Path $Build 'rattle.exe')).Path
$std = (Resolve-Path (Join-Path $Build 'std')).Path
$ref = (Resolve-Path $Reference).Path
$parent = New-Item -ItemType Directory -Force -Path $Work -ErrorAction Stop
$work = (New-Item -ItemType Directory -Path $parent.FullName -Name ([IO.Path]::GetRandomFileName()) -ErrorAction Stop).FullName
$first = 0
$libraries = 'core,os,access,heap,global,alloc,std'
$env:ANTT_CACHE_DIR = Join-Path $work 'anttcache'
New-Item -ItemType Directory -Force $env:ANTT_CACHE_DIR | Out-Null

function Run([string[]]$arguments) {
    # Runs rattle.exe; returns the exit code and what it printed.
    $text = & $rattle @arguments 2>&1 | Out-String
    return @{ Code = $LASTEXITCODE; Text = $text }
}
function Step([int]$number, [string]$name, [scriptblock]$body) {
    $detail = ''
    try { $detail = & $body } catch { $detail = "exception: $_" }
    if ([string]::IsNullOrEmpty($detail)) {
        '{0} ok   {1}' -f $number, $name
    } else {
        '{0} FAIL {1}: {2}' -f $number, $name, $detail
        if ($script:first -eq 0) { $script:first = $number }
    }
}
# Each body returns '' if the step is right and the reason if not.

# 1
Step 1 'rattle.exe --help' {
    $r = Run @('--help')
    if ($r.Code -ne 0) { return "exit $($r.Code)" }
    if ($r.Text -notmatch '^usage: rattle STEP') { return 'the first line is not the usage' }
    ''
}

# 2: the seven library crates, three kinds each, with the interfaces of the crates below. The Linux compiler's files are in library.sha256.
Step 2 'library files equal to the Linux compiler''s (21)' {
    $below = @{ core = @(); global = @('core'); os = @('core'); access = @('core', 'os'); heap = @('core', 'access', 'os'); alloc = @('core', 'global'); std = @('core', 'access', 'alloc', 'global', 'heap', 'os') }
    $out = Join-Path $work 'library'
    New-Item -ItemType Directory -Force $out | Out-Null
    foreach ($c in 'core', 'global', 'os', 'access', 'heap', 'alloc', 'std') {
        $options = @()
        foreach ($d in $below[$c]) { $options += '--interface', "$out\$d.interface", '--codegen-interface', "$out\$d.codegen-interface" }
        foreach ($kind in 'interface', 'codegen-interface', 'object') {
            $extra = @(); if ($kind -eq 'object') { $extra = @('--baseline') }
            $r = Run (@($kind, '--library-crates', $libraries, '--crate-name', $c, '--output', "$out\$c.$kind") + $extra + $options + @("$ref\lib\$c\src\lib.rt"))
            if ($r.Code -ne 0) { return "$c $kind exit $($r.Code): $($r.Text.Trim())" }
        }
    }
    $want = @{}
    foreach ($line in Get-Content "$ref\library.sha256") {
        $parts = $line -split '\s+', 2
        $want[$parts[1].Trim('*')] = $parts[0].ToLower()
    }
    # The planted digit always differs from the real one: an f becomes 0.
    if ($Plant -eq 'byte') { $k = @($want.Keys)[0]; $h = $want[$k]; $d = if ($h[8] -eq 'f') { '0' } else { 'f' }; $want[$k] = ($h.Substring(0, 8) + $d + $h.Substring(9)) }
    $bad = @()
    foreach ($name in $want.Keys) {
        $file = Join-Path $out $name
        if (-not (Test-Path $file)) { $bad += "$name missing"; continue }
        if ((Get-FileHash $file -Algorithm SHA256).Hash.ToLower() -ne $want[$name]) { $bad += "$name differs" }
    }
    if ($want.Count -ne 21) { $bad += "the list has $($want.Count) files, not 21" }
    if ($bad.Count -gt 0) { return ($bad -join '; ') }
    ''
}

# 3: the eight first programs: compile, link, run, compare with expected.txt.
Step 3 'the eight first programs run and print what expected.txt says' {
    $options = @()
    foreach ($n in 'core', 'os', 'access', 'heap', 'global', 'alloc', 'std') { $options += '--interface', "$std\$n.interface", '--codegen-interface', "$std\$n.codegen-interface" }
    $objects = @(Get-ChildItem "$std\*.object" | ForEach-Object { $_.FullName })
    $out = Join-Path $work 'programs'
    New-Item -ItemType Directory -Force $out | Out-Null
    $bad = @()
    $programs = @(Get-ChildItem "$ref\progs" -Directory)
    if ($programs.Count -ne 8) { return "the reference has $($programs.Count) programs, not 8" }
    foreach ($p in $programs) {
        $n = $p.Name
        $r = Run (@('object', '--library-crates', $libraries, '--crate-name', 'app', '--output', "$out\$n.object", '--baseline') + $options + @("$($p.FullName)\main.rt"))
        if ($r.Code -ne 0) { $bad += "$n object exit $($r.Code)"; continue }
        $r = Run (@('link', '--unproved', '--target', 'x86_64-windows', '--library-crates', $libraries, '--crate-name', 'app', '--output', "$out\$n.exe", "$out\$n.object") + $objects)
        if ($r.Code -ne 0) { $bad += "$n link exit $($r.Code)"; continue }
        $got = & "$out\$n.exe" 2>&1 | Out-String
        $code = $LASTEXITCODE
        $want = [IO.File]::ReadAllText("$($p.FullName)\expected.txt")
        if ($Plant -eq 'expected' -and $n -eq 'bank') { $want = $want + 'x' }
        if ($code -ne 0) { $bad += "$n ran with exit $code" }
        elseif ($got.Replace("`r`n", "`n") -ne $want.Replace("`r`n", "`n")) { $bad += "$n printed other text" }
    }
    if ($bad.Count -gt 0) { return ($bad -join '; ') }
    ''
}

# 4 to 6: the proving chain of three crates (low: the prelude only; dep: `fn seven() -> u8 ensures { result == 7 }`; app calls it).
$chain = Join-Path $work 'chain'
Copy-Item -Recurse "$ref\chain" $chain
if ($Plant -eq 'claim') { Copy-Item -LiteralPath "$chain\app.rt" -Destination "$chain\app_false.rt" -Force }
Push-Location $chain
$logic = @('--logic-hashes', 'hashes'); foreach ($l in Get-Content args.rel) { $logic += '--logic'; $logic += $l }
$libs = @('--library-crates', 'low', '--threads', '8')
$proofs = @()
function Prove([string]$step, [string]$crate, [string[]]$rest, [bool]$checked) {
    $extra = @(); if ($checked) { $extra = $logic + @('--checked-logic', 'low.logic') }
    $r = Run (@($step, '--crate-name', $crate) + $libs + @('--output', "out\$crate.$step") + $rest + $extra)
    $script:proofs += "$step $crate exit $($r.Code)"
    return $r
}
Step 4 'proving chain: logic, then interface, contracts and theorem of low, dep and app, then verdict' {
    New-Item -ItemType Directory -Force out | Out-Null
    $r = Run (@('logic', '--crate-name', 'low') + $libs + @('--output', 'low.logic') + $logic + @('low.rt'))
    if ($r.Code -ne 0) { return "logic exit $($r.Code): $($r.Text.Trim())" }
    $steps = @(
        { Prove 'interface' 'low' @('low.rt') $false },
        { Prove 'contracts' 'low' @('low.rt') $true },
        { Prove 'theorem' 'low' @('low.rt', '--antt', 'Lib.antt=Lib.antt', '--contracts', 'out/low.contracts') $true },
        { Prove 'interface' 'dep' @('--interface', 'out/low.interface', 'dep/lib.rt') $false },
        { Prove 'contracts' 'dep' @('--interface', 'out/low.interface', '--contracts', 'out/low.contracts', 'dep/lib.rt') $true },
        { Prove 'theorem' 'dep' @('dep/lib.rt', '--antt', 'Lib.antt=Lib.antt', '--interface', 'out/low.interface', '--contracts', 'out/low.contracts', '--contracts', 'out/dep.contracts') $true },
        { Prove 'theorem' 'app' @('app.rt', '--antt', 'Lib.antt=Lib.antt', '--interface', 'out/low.interface', '--contracts', 'out/low.contracts', '--interface', 'out/dep.interface', '--contracts', 'out/dep.contracts') $true }
    )
    foreach ($s in $steps) {
        $r = & $s
        if ($r.Code -ne 0) { return ($script:proofs[-1] + ': ' + $r.Text.Trim()) }
    }
    $r = Run (@('verdict', '--crate-name', 'app') + $libs + @('--output', 'out\app.verdict', 'out\low.theorem', 'out\dep.theorem', 'out\app.theorem') + $logic + @('--checked-logic', 'low.logic'))
    if ($r.Code -ne 0) { return "verdict exit $($r.Code): $($r.Text.Trim())" }
    ''
}
Step 5 'the verdict file has the sha256 of the Linux compiler''s' {
    if (-not (Test-Path 'out\app.verdict')) { return 'no verdict file' }
    $got = (Get-FileHash 'out\app.verdict' -Algorithm SHA256).Hash.ToLower()
    $want = ((Get-Content "$ref\verdict.sha256" -Raw) -split '\s+')[0].ToLower()
    if ($got -ne $want) { return "$got is not $want" }
    ''
}
Step 6 'a false claim (result == 8, where dep gives 7) is refused, with no theorem file' {
    $r = Run (@('theorem', '--crate-name', 'app', '--library-crates', 'low', '--threads', '8', '--output', 'out\false.theorem', 'app_false.rt', '--antt', 'Lib.antt=Lib.antt', '--interface', 'out/low.interface', '--contracts', 'out/low.contracts', '--interface', 'out/dep.interface', '--contracts', 'out/dep.contracts') + $logic + @('--checked-logic', 'low.logic'))
    if ($r.Code -eq 0) { return 'rattle.exe accepted it (exit 0)' }
    if (Test-Path 'out\false.theorem') { return 'a theorem file was written' }
    if ($r.Text -notmatch "tactic doesn't prove") { return "refused for another reason: $($r.Text.Trim())" }
    ''
}
Pop-Location
exit $first
