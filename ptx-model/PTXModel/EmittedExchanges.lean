-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

public import PTXModel.EmittedGroup
public meta import PTXModel.EmittedGroup

/-! `exchanges_u32` of `emitted/group.ptx`, as instructions. -/

@[expose] public section

namespace PTXModel.EmittedGroup.Exchanges

def code : List Instr :=
  [ .ldParam64 0 0, .ldParam64 1 1, .ldParam64 2 2, .ldParam32 0 3,
    .movSpecial 1 .ctaid, .movSpecial 2 .ntid, .mulLo32 3 1 2, .movSpecial 4 .tid, .add32 5 3 (.reg 4),
    .setp .lt 0 5 (.reg 0), .braUnless 0 26,
    .mov32 6 (.imm 0),
    -- 12: the head of the loop
    .add32 7 6 (.imm 1), .cas 8 0 6 7, .setp .eq 1 8 (.reg 6), .braUnless 1 17, .bra 19,
    .mov32 6 (.reg 8), .bra 12,
    -- 19: after the loop
    .add32 9 5 (.imm 1), .mov32 10 (.reg 9), .atom .exch 11 1 10,
    .cvtU64U32 3 5, .mulLo64Imm 4 3 4, .add64 5 2 (.reg 4), .st32 5 11,
    .ret ]

-- The theorem is about the file: the build fails if `code` is not what it says.
#guard match read (include_str "../emitted/group.ptx") "exchanges_u32" [.u64 0, .u64 0, .u64 0, .u32 0] with
  | .ok instrs => instrs == code.toArray
  | .error _ => false

end PTXModel.EmittedGroup.Exchanges
