-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Emitted
meta import PTXModel.Emitted

@[expose] public section

namespace PTXModel.Emitted.MatmulAny

/-- The body of `matmul_any` in `emitted/matmul_any.ptx`. -/
def code : List Instr :=
  [ .ldParam64 0 0, .ldParam64 1 1, .ldParam64 2 2, .ldParam32 0 3, .ldParam32 1 4, .ldParam32 2 5,
    .movSpecial 3 .ctaid, .setpLt32 0 3 0, .braUnless 0 58,
    .movSpecial 4 .ntid, .movSpecial 5 .tid, .mulLo32 6 3 1,
    -- Outer guard (12)
    .setpLt32 1 5 2, .braUnless 1 15, .bra 16, .bra 58,
    .movF32Zero 0, .setpGt32Imm 2 1 0, .braUnless 2 49,
    .cvtU64U32 3 6, .mulLo64Imm 4 3 4, .add64 5 0 4, .ldF32 1 5,
    .cvtU64U32 6 5, .mulLo64Imm 7 6 4, .add64 8 1 7, .ldF32 2 8,
    .mulF32 0 1 2, .mov32Imm 7 1,
    -- Inner guard (29)
    .setpLt32 3 7 1, .braUnless 3 32, .bra 33, .bra 49,
    .add32 8 6 7, .mulLo32 9 7 2, .add32 10 9 5,
    .cvtU64U32 9 8, .mulLo64Imm 10 9 4, .add64 11 0 10, .ldF32 3 11,
    .cvtU64U32 12 10, .mulLo64Imm 13 12 4, .add64 14 1 13, .ldF32 4 14,
    .mulF32 5 3 4, .addF32 0 0 5, .add32Imm 11 7 1, .mov32 7 11, .bra 29,
    -- Store and advance (49)
    .mulLo32 12 3 2, .add32 13 12 5, .cvtU64U32 15 13, .mulLo64Imm 16 15 4, .add64 17 2 16,
    .stF32 17 0, .add32 14 5 4, .mov32 5 14, .bra 12, .ret ]

#guard read (include_str "../emitted/matmul_any.ptx") "matmul_any" = some code
#guard valuesSize (include_str "../emitted/matmul_any.ptx") "matmul_any" = some 0
#guard parameterTypes (include_str "../emitted/matmul_any.ptx") "matmul_any" =
  ["u64", "u64", "u64", "u32", "u32", "u32"]

end PTXModel.Emitted.MatmulAny
