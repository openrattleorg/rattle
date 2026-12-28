# A Rattle operator for PyTorch

This example registers `torch.ops.rattle.squared_relu` for strided CPU
float32 tensors. It computes `relu(x) ** 2` in Rattle. PyTorch owns the
output and supplies the backward formula and fake implementation.

## Run on x86-64 Linux

Follow the [Rattle build instructions](../../README.md#building-from-source)
and use a Python environment with PyTorch 2.4 or newer. From the directory
containing Rattle's `MODULE.bazel`, run

```sh
bazel build //examples/pytorch:shared
python examples/pytorch/test_ops.py bazel-bin/examples/pytorch/shared
```

Load the **joined** file named `shared` once per Python process. The
intermediate image lacks the Rattle code. For example, from the same directory

```python
import torch
from examples.pytorch.rattle_ops import register

register("bazel-bin/examples/pytorch/shared")
x = torch.tensor([-2.0, 0.0, 3.0], requires_grad=True)
y = torch.ops.rattle.squared_relu(x)
y.sum().backward()
print(y, x.grad)  # [0, 0, 9] and [0, 0, 6]
```

## Boundary and limitations

The [shared image](../../tests/ffi/images/BUILD.bazel) pattern lets Python
call the C export directly. The kernel uses Rattle's Rust dialect. The wrapper
clones the input into contiguous storage before taking a pointer, so the
kernel can write the result without changing the input or handling strides.
The call is synchronous and keeps the tensor alive. Empty tensors return
before the kernel forms a slice. The fake implementation accesses no data.

The kernel is built unproved (`proved = False`). This example relies on the
caller to satisfy the safety requirements of `core::slice::from_raw_parts_mut`.
For a nonempty tensor, the pointer must be aligned and valid for exclusive
access to the specified number of initialized `f32` elements in one allocation
for the duration of the call. The joined library has no executable-level proof.

This example does not require a Python extension generator, NumPy, or a GPU.
