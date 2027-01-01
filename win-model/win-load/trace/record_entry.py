# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""record_entry.py PROGRAM [PAGES]: starts a program of ours on this Windows machine, stops it before its first instruction, and compares
what is there with the fields of `Documented` and `Assumed` (`WinLoad.Loading`). It prints `yes` or `NO` for each field, with the
numbers, and ends with 1 if one is `NO`. The program itself never runs: it is ended there.

Like `win-user/trace/record_program.py`, the script is the program's debugger. It reads the image a first time when Windows
reports the new process, before the loader has run in it: that is `mapped`. Then it puts a breakpoint on the entry point, and
reads everything again when the thread gets there: that is `memory`. It takes the file to be one that `WinLoad.Parse` accepts
(`check_image.py`), and does not check that again.

Lines that begin with `---` tell what is there and that the model says nothing about: which bytes of the headers are not the
file's, and what lies below the committed stack. With PAGES, a copy of the program runs whose header asks to commit all of the
stack but that many pages.

`docs/CLAIM.md` (Testing) says on which programs and which build it was run. A run shows one start on one machine, under a debugger, which may itself change what the loader does.
"""

import ctypes as C
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

K = C.WinDLL("kernel32", use_last_error=True)
K.VirtualQueryEx.restype = C.c_size_t

DEBUG_ONLY_THIS_PROCESS = 2
CONTINUE, NOT_HANDLED = 0x10002, 0x80010001
BREAKPOINT = 0x80000003
EXCEPTION, NEW_PROCESS, END_PROCESS, LOAD_DLL = 1, 3, 5, 6
# In CONTEXT for x86-64: control, integer and floating-point registers, and where each is.
CONTEXT_BYTES, CONTEXT_FLAGS, WANTED = 1232, 0x30, 0x10000B
MXCSR, EFLAGS, RSP, RIP, X87_CONTROL = 0x34, 0x44, 0x98, 0xF8, 0x100
COMMITTED, RESERVED, GUARD = 0x1000, 0x2000, 0x100
# PAGE_*: whether it may be written and executed. All of these may be read.
RIGHTS = {
    0x02: (False, False), 0x04: (True, False), 0x08: (True, False),
    0x20: (False, True), 0x40: (True, True), 0x80: (True, True),
}  # fmt: skip
TOP = 1 << 47


def check(done):
    if not done:
        raise C.WinError(C.get_last_error())
    return done


class Image:
    """What the model's parser finds in the file, read without its checks."""

    def __init__(self, data):
        self.data = data
        u16, u32, u64 = (lambda at, form=form: struct.unpack_from(form, data, at)[0] for form in ("<H", "<I", "<Q"))
        self.entry, self.size, self.commit = u32(168), u32(208), u64(232)
        self.table = range(u32(360), u32(360) + u32(364))
        self.sections = []
        for i in range(u16(134)):
            memory, rva, raw, offset = struct.unpack_from("<IIII", data, 400 + 40 * i)
            flags = u32(392 + 40 * i + 36)
            self.sections.append((rva, memory, raw, offset, bool(flags >> 31), bool(flags >> 29 & 1)))

    def bytes_of(self, section):
        _, memory, raw, offset, _, _ = section
        size = min(memory, raw)
        return self.data[offset : offset + size] + bytes(memory - size)

    def slots(self):
        """The entries of the import address table that are not zero in the file."""
        for rva, memory, _, _, _, _ in self.sections:
            if rva <= self.table.start < rva + memory:
                content = self.bytes_of(next(s for s in self.sections if s[0] == rva))
                for at in range(self.table.start, self.table.stop, 8):
                    if any(content[at - rva : at - rva + 8]):
                        yield at


