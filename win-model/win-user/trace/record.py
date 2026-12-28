# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""record.py FOLDER: calls the functions of the model on this Windows machine and writes what they did, for `win-trace`.

Each case runs in a process of its own and gives one file `FOLDER/CASE.trace`. A case works in a new temporary folder and on
the loopback address, and opens no window. The format is in `../lean/Main.lean`.

What is recorded of a buffer that Windows writes: it is filled with 0xA5 first, with 64 more bytes behind it, and the bytes up
to the last one that changed count as written. So a write past the end shows, and the model refuses it. A last byte that Windows
set to 0xA5 can't be seen; for `ProcessPrng`, whose bytes are random, a comment in the trace says so and the byte counts.

Texts (paths, the command line, the environment) are written as as many letters `x`, and the network settings as zeros, since
they say who uses the machine and the model looks only at where their zeros are. The serial number of the disk and the number of
the file, in `GetFileInformationByHandle`, are zeros too. The start of a call is written before it is
made and its return after it, under one lock, so the order of the lines is one that the calls could have had.
"""

import ctypes as C
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import threading

FILL, GUARD = 0xA5, 64
ONES = 2**64 - 1
INFINITE = 2**32 - 1

DLLS = {
    "kernel32": C.WinDLL("kernel32", use_last_error=True),
    "synch": C.WinDLL("api-ms-win-core-synch-l1-2-0.dll", use_last_error=True),
    "ws2_32": C.WinDLL("ws2_32", use_last_error=True),
    "iphlpapi": C.WinDLL("iphlpapi", use_last_error=True),
    "bcryptprimitives": C.WinDLL("bcryptprimitives", use_last_error=True),
}
SYNCH = {"WaitOnAddress", "WakeByAddressSingle", "WakeByAddressAll"}
SOCKETS = {
    "WSAStartup", "WSACleanup", "WSAGetLastError", "WSASocketW", "closesocket", "bind", "listen", "accept", "connect",
    "shutdown", "send", "recv", "sendto", "recvfrom", "getsockname", "getpeername", "setsockopt", "getsockopt",
    "ioctlsocket", "WSAIoctl", "WSAPoll",
}  # fmt: skip
WIDE_RESULT = {
    "GetStdHandle", "VirtualAlloc", "CreateThread", "GetCurrentProcess", "GetCommandLineW", "GetEnvironmentStringsW",
    "CreateWaitableTimerExW", "CreateFileW", "ReOpenFile", "WSASocketW", "accept",
}  # fmt: skip
NO_RESULT = {"Sleep", "SetLastError", "GetSystemTimePreciseAsFileTime", "WakeByAddressSingle", "WakeByAddressAll"}
TEXT_OUT = {
    "GetModuleFileNameW", "GetCurrentDirectoryW", "GetFullPathNameW", "GetFinalPathNameByHandleW", "GetTempPathW",
    "GetSystemDirectoryW",
}  # fmt: skip
PRIVATE_OUT = {"GetNetworkParams", "GetAdaptersAddresses", "DeviceIoControl"}
# Parts of an output that say which machine it is: the volume's serial number and the file's number.
PRIVATE_PARTS = {"GetFileInformationByHandle": [(28, 32), (44, 52)]}


class Bytes:
    def __init__(self, data):
        self.data = bytes(data)


class Text(Bytes):
    def __init__(self, text):
        super().__init__((text + "\0").encode("utf-16-le"))


class Room:
    def __init__(self, size):
        self.size = size


class Cell(Bytes):
    """Bytes that Windows reads and writes. `data` has the new ones after the call."""


def hide(data):
    """Each UTF-16 unit that is not zero becomes an `x`. An odd last byte stays."""
    whole = len(data) // 2 * 2
    return b"".join(b"\0\0" if data[i : i + 2] == b"\0\0" else b"x\0" for i in range(0, whole, 2)) + data[whole:]


def digits(data):
    """The bytes in hex. Many zeros are written as their count, since the check for secrets in CI can't take very long lines."""
    return f"00*{len(data)}" if len(data) > 256 and not any(data) else data.hex()


