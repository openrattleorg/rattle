# The start of a program on Windows

What memory and registers the first thread of an `.exe` may start with on x86-64 Windows, in Lean (`lean/`) and AnTT (`antt/`). It is for the files that our own linker writes, and is the Windows counterpart of the part of [`x86-user`](../../x86-model/x86-user) about `execve`.

This is an interface. A later proof about a program can rest on it. Nothing here proves that a release of Windows matches it, two starts on one machine were compared with it, and no proof uses it. `docs/CLAIM.md` says what is assumed, each point with its page or with "no page", and `docs/COVERAGE.md` what is left out.

## How it works

1. `parse` reads the bytes of a file. It gives an `Image` (sections, entry point, stack sizes, imported functions) or a reason to refuse the file. It accepts little: every field that could make the loader do something else has to hold the one value that is expected.
2. `Process` is the process at two moments: when the image has just been mapped, and at the first instruction.
3. `Documented` says of it what Microsoft's pages say. `Assumed` says what we need and no known page says, one field for each point. Neither is an axiom: a theorem that needs them takes them as arguments.
4. `WhenLoaded room file P` puts them together: `P` holds of every process that Windows may make of the file.

Everything is a natural number or a function on them. The model does not import `x86-model`, and joining it to that machine is a later step. It imports nothing from `rattle/`: the format is written down here a second time, from Microsoft's page.

## Reading order

Paths are under `antt/WinLoad/`. The files in `lean/WinLoad/` have the same names, and the same definitions but for a few names that are words of Lean.

| File | Contents |
|---|---|
| Bytes, Image | Files, numbers in them; sections, slots and the image |
| Parse | The parser |
| Loading | The process, `Documented`, `Assumed` and `WhenLoaded` |
| Proofs | What `docs/CLAIM.md` lists as proved |
| MappedImage | Structural properties of Rattle's five-section layout (`.ptrs`, `.rdata`, `.text`, `.data`, `.idata`), `rattle_stack_fits` (for multiples of 64 KiB; `routines.rt::stack_bytes` rounds `--stack-size` to 4 KiB pages, so non-64 KiB multiples lie outside `WinLoad`), and a hand-built sample PE file (`rattleSample`, using `routines.rt::lists()` import slots) checked against `parse`, `Checked`, `byte_at_start`, and 6 planted faults. Only in AnTT |
| Tests | A small file that is accepted, 42 faults that are refused, each for its reason, and 3 claims that the model must not make |

To trust the model, read the files before `Proofs`.

## Checks

| Command | What it does |
|---|---|
| `antt check --no-cache WinLoad` in `antt/` | Checks the proofs and the tests |
| `lake build` in `lean/` | The same for Lean, and that no theorem rests on more than Lean's three axioms. CI builds them, and plants a parser that accepts a section with writable code: a test has to see it |
| `python trace/check_image.py EXE FOLDER` | Writes the bytes of an `.exe` as an AnTT project, so that `parse` can read a real file. The script's text says how to go on |
| `python trace/record_entry.py PROGRAM [PAGES]` | On Windows: stops a program at its entry point and compares the process with the fields. `docs/CLAIM.md` has the two runs so far |

`check_image.py` was tried on 16 programs that our linker had made, from 57 KB to 1.1 MB, and `parse` accepted each. It refused a small file of `pe::write`, which is shorter than a page.
