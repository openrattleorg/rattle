// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! What a search for something named answers. A search that says only "found" or "not found" makes
//! whatever stands in the way look like nothing, and the reading then goes on by another way: to a
//! meaning that the rules do not give. So what stands in the way is an answer of its own, and whoever
//! asks has to say what comes of it.

/// The answer of a search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lookup<T> {
    /// nothing has the name
    Nothing,
    /// this has it
    One(T),
    /// more than one thing has it, and no rule says which is meant
    Several,
    /// something has the name, and it cannot be used here
    Barred,
}
