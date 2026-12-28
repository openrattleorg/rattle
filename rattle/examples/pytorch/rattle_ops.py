# SPDX-License-Identifier: Apache-2.0
"""Register a Rattle CPU kernel with PyTorch."""

import ctypes
from pathlib import Path

import torch


def register(library):
    """Register once per process, using the joined Rattle shared object."""
    kernel = ctypes.CDLL(str(Path(library).resolve())).rattle_squared_relu
    kernel.argtypes = (ctypes.c_void_p, ctypes.c_size_t)
    kernel.restype = None

    def check(x):
        if x.layout != torch.strided or x.dtype != torch.float32:
            raise TypeError("squared_relu requires a strided float32 tensor")

    @torch.library.custom_op(
        "rattle::squared_relu", mutates_args=(), device_types="cpu"
    )
    def squared_relu(x: torch.Tensor) -> torch.Tensor:
        check(x)
        # Keep a fresh, dense allocation alive throughout the synchronous call.
        out = x.clone(memory_format=torch.contiguous_format)
        kernel(out.data_ptr(), out.numel())
        return out

    @squared_relu.register_fake
    def fake(x):
        check(x)
        return torch.empty_like(x, memory_format=torch.contiguous_format)

    def setup_context(ctx, inputs, output):
        ctx.save_for_backward(inputs[0])

    def backward(ctx, grad):
        (x,) = ctx.saved_tensors
        return grad * (2 * torch.relu(x))

    squared_relu.register_autograd(backward, setup_context=setup_context)
    return squared_relu