class Run:
    def __init__(self, image):
        self.image, self.process, self.failed = image, None, False

    def say(self, field, holds, detail=""):
        self.failed |= not holds
        print(f"{'yes' if holds else 'NO '} {field} {detail}".rstrip())

    def read(self, address, size):
        data = C.create_string_buffer(size)
        done = C.c_size_t()
        check(K.ReadProcessMemory(self.process, C.c_void_p(address), data, C.c_size_t(size), C.byref(done)))
        return data.raw

    def write(self, address, data):
        old, done = C.c_uint32(), C.c_size_t()
        place, size = C.c_void_p(address), C.c_size_t(len(data))
        check(K.VirtualProtectEx(self.process, place, size, 0x40, C.byref(old)))
        check(K.WriteProcessMemory(self.process, place, data, size, C.byref(done)))
        check(K.VirtualProtectEx(self.process, place, size, old, C.byref(old)))

    def region(self, address):
        """The end of the region that holds the address, and its protection, or None if it is not committed."""
        info = C.create_string_buffer(48)
        check(K.VirtualQueryEx(self.process, C.c_void_p(address), info, C.c_size_t(48)))
        start, _, _, _, size, state, protection, _, _ = struct.unpack("<QQIIQIIII", info.raw)
        return start + size, protection if state == COMMITTED else None

    def headers(self, base, when):
        now, then = self.read(base, 4096), self.image.data[:4096]
        places = [k for k in range(4096) if now[k] != then[k]]
        field = "only in ImageBase" if set(places) <= set(range(176, 184)) else f"at {[hex(k) for k in places]}"
        found = f"{len(places)} differ, {field}" if places else "as in the file"
        print(f"--- bytes of the headers, {when}: {found}")
        print(f"--- ImageBase, {when}: {struct.unpack_from('<Q', now, 176)[0]:#x}, and the image is at {base:#x}")

    def below_stack(self, low):
        """The parts of the stack's reservation below its committed part, from the top down."""

        def query(address):
            info = C.create_string_buffer(48)
            check(K.VirtualQueryEx(self.process, C.c_void_p(address), info, C.c_size_t(48)))
            return struct.unpack("<QQIIQIIII", info.raw)

        at, found = query(low)[1], []
        while at < low:
            _, _, _, _, size, state, protection, _, _ = query(at)
            kind = "reserved" if state == RESERVED else "guard" if protection & GUARD else f"committed ({protection:#x})"
            found.insert(0, f"{size // 4096} {kind}")
            at += size
        print(f"--- pages below the committed stack: {', '.join(found) or 'none'}")

    def rights(self, start, stop):
        """The rights of each region between two addresses. None stands for memory that can't be read."""
        found = []
        while start < stop:
            start, protection = self.region(start)
            found.append(RIGHTS.get(protection))
        return found

    def image_rights(self, base, when):
        for i, (rva, memory, _, _, writes, executes) in enumerate(self.image.sections):
            found = self.rights(base + rva, base + rva + memory)
            self.say(f"section_* and not_* of section {i}, {when}", all(r == (writes, executes) for r in found), str(found))
        found = self.rights(base, base + 4096)
        self.say(f"headers_read_only, {when}", all(r == (False, False) for r in found), str(found))

    def section_bytes(self, base, when, skip):
        for i, section in enumerate(self.image.sections):
            rva = section[0]
            now, then = self.read(base + rva, section[1]), self.image.bytes_of(section)
            wrong = [] if now == then else [k for k in range(section[1]) if now[k] != then[k] and rva + k not in skip]
            self.say(f"bytes of section {i}, {when}", not wrong, f"{len(wrong)} differ, the first at {rva + wrong[0]:#x}" if wrong else "")

    def at_entry(self, base, block, thread):
        store = (C.c_uint64 * (CONTEXT_BYTES // 8 + 2))()
        at = C.addressof(store) + C.addressof(store) % 16
        C.c_uint32.from_address(at + CONTEXT_FLAGS).value = WANTED
        check(K.GetThreadContext(thread, C.c_void_p(at)))
        quad = lambda offset: C.c_uint64.from_address(at + offset).value  # noqa: E731
        word = lambda offset: C.c_uint32.from_address(at + offset).value  # noqa: E731
        end = base + self.image.size
        self.headers(base, "at the entry")
        self.section_bytes(base, "at the entry (sections_kept)", self.image.table)
        self.image_rights(base, "at the entry (rights_kept)")
        targets = [struct.unpack("<Q", self.read(base + slot, 8))[0] for slot in self.image.slots()]
        outside = all(0 < t < TOP and not base <= t < end for t in targets)
        # That the address is the right function's is not looked at.
        self.say("slots_filled, targets_outside, targets_below_top", outside, f"{len(targets)} slots")

        rsp = quad(RSP)
        top, limit = struct.unpack("<QQ", self.read(block + 8, 16))
        low = rsp // 4096 * 4096
        while (protection := self.region(low - 4096)[1]) is not None and not protection & GUARD:
            low -= 4096
        # The breakpoint has run, so `rip` is one byte behind the entry point.
        self.say("starts_at_entry", quad(RIP) - 1 == base + self.image.entry)
        self.say("stack_committed", low + self.image.commit <= top, f"{top - low} bytes, {self.image.commit} asked for")
        self.below_stack(low)
        self.say("stack_usable", all(r and r[0] for r in self.rights(low, top)))
        self.say("stack_limit", limit == low, f"limit - low = {limit - low}")
        self.say("rsp_in_stack", low <= rsp <= top, f"room = {rsp - low}, used = {top - rsp}")
        self.say("stack_apart, stack_below_top", (top <= base or end <= low) and top <= TOP)
        self.say("mxcsr_control", word(MXCSR) // 64 % 1024 == 0x7E, f"{word(MXCSR):#x}")
        control = C.c_uint16.from_address(at + X87_CONTROL).value
        self.say("x87_control", control % 8192 == 0x27F, f"{control:#x}")
        self.say("direction_clear", not word(EFLAGS) >> 10 & 1, f"{word(EFLAGS):#x}")
        self.say("EnteredAsFunction", rsp % 16 == 8, f"rsp % 16 = {rsp % 16}")

    def run(self, program):
        # Python makes the process, and this thread is then its debugger.
        child = subprocess.Popen([program], creationflags=DEBUG_ONLY_THIS_PROCESS)
        event = (C.c_uint64 * 32)()
        at = C.addressof(event)
        word = lambda offset: C.c_uint32.from_address(at + offset).value  # noqa: E731
        quad = lambda offset: C.c_uint64.from_address(at + offset).value  # noqa: E731
        base = block = 0
        try:
            while True:
                check(K.WaitForDebugEvent(C.byref(event), 0xFFFFFFFF))
                kind, answer = word(0), CONTINUE
                if kind == NEW_PROCESS:
                    K.CloseHandle(C.c_void_p(quad(16)))
                    self.process, thread = C.c_void_p(quad(24)), C.c_void_p(quad(32))
                    base, block = quad(40), quad(56)
                    end = base + self.image.size
                    self.say("base_aligned, base_positive, image_below_top", base % 65536 == 0 and 0 < base and end <= TOP, f"{base:#x}")
                    self.headers(base, "mapped")
                    self.section_bytes(base, "mapped (section_bytes)", ())
                    self.image_rights(base, "mapped")
                    first = self.read(base + self.image.entry, 1)
                    self.write(base + self.image.entry, b"\xcc")
                elif kind == LOAD_DLL:
                    K.CloseHandle(C.c_void_p(quad(16)))
                elif kind == EXCEPTION:
                    if word(16) == BREAKPOINT and quad(32) == base + self.image.entry:
                        self.write(base + self.image.entry, first)
                        self.at_entry(base, block, thread)
                        return self.failed
                    # The breakpoint that the loader has for debuggers, or an exception that the start code of a DLL handles.
                    answer = CONTINUE if word(16) == BREAKPOINT else NOT_HANDLED
                elif kind == END_PROCESS:
                    raise SystemExit("record_entry.py: the program ended before its entry point")
                check(K.ContinueDebugEvent(word(4), word(8), answer))
        finally:
            child.kill()


def main():
    if len(sys.argv) not in (2, 3):
        print("usage: record_entry.py PROGRAM [PAGES]", file=sys.stderr)
        return 2
    program = Path(sys.argv[1]).resolve()
    data = bytearray(program.read_bytes())
    if len(sys.argv) == 2:
        return int(Run(Image(data)).run(str(program)))
    # SizeOfStackReserve is at 224, and SizeOfStackCommit at 232.
    struct.pack_into("<Q", data, 232, struct.unpack_from("<Q", data, 224)[0] - 4096 * int(sys.argv[2]))
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        copy = Path(folder) / program.name
        copy.write_bytes(data)
        return int(Run(Image(data)).run(str(copy)))


if __name__ == "__main__":
    sys.exit(main())
