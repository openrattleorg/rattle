#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""check_image.py FILE.exe: an independent reader of the image that pe writes. It uses only Python's own modules, and the
PE specification (learn.microsoft.com, "PE Format"). It exits with 1 and says which rule fails."""
import hashlib, struct, sys

def fail(rule):
    print("FAIL:", rule); sys.exit(1)

def check(rule, ok):
    if not ok: fail(rule)

def main(path):
    d = open(path, "rb").read()
    u16 = lambda o: struct.unpack_from("<H", d, o)[0]
    u32 = lambda o: struct.unpack_from("<I", d, o)[0]
    u64 = lambda o: struct.unpack_from("<Q", d, o)[0]
    check("MZ", d[:2] == b"MZ")
    pe = u32(0x3C)
    check("signature at e_lfanew", d[pe:pe+4] == b"PE\0\0")
    c = pe + 4
    machine, nsec, stamp, symptr, nsym, optsize, chars = struct.unpack_from("<HHIIIHH", d, c)
    check("at most 96 sections, as the loader takes", nsec <= 96)
    check("machine is AMD64", machine == 0x8664)
    check("time stamp is 0 (reproducible)", stamp == 0)
    check("no symbol table", symptr == 0 and nsym == 0)
    check("optional header is 240 bytes", optsize == 240)
    check("characteristics: executable, large address aware, not a DLL, relocs not stripped", chars == 0x22)
    o = c + 20
    check("PE32+ magic", u16(o) == 0x20B)
    entry, code_base = u32(o+16), u32(o+20)
    base, salign, falign = u64(o+24), u32(o+32), u32(o+36)
    check("ImageBase 0x140000000", base == 0x140000000)
    check("SectionAlignment 4096, FileAlignment 512", salign == 4096 and falign == 512)
    size_image, size_headers, checksum = u32(o+56), u32(o+60), u32(o+64)
    subsystem, dllchars = u16(o+68), u16(o+70)
    check("checksum 0 (reproducible)", checksum == 0)
    check("console subsystem", subsystem == 3)
    check("DllCharacteristics HIGH_ENTROPY_VA|DYNAMIC_BASE|NX_COMPAT", dllchars == 0x160)
    check("Win32VersionValue and LoaderFlags are 0", u32(o+52) == 0 and u32(o+104) == 0)
    ndir = u32(o+108)
    check("16 data directories", ndir == 16)
    dirs = [(u32(o+112+8*i), u32(o+116+8*i)) for i in range(16)]
    sh = o + optsize
    secs = []
    for i in range(nsec):
        s = sh + 40*i
        name = d[s:s+8].rstrip(b"\0").decode()
        vsize, va, rawsize, rawptr = struct.unpack_from("<IIII", d, s+8)
        flags = u32(s+36)
        secs.append((name, vsize, va, rawsize, rawptr, flags))
    check("headers fit in SizeOfHeaders", sh + 40*nsec <= size_headers)
    check("SizeOfHeaders is a multiple of FileAlignment", size_headers % falign == 0)
    check("SizeOfImage is a multiple of SectionAlignment", size_image % salign == 0)
    prev_end, raw_end = size_headers, size_headers
    nxt = salign
    for (name, vsize, va, rawsize, rawptr, flags) in secs:
        check(f"{name}: VirtualAddress is the next free page", va == nxt)
        check(f"{name}: raw size multiple of FileAlignment", rawsize % falign == 0)
        if rawsize:
            check(f"{name}: raw pointer is the next free file offset", rawptr == raw_end and rawptr % falign == 0)
            raw_end += rawsize
        check(f"{name}: raw size covers the initialized bytes", rawsize <= (vsize + falign - 1)//falign*falign)
        nxt = va + (vsize + salign - 1)//salign*salign
        check(f"{name}: not both writable and executable", not (flags & 0x80000000 and flags & 0x20000000))
    check("SizeOfImage is the end of the last section", size_image == nxt)
    check("file size is the end of the last raw section", len(d) == raw_end)
    by = {s[0]: s for s in secs}
    def rva_to_off(rva):
        for (name, vsize, va, rawsize, rawptr, flags) in secs:
            if va <= rva < va + max(vsize, rawsize) and rawsize:
                return rawptr + rva - va
        fail(f"RVA {rva:#x} is in no section")
    text = by[".text"]
    check("entry point is in .text and executable", text[2] <= entry < text[2] + text[1] and text[5] & 0x20000000)
    check("BaseOfCode is .text", code_base == text[2])
    # Imports. Many entries may name the same bytes. Each use of a name is counted, so that the work, and what is printed
    # at the end, are bounded by the file's size, not by what it names.
    imports = {}
    seen = [0, 0, 0]   # descriptors, thunks, bytes of names
    def text(at):
        end = d.find(b"\0", at, at + len(d) - seen[2] + 1)
        check("names end, and together are no longer than the file", end >= 0)
        seen[2] += end - at
        return d[at:end].decode()
    ioff, isz = dirs[1]
    check("import directory present", ioff != 0)
    p = rva_to_off(ioff); iat_lo, iat_hi = 1 << 62, 0
    while True:
        lookup, stamp_, chain, name_rva, iat = struct.unpack_from("<IIIII", d, p)
        if lookup == 0 and name_rva == 0 and iat == 0 and stamp_ == 0 and chain == 0: break
        check("import directory entry has zero stamp and chain", stamp_ == 0 and chain == 0)
        seen[0] += 1
        check("import descriptors stay inside the directory", 20*(seen[0]+1) <= isz)
        dll = text(rva_to_off(name_rva))
        funcs = []
        q, r = rva_to_off(lookup), rva_to_off(iat)
        while True:
            e, f = u64(q), u64(r)
            check("IAT starts equal to the lookup table", e == f)
            if e == 0: break
            seen[1] += 1
            check("the file has room for every import (8 bytes in each table)", 16*seen[1] <= len(d))
            check("imports by name (bit 63 clear)", e >> 63 == 0)
            h = rva_to_off(e)
            check("hint/name entries are 2-aligned", e % 2 == 0)
            funcs.append((text(h+2), iat + 8*len(funcs)))
            q += 8; r += 8
        iat_lo, iat_hi = min(iat_lo, iat), max(iat_hi, iat + 8*(len(funcs)+1))
        imports[dll] = funcs
        p += 20
    check("directory table size is 20 bytes per DLL and a terminator", isz == 20*(len(imports)+1))
    check("IAT directory covers the address tables", dirs[12] == (iat_lo, iat_hi - iat_lo))
    # Relocations.
    roff, rsz = dirs[5]
    places = []
    if rsz:
        check(".reloc is where the directory says", by[".reloc"][2] == roff and by[".reloc"][1] == rsz)
        p, end = rva_to_off(roff), rva_to_off(roff) + rsz
        while p < end:
            page, size = struct.unpack_from("<II", d, p)
            check("reloc block is 4-aligned and holds whole entries", size % 4 == 0 and size >= 8)
            check("reloc page is a page", page % 4096 == 0)
            for k in range((size - 8)//2):
                ent = u16(p + 8 + 2*k)
                t, off = ent >> 12, ent & 0xFFF
                check("reloc type is DIR64 or ABSOLUTE", t in (10, 0))
                if t == 10: places.append(page + off)
            p += size
        check("reloc places ascend", places == sorted(set(places)))
    # The debug directory: one entry of type 16 (IMAGE_DEBUG_TYPE_REPRO) whose data is a length and a hash of the file.
    doff, dsz = dirs[6]
    check("debug directory: one entry of 28 bytes", dsz == 28)
    rd = by[".rdata"]
    check("debug directory is in .rdata, with its data (Microsoft's tools fail on one that is in no section)",
          rd[2] <= doff and doff + 28 + 36 <= rd[2] + rd[3])
    entry_at = rva_to_off(doff)
    chars_, stamp_d, major, minor, dtype, dsize, daddr, dptr = struct.unpack_from("<IIHHIIII", d, entry_at)
    check("debug entry: Characteristics is reserved (0), the time stamp and versions are 0",
          chars_ == 0 and stamp_d == 0 and major == 0 and minor == 0)
    check("debug entry type is 16 (REPRO)", dtype == 16)
    check("debug entry's data is a four-byte length and a 32-byte hash", dsize == 4 + 32)
    check("debug entry's address and pointer name the same bytes", daddr == doff + 28 and dptr == rva_to_off(daddr))
    check("debug data length word is the hash length", u32(dptr) == 32)
    hash_ = d[dptr + 4:dptr + 36]
    check("build id is not all zero", any(hash_))
    zeroed = d[:dptr + 4] + bytes(32) + d[dptr + 36:]
    want = hashlib.sha256(zeroed).digest()
    check("build id is the SHA-256 of the file with its own bytes zero", hash_ == want)
    # Every relocated place holds an address inside the image.
    for pl in places:
        v = u64(rva_to_off(pl))
        check(f"place {pl:#x} holds an address inside the image", base <= v < base + size_image)
    # A heuristic for a missing relocation: an 8-aligned number in a data section that points into the image has to
    # be a relocated place, or it would be wrong when the image is not at its preferred address.
    relocated = set(places)
    for (name, vsize, va, rawsize, rawptr, flags) in secs:
        if flags & 0x20 or name in (".idata", ".reloc") or not rawsize: continue
        for k in range(0, min(vsize, rawsize) - 7, 8):
            v = u64(rawptr + k)
            if base <= v < base + size_image:
                check(f"{name}+{k:#x} holds an address in the image but is not in .reloc", va + k in relocated)
    print("OK", path, "build id", hash_.hex(), "sections", [s[0] for s in secs],
          "imports", {k: [f for f, _ in v] for k, v in imports.items()}, "places", [hex(x) for x in places])

main(sys.argv[1])
