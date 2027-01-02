-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
module

import PTXModel.EmittedRaceProof
import PTXModel.EmittedConflictTests
meta import PTXModel.EmittedRaceProof

namespace PTXModel.Emitted

private def vector : VectorAdd.Launch :=
  { a := 0, b := 0x100, out := 0x200, n := 2, blocks := 2, threads := 2 }

private def saxpy : Saxpy.Launch :=
  { a := 2, x := 0x100, y := 0x100, n := 2, blocks := 2, threads := 2 }

private def round (turns : Nat) : List Point :=
  (List.replicate turns [(0, 1), (1, 0), (0, 0)]).flatten

private def vectorTrace (order : List Point) : Option (List GlobalAccess) :=
  (VectorAdd.runWithTrace vector (fun _ => true) order (VectorAdd.Config.start (fun _ => 0))).map Prod.snd

private def saxpyTrace (order : List Point) : Option (List GlobalAccess) :=
  (Saxpy.runWithTrace saxpy (fun _ => true) order (Elementwise.Config.start (fun _ => 0))).map Prod.snd

#guard vectorTrace (round 46) = some [⟨(0, 1), 4, false⟩, ⟨(0, 0), 0, false⟩,
  ⟨(0, 1), 0x104, false⟩, ⟨(0, 0), 0x100, false⟩, ⟨(0, 1), 0x204, true⟩, ⟨(0, 0), 0x200, true⟩]

#guard vectorTrace (List.replicate 45 (0, 0) ++ [(0, 1)]) = some
  [⟨(0, 0), 0, false⟩, ⟨(0, 0), 0x100, false⟩, ⟨(0, 0), 0x200, true⟩]

#guard saxpyTrace ([(9, 9)] ++ round 51) = some [⟨(0, 1), 0x104, false⟩, ⟨(0, 0), 0x100, false⟩,
  ⟨(0, 1), 0x104, false⟩, ⟨(0, 0), 0x100, false⟩, ⟨(0, 1), 0x104, true⟩, ⟨(0, 0), 0x100, true⟩]

#guard saxpyTrace (round 48) = some [⟨(0, 1), 0x104, false⟩, ⟨(0, 0), 0x100, false⟩,
  ⟨(0, 1), 0x104, false⟩, ⟨(0, 0), 0x100, false⟩]

#guard (VectorAdd.runWithTrace vector (fun _ => false) (round 45) (VectorAdd.Config.start (fun _ => 0))).isNone

#print axioms VectorAdd.vector_add_no_conflicts
#print axioms Saxpy.saxpy_no_conflicts

end PTXModel.Emitted
