# What Windows must match

The claim: take an `.exe` that `parse` accepts and whose DLLs are Windows' own, and one run of it on x86-64 Windows in which each name loads Windows' own file and the first thread reaches the entry point. Read `Process` from that run (below). Then every field of `Documented` holds, and every field of `Assumed` for the `room` that the user of the model names, if that much committed stack lies below `rsp` in this run. `room_committed` alone does not give that.

The claim was compared with two starts on one machine (Testing), not proved. It is one-sided: the model also allows processes that Windows never makes. It does not say that Windows starts the program: a process that ends before the entry point is outside the claim.

## How a real run is read

- **`mapped`** is the process's memory once Windows has mapped the image, before any code runs in the process.
- **`memory`** and the registers are those at the moment when the first thread is about to run the instruction at the entry point.
- **`base`** is the address of the image's first byte. Addresses in the file's tables count from it.
- **`stackLow`** is the lowest address such that all pages from there up to the end of the first thread's stack, `stackTop`, are committed and are no guard pages.
- **`target`** gives, for a slot, the address of the function that the DLL exports under the name in the slot.

The pages are named by a letter:

| | Page |
|---|---|
| P | [PE Format](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format) |
| C | [x64 calling convention](https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-180) |
| S | [Thread Stack Size](https://learn.microsoft.com/en-us/windows/win32/procthread/thread-stack-size) |

## What the parser takes from the format

All of it is in P, in the part named here.

| In `Parse` | Part of the page |
|---|---|
| `fixed`: signature, machine, flags, alignments, subsystem | COFF File Header; Optional Header; Characteristics; DLL Characteristics |
| `directoryAt`, `absent` | Optional Header Data Directories |
| `readSections`, `hasKnownFlags` | Section Table (Section Headers); Section Flags |
| `adjacent`: sections ascend and touch each other | Section Table, VirtualAddress |
| `isPaged`, `inFileOrder`: places in the file are multiples of FileAlignment and in the order of the addresses | Section Table, SizeOfRawData and PointerToRawData |
| `readDlls`, `readSlots`, `name` | The .idata Section |
| `noRelocations`, `areAligned`: a block starts on a multiple of 4 | The .reloc Section; Base Relocation Types |
| `hasBuildId` | Debug Directory |

The order and the closeness of the tables (`areInOrder`), that they are in one section without code (`isData`), the 8 in `areAligned`, and that each section has bytes in the file, are what our linker writes and not rules of the page. The limits of 92 sections (they fit in the page of headers; Windows takes 96) and of 2 GiB for the image and the stack are the model's own. So is the choice to refuse what the format allows and our linker does not write.

## `Documented`

| Field | Page | What the page says, and how the field reads it |
|---|---|---|
| `section_bytes` | P, Section Table | The section's data is at its address in memory, and what VirtualSize has beyond SizeOfRawData is filled with zeros |
| `section_readable`, `section_writable`, `section_executable` | P, Section Flags | The section can be read, written or executed. The rest of its last page is not covered |
| `starts_at_entry` | P, Optional Header Standard Fields | AddressOfEntryPoint counts from the image base and is the starting address of a program |
| `stack_committed` | P, Optional Header Windows-Specific Fields; S | SizeOfStackCommit is committed at first. S says that the header's sizes are the defaults for each new thread. That the first thread follows them too is how we read P. S also says that one page of the reserve stays a guard page. With the commit that our linker asks for that is not so (Testing), and no field says it. `isStack` refuses a commit that leaves fewer than two pages, since our linker writes none. That what S and P say of the commit holds up to two pages below the reserve is how we read them: no page has an example of it |
| `mxcsr_control` | C, MXCSR | The values of bits 6 to 15 at the start of program execution. We take this start to be the entry point |
| `x87_control` | C, FPCSR | The same for bits 0 to 12 of the control word |

## `Assumed`

No page of Microsoft's is known to say these. The search was in Microsoft Learn alone.

| Field | What is assumed | Nearest page |
|---|---|---|
| `base_aligned` | The image starts at a multiple of 64 KiB | P says it of the ImageBase field, not of the place to which Windows moves an image |
| `base_positive` | It does not start at 0 | |
| `image_below_top`, `stack_below_top` | The image and the stack are below 128 TiB | not looked up |
| `stack_apart` | The stack does not overlap the image | |
| `not_writable`, `not_executable` | A section without the flag can't be written or executed | P says only what a flag allows |
| `headers_read_only` | The page of headers can be read, and neither written nor executed | P says that SizeOfImage includes the headers, not which rights they have |
| `stack_usable` | The committed stack can be read and written | |
| `sections_kept` | See below | |
| `rights_kept` | See below | |
| `slots_filled` | The import address table has the addresses of the functions before the first instruction runs | P says that the loader overwrites the entries with the addresses, not when |
| `targets_outside`, `targets_below_top` | Those addresses are outside the image and below 128 TiB | |
| `rsp_in_stack` | `rsp` is in the committed stack, with `room` bytes below it. How large `room` may be is for the user of the model to say | |
| `stack_limit` | The number at `gs:[0x10]` is the lowest committed address of the stack | [TEB](https://learn.microsoft.com/en-us/windows/win32/api/winternl/ns-winternl-teb) keeps this part of the structure as reserved, and warns that it may change |
| `direction_clear` | The direction flag is 0 | |
| `EnteredAsFunction` | `rsp` is 8 more than a multiple of 16. It is not in `Assumed`: our start code does not need it | The page on [stack usage](https://learn.microsoft.com/en-us/cpp/build/stack-usage?view=msvc-180) speaks of functions, not of the entry point |

### Code that runs before the program

The loader, and the start code of each DLL (`DllMain` with `DLL_PROCESS_ATTACH`), run in the process before the entry point: [DllMain](https://learn.microsoft.com/en-us/windows/win32/dlls/dllmain). That code could write anywhere. Two fields say what it leaves alone:

- `sections_kept`: every byte of every section, but for the whole import address table. In the table, only the slots of functions are known. The zeros between them are not.
- `rights_kept`: what may be done with each page of the image. The loader has to make the import address table writable for a time, so this says that it has put the rights back.

The model says nothing about all other memory: what the headers hold, what lies on the stack and below it, and what DLLs and the heap hold. For two of these a real Windows does what one may not expect (Testing):

- **The headers in memory are not the file's.** Windows writes the address of the image into ImageBase. `section_bytes` starts behind the page of headers, and `headers_read_only` is about rights alone.
- **There may be no guard page below the stack.** In the programs of our linker there is none.

This also takes for granted that no other software changes the process: no injected DLL, no debugger, and no tool that patches the image.

## Testing

`trace/record_entry.py` was run on Windows 11 Pro, build 26200 (x86-64), on 25 December 2026, for two programs that our compiler had made, `hello` and `threads`. It answered yes for each field, and ended with 0. For both:

- 8,380,416 bytes of stack were committed, as the header asks, and the number at `gs:[0x10]` was the lowest address of them.
- `rsp` was 936 bytes below the top of the stack for one program and 600 for the other, and 8 more than a multiple of 16.
- MXCSR was 0x1F80, the x87 control word 0x27F, and the direction flag 0.
- The 21 and 22 slots of the import address table were filled.

This is one start of each program on one machine and one build, under a debugger, which may itself change what the loader does. The script does not check that the address in a slot is that of the right function. It shows that the model was not wrong in those two starts, not that it is right in others.

### The headers, and the memory below the stack

Both were looked at on the same machine and on the same day, with `hello` and `threads`, now from a compiler that commits as much as before, and with copies of `hello` whose SizeOfStackCommit was changed. `record_entry.py PROGRAM PAGES` makes such a copy, and shows both on the lines that begin with `---`.

- Of the 4,096 bytes of the headers, 4 were not the file's, all in ImageBase. It held the address at which the image was, both when Windows reported the process and at the entry point.
- Which pages lay below the committed stack depended on how many the commit left of the 2,048 of the reserve:

| Left | Below the committed stack |
|---|---|
| 0 | Nothing |
| 1 | 1 reserved page |
| 2, as our linker asks | 2 reserved pages |
| 3 | 3 guard pages |
| 4 | 3 guard pages, then 1 reserved |
| 16 | 3 guard pages, then 13 reserved |

So this Windows makes its three guard pages only if there is room for all of them, and otherwise none, without an error. A reserve of 1 MiB gave the same for 2, 3 and 4. Every field of the model held in each of these starts, `stack_limit` too. The numbers were the same in processes that were made suspended and had no debugger. They are measured, not documented, and the model does not use them.

## What is proved

These are theorems about the model, not facts about Windows. They are in `Proofs`.

- **`parse_checked`**: in an accepted file no section may be both written and executed, sections overlap neither in memory nor in the file, the file holds their bytes, and the entry point is in code.
- **`example_documented`, `example_assumed`**: for each accepted file there is a process that meets every field, with `room` up to SizeOfStackCommit, whatever the page of headers holds, and whether or not the memory below the stack can be used. So the assumptions do not contradict each other. It is no real process: its functions are at address 0, which the model does not rule out.
- **`example_headers`, `example_below`**: these processes do have the headers and the memory below the stack that were chosen. So no field says anything of either. In `Tests`, three claims are refuted for the sample: that the headers are the file's, that the byte below the stack can't be used, and that it can.
- **`byte_at_start`**: what `HasByte` says of the file holds of the memory at the first instruction: the byte, that it can be read, and whether it can be written and executed.
