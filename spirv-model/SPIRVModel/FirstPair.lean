-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import Std.Data.HashMap

namespace SPIRVModel

/-- The first item that conflicts with an earlier one, and the latest such earlier one before it. Only items with the
same key are compared. -/
def firstPair [BEq Key] [Hashable Key] (key : Item → Key) (conflict : Item → Item → Bool) (items : Array Item) :
    Option (Item × Item) := Id.run do
  let mut seen : Std.HashMap Key (List Item) := {}
  for later in items do
    let previous := (seen[key later]?).getD []
    if let some earlier := previous.find? (conflict · later) then
      return some (earlier, later)
    seen := seen.insert (key later) (later :: previous)
  return none

end SPIRVModel
