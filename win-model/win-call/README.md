# Calls of Windows functions from machine code

What must hold when x86-64 machine code calls an imported Windows function, and what holds when the call returns, in Lean (`lean/`) and AnTT (`antt/`). It joins two models that know nothing of each other: [`x86-model`](../../x86-model/README.md), the processor and its memory, and [`win-user`](../win-user/README.md), what the functions do. This folder imports both, and neither imports it. The processor model gets no step for a call.

This is an interface. A later proof about a program can rest on it, and `Returns` is then an assumption about Windows. Nothing here proves that a release of Windows matches it, and no proof about a program uses it yet. `docs/CLAIM.md` gives the page or the word "assumed" for each clause, and `docs/COVERAGE.md` what is left out.

## How it works

A call is two events, and other threads run between them.

| Event | Statement | When | In WinUser |
|---|---|---|---|
| Start | `Starts` | `rip` is the address that a slot of the import address table holds, and the return address is on the stack | `Event.start t api args` |
| Between | `During` | Steps of the x86 model's memory: those of the call, of other threads, and stores that leave a buffer | Events of other threads |
| Return | `Returns` | `rip` is the return address | `Event.finish t reply` |

The start fits both ways in which the runtime calls: `lea rax, [table]; mov rax, [rax + 8 * n]; call rax`, and a call of a routine that ends in `jmp rax`. It also fits `call [rip + slot]`. After each of them `rip` is what slot `n` holds and `rsp` points to the return address. That the instructions lead there is for the proof of the stub to show, on the x86 model.

The program proves `Starts`, also that nobody else writes to the stack of the call or to what it reads. It may then assume, for some registers, memory and reply, `Returns` and WinUser's step `finish` (`InProcess`). What no page says is a field of `Assumed`, or the separate record `KeepsMode`.

## Reading order

Paths are under `antt/WinCall/`. The files in `lean/WinCall/` have the same names.

| File | Contents |
|---|---|
| Machine | What is known of the program, what a thread sees of memory, `AtImport` |
| Widths | How many bits of an argument or a result count |
| Before | Registers and stack at the start, and how the machine carries WinUser's arguments |
| During | What may happen to memory in the call, `LeftAlone`, and `Starts` |
| After | The registers at the return, and `KeepsMode` |
| Call | `Returns` and `InProcess` |
| Proofs | The theorems below |
| Example | A call of `WriteFile`, with five arguments, from start to return. Only in AnTT |
| AbiBridge | Win64 stack alignment (`_start` and `FRAME_BYTES = 40`), shadow-space/stack-arg separation, nonvolatile preservation (`rdi`/`rsi` included), sequential composition, and synthetic `Starts` fixtures (independently constructed model memory using `rattleSampleImage`'s `routines.rt::lists()` slots — not a loaded process from `WinLoad`) for `SetErrorMode` (slot 9), 7-arg `CreateFileW` (slot 15), and negative controls. Only in AnTT |
| Faults | Wrong calls and wrong functions that the statement refuses. Five of the nine are only in AnTT |

## What is proved

In AnTT:

- **`word_kept`, `rbx_kept`**: after the call, a word of the caller's frame above the shadow space and the arguments reads as before, and so does `rbx`. The word must not lie in a buffer that the call writes, and must be left alone by others (`LeftAlone`): no other thread writes it, or has a store to it in its buffer.
- **`fifth_argument`**: the fifth argument lies at `rsp + 32` at the call.
- **`starts`, `returns`, `in_process`**: the example meets the statement, so the statement can be met.
- **`refuses_changed_rdi`, `refuses_unaligned`, `refuses_misaligned`, `refuses_forgotten`, `refuses_unreadable`, `refuses_stray_store`**: no call fits the statement if the function changes `rdi`, if `rsp` is off by 8, if the fifth argument is missing, if the program can't read the buffer that the function is to read, or if the function stores a byte in the caller's frame.
- **`refuses_made_thread`, `refuses_another_call`**: `WriteFile` can't have made a thread, and a call can't return with the reply of a later call of the same thread. `allows_child` says that a thread which the call makes may begin before the call returns.
- **`meddled_starts`, `meddled_returns`, `meddled_count`**: if another thread writes over the count of `WriteFile` during the call, the statement still allows the call, and does not promise the count: the thread reads 0xFF where the reply says 2.

CI builds the Lean files, and plants a function that need not give `rdi` back: a proof has to refuse it.

## Checks

| Command | What it does |
|---|---|
| `antt check --no-cache WinCall` in `antt/` | Checks the statement and the proofs |
| `lake build` in `lean/` | The same for Lean, and that no theorem rests on more than Lean's three axioms |

The x86 model finds AnTT's libraries through the link `x86-model/antt.lib`, which `x86-model/env.sh` makes. It must lead to the `antt/lib` of this repository.
