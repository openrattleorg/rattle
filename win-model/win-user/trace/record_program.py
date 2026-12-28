# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""record_program.py WIN-TRACE TRACE PROGRAM [ARGUMENT]...: runs a Rattle program on this Windows machine and writes the calls
that it makes, for `win-trace`. Its standard streams are this script's. The exit status is the program's.

The script is the program's debugger. Before the first instruction it puts, in the program's import table, the address of a trap
in the place of each function. At the trap it writes the start of the call, and at another trap, where the call returns to, it
writes the return. Every thread stands still while a trap is handled, so the order of the lines is one that the calls had. The
program itself is not changed, and it needs no other build.

What a parameter is comes from the model's table (`win-trace --rows`), so a new row needs nothing here. A function that the
table lacks stops the recording: the line `start THREAD NAME` can't be read by `win-trace`.

A buffer that Windows only writes is filled with one odd byte before the call. After it, the bytes up to the last one that
changed count as written, and the ones behind get their old values again. Up to two last bytes may be equal to the fill by chance:
if the table promises them, a comment says so and they count. What lies behind a buffer belongs to the program, whose other
threads may change it, so a write past the end is not seen here (`record.py` sees one).

The trace has no text or data of the program. It shows only the small buffers whose size the table fixes (numbers, times,
`OVERLAPPED`) and the lists for `WSAPoll`. All others are written as letters `x`, with their zeros if they are texts.
"""

import ctypes as C
import os
import struct
import subprocess
import sys

K = C.WinDLL("kernel32", use_last_error=True)
for name, result in (("VirtualAllocEx", C.c_uint64), ("GetProcAddress", C.c_uint64), ("GetModuleHandleW", C.c_uint64)):
    getattr(K, name).restype = result

DEBUG_ONLY_THIS_PROCESS = 2
CONTINUE, NOT_HANDLED = 0x10002, 0x80010001
BREAKPOINT, INVALID_HANDLE = 0x80000003, 0xC0000008
EXCEPTION, NEW_THREAD, NEW_PROCESS, END_THREAD, END_PROCESS, LOAD_DLL = 1, 2, 3, 4, 5, 6
# In CONTEXT for x86-64: where each register is.
CONTEXT_BYTES, CONTEXT_FLAGS, CONTROL_AND_INTEGER = 1232, 0x30, 0x100003
RAX, RCX, RDX, RSP, R8, R9, RIP = 0x78, 0x80, 0x88, 0x98, 0xB8, 0xC0, 0xF8
STUB_BYTES = 16
SHOWN_BYTES = 32

DLLS = {
    "kernel32.dll": "kernel32", "api-ms-win-core-synch-l1-2-0.dll": "synch", "ws2_32.dll": "ws2_32",
    "iphlpapi.dll": "iphlpapi", "bcryptprimitives.dll": "bcryptprimitives",
}  # fmt: skip


def check(done):
    if not done:
        raise C.WinError(C.get_last_error())
    return done


def number(data):
    return int.from_bytes(data, "little")


def hide(data):
    """Each UTF-16 unit that is not zero becomes an `x`. An odd last byte stays."""
    whole = len(data) // 2 * 2
    return b"".join(b"\0\0" if data[i : i + 2] == b"\0\0" else b"x\0" for i in range(0, whole, 2)) + data[whole:]


def digits(data):
    return f"00*{len(data)}" if len(data) > 256 and not any(data) else data.hex()


class Row:
    def __init__(self, line):
        self.dll, self.name, bits, self.behind, *self.params = line.split(" ")
        self.mask = (1 << int(bits)) - 1


class Call:
    """A call that has not returned."""

    def __init__(self, row, args, back, buffers):
        self.row, self.args, self.back, self.buffers = row, args, back, buffers


class Buffer:
    def __init__(self, param, address, size, old, fill, words):
        self.kind, self.address, self.size, self.old, self.fill, self.words = param.split(":")[0], address, size, old, fill, words
        # A struct or number, and a list for `WSAPoll`. The rest is the program's own data, which the model does not look at.
        self.is_shown = self.kind == "polled" or (param.split(":")[1] == "fixed" and size <= SHOWN_BYTES)

    def shown(self, data):
        """What the trace tells of the buffer."""
        if self.is_shown:
            return digits(data)
        return digits(hide(data) if self.words[:1] == ["text"] else b"x" * len(data))


class Recorder:
    def __init__(self, rows, path):
        self.rows = rows
        self.file = open(path, "w", encoding="ascii", newline="\n")
        self.process = None
        self.handles = {}
        self.numbers = {}
        self.threads = 0
        self.ending = False
        self.calls = {}
        self.traps = []
        self.stubs = 0
        self.fills = 0
        self.ready = False
        self.image = range(0)

    def line(self, text):
        self.file.write(text + "\n")

    # ---- The memory and the registers of the program.

    def read(self, address, size):
        data = C.create_string_buffer(size)
        done = C.c_size_t()
        check(K.ReadProcessMemory(self.process, C.c_void_p(address), data, C.c_size_t(size), C.byref(done)))
        return data.raw

    def write(self, address, data):
        done = C.c_size_t()
        check(K.WriteProcessMemory(self.process, C.c_void_p(address), data, C.c_size_t(len(data)), C.byref(done)))

    def text(self, address, block=False):
        """The UTF-16 text at an address with its zero, or the block of texts with its last one."""
        data = b""
        while True:
            # Up to the end of the page, since the next one may not be there.
            piece = self.read(address + len(data), 4096 - (address + len(data)) % 4096)
            data += piece
            for i in range(max(0, (len(data) - len(piece)) // 2 * 2 - 2), len(data) - 1, 2):
                if data[i : i + 2] == b"\0\0" and (not block or i == 0 or data[i - 2 : i] == b"\0\0"):
                    return data[: i + 2]

    def registers(self, thread):
        store = (C.c_uint64 * (CONTEXT_BYTES // 8 + 2))()
        at = C.addressof(store) + C.addressof(store) % 16
        C.c_uint32.from_address(at + CONTEXT_FLAGS).value = CONTROL_AND_INTEGER
        check(K.GetThreadContext(self.handles[thread], C.c_void_p(at)))
        return store, at

    def set_register(self, thread, context, register, value):
        C.c_uint64.from_address(context[1] + register).value = value
        check(K.SetThreadContext(self.handles[thread], C.c_void_p(context[1])))

    # ---- The traps.

    def imports(self, base):
        """The slots of the import table: where each is, its DLL and its name."""
        pe = base + number(self.read(base + 0x3C, 4))
        self.image = range(base, base + number(self.read(pe + 24 + 56, 4)))
        directory = base + number(self.read(pe + 24 + 112 + 8, 4))
        while True:
            lookup, _, _, name, slots = struct.unpack("<IIIII", self.read(directory, 20))
            if name == 0:
                return
            dll = self.name(base + name).lower()
            at = 0
            while entry := number(self.read(base + (lookup or slots) + at, 8)):
                yield base + slots + at, dll, self.name(base + (entry & 0x7FFFFFFF) + 2)
                at += 8
            directory += 20

    def name(self, address):
        data = b""
        while not data.endswith(b"\0"):
            data += self.read(address + len(data), 1)
        return data[:-1].decode("ascii")

    def plant(self, base):
        slots = list(self.imports(base))
        self.stubs = check(K.VirtualAllocEx(self.process, None, C.c_size_t(STUB_BYTES * (len(slots) + 1)), 0x3000, 0x40))
        # The first trap is where calls return to.
        self.write(self.stubs, b"\xcc" * STUB_BYTES * (len(slots) + 1))
        for k, (slot, dll, name) in enumerate(slots, 1):
            old = C.c_uint32()
            check(K.VirtualProtectEx(self.process, C.c_void_p(slot), C.c_size_t(8), 4, C.byref(old)))
            self.traps.append((DLLS.get(dll, dll), name, number(self.read(slot, 8))))
            self.write(slot, struct.pack("<Q", self.stubs + STUB_BYTES * k))
            check(K.VirtualProtectEx(self.process, C.c_void_p(slot), C.c_size_t(8), old, C.byref(old)))

    # ---- The calls.

    def size(self, words, args):
        """The bytes of a buffer, from the words of its extent, and the words behind them."""
        if words[0] == "fixed":
            return int(words[1]), words[2:]
        if words[0] == "items":
            return (args[int(words[1])] & 0xFFFFFFFF) * int(words[2]), words[3:]
        where = args[int(words[1])]
        return number(self.read(where, 4)) if where else 0, words[2:]

    def start(self, thread, trap, context):
        dll, name, target = self.traps[trap]
        me = self.numbers[thread]
        row = self.rows.get(name)
        if row is None or row.dll != dll:
            self.line(f"start {me} {name}")
            raise SystemExit(f"record_program.py: the model has no {name} of {dll}")
        register = lambda offset: C.c_uint64.from_address(context[1] + offset).value  # noqa: E731
        stack = register(RSP)
        count = len(row.params)
        args = [register(r) for r in (RCX, RDX, R8, R9)][:count]
        if count > 4:
            args += struct.unpack(f"<{count - 4}Q", self.read(stack + 0x28, 8 * (count - 4)))
        # The other half of a register that holds 32 bits means nothing.
        args = [value & 0xFFFFFFFF if param == "number:32" else value for param, value in zip(row.params, args)]
        shown, buffers = [], {}
        for k, (param, value) in enumerate(zip(row.params, args)):
            kind, *words = param.split(":")
            if kind == "number":
                shown.append(str(value))
            elif value == 0:
                shown.append("null")
            elif kind == "null":
                shown.append(str(value))
            elif kind == "text":
                shown.append("bytes:" + hide(self.text(value)).hex())
            elif kind == "security":
                shown.append("bytes:" + self.read(value, 24).hex())
            else:
                size, words = (16 * (args[int(words[0])] & 0xFFFFFFFF), []) if kind == "polled" else self.size(words, args)
                old = self.read(value, size) if size else b""
                fill = 0
                if kind == "writes":
                    self.fills = (self.fills + 1) % 60
                    fill = 0x81 + 2 * self.fills
                    if size:
                        self.write(value, bytes([fill]) * size)
                buffers[k] = Buffer(param, value, size, old, fill, words)
                shown.append(f"room:{size}" if kind == "writes" else
                             ("bytes:" if kind == "reads" else "cell:") + buffers[k].shown(old))  # fmt: skip
        self.line(" ".join(["start", str(me), name, *shown]))
        self.calls[thread] = Call(row, args, number(self.read(stack, 8)), buffers)
        self.ending |= name in ("TerminateProcess", "ExitProcess")
        self.write(stack, struct.pack("<Q", self.stubs))
        self.set_register(thread, context, RIP, target)

    def promised(self, call, buffer, result, done):
        """How many bytes the table says that a call that succeeded has written, or 0."""
        kind, *words = buffer.words
        if kind == "whole" or kind == "atMost":
            return buffer.size
        if kind == "first":
            return int(words[0])
        if kind == "result":
            return result
        if kind == "counted" and int(words[0]) in done:
            return number(done[int(words[0])][:4]) * int(words[1])
        return 0

    def finish(self, thread, context):
        call = self.calls.pop(thread)
        result = C.c_uint64.from_address(context[1] + RAX).value & call.row.mask
        done, notes = {}, []
        # The counts come behind the buffers that they are for.
        for k, buffer in sorted(call.buffers.items(), reverse=True):
            now = self.read(buffer.address, buffer.size) if buffer.size else b""
            if buffer.kind == "reads":
                if now != buffer.old:
                    done[k] = now
            elif buffer.kind != "writes":
                done[k] = now
            else:
                data = now.rstrip(bytes([buffer.fill]))
                missing = min(self.promised(call, buffer, result, done), buffer.size) - len(data)
                if data and 0 < missing <= 2:
                    notes.append(f"# the last {missing} bytes of {k} were the fill")
                    data = now[: len(data) + missing]
                if len(data) < buffer.size:
                    self.write(buffer.address + len(data), buffer.old[len(data) :])
                if data:
                    done[k] = data
        outputs = []
        for k, data in sorted(done.items()):
            outputs.append(f"{k}:{call.buffers[k].shown(data)}")
        if call.row.behind != "nothing" and result:
            outputs.append("behind:" + hide(self.text(result, call.row.behind == "environment")).hex())
        for note in notes:
            self.line(note)
        self.line(" ".join(["finish", str(self.numbers[thread]), str(result), *outputs]))
        self.set_register(thread, context, RIP, call.back)

    # ---- The events.

    def new_thread(self, thread, entry):
        """A thread that Windows made for itself has its start outside the program, and calls nothing through its table."""
        if entry not in self.image:
            return
        value = C.c_uint64.from_address(self.registers(thread)[1] + RDX).value
        parent = "-"
        for other, call in self.calls.items():
            if call.row.name == "CreateThread" and call.args[2:4] == [entry, value] and not getattr(call, "begun", False):
                parent, call.begun = self.numbers[other], True
                break
        self.threads += 1
        self.numbers[thread] = self.threads
        self.line(f"begin {self.numbers[thread]} {parent}")

    def exception(self, thread, code, address):
        if code == BREAKPOINT:
            if not self.ready:
                self.ready = True
                return CONTINUE
            trap, rest = divmod(address - self.stubs, STUB_BYTES)
            if rest == 0 and 0 <= trap <= len(self.traps):
                context = self.registers(thread)
                if trap == 0:
                    self.finish(thread, context)
                else:
                    self.start(thread, trap - 1, context)
                return CONTINUE
        # With a debugger, `CloseHandle` and others raise this for a bad handle. Without one they only fail.
        if code == INVALID_HANDLE:
            return CONTINUE
        self.line(f"# exception {code:#x}")
        return NOT_HANDLED

    def run(self, command):
        # Python makes the process, and this thread is then its debugger.
        child = subprocess.Popen(command, creationflags=DEBUG_ONLY_THIS_PROCESS)
        event = (C.c_uint64 * 32)()
        at = C.addressof(event)
        word = lambda offset: C.c_uint32.from_address(at + offset).value  # noqa: E731
        quad = lambda offset: C.c_uint64.from_address(at + offset).value  # noqa: E731
        base = 0
        try:
            while True:
                check(K.WaitForDebugEvent(C.byref(event), 0xFFFFFFFF))
                kind, process, thread, answer = word(0), word(4), word(8), CONTINUE
                if kind == NEW_PROCESS:
                    K.CloseHandle(C.c_void_p(quad(16)))
                    self.process, base = C.c_void_p(quad(24)), quad(40)
                    self.handles[thread], self.numbers[thread] = C.c_void_p(quad(32)), 0
                elif kind == NEW_THREAD:
                    self.handles[thread] = C.c_void_p(quad(16))
                    self.new_thread(thread, quad(32))
                elif kind == LOAD_DLL:
                    K.CloseHandle(C.c_void_p(quad(16)))
                elif kind == EXCEPTION:
                    first = not self.ready
                    answer = self.exception(thread, word(16), quad(32))
                    if first and self.ready:
                        self.plant(base)
                elif kind == END_THREAD:
                    # Windows gives the number of a thread that has ended to another.
                    if thread in self.numbers and thread not in self.calls and not self.ending:
                        self.line(f"leave {self.numbers.pop(thread)}")
                    self.handles.pop(thread, None)
                elif kind == END_PROCESS:
                    if self.ending:
                        self.line(f"end {word(16)}")
                    check(K.ContinueDebugEvent(process, thread, CONTINUE))
                    break
                check(K.ContinueDebugEvent(process, thread, answer))
        except BaseException:
            child.kill()
            raise
        finally:
            self.file.close()
        code = child.wait()
        # Python takes a status as a signed number.
        return code - (1 << 32) if code >> 31 else code


def main():
    if len(sys.argv) < 4:
        print("usage: record_program.py WIN-TRACE TRACE PROGRAM [ARGUMENT]...", file=sys.stderr)
        return 2
    table = subprocess.run([os.path.abspath(sys.argv[1]), "--rows"], capture_output=True, text=True, check=True).stdout
    rows = {row.name: row for row in map(Row, table.splitlines())}
    return Recorder(rows, sys.argv[2]).run([os.path.abspath(sys.argv[3]), *sys.argv[4:]])


if __name__ == "__main__":
    sys.exit(main())
