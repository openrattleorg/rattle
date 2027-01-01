# What the model covers

## What our start code relies on

`start` in `rattle/compiler/backend/windows/src/routines.rt` is the first code that runs. Each line is something that it needs to be true. "Gap" means that the model does not say it.

| # | What `start` does or needs | In the model |
|---|---|---|
| 1 | It is at the entry point, and can be read and executed | `starts_at_entry`; `section_bytes` with `sections_kept`; `section_executable` with `rights_kept`; together `byte_at_start` |
| 2 | `and rsp, -16`: no alignment is needed at the entry | Nothing to assume. `EnteredAsFunction` is there for other code |
| 3 | The calls push below `rsp`: that memory is there | `rsp_in_stack` with `stack_usable`. **Gap:** how large `room` is. It is a parameter, and no page gives a number. See 9 for how much is needed |
| 4 | `STACK_BYTES`, 8 MiB, is the size of the first stack | `stackReserve` has the header's number. Not compared with the constant: `start` only stores it, as the default for new threads. **Gap:** that Windows reserves as much |
| 5 | `record_settings` writes to variables | `section_writable` with `rights_kept` |
| 6 | Variables that the file does not hold are zero | `section_bytes` with `sections_kept` |
| 7 | `fill_in_pointers` reads the list of pointers and writes to variables, by the image's own address | As 1 and 5, with `base`. The image has no relocation (`noRelocations`), so the loader changes no pointer. **Gap:** that the list names only places in variables is about our linker |
| 8 | `mov rax, gs:[0x10]` gives the lowest committed address of the stack | `stack_limit`. No page says it |
| 9 | `r15` is that address, the reserve and 64 KiB: all pages from there to `rsp` are committed, and `rsp` is above it | `stack_committed`, `stack_usable`, `stack_limit`, and `rsp_in_stack` with a `room` larger than the reserve of the code and 64 KiB (`HEADROOM_BYTES`), and the few bytes that `start` itself takes. `start` does not compare `rsp` with `r15`, and it calls Windows before `main` does. **Gap:** that this much is enough for the functions of Windows |
| 10 | 8 MiB less two pages can be committed | `isStack` accepts no larger commit, and `stack_committed` says that Windows grants it. The linker leaves the two pages for Windows' guard pages, but Windows makes none when only two are left (`CLAIM.md`, Testing). `start` needs none: our code compares `rsp` with the limit of 9. **Gap:** a function of Windows that runs below the committed stack meets reserved memory there, not a guard page |
| 11 | `rbp` and `r14` are set and no register is saved: nothing is returned to | Nothing to assume. The model says that registers other than `rip` and `rsp` are unknown |
| 12 | `fills.make_tables` calls code in the image and writes to variables | As 1, 5 and 6 |
| 13 | With callbacks: `TlsAlloc` and `TlsSetValue` work | **Gap.** Neither this model nor `win-user` has them |
| 14 | With callbacks: `enter::start` takes 48 bytes of stack and never gives them back. The word at `rsp + 32` is the first thread's record, which has to stay as it is while `main` runs. The slot's number goes to a variable | The memory is there as in 3 and 5, and `room` has to count the 48 bytes. **Gap:** that nothing else writes the word is about our own code and the functions that it calls |
| 15 | `call_import` reads a slot of the import address table and calls the address | `slots_filled`, `targets_outside`. The slot can be read: `section_readable` with `rights_kept`. That the slots are the ones that the code uses is about our linker: `slots` names each one's function |
| 16 | `SetErrorMode` and `TerminateProcess` do what their pages say | **Gap** here. `../../win-user` has the functions that it covers, and nothing joins the two models yet |
| 17 | A call keeps the registers that the x64 convention names, and uses 32 bytes above the return address | **Gap** here and in `win-user` |
| 18 | The direction flag is 0: `start` never clears it | `direction_clear`. No page says it. **Gap:** that it is still 0 after the calls of `SetErrorMode`, `TlsAlloc` and `TlsSetValue`, before `main` |
| 19 | Floating point rounds to nearest, with all exceptions masked | `mxcsr_control`, `x87_control`. **Gap:** that the same calls keep them |
| 20 | No other thread changes the program's memory | Up to the entry: `sections_kept`. **Gap:** after it. Threads of Windows itself may still run in the process |
| 21 | What it writes to its stack changes neither its code nor its variables | `stack_apart` |
| 22 | `gs` leads to memory that can be read | Part of what `stack_limit` assumes: the number at `gs:[0x10]` is there |

## Not said

- What the page of headers holds. It is not what the file has: ImageBase is changed (`CLAIM.md`, Testing). Nor what the rest of a section's last page holds behind VirtualSize.
- The registers but for `rip`, `rsp`, and parts of MXCSR, the x87 control word and the flags. The status bits of MXCSR, the x87 stack and the vector registers may hold anything.
- The stack above `rsp`, such as the address to which the entry point could return.
- What lies below `stackLow`: whether there is a guard page (in our programs there is none), what one does, and that the stack grows.
- Standard handles, the command line and the environment.
- Threads that `CreateThread` starts.
- Which DLL a name finds, and that the function at an address does what its page says. `parse` accepts any name; a DLL of one's own could write into the image before the entry point, so `CLAIM.md` leaves such files out.
- That no other thread has a store to the program's stack or image under way at the entry. Threads of Windows are there already.
- That Windows starts an accepted file. It may refuse it, for example if a function is missing.

## Refused files

`parse` refuses each file that is not in the form of `mapped` in `rattle/compiler/backend/pe`, though Windows may run it: other alignments, a fixed address or relocations, imports by number, bound or delayed imports, thread-local storage with callbacks, a load configuration, a section with no bytes in the file, tables in another order, DLLs. `pe::write`, with a FileAlignment of 512, makes such files too.

Some fields are not looked at. The model promises nothing that depends on them.

- SizeOfHeapReserve and SizeOfHeapCommit. PE Format says that they are the local heap's size to reserve and to commit. The model says nothing of the heap. With absurd numbers Windows may refuse to start the program, which the claim leaves open.
- CheckSum. PE Format says that it is checked for drivers and some DLLs.
- The time stamp, the symbol table's place, the versions of linker and image, SizeOfCode and its neighbours, BaseOfCode, the DOS program, and a section's name, relocations and line numbers. No page is known to say that the loader acts on them.
- The hint before a function's name, and the hash in the debug data.
- Whether a DLL or a function is named twice, and which letters a name has.
- What the file has behind its last section.

A `File` may have numbers of 256 and more as bytes, which no real file has. For such a `File` the claim says nothing.
