-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.Emitted
meta import PTXModel.Emitted

@[expose] public section

namespace PTXModel.Emitted.VectorAdd

/-- The bytes of `values`, as `emitted/vector_add.ptx` declares it. -/
def valuesBytes : Nat := 24

/-- The body of `vector_add` in `emitted/vector_add.ptx`. -/
def code : List Instr :=
  [ .ldParam64 0 0, .movValues 1, .cvtaLocal 1 1, .st64 1 0,
    .ldParam64 2 1, .movValues 3, .cvtaLocal 3 3, .add64Imm 4 3 8, .st64 4 2,
    .ldParam64 5 2, .movValues 6, .cvtaLocal 6 6, .add64Imm 7 6 16, .st64 7 5,
    .ldParam32 0 3, .movSpecial 1 .ctaid, .movSpecial 2 .ntid, .mulLo32 3 1 2, .movSpecial 4 .tid, .add32 5 3 4,
    .setpLt32 0 5 0, .braUnless 0 44,
    .cvtU64U32 8 5, .movValues 10, .cvtaLocal 10 10, .ld64 9 10, .mulLo64Imm 11 8 4, .add64 12 9 11, .ldF32 0 12,
    .movValues 14, .cvtaLocal 14 14, .add64Imm 15 14 8, .ld64 13 15, .mulLo64Imm 16 8 4, .add64 17 13 16, .ldF32 1 17,
    .addF32 2 0 1,
    .movValues 19, .cvtaLocal 19 19, .add64Imm 20 19 16, .ld64 18 20, .mulLo64Imm 21 8 4, .add64 22 18 21,
    .stF32 22 2,
    .ret ]

-- The theorems below are about the file: the build fails if `code` is not what it says.
#guard read (include_str "../emitted/vector_add.ptx") "vector_add" = some code
#guard valuesSize (include_str "../emitted/vector_add.ptx") "vector_add" = some valuesBytes
#guard parameterTypes (include_str "../emitted/vector_add.ptx") "vector_add" = ["u64", "u64", "u64", "u32"]
