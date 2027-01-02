# What Windows must match

The claim: a thread of a process on x86-64 Windows calls an imported function at a moment `x` for which `Starts` holds, and WinUser allows the call. If the call returns, at a moment `y`, then there is a reply for which `Returns` holds and WinUser's `finish` is allowed. Nothing says that a call returns.

It is not tested. The pages below were read in December 2026. "Assumed" means that no page of Microsoft's is known to say it.

## Before the call (`Before`, `Starts`)

| Clause | Says | Source |
|---|---|---|
| `aligned` | `rsp` is a multiple of 16 at the call | [Stack usage][stack] |
| `stack`, shadow space | The caller has 32 bytes above the return address, always | [Calling convention][call] |
| `stack`, arguments | The caller's parameter area holds all arguments | [Stack usage][stack] |
| `arguments`, places | The first four are in `rcx`, `rdx`, `r8`, `r9`, the others above the shadow space, 8 bytes each | [Calling convention][call] |
| `arguments`, narrow ones | Only the bits of the type count. The page asks for no extension | [Calling convention][call] |
| `Widths` | The width of each type | The function's own page, as for WinUser's rows. Compared with the declarations in `rattle/library/std/src/os/windows/`, where there is one |
| `direction` | The direction flag is clear | [Software conventions][soft], for system calls and the C runtime |
| `mxcsr` | Bits 6 to 15 of MXCSR have their standard values | [Calling convention][call] |
| `x87` | The x87 control word has its standard value | [Calling convention][call] |
| `low`, `stack`, below `rsp` | `Assumed.stackBytes` bytes below the return address are committed, and the function needs no more | **Assumed.** No page gives a number |
| `lent`, `apart` | Buffers are the program's, are not null unless empty, lie outside what the call may use of the stack, and share no byte with one that is written | **Assumed**, as the reading of WinUser's buffers: it asks the program for more than the pages do |
| `lent`, `readable` | A buffer that the function reads can be read by the program: it is committed, and its pages allow it | **Assumed**, with the rest of `lent` |
| `alone` | No other thread writes to the call's part of the stack, or to a buffer that it reads | **Assumed**, as the reading of WinUser's buffers |
| `at` | `rip` is what the slot holds | [PE format][pe]: a bound slot holds the function's address |
| `named` | The slot is that of this function, and is filled before the program starts | **Assumed.** The PE format does not say when |

## After the call (`After`, `Returns`, `InProcess`)

| Clause | Says | Source |
|---|---|---|
| `returned` | The thread goes on at the return address | **Assumed.** It is what a call means |
| `stack`, `kept` | `rsp`, `rbx`, `rbp`, `rdi`, `rsi` and `r12` to `r15` are as at the call | [Calling convention][call] |
| `vectors` | The low 128 bits of XMM6 to XMM15 are kept, and nothing above them | [Calling convention][call] |
| `result` | `rax` holds the result at the width of its type. Its other bits are undefined | [Calling convention][call] |
| `direction` | The direction flag is clear | [Software conventions][soft] |
| `mxcsr`, `x87` | Bits 6 to 15 of MXCSR, and the x87 control word, are kept. The status bits are unknown | [Calling convention][call] |
| `During`, scratch | The call may write the shadow space, the return address, and the stack below | [Stack usage][stack] |
| `During`, arguments | It may write the arguments on the stack too | No page forbids it, so nothing is promised of them |
| `During`, the rest | It writes no other memory of the program but the buffers of the row that are written | **Assumed**, as WinUser's assumption 1 |
| `outputs`, `behind` | The thread sees the reply's bytes in the buffers and behind the result, where others leave them alone | The function's page, as for WinUser's rows |
| `zeros` | What `VirtualAlloc` gives holds zeros, where others leave it alone | [VirtualAlloc][alloc] |
| `ordered`, `first` | For the functions that `Assumed.orders` names, the thread's earlier stores have reached memory at some moment of the call, and the thread that the call made takes its first step after it | **Assumed** for each function that a proof names. [Memory ordering][order] lists the wait functions and those that signal an object as barriers, but not `WaitOnAddress`, `WakeByAddressSingle`, `WakeByAddressAll`, `CreateThread`, `VirtualAlloc` or those on files |
| `created` | Only `CreateThread` can have made the thread that begins with this call as its parent | WinUser's row: no other function starts a thread |
| `elsewhere` | Between the two events the thread itself takes no step in WinUser, so `finish` is that of this call. A thread that the call makes may begin there | It is what a call means: the thread is in it until it returns |
| `KeepsMode` | The segments, the system flags and the rights to pages are as before | **Assumed**, and not part of `Returns` |

## How it is to be read

- **The moment of the start** is before the function's first instruction, with the return address on the stack. That is where WinUser's `start` is too.
- **The program's memory** (`Program.own`) is what stays the program's for the whole call. A mapping that `VirtualFree` takes back is not in it, and neither is what `VirtualAlloc` or a pointer in the result gives.
- **Windows' own memory** may change in any way, and nothing is said of it.
- **Other threads.** What Windows does for the call of another thread counts as that thread's (`During.other`). A proof says with `rely` what these steps may be.
- **Who works on the call.** Windows may do its part on another processor or by a device, so a step of the call may be of any agent.
- **Memory order.** A step of the call obeys the store buffers of the x86 model. That the calling thread sees the outputs at the return is `outputs`. When other threads see them is not said.
- **What others write.** `outputs`, `behind` and `zeros` hold for bytes that others leave alone during the call (`LeftAlone`), each buffer for itself. For a buffer this follows if the caller owns it for the whole call. New memory has no other owner before the return, since nobody else has its address. What `GetCommandLineW` gives is the same block at each call, so another thread may have it already, and the program has to know that none writes there.
- **Order.** For `CreateThread`, `orders` gives what a proof of a spawn needs: the new thread starts after the parent's earlier stores have reached memory. For `WakeByAddressSingle` and `WakeByAddressAll` it does not: the moment lies in the waker's call, and nothing says that a waiter goes on only after it.
- **Addresses.** `Program.place` stays the same during the call, and no two of the program's bytes have one place (`separate`). For memory that the call gives, it is the storage that comes with it. If another thread gave the same address back during the call, its old bytes were in other storage.
- **Functions that never return** have no `finish` in WinUser, so nothing follows from them.

[stack]: https://learn.microsoft.com/en-us/cpp/build/stack-usage?view=msvc-180
[call]: https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-180
[soft]: https://learn.microsoft.com/en-us/cpp/build/x64-software-conventions?view=msvc-180
[pe]: https://learn.microsoft.com/en-us/windows/win32/debug/pe-format
[alloc]: https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualalloc
[order]: https://learn.microsoft.com/en-us/windows/win32/sync/synchronization-and-multiprocessor-issues
