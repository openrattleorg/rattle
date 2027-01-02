# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# test-host.ps1 -Dll FILE -Shims FILE [-Imports FILE]
#
# Checks rattle_host.dll without Rattle, in 64-bit Windows PowerShell:
#   1. Every function that antt.shims defines is in the DLL's export table, and so is every shim that rattle.imports names. The table
#      is read from the file. A missing name is an error here and not a failed call, or a failed link, later.
#   2. The debug directory of the DLL has the hash that link.exe writes under /Brepro. antt's cache tells one build of the DLL from
#      another by it. Without it `rattle verdict` refuses the files of its own steps. The hash has to have the form that repro_hash_of reads (antt-elab's
#      artifact.rs).
#   3. The DLL loads, its C runtime starts, and three of its functions can be called: a Path is made, a name is pushed on it, and a
#      universe term is made. Each answer has to be a pointer. That uses the DLL's allocator and the facade's types.
# Prints "test-host: ok" and exits 0, or says what is wrong and exits 1.
param(
    [Parameter(Mandatory)][string]$Dll,
    [Parameter(Mandatory)][string]$Shims,
    [string]$Imports
)
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;

public static class HostCheck {
    // The names in the export table of a 64-bit PE file, read from the file itself.
    public static List<string> Exports(string path) {
        byte[] b = File.ReadAllBytes(path);
        int pe = BitConverter.ToInt32(b, 0x3c);
        if (b[pe] != (byte)'P' || b[pe + 1] != (byte)'E') throw new Exception("not a PE file");
        int sections = BitConverter.ToUInt16(b, pe + 6);
        int optionalSize = BitConverter.ToUInt16(b, pe + 20);
        int optional = pe + 24;
        if (BitConverter.ToUInt16(b, optional) != 0x20b) throw new Exception("not a 64-bit PE file");
        uint exportRva = BitConverter.ToUInt32(b, optional + 112);
        if (exportRva == 0) return new List<string>();
        int table = Offset(b, pe + 24 + optionalSize, sections, exportRva);
        int count = (int)BitConverter.ToUInt32(b, table + 24);
        int names = Offset(b, pe + 24 + optionalSize, sections, BitConverter.ToUInt32(b, table + 32));
        List<string> result = new List<string>();
        for (int i = 0; i < count; i++) {
            int at = Offset(b, pe + 24 + optionalSize, sections, BitConverter.ToUInt32(b, names + 4 * i));
            int end = at;
            while (b[end] != 0) end++;
            result.Add(System.Text.Encoding.ASCII.GetString(b, at, end - at));
        }
        return result;
    }

    // Null if the file has a hash of /Brepro (a debug entry of type 16 that names its length and is not all zeros), else what is wrong.
    public static string NoHash(string path) {
        byte[] b = File.ReadAllBytes(path);
        int pe = BitConverter.ToInt32(b, 0x3c);
        int sections = BitConverter.ToUInt16(b, pe + 6);
        int optional = pe + 24, first = optional + BitConverter.ToUInt16(b, pe + 20);
        uint rva = BitConverter.ToUInt32(b, optional + 160), size = BitConverter.ToUInt32(b, optional + 164);
        if (BitConverter.ToUInt32(b, optional + 108) < 7 || rva == 0 || size < 28) return "it has no debug directory";
        if (size > 64 * 28) return "its debug directory is too long";
        int table = Offset(b, first, sections, rva);
        for (int entry = table; entry + 28 <= table + size; entry += 28) {
            if (BitConverter.ToUInt32(b, entry + 12) != 16) continue;
            uint length = BitConverter.ToUInt32(b, entry + 16);
            if (length < 4 + 16 || length > 4 + 64) return "its debug entry of type 16 has no hash";
            int at = Offset(b, first, sections, BitConverter.ToUInt32(b, entry + 20));
            if (BitConverter.ToUInt32(b, at) != length - 4) return "its debug entry of type 16 names another length than its hash has";
            for (int i = 4; i < length; i++) if (b[at + i] != 0) return null;
            return "the hash in its debug entry of type 16 is all zeros";
        }
        return "it has no debug entry of type 16";
    }

    static int Offset(byte[] b, int first, int sections, uint rva) {
        for (int i = 0; i < sections; i++) {
            int s = first + 40 * i;
            uint virtualSize = BitConverter.ToUInt32(b, s + 8), at = BitConverter.ToUInt32(b, s + 12);
            uint rawSize = BitConverter.ToUInt32(b, s + 16), raw = BitConverter.ToUInt32(b, s + 20);
            if (rva >= at && rva < at + Math.Max(virtualSize, rawSize)) return (int)(rva - at + raw);
        }
        throw new Exception("an address in its headers is in no section");
    }

