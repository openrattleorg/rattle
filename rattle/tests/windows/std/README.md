# The standard library's program tests, run on Windows

`library/std/tests` has 59 programs that Bazel runs on Linux (`program_test`): each ends with a status and prints an expected
output. This folder links each of them for Windows, runs it on a Windows machine and compares it with the same status and
output. It needs the compiler's objects of `std` for Windows, which `../build_check.sh` writes.

    # on Linux: RATTLE is a compiler, STD the folder of the objects (build_check.sh's work/std), LINK the program link_windows
    bash build.sh "$RATTLE" "$STD" out "$LINK"
    # on Windows, with `out` copied over:
    powershell -NoProfile -ExecutionPolicy Bypass -File run.ps1 out > results.txt
    # anywhere with Python 3:
    python3 compare.py out/manifest.json results.txt ../../../library/std/tests

`compare.py` ends with `59 of 59 programs as they should be`. Three programs print something else on Windows, and it names why
(`DIFFERENT` in `compare.py`). A program that Linux limits is limited here too where Windows can: `ulimit -v` of a test is a
limit on committed memory of a job object (the two thread tests that release memory), and `table_space` is passed to the link.
`ulimit -s` and `ulimit -n` have no Windows equivalent; `deep_join` and `large_swap` pass without them, and `no_descriptors`
uses up the handles of the process instead (about 16.7 million, 8 seconds).

The larger suite, `tests/programs` and `tests/library`, is run the same way by [`../programs`](../programs/README.md), with this folder's
`run.ps1` and `compare.py`.
