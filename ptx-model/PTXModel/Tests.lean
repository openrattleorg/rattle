-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.VectorAdd
public meta import PTXModel.VectorAdd

@[expose] public section

namespace PTXModel

set_option maxRecDepth 10000

/-- a = [1,2,3], b = [4,5,6], out = [0,0,0], in one global allocation. -/
def initialMemory : Memory := [1, 2, 3, 4, 5, 6, 0, 0, 0]

/-- The expected result after threads 0, 1 and 2; thread 3 is out of bounds. -/
def expectedMemory : Memory := [1, 2, 3, 4, 5, 6, 5, 7, 9]

-- The interpreter adds both vectors and leaves the out-of-bounds thread untouched.
#guard runVectorAdd [0, 1, 2, 3] 3 initialMemory 32 == some expectedMemory

-- An out-of-bounds thread takes the branch and does not write.
#guard runVectorAdd [3] 3 initialMemory 32 == some initialMemory

/-- Global loads and stores reject unaligned and out-of-bounds addresses. -/
example : loadF32 [1.0] 1 = none := by
  decide

example : storeF32 [1.0] 4 2.0 = none := by
  decide

/-- The arithmetic is binary32, not binary64: 2^24 + 1 rounds back to 2^24. -/
example : (16777216.0 : Float32) + 1.0 = 16777216.0 := by
  decide

end PTXModel