    [DllImport("kernel32", CharSet = CharSet.Ansi, SetLastError = true)]
    static extern IntPtr LoadLibraryA(string name);
    [DllImport("kernel32", CharSet = CharSet.Ansi)]
    static extern IntPtr GetProcAddress(IntPtr module, string name);

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] delegate IntPtr Make();
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] delegate IntPtr MakeFrom(uint level);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] delegate void Push(IntPtr slot, IntPtr text, UIntPtr length);

    static T Get<T>(IntPtr module, string name) {
        IntPtr at = GetProcAddress(module, name);
        if (at == IntPtr.Zero) throw new Exception("GetProcAddress finds no " + name);
        return (T)(object)Marshal.GetDelegateForFunctionPointer(at, typeof(T));
    }

    // Calls three functions of the loaded DLL. `names` are the exports to use: new_path, push_name and universe.
    public static void Call(string dll, string newPath, string pushName, string universe) {
        IntPtr module = LoadLibraryA(dll);
        if (module == IntPtr.Zero) throw new Exception("LoadLibrary failed, error " + Marshal.GetLastWin32Error());
        IntPtr path = Get<Make>(module, newPath)();
        if (path == IntPtr.Zero) throw new Exception("new_path returned no pointer");
        IntPtr slot = Marshal.AllocHGlobal(8);
        Marshal.WriteIntPtr(slot, path);
        IntPtr text = Marshal.StringToHGlobalAnsi("Lemma");
        Get<Push>(module, pushName)(slot, text, (UIntPtr)5);
        if (Marshal.ReadIntPtr(slot) == IntPtr.Zero) throw new Exception("push_name lost the path");
        IntPtr term = Get<MakeFrom>(module, universe)(3);
        if (term == IntPtr.Zero) throw new Exception("universe returned no pointer");
    }
}
'@

function Fail([string]$message) { Write-Host "test-host: $message" -ForegroundColor Red; exit 1 }
function Pick([string[]]$names, [string]$what) {
    $found = @($names | Where-Object { $_ -match "^rattle_shim_antt_3a_3afacade_3a_3a${what}_[0-9a-f]{16}$" })
    if ($found.Count -ne 1) { Fail "expected one export for '$what', found $($found.Count)" }
    $found[0]
}

foreach ($file in $Dll, $Shims) { if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { Fail "no file at '$file'" } }
$exports = [HostCheck]::Exports((Resolve-Path -LiteralPath $Dll).Path)
$set = New-Object 'System.Collections.Generic.HashSet[string]' (, [string[]]$exports)

$defined = @([regex]::Matches([System.IO.File]::ReadAllText((Resolve-Path -LiteralPath $Shims).Path), 'unsafe extern "C" fn (rattle_shim_\w+)\(') | ForEach-Object { $_.Groups[1].Value })
if ($defined.Count -eq 0) { Fail "'$Shims' defines no shim" }
$lacking = @($defined | Where-Object { -not $set.Contains($_) })
if ($lacking.Count) { Fail "the DLL does not export $($lacking.Count) of the $($defined.Count) shims in $Shims, for example $($lacking[0])" }

if ($Imports) {
    # rattle.imports is an object file whose names are plain text; the shim names are letters, digits and underscores.
    $text = [System.Text.Encoding]::GetEncoding(28591).GetString([System.IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Imports).Path))
    $imported = @([regex]::Matches($text, 'rattle_shim_[0-9A-Za-z_]+') | ForEach-Object { $_.Value } | Sort-Object -Unique)
    if ($imported.Count -eq 0) { Fail "'$Imports' names no shim: it is not a rattle.imports" }
    $lacking = @($imported | Where-Object { -not $set.Contains($_) })
    if ($lacking.Count) { Fail "the compiler imports $($lacking.Count) shims that the DLL does not export, for example $($lacking[0])" }
}

$wrong = try { [HostCheck]::NoHash((Resolve-Path -LiteralPath $Dll).Path) } catch { $_.Exception.GetBaseException().Message }
if ($wrong) { Fail "the DLL has no build id for antt's cache: $wrong. .cargo/config.toml has to pass /Brepro to the linker (link-arg=/Brepro)" }

try {
    [HostCheck]::Call((Resolve-Path -LiteralPath $Dll).Path, (Pick $exports 'new_5fpath'), (Pick $exports 'push_5fname'), (Pick $exports 'universe'))
} catch { Fail "calling the DLL failed: $($_.Exception.Message)" }

$imports = if ($Imports) { ", all $($imported.Count) imports of the compiler found" } else { "" }
Write-Host "test-host: ok ($($exports.Count) exports, all $($defined.Count) shims found$imports, a build id, 3 calls made)"
exit 0
