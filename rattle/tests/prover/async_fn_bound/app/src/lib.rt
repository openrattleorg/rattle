// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Proves over `dep`'s `async fn`s that hold `Fn`/`FnMut`/`FnOnce`-bounded futures and `async` blocks.

pub fn f() {
    let _made = dep::read(1);
    let _made_closure = dep::read_closure(2);
    let _made_block = dep::read_async_block(3);
}

pub async fn g(x: u32) -> u32 {
    let a = dep::read(x).await;
    let b = dep::read_closure(a).await;
    dep::read_async_block(b).await
}
