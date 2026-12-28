# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# test_run.ps1 FOLDER KEY: use one program from build.sh. Give the child a private TEMP
# with a marker where another run of the same program used to keep its files.
param([Parameter(Mandatory)][string]$Folder, [Parameter(Mandatory)][string]$Key)
$ErrorActionPreference = 'Stop'
$exe = Get-Item -LiteralPath (Join-Path $Folder "exe\$Key.exe")
$before = $env:TEMP
$tempDir = Join-Path $before ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $tempDir | Out-Null
try {
  $env:TEMP = $tempDir
  $other = Join-Path $tempDir 'winstdtests-run'
  $scratch = Join-Path $other $exe.BaseName
  New-Item -ItemType Directory -Path $scratch | Out-Null
  $marker = Join-Path $scratch 'marker'
  Set-Content -LiteralPath $marker -Value 'keep'
  $result = & powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$PSScriptRoot\run.ps1" $Folder $Key
  if ($LASTEXITCODE -ne 0 -or !([string]$result).StartsWith("RESULT $Key ")) { throw "No result for $Key" }
  if (!(Test-Path -LiteralPath $marker)) { throw 'Removed a file from another run' }
  if (@(Get-ChildItem -LiteralPath $tempDir -Force).Count -ne 1) { throw 'Left scratch files behind' }
  $result
} finally {
  $env:TEMP = $before
  Remove-Item -LiteralPath $tempDir -Recurse -Force
}
