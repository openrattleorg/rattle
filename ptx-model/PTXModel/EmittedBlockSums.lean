-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedGroup
public meta import PTXModel.EmittedGroup

/-! `block_sums` of `emitted/group.ptx`, as instructions. -/

@[expose] public section

namespace PTXModel.EmittedGroup.BlockSums

def code : List Instr :=
  [ .ldParam64 0 0, .ldParam64 1 1, .movSpecial 0 .tid, .movShared 2, .cvtaShared 2 2,
    .movSpecial 1 .ctaid, .movSpecial 2 .ntid, .mulLo32 3 1 2, .movSpecial 4 .tid, .add32 5 3 (.reg 4),
    .cvtU64U32 3 5, .mulLo64Imm 4 3 4, .add64 5 0 (.reg 4), .ld32 6 5,
    .cvtU64U32 6 0, .mulLo64Imm 7 6 4, .add64 8 2 (.reg 7), .st32 8 6,
    .movSpecial 7 .ntid, .div32Imm 8 7 2,
    -- 20: the head of the loop
    .setp .gt 0 8 (.imm 0), .braUnless 0 23, .bra 24, .bra 43,
    .barSync 0, .setp .lt 1 0 (.reg 8), .braUnless 1 41,
    .cvtU64U32 9 0, .mulLo64Imm 11 9 4, .add64 12 2 (.reg 11), .mov64 10 (.reg 12),
    .mulLo64Imm 13 9 4, .add64 14 2 (.reg 13), .ld32 9 14,
    .add32 10 0 (.reg 8), .cvtU64U32 15 10, .mulLo64Imm 16 15 4, .add64 17 2 (.reg 16), .ld32 11 17,
    .add32 12 9 (.reg 11), .st32 10 12,
    .div32Imm 8 8 2, .bra 20,
    -- 43: after the loop
    .setp .eq 2 0 (.imm 0), .braUnless 2 51,
    .ld32 13 2, .movSpecial 14 .ctaid, .cvtU64U32 18 14, .mulLo64Imm 19 18 4, .add64 20 1 (.reg 19), .st32 20 13,
    .ret ]

-- The theorem is about the file: the build fails if `code` is not what it says.
#guard match read (include_str "../emitted/group.ptx") "block_sums" [.u64 0, .u64 0] with
  | .ok instrs => instrs == code.toArray
  | .error _ => false

end PTXModel.EmittedGroup.BlockSums
