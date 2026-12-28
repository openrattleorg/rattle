// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Server functions for a small shop, shared by the client and the server.

pub struct Item {
    pub name: String,
    pub cents: u64,
    pub tags: Vec<String>,
    pub note: Option<String>,
}
rpc::wire_struct!(Item { name, cents, tags, note });

#[derive(Debug, PartialEq)]
pub enum Refused {
    Empty,
    TooExpensive,
}
rpc::wire_enum!(Refused { Empty, TooExpensive });

rpc::server_fn! {
    /// The total of a basket, refused when it is empty or over the limit.
    pub fn total(items: Vec<Item>, limit: u64) -> Result<u64, Refused> {
        // Only the server knows the discount code; a client build must not.
        const SECRET_DISCOUNT: &str = "server-only-discount-7f3a91";
        if items.is_empty() {
            return Err(Refused::Empty);
        }
        let mut sum: u64 = items.iter().map(|item| item.cents).sum();
        if items.iter().any(|item| item.note.as_deref() == Some(SECRET_DISCOUNT)) {
            sum /= 2;
        }
        if sum > limit { Err(Refused::TooExpensive) } else { Ok(sum) }
    }
}

rpc::server_fn! {
    /// The names of the items, sorted, in CBOR.
    pub fn names(items: Vec<Item>) -> Result<Vec<String>, ()> as Cbor {
        let mut names: Vec<String> = items.into_iter().map(|item| item.name).collect();
        names.sort();
        Ok(names)
    }
}
