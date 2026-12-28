# What Windows must match

The claim: take a real run of a process on x86-64 Windows and read its calls as events (below). Follow them with `run` from `State.initial`. Then the answer is never `impossible` before it is `undefined`, as long as the assumptions hold.

It is tested on one machine (Testing), not proved. It is one-sided: the model also allows runs that Windows never has. It is about safety alone: nothing says that a call returns, that a wait ends or that a call succeeds.

## How a real run is read

- **Start.** `start` stands for the moment when the thread enters the function, with the arguments that the function gets. A parameter that is narrower than 64 bits counts at its own width, and a negative `int` as its two's complement.
- **Buffers.** For a pointer, the argument is the memory that the program lets the call use: `bytes` to read, `room` to write, `cell` for both. The program owns that memory from the start to the return: no other thread writes what the call reads, or uses what it writes.
- **Return.** `finish` stands for the moment when the function returns. The result is at the width of its type. `outputs` has for each buffer the bytes from its first one up to the last one that Windows wrote; bytes between that it left alone count with the value that they had.
- **Order.** Events of one thread are in their order. Events of two threads are in any order that fits real time. The claim holds for each such order.
- **Threads.** `begin` is the first instruction of the thread's start function, and `leave` its return. Threads that Windows itself starts in the process are not in the model.
- **The end.** `ExitProcess` and `TerminateProcess` start and never return. `mayEndWith` says with which code the process may end. A process that ends in another way, such as by an exception, is not in the model from then on.

## What is assumed

Each row of `Rows` is an assumption about one function, and follows Microsoft's page on it, which `rattle/library/std/src/os/windows/` names. Beyond the rows:

1. **Memory.** A call uses no memory of the program but the buffers that it was given, those behind a pointer that it gave back (`behind`), the word of `WaitOnAddress`, and what `VirtualFree` and `FreeEnvironmentStringsW` take back. The memory that `VirtualAlloc` gives holds zeros, and no one else has it.
2. **Handles.** A handle that Windows gives is new: no open one has its number. It fits in 32 bits, sign-extended (documented under "Interprocess Communication Between 32-bit and 64-bit Applications").
3. **Nobody else closes them.** No other process, and no DLL in this one, closes a handle of the program or changes its flags.
4. **Failures.** A call that fails, but for a call of Winsock or one whose result is the code itself, leaves a code that is not zero in `GetLastError`. Winsock does so in `WSAGetLastError`. A program must not use either after a call that succeeded, but for `SetLastError`.
5. **No hooks.** The functions are those of Windows. No other software has changed them, and none runs code in the process.
6. **Standard handles.** What `GetStdHandle` gives was not opened with `FILE_FLAG_OVERLAPPED`. Whoever starts the program decides that, and with such a handle a call may use its buffers after it has returned.
7. **The processor.** The calling convention and what a call does to registers are not here. The x64 convention of the backend covers them.

### Without a page that says so

No page of Microsoft's is known to say these. `std` or the runtime needs them, or the recorder showed them:

- **A handle is a multiple of 4.** `std` tells a socket from a file by the two low bits of a descriptor. The recorder checks it for each handle that it gets.
- **A socket is a kernel handle**, so that `SetHandleInformation` works on it and its number is no other handle's. A layered service provider that makes sockets of its own breaks this.
- **No handle.** The functions with an `io` parameter fail for 0 and all ones, and do nothing else.
- **`WSAPoll`** sets `POLLNVAL` for an entry to skip, and does not count it. The page says only that such an entry is skipped.
- **`WSAStartup`** fills only the versions for sure. Windows 11 leaves other parts of `WSADATA` as they were.
- **A failed `closesocket`** leaves the socket open, as the page says of `WSAEWOULDBLOCK`. The model takes this for each failure.
- **`GetCommandLineW`** gives the same pointer at each call, and the clocks of two threads differ by at most one tick, as the page on time stamps says of comparisons between threads.

## Testing

`trace/record.py` was run on Windows 11 Pro, build 26300 (x86-64), on 21 December 2026. It made 14 runs that call each of
the 88 functions at least once, with 6 threads at a time in one run, and `win-trace` allowed all of them. `trace/plant.py`
changed them in 15 ways, and `win-trace` stopped at each.

The first recording found two mistakes in the model, both now corrected: the rows of `WSAStartup` and `WSAPoll` promised more than Windows does.

A later recording found a third, also corrected. Windows gave a handle's number to a second thread before the first thread's `CloseHandle` had returned, and the second thread closed it in turn. The model took the first close for a use of the new handle and refused the second one. `trace/recorded/threads.trace` is that recording. After the correction, 40 more recordings of the threads were allowed, and 5 closes in them were of this kind.

The 14 `.trace` files of the last recording are in `trace/recorded/`, so `win-trace` and `plant.py` can be run on them on any system. The first recording had 150 rounds in each of its 6 threads. This one has 40, to keep the files small.

The traces hold no paths, names or addresses of the machine: texts are written as `x`, and the network settings, and the serial number of the disk and the number of the file in `GetFileInformationByHandle`, as zeros. The lengths of the texts, the times and the handles are the real ones, and so are the names and numbers in the listing of a folder, which are those of the recorder's own temporary files.

The recorder looks at 64 bytes behind each buffer, so it does not see a write further away. `finish_writes` is about the replies that the model allows, not about what Windows did outside those bytes.

A test shows that the model is not wrong in those runs. It does not show that it is right in others: other releases of Windows, other arguments and other errors are not tested. Those calls are the recorder's own, in Python.

### Rattle programs

`trace/record_program.py` records a Rattle program as it is, by being its debugger. On the same machine and day it recorded 84: the 4 programs of `trace/programs/`, 26 of `rattle/tests/first_programs` and 54 tests of `rattle/library/std/tests`. `std` and `link_windows` were those of `main` at 85e78f538. The compiler that built them was the unofficial preview `compiler-windows-preview-1`, which is a day older.

- The model allows 83 of them. The other one is the test of signals, which stops at `TlsAlloc`, a function that has no row.
- They call 73 of the 88 functions. These were not called: `CompareStringOrdinal`, `DeviceIoControl`, `GetAdaptersAddresses`, `GetFileSizeEx`, `GetHandleInformation`, `GetNetworkParams`, `MoveFileExW`, `ReadConsoleW`, `ReOpenFile`, `SetFileAttributesW`, `SetLastError`, `Sleep`, `WakeByAddressSingle`, `WSACleanup` and `WSAIoctl`. So nothing has checked that their rows cover what `std` passes.
- The test of links stopped early, since Windows lets only some users make a symbolic link.
- Two tests that use up all threads or all handles were followed for their first 20,000 events only.
- `trace/programs/wrong.rt` makes five mistakes, and `win-trace` stops at each.

The recorder takes the size of a buffer from the row, so it can't show that a row gives a buffer the wrong size. It does not see a write past the end of one either.
