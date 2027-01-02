# RFC 0075 step 2: hand-written CPython `abi3` extension

Hand-written reference extension for [RFC 0075](../../../../rfcs/0075-python-interop.md) step 2 (`#26`).

- `src/lib.rt`: total `extern "C"` export `rattle_dot(a: &[f32], b: &[f32], out: &mut f32) -> c_int` (returns `0` on success, `1` without modifying `out` when `a.len() != b.len()`).
- `dot_ext.c`: trusted CPython stable-ABI (`Py_LIMITED_API 0x030B0000`, Python 3.11+) wrapper linked with `-Wl,-z,nodelete` and no C constructors. Checks C-contiguity, native `f32` format (`"f"`, `"=f"`, or native `"<f"`/`">f"`), byte-size divisibility, `_Alignof(float)` alignment, single-element writable `out`, non-overlapping `&mut` aliasing, empty-buffer sentinels, and floating-point environment save/reset/restore (`FE_DFL_ENV`).
- `test_python_ext.py`: `pytest` suite covering valid calls, read-only aliasing, empty buffers, length mismatch, wrong dtype/type, non-contiguous slices, read-only `out`, wrong `out` size, unaligned `f32` buffers (and native `ctypes` `<f`), writable overlap, floating-point rounding mode preservation and round-to-nearest execution, and concurrent Python threads.
- **Guarantee level:** A1 (unproved build, trusted binding T1, CPython T2, C compiler/linker T3, hypotheses H1–H8 T4 in RFC 0075).

## Running on Linux x86-64

CI runs `.github/workflows/python-ffi.yml` when files under `rattle/tests/ffi/python/` change. Locally with a pinned compiler package in `$PKG` (`rattle` + `std/`), `python3-dev`, and `pytest`:

```sh
# Build dot_lib (.rti/.rtc/.rtb/.rts), generate imports.o, link dot_ext_image.so
# with -Wl,-z,nodelete, join with `rattle link --unproved --image`, then run:
PYTHONPATH="$OUT" python3 -m pytest -v rattle/tests/ffi/python/test_python_ext.py
```
