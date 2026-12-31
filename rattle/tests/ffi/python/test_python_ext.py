# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""pytest suite for the hand-written RFC 0075 step 2 CPython abi3 extension."""

from array import array
import ctypes
import threading

import pytest

import dot_ext

FE_TONEAREST = 0x0
FE_UPWARD = 0x800  # x86-64 Linux glibc <fenv.h>


def _f32(values):
    return array("f", values)


def test_dot_basic_and_readonly_alias():
    a = _f32([1.0, 2.0, 3.0])
    b = _f32([4.0, 5.0, 6.0])
    out = _f32([0.0])
    assert dot_ext.dot(a, b, out) is None
    assert out[0] == pytest.approx(32.0)

    # Read-only aliasing between a and b is allowed.
    assert dot_ext.dot(a, a, out) is None
    assert out[0] == pytest.approx(14.0)


def test_dot_empty_buffers():
    out = _f32([99.0])
    assert dot_ext.dot(_f32([]), _f32([]), out) is None
    assert out[0] == 0.0


def test_dot_length_mismatch_leaves_out_unchanged():
    out = _f32([7.5])
    with pytest.raises(ValueError, match="equal length"):
        dot_ext.dot(_f32([1.0, 2.0]), _f32([1.0]), out)
    assert out[0] == 7.5


def test_dot_rejects_bad_types_and_dtypes():
    out = _f32([0.0])
    with pytest.raises(TypeError):
        dot_ext.dot([1.0, 2.0], [1.0, 2.0], out)
    with pytest.raises(TypeError):
        dot_ext.dot(None, _f32([]), out)
    with pytest.raises(ValueError, match="dtype"):
        dot_ext.dot(array("d", [1.0]), array("d", [1.0]), out)
    with pytest.raises(ValueError, match="dtype"):
        dot_ext.dot(array("i", [1]), array("i", [1]), out)
    with pytest.raises(ValueError, match="dtype"):
        dot_ext.dot(b"\x00\x00\x00\x00", _f32([1.0]), out)


def test_dot_rejects_non_contiguous_and_readonly_out_and_wrong_out_size():
    a = _f32([1.0, 2.0, 3.0, 4.0])
    out = _f32([0.0])
    with pytest.raises(ValueError, match="C-contiguous"):
        dot_ext.dot(memoryview(a)[::2], _f32([1.0, 2.0]), out)

    with pytest.raises((TypeError, BufferError)):
        dot_ext.dot(_f32([1.0]), _f32([1.0]), b"\x00\x00\x00\x00")
    with pytest.raises((TypeError, BufferError)):
        dot_ext.dot(_f32([1.0]), _f32([1.0]), memoryview(out).toreadonly())

    with pytest.raises(ValueError, match="exactly one f32"):
        dot_ext.dot(_f32([1.0]), _f32([1.0]), _f32([]))
    with pytest.raises(ValueError, match="exactly one f32"):
        dot_ext.dot(_f32([1.0]), _f32([1.0]), _f32([0.0, 0.0]))


def test_dot_rejects_unaligned_buffer_and_accepts_native_ctypes():
    aligned_a = (ctypes.c_float * 2)(3.0, 4.0)
    aligned_b = (ctypes.c_float * 2)(5.0, 6.0)
    out = _f32([0.0])
    assert dot_ext.dot(aligned_a, aligned_b, out) is None
    assert out[0] == pytest.approx(39.0)

    class Unaligned(ctypes.Structure):
        _pack_ = 1
        _fields_ = [("pad", ctypes.c_byte), ("arr", ctypes.c_float * 2)]

    unaligned = Unaligned()
    assert ctypes.addressof(unaligned.arr) % 4 != 0
    with pytest.raises(ValueError, match="not aligned"):
        dot_ext.dot(unaligned.arr, aligned_b, out)
    with pytest.raises(ValueError, match="not aligned"):
        dot_ext.dot(_f32([1.0]), _f32([2.0]), ctypes.c_float.from_address(ctypes.addressof(unaligned.arr)))


def test_dot_rejects_overlapping_mut_out():
    buf = _f32([1.0, 2.0, 3.0])
    mv = memoryview(buf)
    # Full alias with a
    with pytest.raises(ValueError, match="overlap"):
        dot_ext.dot(mv[:1], _f32([9.0]), mv[:1])
    # Partial slice alias with b
    with pytest.raises(ValueError, match="overlap"):
        dot_ext.dot(_f32([1.0, 2.0, 3.0]), mv, mv[1:2])
    assert list(buf) == [1.0, 2.0, 3.0]


def test_dot_resets_and_restores_float_rounding_mode():
    libm = ctypes.CDLL("libm.so.6")
    libm.fegetround.restype = ctypes.c_int
    libm.fesetround.argtypes = [ctypes.c_int]
    libm.fesetround.restype = ctypes.c_int

    prev = libm.fegetround()
    try:
        assert libm.fesetround(FE_UPWARD) == 0
        out = _f32([0.0])
        # Under FE_UPWARD, 1.0f + 1e-8f > 1.0f; under FE_DFL_ENV (FE_TONEAREST), it equals 1.0f.
        dot_ext.dot(_f32([1.0, 1.0]), _f32([1.0, 1e-8]), out)
        assert out[0] == 1.0
        assert libm.fegetround() == FE_UPWARD

        # Error path must restore caller rounding mode too.
        with pytest.raises(ValueError, match="equal length"):
            dot_ext.dot(_f32([1.0]), _f32([1.0, 2.0]), out)
        assert libm.fegetround() == FE_UPWARD
    finally:
        libm.fesetround(prev if prev >= 0 else FE_TONEAREST)


def test_dot_multithreaded_calls():
    errors = []

    def worker():
        try:
            a = _f32([1.0, 2.0, 3.0, 4.0])
            b = _f32([2.0, 3.0, 4.0, 5.0])
            out = _f32([0.0])
            for _ in range(500):
                dot_ext.dot(a, b, out)
                if out[0] != 40.0:
                    errors.append(f"unexpected result: {out[0]}")
                    return
        except Exception as exc:  # pragma: no cover
            errors.append(repr(exc))

    threads = [threading.Thread(target=worker) for _ in range(8)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    assert not errors
