-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Emitted
meta import PTXModel.Emitted

@[expose] public section

namespace PTXModel.Emitted.Matmul

/-- The body of `matmul` in `emitted/matmul.ptx`. Both exit labels lead to instruction 49. -/
def code : List Instr :=
  [ .ldParam64 0 0, .ldParam64 1 1, .ldParam64 2 2, .ldParam32 0 3, .ldParam32 1 4,
    .movSpecial 2 .ctaid, .movSpecial 3 .tid, .setpLt32 0 2 0, .braUnless 0 49,
    .setpLt32 1 3 1, .braUnless 1 49,
    .mulLo32 4 2 1, .add32 5 4 3, .cvtU64U32 3 2, .cvtU64U32 4 3,
    .add32 6 3 1, .cvtU64U32 5 6, .add32 7 3 1, .add32 8 7 1, .cvtU64U32 6 8,
    .mulLo64Imm 7 3 12, .add64 8 0 7, .ldF32 0 8,
    .mulLo64Imm 9 4 4, .add64 10 1 9, .ldF32 1 10, .mulF32 2 0 1,
    .mulLo64Imm 11 3 12, .add64 12 0 11, .add64Imm 13 12 4, .ldF32 3 13,
    .mulLo64Imm 14 5 4, .add64 15 1 14, .ldF32 4 15, .mulF32 5 3 4, .addF32 6 2 5,
    .mulLo64Imm 16 3 12, .add64 17 0 16, .add64Imm 18 17 8, .ldF32 7 18,
    .mulLo64Imm 19 6 4, .add64 20 1 19, .ldF32 8 20, .mulF32 9 7 8, .addF32 10 6 9,
    .cvtU64U32 21 5, .mulLo64Imm 22 21 4, .add64 23 2 22, .stF32 23 10, .ret ]

#guard read (include_str "../emitted/matmul.ptx") "matmul" = some code
#guard valuesSize (include_str "../emitted/matmul.ptx") "matmul" = some 0
#guard parameterTypes (include_str "../emitted/matmul.ptx") "matmul" = ["u64", "u64", "u64", "u32", "u32"]

end PTXModel.Emitted.Matmul
