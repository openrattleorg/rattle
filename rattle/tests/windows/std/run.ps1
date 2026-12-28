# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# run.ps1 FOLDER [KEY,KEY...]: runs each exe of FOLDER\exe (build.sh's) with a fresh scratch folder as its one argument (as program_test
# does with $TEST_TMPDIR), empty input, working folder FOLDER\cwd, and a limit of 60 s. Prints one line for each, `RESULT KEY EXIT
# MILLISECONDS STDOUT STDERR`, with the two outputs in base64; EXIT is TIMEOUT for a program that was stopped. The process starts
# suspended and joins a job object before it runs, so that the `ulimit -v` of a program_test (the address space, in KiB) is a limit on
# committed memory. Windows has no `ulimit -s` or `-n` to set: see compare.py for what that means for the programs that have one.
# A manifest line may also have `arguments` (a list, instead of the scratch folder), `variables` (environment variables to set) and
# `input_file` (a path, relative to FOLDER, that is the input): the programs of ../programs have them.
param([string]$Folder, [string[]]$Only)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System; using System.IO; using System.Runtime.InteropServices; using System.Text; using Microsoft.Win32.SafeHandles;
public static class Runner {
  [StructLayout(LayoutKind.Sequential)] struct BASIC { public long a, b; public uint LimitFlags; public UIntPtr min, max; public uint ap; public UIntPtr aff; public uint pc, sc; }
  [StructLayout(LayoutKind.Sequential)] struct IO { public ulong a,b,c,d,e,f; }
  [StructLayout(LayoutKind.Sequential)] struct EXT { public BASIC Basic; public IO Io; public UIntPtr ProcessMemoryLimit, JobMemoryLimit, Peak, JobPeak; }
  [StructLayout(LayoutKind.Sequential)] struct SA { public int n; public IntPtr d; public int inherit; }
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct SI { public int cb; public string r, d, t; public int x, y, xs, ys, xc, yc, fill, flags; public short show, res; public IntPtr res2, hin, hout, herr; }
  [StructLayout(LayoutKind.Sequential)] struct PI { public IntPtr hp, ht; public int pid, tid; }
  [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr CreateJobObject(IntPtr a, string n);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool SetInformationJobObject(IntPtr j, int c, ref EXT i, int n);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool AssignProcessToJobObject(IntPtr j, IntPtr p);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool TerminateJobObject(IntPtr j, uint c);
  [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool CreateProcessW(string app, StringBuilder cmd, IntPtr pa, IntPtr ta, bool inherit, uint flags, IntPtr env, string cwd, ref SI si, out PI pi);
  [DllImport("kernel32.dll", SetLastError = true)] static extern uint ResumeThread(IntPtr t);
  [DllImport("kernel32.dll", SetLastError = true)] static extern uint WaitForSingleObject(IntPtr h, uint ms);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool GetExitCodeProcess(IntPtr h, out uint c);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern IntPtr CreateFileW(string n, uint acc, uint share, ref SA sa, uint disp, uint attr, IntPtr t);
  static IntPtr Open(string path, bool write) { SA sa = new SA(); sa.n = Marshal.SizeOf(sa); sa.inherit = 1;
    IntPtr h = CreateFileW(path, write ? 0x40000000u : 0x80000000u, 3, ref sa, write ? 2u : 3u, 0x80, IntPtr.Zero);
    if (h == new IntPtr(-1)) throw new Exception("open " + path + " " + Marshal.GetLastWin32Error()); return h; }
  // Returns the exit code, or -1 and timedOut = true.
  public static long Run(string exe, string arg, string cwd, string outp, string errp, string inp, ulong limit, uint timeoutMs, out bool timedOut) {
    timedOut = false; IntPtr hin = Open(inp, false), hout = Open(outp, true), herr = Open(errp, true);
    SI si = new SI(); si.cb = Marshal.SizeOf(si); si.flags = 0x100; si.hin = hin; si.hout = hout; si.herr = herr;
    PI pi; StringBuilder cmd = new StringBuilder("\"" + exe + "\" " + arg);
    if (!CreateProcessW(exe, cmd, IntPtr.Zero, IntPtr.Zero, true, 4u, IntPtr.Zero, cwd, ref si, out pi)) throw new Exception("CreateProcess " + Marshal.GetLastWin32Error());
    IntPtr job = CreateJobObject(IntPtr.Zero, null); EXT e = new EXT(); e.Basic.LimitFlags = 0x2000; // kill on close
    if (limit > 0) { e.Basic.LimitFlags |= 0x100; e.ProcessMemoryLimit = new UIntPtr(limit); }
    if (!SetInformationJobObject(job, 9, ref e, Marshal.SizeOf(e))) throw new Exception("SetInformationJobObject " + Marshal.GetLastWin32Error());
    if (!AssignProcessToJobObject(job, pi.hp)) throw new Exception("Assign " + Marshal.GetLastWin32Error());
    ResumeThread(pi.ht);
    uint w = WaitForSingleObject(pi.hp, timeoutMs); long code = -1;
    if (w != 0) { timedOut = true; TerminateJobObject(job, 1); WaitForSingleObject(pi.hp, 5000); }
    else { uint c; GetExitCodeProcess(pi.hp, out c); code = (int)c; }
    CloseHandle(pi.hp); CloseHandle(pi.ht); CloseHandle(job); CloseHandle(hin); CloseHandle(hout); CloseHandle(herr); return code; }
}
'@
$exes = Get-ChildItem "$Folder\exe\*.exe" | Sort-Object Name
if ($Only) { $Only = $Only -split ","; $exes = $exes | Where-Object { $Only -contains $_.BaseName } }
# `ulimit -v` in KiB, from the BUILD.bazel files (build.sh wrote them to manifest.json).
$limited = @{}; $extras = @{}
foreach ($p in (Get-Content "$Folder\manifest.json" -Raw | ConvertFrom-Json)) {
  foreach ($u in $p.ulimits) { if ($u -match '^-v (\d+)$') { $limited[$p.key] = [uint64]$Matches[1] } }
  $extras[$p.key] = $p
}
# One argument as CommandLineToArgvW reads it back: quoted, with `"` and the `\` before it escaped.
function Quote([string]$a) { '"' + ($a -replace '(\\*)"', '$1$1\"' -replace '(\\+)$', '$1$1') + '"' }
# Two runs may be testing the same program at once. Each owns its directory and streams.
$root = Join-Path $env:TEMP ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $root | Out-Null
try {
  foreach ($e in $exes) {
    $name = $e.BaseName
    $scratch = Join-Path $root $name
    New-Item -ItemType Directory -Path $scratch | Out-Null
    $out = "$scratch.out"; $err = "$scratch.err"; $in = "$scratch.in"
    $x = $extras[$name]
    if ($x -and $x.input_file) { Copy-Item "$Folder\$($x.input_file)" $in } else { Set-Content -LiteralPath $in -Value '' -NoNewline }
    $args_ = Quote $scratch
    if ($x -and $null -ne $x.arguments) { $args_ = ($x.arguments | ForEach-Object { Quote $_ }) -join ' ' }
    $set = @{}; if ($x -and $x.variables) { foreach ($v in $x.variables.PSObject.Properties) { $set[$v.Name] = $v.Value } }
    foreach ($k in $set.Keys) { Set-Item -Path "Env:$k" -Value $set[$k] }
    $limit = [uint64]0; if ($limited.ContainsKey($name)) { $limit = $limited[$name] * 1024 }
    $timedOut = $false
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $code = [Runner]::Run($e.FullName, $args_, "$Folder\cwd", $out, $err, $in, $limit, 60000, [ref]$timedOut)
    $sw.Stop()
    foreach ($k in $set.Keys) { Remove-Item -Path "Env:$k" }
    if ($timedOut) { $code = "TIMEOUT"; Start-Sleep -Seconds 3 }
    $o = [Convert]::ToBase64String([IO.File]::ReadAllBytes($out)); $r = [Convert]::ToBase64String([IO.File]::ReadAllBytes($err))
    Write-Output "RESULT $name $code $($sw.ElapsedMilliseconds) $o $r"
  }
} finally {
  Remove-Item -LiteralPath $root -Recurse -Force
}
