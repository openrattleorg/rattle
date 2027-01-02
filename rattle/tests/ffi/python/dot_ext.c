/* Copyright 2026 Open Rattle contributors
 * SPDX-License-Identifier: Apache-2.0
 *
 * Hand-written RFC 0075 step 2 CPython abi3 extension (Python 3.11+ minimum).
 * Guarantee level: A1 (trusted C binding T1, CPython T2, CC/linker T3, H1-H8 T4).
 * Link with -Wl,-z,nodelete (H8) and emit no constructors so the Rattle runtime
 * runs first in .init_array.
 */
#define Py_LIMITED_API 0x030B0000
#include <Python.h>
#include <fenv.h>
#include <stdalign.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

extern int rattle_dot(const float *a, size_t a_len, const float *b, size_t b_len, float *out);

static int ranges_overlap(const void *a, size_t a_len, const void *b, size_t b_len) {
    if (a_len == 0 || b_len == 0) {
        return 0;
    }
    uintptr_t a_start = (uintptr_t)a;
    uintptr_t b_start = (uintptr_t)b;
    if (a_start < b_start) {
        return a_len > (b_start - a_start);
    }
    return b_len > (a_start - b_start);
}

static int is_native_f32_format(const char *fmt) {
    if (!fmt) {
        return 0;
    }
#if defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
    return strcmp(fmt, "f") == 0 || strcmp(fmt, "=f") == 0 || strcmp(fmt, ">f") == 0;
#else
    return strcmp(fmt, "f") == 0 || strcmp(fmt, "=f") == 0 || strcmp(fmt, "<f") == 0;
#endif
}

static int acquire_f32_buffer(PyObject *obj, Py_buffer *view, int writable, int single_elem) {
    int flags = PyBUF_FORMAT | PyBUF_ND | PyBUF_STRIDES;
    if (writable) {
        flags |= PyBUF_WRITABLE;
    }
    if (PyObject_GetBuffer(obj, view, flags) != 0) {
        return -1;
    }
    if (!PyBuffer_IsContiguous(view, 'C')) {
        PyErr_SetString(PyExc_ValueError, "buffer must be C-contiguous");
        return -1;
    }
    if (view->itemsize < 0 || (size_t)view->itemsize != sizeof(float) ||
        !is_native_f32_format(view->format)) {
        PyErr_SetString(PyExc_ValueError, "buffer dtype must be native f32 ('f', '=f', or native '<f'/'>f')");
        return -1;
    }
    if (view->len < 0 || (view->len > 0 && !view->buf) ||
        ((size_t)view->len % sizeof(float)) != 0) {
        PyErr_SetString(PyExc_ValueError, "buffer byte length is invalid for f32");
        return -1;
    }
    if (view->len > 0 && ((uintptr_t)view->buf % _Alignof(float)) != 0) {
        PyErr_SetString(PyExc_ValueError, "buffer address is not aligned for f32");
        return -1;
    }
    if (single_elem && (size_t)view->len != sizeof(float)) {
        PyErr_SetString(PyExc_ValueError, "out buffer must hold exactly one f32");
        return -1;
    }
    return 0;
}

static PyObject *py_dot(PyObject *self, PyObject *const *args, Py_ssize_t nargs) {
    (void)self;
    if (nargs != 3) {
        PyErr_SetString(PyExc_TypeError, "dot() expects exactly 3 buffer arguments (a, b, out)");
        return NULL;
    }

    Py_buffer a_buf = {0};
    Py_buffer b_buf = {0};
    Py_buffer out_buf = {0};
    int have_a = 0;
    int have_b = 0;
    int have_out = 0;
    fenv_t fp_env;
    int have_fp_env = 0;
    PyObject *result = NULL;
    float empty_a = 0.0f;
    float empty_b = 0.0f;

    if (acquire_f32_buffer(args[0], &a_buf, 0, 0) != 0) {
        have_a = (a_buf.obj != NULL);
        goto done;
    }
    have_a = 1;

    if (acquire_f32_buffer(args[1], &b_buf, 0, 0) != 0) {
        have_b = (b_buf.obj != NULL);
        goto done;
    }
    have_b = 1;

    if (acquire_f32_buffer(args[2], &out_buf, 1, 1) != 0) {
        have_out = (out_buf.obj != NULL);
        goto done;
    }
    have_out = 1;

    /* Rattle `&mut` requires uniqueness; read-only `a` and `b` may alias each other. */
    if (ranges_overlap(out_buf.buf, (size_t)out_buf.len, a_buf.buf, (size_t)a_buf.len) ||
        ranges_overlap(out_buf.buf, (size_t)out_buf.len, b_buf.buf, (size_t)b_buf.len)) {
        PyErr_SetString(PyExc_ValueError, "out buffer must not overlap a or b");
        goto done;
    }

    /* H5: save caller's floating-point environment, reset to default, and restore on return. */
    if (fegetenv(&fp_env) != 0) {
        PyErr_SetString(PyExc_RuntimeError, "failed to save floating-point environment");
        goto done;
    }
    have_fp_env = 1;
    if (fesetenv(FE_DFL_ENV) != 0) {
        PyErr_SetString(PyExc_RuntimeError, "failed to reset floating-point environment");
        goto done;
    }

    const float *a_ptr = a_buf.len == 0 ? &empty_a : (const float *)a_buf.buf;
    const float *b_ptr = b_buf.len == 0 ? &empty_b : (const float *)b_buf.buf;
    size_t a_len = (size_t)a_buf.len / sizeof(float);
    size_t b_len = (size_t)b_buf.len / sizeof(float);
    int rc = rattle_dot(a_ptr, a_len, b_ptr, b_len, (float *)out_buf.buf);

    if (rc == 0) {
        Py_INCREF(Py_None);
        result = Py_None;
    } else if (rc == 1) {
        PyErr_SetString(PyExc_ValueError, "input buffers must have equal length");
    } else {
        PyErr_SetString(PyExc_RuntimeError, "unexpected status code from rattle_dot");
    }

done:
    if (have_fp_env) {
        (void)fesetenv(&fp_env);
    }
    if (have_out) {
        PyBuffer_Release(&out_buf);
    }
    if (have_b) {
        PyBuffer_Release(&b_buf);
    }
    if (have_a) {
        PyBuffer_Release(&a_buf);
    }
    return result;
}

static PyMethodDef dot_methods[] = {
    {"dot", (PyCFunction)(void (*)(void))py_dot, METH_FASTCALL,
     "Compute dot(a, b) into out (f32 buffers); raises ValueError on mismatch or overlap."},
    {NULL, NULL, 0, NULL}
};

static struct PyModuleDef dot_module = {
    PyModuleDef_HEAD_INIT,
    "dot_ext",
    "RFC 0075 step 2 hand-written abi3 extension (A1; hypotheses H1-H8).",
    -1,
    dot_methods,
    NULL,
    NULL,
    NULL,
    NULL
};

PyMODINIT_FUNC PyInit_dot_ext(void) {
    return PyModule_Create(&dot_module);
}
