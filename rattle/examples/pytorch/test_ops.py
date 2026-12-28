# SPDX-License-Identifier: Apache-2.0
"""Run with python test_ops.py PATH_TO_JOINED_LIBRARY."""

import sys
import unittest

import torch
from rattle_ops import register


class TestSquaredRelu(unittest.TestCase):
    def test_values_and_storage(self):
        for x in (
            torch.tensor(-1.0),
            torch.empty(3, 0),
            torch.arange(-6.0, 6.0).reshape(3, 4).t(),
            torch.tensor([0.0, -float("inf"), float("inf"), float("nan")]),
        ):
            with self.subTest(shape=x.shape):
                before = x.clone()
                y = torch.ops.rattle.squared_relu(x)
                torch.testing.assert_close(y, before.relu().square(), equal_nan=True)
                torch.testing.assert_close(x, before, equal_nan=True)
                self.assertTrue(y.is_contiguous())
                if x.numel():
                    self.assertNotEqual(x.data_ptr(), y.data_ptr())

    def test_dtype(self):
        with self.assertRaisesRegex(TypeError, "float32"):
            torch.ops.rattle.squared_relu(torch.ones(4, dtype=torch.float64))

    def test_autograd_and_dispatch(self):
        x = torch.tensor([-2.0, 0.0, 3.0], requires_grad=True)
        op = torch.ops.rattle.squared_relu.default
        torch.library.opcheck(op, (x,))
        op(x).sum().backward()
        torch.testing.assert_close(x.grad, torch.tensor([0.0, 0.0, 6.0]))


if __name__ == "__main__":
    register(sys.argv.pop(1))
    unittest.main()
