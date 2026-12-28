-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Emitted
meta import PTXModel.Emitted

@[expose] public section

namespace PTXModel.Emitted.Saxpy

/-- The bytes of `values`, as `emitted/saxpy.ptx` declares it. -/
def valuesBytes : Nat := 16

/-- The body of `saxpy` in `emitted/saxpy.ptx`. -/
def code : List Instr :=
  [ .ldParamF32 0 0, .ldParam64 0 1, .movValues 1, .cvtaLocal 1 1, .st64 1 0,
    .ldParam64 2 2, .movValues 3, .cvtaLocal 3 3, .add64Imm 4 3 8, .st64 4 2,
    .ldParam32 0 3, .movSpecial 1 .ctaid, .movSpecial 2 .ntid, .mulLo32 3 1 2, .movSpecial 4 .tid,
    .add32 5 3 4, .setpLt32 0 5 0, .braUnless 0 19, .bra 20, .bra 51,
    .cvtU64U32 5 5, .movValues 7, .cvtaLocal 7 7, .ld64 6 7, .mulLo64Imm 8 5 4,
    .add64 9 6 8, .ldF32 1 9, .setpLt32 1 5 0, .braUnless 1 30, .bra 31,
    .bra 51, .cvtU64U32 10 5, .movValues 12, .cvtaLocal 12 12, .add64Imm 13 12 8,
    .ld64 11 13, .mulLo64Imm 14 10 4, .add64 15 11 14, .ldF32 2 15, .mulF32 3 0 1,
    .addF32 4 3 2, .setpLt32 2 5 0, .braUnless 2 51, .cvtU64U32 16 5, .movValues 18,
    .cvtaLocal 18 18, .add64Imm 19 18 8, .ld64 17 19, .mulLo64Imm 20 16 4, .add64 21 17 20,
    .stF32 21 4, .ret ]

-- The theorems below are about the file: the build fails if `code` is not what it says.
#guard read (include_str "../emitted/saxpy.ptx") "saxpy" = some code
#guard valuesSize (include_str "../emitted/saxpy.ptx") "saxpy" = some valuesBytes
#guard parameterTypes (include_str "../emitted/saxpy.ptx") "saxpy" = ["f32", "u64", "u64", "u32"]

end PTXModel.Emitted.Saxpy