class Recorder:
    def __init__(self, path):
        self.file = open(path, "w", encoding="ascii", newline="\n")
        self.lock = threading.Lock()
        self.numbers = threading.local()
        self.numbers.id = 0
        self.threads = 0
        self.keep = []

    def line(self, text):
        self.file.write(text + "\n")
        self.file.flush()

    def call(self, name, *args):
        """Calls a function. Gives its result, and for each `Room` the bytes that were written."""
        dll = DLLS["synch" if name in SYNCH else "ws2_32" if name in SOCKETS else
                   "iphlpapi" if name in ("GetNetworkParams", "GetAdaptersAddresses") else
                   "bcryptprimitives" if name == "ProcessPrng" else "kernel32"]  # fmt: skip
        words, passed, buffers = [], [], {}
        for index, arg in enumerate(args):
            if arg is None:
                words.append("null")
                passed.append(C.c_void_p(None))
            elif isinstance(arg, int):
                words.append(str(arg))
                passed.append(C.c_uint64(arg))
            else:
                size = arg.size if isinstance(arg, Room) else len(arg.data)
                start = bytes([FILL]) * size if isinstance(arg, Room) else arg.data
                # Aligned to 8, as the network functions ask.
                store = (C.c_uint64 * ((size + GUARD) // 8 + 2))()
                C.memset(store, FILL, C.sizeof(store))
                C.memmove(store, start, size)
                buffers[index] = (arg, store, size)
                passed.append(C.byref(store))
                shown = hide(arg.data) if isinstance(arg, Text) else arg.data if isinstance(arg, Bytes) else b""
                words.append(f"room:{size}" if isinstance(arg, Room) else
                             ("cell:" if isinstance(arg, Cell) else "bytes:") + shown.hex())  # fmt: skip
        function = dll[name]
        function.restype = C.c_uint64
        me = self.numbers.id
        with self.lock:
            self.line(" ".join(["start", str(me), name, *words]))
        result = function(*passed)
        result &= 0 if name in NO_RESULT else ONES if name in WIDE_RESULT else 0xFF if name == "CreateSymbolicLinkW" \
            else 0xFFFFFFFF  # fmt: skip
        outputs, rooms, note = [], [], None
        for index, (arg, store, size) in buffers.items():
            now = C.string_at(store, size + GUARD)
            if isinstance(arg, (Room, Cell)):
                tail = now[size:].rstrip(bytes([FILL]))
                if tail:
                    data = now[: size + len(tail)]
                elif isinstance(arg, Cell):
                    data = now[:size]
                else:
                    data = now[:size].rstrip(bytes([FILL]))
                    if name == "ProcessPrng" and len(data) < size:
                        note = f"# the last {size - len(data)} random bytes were {FILL:#x}"
                        data = now[:size]
                if isinstance(arg, Room):
                    rooms.append(data)
                else:
                    arg.data = data
                if isinstance(arg, Cell) or data:
                    shown = hide(data) if name in TEXT_OUT and isinstance(arg, Room) and size != 8 else data
                    if name in PRIVATE_OUT and isinstance(arg, Room) and size > 4:
                        shown = bytes(len(data))
                    for start, end in PRIVATE_PARTS.get(name, []):
                        shown = shown[:start] + bytes(len(shown[start:end])) + shown[end:]
                    outputs.append(f"{index}:{digits(shown)}")
            elif now[:size] != arg.data or now[size:].strip(bytes([FILL])):
                outputs.append(f"{index}:{now[: size + 1].hex()}")
        if name in ("GetCommandLineW", "GetEnvironmentStringsW") and result:
            outputs.append("behind:" + hide(behind(result, name == "GetEnvironmentStringsW")).hex())
        with self.lock:
            if note:
                self.line(note)
            self.line(" ".join(["finish", str(me), str(result), *outputs]))
        return (result, *rooms) if rooms else result

    def thread(self, body, stack=262144):
        """Runs `body` on a thread that `CreateThread` makes. Gives the handle."""
        parent = self.numbers.id
        with self.lock:
            self.threads += 1
            number = self.threads
        returned = []

        def start(_):
            self.numbers.id = number
            with self.lock:
                self.line(f"begin {number} {'-' if returned else parent}")
            try:
                body()
            except BaseException:  # A traceback in a thread of Windows would be lost, and it can hold a path.
                with self.lock:
                    self.line("# a call in this thread failed")
                    self.line("failed")
            with self.lock:
                self.line(f"leave {number}")
            return 0

        routine = C.WINFUNCTYPE(C.c_uint32, C.c_void_p)(start)
        self.keep.append(routine)
        address = C.cast(routine, C.c_void_p).value
        function = DLLS["kernel32"]["CreateThread"]
        function.restype = C.c_uint64
        with self.lock:
            self.line(f"start {parent} CreateThread null {stack} {address} 0 0 null")
        zero = C.c_void_p(None)
        handle = function(zero, C.c_uint64(stack), C.c_uint64(address), C.c_uint64(0), C.c_uint64(0), zero)
        with self.lock:
            self.line(f"finish {parent} {handle}")
            returned.append(True)
        return handle


def behind(address, block):
    """The text at an address with its zero, or the block of texts with its last one."""
    data, at = b"", address
    while True:
        unit = C.string_at(at, 2)
        data, at = data + unit, at + 2
        if unit == b"\0\0" and (not block or data[-4:] == b"\0\0\0\0" or len(data) == 2):
            return data


def number(data):
    return int.from_bytes(data, "little")


# ---- The cases. Each gets a recorder and an empty folder.

READ, WRITE, ALL = 0x80000000, 0x40000000, 7
NEW, OPEN, ALWAYS = 1, 3, 4
FOLDER_FLAG, REPARSE_FLAG = 0x2000000, 0x200000


def case_process(r, folder):
    r.call("SetErrorMode", 0x8003)
    for _ in range(2):
        r.call("GetCurrentProcess")
        r.call("GetCurrentProcessId")
        r.call("GetCommandLineW")
    block = r.call("GetEnvironmentStringsW")
    other = r.call("GetEnvironmentStringsW")
    r.call("FreeEnvironmentStringsW", block)
    r.call("FreeEnvironmentStringsW", other)
    for room in (1, 4, 1024):
        r.call("GetModuleFileNameW", 0, Room(2 * room), room)
        r.call("GetLastError")
    r.call("SetLastError", 1234)
    r.call("GetLastError")
    r.call("GetLastError")
    r.call("GetActiveProcessorCount", 0xFFFF)
    r.call("GetProcessAffinityMask", ONES, Room(8), Room(8))
    for one, two, ignore in (("Path", "PATH", 1), ("a", "b", 0), ("b", "a", 0), ("", "a", 0)):
        a, b = one.encode("utf-16-le"), two.encode("utf-16-le")
        r.call("CompareStringOrdinal", Bytes(a), len(one), Bytes(b), len(two), ignore)
    for size in (1, 16, 4096):
        r.call("ProcessPrng", Room(size), size)


def case_time(r, folder):
    for _ in range(3):
        r.call("QueryPerformanceFrequency", Room(8))
        r.call("QueryPerformanceCounter", Room(8))
        r.call("GetSystemTimePreciseAsFileTime", Room(8))
        r.call("Sleep", 1)
        r.call("SwitchToThread")
    for flags in (0, 2):
        timer = r.call("CreateWaitableTimerExW", None, None, flags, 0x1F0003)
        r.call("WaitForSingleObject", timer, 0)
        r.call("SetWaitableTimerEx", timer, Bytes(struct.pack("<q", -20000)), 0, 0, None, None, 0)
        r.call("WaitForSingleObject", timer, INFINITE)
        r.call("CloseHandle", timer)


def case_memory(r, folder):
    bases = [r.call("VirtualAlloc", None, size, 0x3000, 4) for size in (1, 4096, 65536, 65537, 1 << 20)]
    for base, size in zip(bases, (1, 4096, 65536, 65537, 1 << 20)):
        if any(C.string_at(base, size)):
            r.line("# a new mapping is not zero")
            r.line("failed")
    r.call("VirtualFree", bases[3] + 4096, 0, 0x8000)
    r.call("GetLastError")
    r.call("VirtualAlloc", None, 0, 0x3000, 4)
    r.call("GetLastError")
    r.call("VirtualAlloc", None, 1 << 60, 0x3000, 4)
    r.call("GetLastError")
    for base in bases:
        r.call("VirtualFree", base, 0, 0x8000)
    for _ in range(50):
        r.call("VirtualFree", r.call("VirtualAlloc", None, 5000, 0x3000, 4), 0, 0x8000)


def overlapped(offset):
    return Cell(struct.pack("<QQIIQ", 0, 0, offset & 0xFFFFFFFF, offset >> 32, 0))


def case_files(r, folder):
    name = Text(os.path.join(folder, "one.txt"))
    f = r.call("CreateFileW", name, READ | WRITE, ALL, None, NEW, 0, 0)
    r.call("CreateFileW", name, READ, ALL, None, NEW, 0, 0)
    r.call("GetLastError")
    r.call("CreateFileW", Text(os.path.join(folder, "none")), READ, ALL, None, OPEN, 0, 0)
    r.call("GetLastError")
    r.call("GetFileType", f)
    r.call("GetConsoleMode", f, Room(4))
    r.call("WriteConsoleW", f, Bytes(b"a\0"), 1, Room(4), None)
    r.call("ReadConsoleW", f, Room(8), 4, Room(4), None)
    r.call("WriteFile", f, Bytes(b"hello, world"), 12, Room(4), None)
    r.call("WriteFile", f, Bytes(b""), 0, Room(4), None)
    r.call("WriteFile", f, Bytes(b"HELLO"), 5, Room(4), overlapped(7))
    r.call("FlushFileBuffers", f)
    for method in (0, 1, 2):
        r.call("SetFilePointerEx", f, 0, Room(8), method)
    r.call("SetFilePointerEx", f, ONES, Room(8), 0)
    r.call("GetLastError")
    r.call("SetFilePointerEx", f, 0, None, 0)
    r.call("ReadFile", f, Room(5), 5, Room(4), None)
    r.call("ReadFile", f, Room(100), 100, Room(4), None)
    r.call("ReadFile", f, Room(100), 100, Room(4), None)
    r.call("ReadFile", f, Room(4), 4, Room(4), overlapped(2))
    r.call("ReadFile", f, Room(4), 4, Room(4), overlapped(1000))
    r.call("GetLastError")
    r.call("GetFileSizeEx", f, Room(8))
    r.call("GetFileInformationByHandle", f, Room(52))
    for kind, size in ((0, 40), (1, 24), (9, 8), (0, 8), (1, 100)):
        r.call("GetFileInformationByHandleEx", f, kind, Room(size), size)
    r.call("SetFileTime", f, None, Bytes(struct.pack("<Q", 132000000000000000)), Bytes(struct.pack("<Q", 132000000000000000)))
    r.call("SetFileInformationByHandle", f, 6, Bytes(struct.pack("<q", 3)), 8)
    r.call("GetFileSizeEx", f, Room(8))
    r.call("LockFileEx", f, 3, 0, 10, 0, overlapped(0))
    second = r.call("ReOpenFile", f, READ, ALL, 0)
    r.call("LockFileEx", second, 3, 0, 10, 0, overlapped(5))
    r.call("GetLastError")
    r.call("UnlockFileEx", f, 0, 10, 0, overlapped(0))
    r.call("UnlockFileEx", f, 0, 10, 0, overlapped(0))
    r.call("GetLastError")
    for room in (0, 4, 600):
        r.call("GetFinalPathNameByHandleW", f, Room(2 * room) if room else None, room, 0)
    r.call("DeviceIoControl", f, 0x900A8, None, 0, Room(0x4000), 0x4000, Room(4), None)
    r.call("GetLastError")
    r.call("CloseHandle", second)
    r.call("WriteFile", r.call("CreateFileW", name, READ, ALL, None, OPEN, 0, 0), Bytes(b"a"), 1, Room(4), None)
    r.call("GetLastError")
    r.call("CloseHandle", f)
    # A handle that a child would inherit.
    given = r.call("CreateFileW", name, READ, ALL, Bytes(struct.pack("<IIQII", 24, 0, 0, 1, 0)), OPEN, 0, 0)
    r.call("GetHandleInformation", given, Room(4))
    r.call("CloseHandle", given)
    # The calls that `std` makes for a standard stream that is not there.
    for none in (0, ONES):
        r.call("GetFileType", none)
        r.call("ReadFile", none, Room(1), 1, Room(4), None)
        r.call("GetLastError")


def case_names(r, folder):
    def at(*parts):
        return Text(os.path.join(folder, *parts))

    r.call("CreateDirectoryW", at("d"), None)
    r.call("CreateDirectoryW", at("d"), None)
    r.call("GetLastError")
    f = r.call("CreateFileW", at("d", "a"), READ | WRITE | 0x10000, ALL, None, ALWAYS, 0, 0)
    r.call("CreateHardLinkW", at("d", "b"), at("d", "a"), None)
    r.call("CreateSymbolicLinkW", at("d", "l"), Text("a"), 2)
    r.call("GetLastError")
    r.call("GetFileAttributesW", at("d"))
    r.call("GetFileAttributesW", at("none"))
    r.call("GetLastError")
    r.call("SetFileAttributesW", at("d", "b"), 1)
    r.call("SetFileAttributesW", at("d", "b"), 0x80)
    r.call("MoveFileExW", at("d", "b"), at("d", "c"), 0)
    r.call("MoveFileExW", at("d", "none"), at("d", "c"), 1)
    r.call("GetLastError")
    r.call("SetFileInformationByHandle", f, 21, Bytes(struct.pack("<I", 3)), 4)
    r.call("CloseHandle", f)
    d = r.call("CreateFileW", at("d"), READ, ALL, None, OPEN, FOLDER_FLAG, 0)
    while r.call("GetFileInformationByHandleEx", d, 10, Room(4096), 4096)[0]:
        pass
    r.call("GetLastError")
    r.call("CloseHandle", d)
    # A junction, which needs no right that a symbolic link needs.
    made = subprocess.run(["cmd", "/c", "mklink", "/J", os.path.join(folder, "j"), os.path.join(folder, "d")], capture_output=True)
    if made.returncode == 0:
        j = r.call("CreateFileW", at("j"), 0x80, ALL, None, OPEN, FOLDER_FLAG | REPARSE_FLAG, 0)
        r.call("GetFileInformationByHandleEx", j, 9, Room(8), 8)
        r.call("DeviceIoControl", j, 0x900A8, None, 0, Room(0x4000), 0x4000, Room(4), None)
        r.call("DeviceIoControl", j, 0x900A8, None, 0, Room(16), 16, Room(4), None)
        r.call("GetLastError")
        r.call("CloseHandle", j)
    before = os.getcwd()
    r.call("SetCurrentDirectoryW", at("d"))
    r.call("SetCurrentDirectoryW", at("none"))
    r.call("GetLastError")
    for room in (0, 2, 600):
        buffer = Room(2 * room) if room else None
        r.call("GetCurrentDirectoryW", room, buffer)
        r.call("GetTempPathW", room, buffer)
        r.call("GetSystemDirectoryW", buffer, room)
        r.call("GetFullPathNameW", Text("x\\..\\y"), room, buffer, None)
        r.call("GetFullPathNameW", Text("y"), room, buffer, Room(8))
    r.call("SetCurrentDirectoryW", Text(before))


def case_pipes(r, folder):
    done, read, write = r.call("CreatePipe", Room(8), Room(8), None, 0)
    read, write = number(read), number(write)
    for h in (read, write):
        r.call("GetFileType", h)
        r.call("GetHandleInformation", h, Room(4))
    r.call("WriteFile", write, Bytes(b"abc"), 3, Room(4), None)
    r.call("ReadFile", read, Room(10), 10, Room(4), None)
    r.call("GetFileSizeEx", read, Room(8))
    r.call("SetHandleInformation", read, 1, 1)
    r.call("GetHandleInformation", read, Room(4))
    done, copy = r.call("DuplicateHandle", ONES, write, ONES, Room(8), 0, 0, 2)
    r.call("GetHandleInformation", number(copy), Room(4))
    r.call("CloseHandle", write)
    r.call("CloseHandle", number(copy))
    r.call("ReadFile", read, Room(10), 10, Room(4), None)
    r.call("GetLastError")
    r.call("ReOpenFile", read, READ, ALL, 0)
    r.call("GetLastError")
    r.call("CloseHandle", read)
    # Protected from closing: the close fails. The model lets the program do nothing more with it.
    done, read, write = r.call("CreatePipe", Room(8), Room(8), None, 0)
    r.call("SetHandleInformation", number(read), 2, 2)
    r.call("CloseHandle", number(read))
    r.call("GetLastError")
    r.call("CloseHandle", number(write))


def case_standard(r, folder):
    for which in (0xFFFFFFF6, 0xFFFFFFF5, 0xFFFFFFF4, 0xFFFFFFF5):
        h = r.call("GetStdHandle", which)
        r.call("GetFileType", h)
        r.call("GetConsoleMode", h, Room(4))
        if h not in (0, ONES):
            r.call("GetHandleInformation", h, Room(4))


def case_console(r, folder):
    """The process has a console with no window (`CREATE_NO_WINDOW`)."""
    out = r.call("CreateFileW", Text("CONOUT$"), READ | WRITE, 3, None, OPEN, 0, 0)
    into = r.call("CreateFileW", Text("CONIN$"), READ | WRITE, 3, None, OPEN, 0, 0)
    if ONES in (out, into):
        r.line("# there is no console here")
        return
    r.call("GetFileType", out)
    r.call("GetConsoleMode", out, Room(4))
    r.call("WriteConsoleW", out, Bytes("héllo\r\n".encode("utf-16-le")), 7, Room(4), None)
    r.call("WriteFile", out, Bytes(b"hi\r\n"), 4, Room(4), None)
    r.call("FlushFileBuffers", out)
    keys = b"".join(
        struct.pack("<HHIHHHHI", 1, 0, down, 1, key, 0, ord(letter), 0)
        for letter, key in (("h", 0x48), ("i", 0x49), ("\r", 0x0D))
        for down in (1, 0)
    )
    count = C.c_uint32()
    C.WinDLL("kernel32").WriteConsoleInputW(C.c_uint64(into), keys, 6, C.byref(count))
    r.call("ReadConsoleW", into, Room(2), 1, Room(4), None)
    r.call("ReadConsoleW", into, Room(64), 32, Room(4), Cell(struct.pack("<IIII", 16, 0, 1 << 26, 0)))
    r.call("CloseHandle", into)
    r.call("CloseHandle", out)


def address4(port, host=0x0100007F):
    return struct.pack("<HHI8x", 2, int.from_bytes(port.to_bytes(2, "big"), "little"), host)


def case_sockets(r, folder):
    r.call("WSAGetLastError")
    r.call("WSAStartup", 0x202, Room(408))
    r.call("WSAStartup", 0x202, Room(408))
    r.call("WSACleanup")

    def tcp():
        return r.call("WSASocketW", 2, 1, 6, None, 0, 0x81)

    server = tcp()
    r.call("GetHandleInformation", server, Room(4))
    r.call("SetHandleInformation", server, 1, 0)
    r.call("setsockopt", server, 0xFFFF, 0xFFFFFFFB, Bytes(struct.pack("<I", 1)), 4)
    r.call("bind", server, Bytes(address4(0)), 16)
    r.call("bind", server, Bytes(address4(0)), 16)
    r.call("WSAGetLastError")
    r.call("listen", server, 0x7FFFFFFF)
    size = Cell(struct.pack("<I", 128))
    done, name = r.call("getsockname", server, Room(128), size)
    port = int.from_bytes(name[2:4], "big")
    r.call("getsockname", server, Room(4), Cell(struct.pack("<I", 4)))
    r.call("WSAGetLastError")
    client = tcp()
    r.call("getpeername", client, Room(128), Cell(struct.pack("<I", 128)))
    r.call("WSAGetLastError")
    r.call("connect", client, Bytes(address4(port)), 16)
    taken = r.call("accept", server, Room(128), Cell(struct.pack("<I", 128)))[0]
    r.call("getpeername", taken, Room(128), Cell(struct.pack("<I", 128)))
    for level, option, room in ((6, 1, 4), (0xFFFF, 8, 4), (0xFFFF, 0x1007, 4), (0xFFFF, 0x1008, 4), (0xFFFF, 0x80, 4), (0xFFFF, 0x1002, 1)):
        r.call("getsockopt", client, level, option, Room(room), Cell(struct.pack("<I", room)))
    r.call("setsockopt", client, 6, 1, Bytes(struct.pack("<I", 1)), 4)
    r.call("setsockopt", client, 6, 9999, Bytes(struct.pack("<I", 1)), 4)
    r.call("WSAGetLastError")
    r.call("send", client, Bytes(b"hello"), 5, 0)
    for timeout in (1000, 0):
        r.call("WSAPoll", Cell(struct.pack("<QhhI", taken, 0x100, 0, 0) + struct.pack("<QhhI", ONES, 0x100, 0, 0) + struct.pack("<QhhI", client, 0x10, 0, 0)), 3, timeout)
    r.call("recv", taken, Room(2), 2, 2)
    r.call("recv", taken, Room(100), 100, 0)
    r.call("ioctlsocket", taken, 0x8004667E, Cell(struct.pack("<I", 1)))
    r.call("recv", taken, Room(100), 100, 0)
    r.call("WSAGetLastError")
    r.call("WSAPoll", Cell(struct.pack("<QhhI", taken, 0x100, 0, 0)), 1, 5)
    r.call("shutdown", client, 1)
    r.call("WSAPoll", Cell(struct.pack("<QhhI", taken, 0x100, 0, 0)), 1, 1000)
    r.call("recv", taken, Room(100), 100, 0)
    again = tcp()
    r.call("connect", again, Bytes(address4(port)), 16)
    last = r.call("accept", server, None, None)
    for s in (again, last, taken, client, server):
        r.call("closesocket", s)
    # Datagrams. The second does not fit.
    one, two = (r.call("WSASocketW", 2, 2, 17, None, 0, 0x81) for _ in range(2))
    r.call("bind", one, Bytes(address4(0)), 16)
    port = int.from_bytes(r.call("getsockname", one, Room(16), Cell(struct.pack("<I", 16)))[1][2:4], "big")
    r.call("WSAIoctl", one, 0x9800000C, Bytes(struct.pack("<I", 0)), 4, None, 0, Room(4), None, 0)
    r.call("sendto", two, Bytes(b"datagram"), 8, 0, Bytes(address4(port)), 16)
    r.call("sendto", two, Bytes(b"datagram"), 8, 0, Bytes(address4(port)), 16)
    r.call("recvfrom", one, Room(100), 100, 0, Room(128), Cell(struct.pack("<I", 128)))
    r.call("recvfrom", one, Room(3), 3, 0, None, None)
    r.call("WSAGetLastError")
    r.call("closesocket", one)
    r.call("closesocket", two)
    r.call("WSACleanup")


def case_network(r, folder):
    size = Cell(struct.pack("<I", 0))
    r.call("GetNetworkParams", None, size)
    r.call("GetNetworkParams", Room(number(size.data)), size)
    size = Cell(struct.pack("<I", 0))
    r.call("GetAdaptersAddresses", 0, 0x27, None, None, size)
    room = number(size.data) + 4096
    r.call("GetAdaptersAddresses", 0, 0x27, None, Room(room), Cell(struct.pack("<I", room)))


def case_threads(r, folder):
    """Several threads that open, close, map and free at once, so that Windows gives numbers and addresses again."""

    def work(name):
        def body():
            for i in range(40):
                h = r.call("CreateFileW", Text(os.path.join(folder, name)), READ | WRITE, ALL, None, ALWAYS, 0, 0)
                r.call("WriteFile", h, Bytes(b"x" * i), i, Room(4), None)
                base = r.call("VirtualAlloc", None, 1 + 1000 * i, 0x3000, 4)
                r.call("QueryPerformanceCounter", Room(8))
                r.call("CloseHandle", h)
                r.call("VirtualFree", base, 0, 0x8000)
                r.call("CreateFileW", Text(os.path.join(folder, "none")), READ, ALL, None, OPEN, 0, 0)
                r.call("GetLastError")

        return body

    handles = [r.thread(work(f"t{i}")) for i in range(6)]
    for h in handles:
        r.call("WaitForSingleObject", h, 1)
    for h in handles:
        r.call("WaitForSingleObject", h, INFINITE)
        r.call("CloseHandle", h)


def case_waits(r, folder):
    word = C.c_uint32(0)
    where = C.addressof(word)
    four = Bytes(struct.pack("<I", 0))
    r.call("WaitOnAddress", where, four, 4, 5)
    r.call("GetLastError")
    r.call("WaitOnAddress", where, Bytes(struct.pack("<I", 1)), 4, INFINITE)
    r.call("WakeByAddressAll", where)

    def sleeper():
        while word.value == 0:
            r.call("WaitOnAddress", where, four, 4, INFINITE)

    handles = [r.thread(sleeper) for _ in range(3)]
    r.call("Sleep", 20)
    r.call("WakeByAddressSingle", where)
    r.call("Sleep", 5)
    word.value = 1
    r.call("WakeByAddressAll", where)
    for h in handles:
        r.call("WaitForSingleObject", h, INFINITE)
        r.call("CloseHandle", h)


def case_exit(r, folder):
    r.call("ExitProcess", 7)


def case_terminate(r, folder):
    r.call("TerminateProcess", ONES, 7)


CASES = {name[5:]: case for name, case in list(globals().items()) if name.startswith("case_")}
ENDS = {"exit", "terminate"}


def main():
    if len(sys.argv) == 5 and sys.argv[1] == "--case":
        recorder = Recorder(sys.argv[3])
        CASES[sys.argv[2]](recorder, sys.argv[4])
        return 0
    if len(sys.argv) != 2:
        print("usage: record.py FOLDER", file=sys.stderr)
        return 2
    os.makedirs(sys.argv[1], exist_ok=True)
    failed = 0
    for name in CASES:
        path = os.path.abspath(os.path.join(sys.argv[1], name + ".trace"))
        folder = tempfile.mkdtemp(prefix="win-user-")
        try:
            command = [sys.executable, "-B", "-X", "faulthandler", __file__, "--case", name, path, folder]
            # A console with no window, pipes for the streams, and few variables, so that the trace has no long line.
            few = {key: os.environ[key] for key in ("SystemRoot", "TEMP", "TMP") if key in os.environ}
            run = subprocess.run(command, capture_output=True, timeout=300, stdin=subprocess.DEVNULL, env=few,
                                 creationflags=0x08000000)
            wanted = 7 if name in ENDS else 0
            good = run.returncode == wanted
            print(f"{name}: {'recorded' if good else f'ended with {run.returncode}, not {wanted}'}")
            if not good:
                failed += 1
                sys.stdout.write(run.stderr.decode(errors="replace")[-2000:])
        finally:
            junction = os.path.join(folder, "j")
            if os.path.lexists(junction):
                os.rmdir(junction)  # The junction alone, not what it points to.
            shutil.rmtree(folder, ignore_errors=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
