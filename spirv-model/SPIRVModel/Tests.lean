-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import SPIRVModel.Emit
open SPIRVModel

#guard dispatch vectorAdd #[] #[] 0 == some #[]
#guard dispatch vectorAdd #[0xffffffff, 9] #[1, 3] 2 == some #[0, 12]
#guard dispatch vectorAdd #[1] #[] 1 == none
#guard dispatch vectorAdd #[] #[] UInt32.size == none
#guard invoke vectorAdd #[] #[] 33 1 1 == .skip
#guard dispatch (elementwise .isub)
  #[1] #[2] 1 == some #[0xffffffff]
#guard dispatch (elementwise .imul)
  #[0x80000000] #[2] 1 == some #[0]
#guard dispatch (.load .a (.load .b .globalX)) #[7, 42] #[1, 0] 2 == some #[42, 7]
#guard dispatch (.load .a (.load .b .globalX)) #[7] #[1] 1 == none
#guard dispatch .globalX #[] #[] 65 == some ((Array.range 65).map Nat.toUInt32)

-- The interpreter can check an indirect load against actual inputs. The emitter cannot.
#guard (assembly vectorAdd).isOk
#guard !(assembly (.load .a (.load .b .globalX))).isOk
#guard
  let computed := Expr.load .b (.binary .iadd .globalX .globalX)
  !(assembly (.binary .iadd vectorAdd computed)).isOk
