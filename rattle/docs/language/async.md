# `async` and futures

`async fn`, `async` blocks and `await` work as in Rust, and `async` closures do less. As in Rust, the standard library has no executor, so a program brings its own, such as `run` in the first of these programs. [One](../../tests/language/reference/async/main.rt) shows what holds as in Rust, [another](../../tests/language/reference/async/differs) shows what doesn't, [a third](../../tests/language/reference/async/polled_again) ends in a panic, and [a folder of refusals](../../tests/errors/reference) shows the errors.

## Where Rust does otherwise

These describe the compiler of today.

r[closure.change] differs
An `async` closure that changes a variable outside it can be called once, and a second call is refused with `error[moved-value]: this value may have been moved`. In Rust that works. Both languages take it as an `FnOnce`, and refuse it as an `FnMut`. A `Cell` helps.

r[closure.owned] differs
An `async move` closure can't change what it captured, only read a captured `String` or another value with a destructor, or use a captured `Cell` or atomic: ``error: an `async` closure can't lend what it owns to its future yet, so capture a reference to this, or move it out in the body``. One that lends some other value that isn't `Copy`, as to a `&self` method, can be called once. Passed as an `FnOnce`, all of these work. So does a reference: `let name = &name;` above the closure.

r[closure.bound]
A function can ask for a closure that returns a future, with one type for the closure and one for the future:

```rattle from=rattle/tests/language/reference/async/main.rt
async fn call_twice<F: Fn(u32) -> R, R: Future<Output = u32>>(call: F) -> u32 {
    call(1).await + call(2).await
}
```

r[async.dyn] differs
A trait with `async` methods can be a `dyn`, which Rust refuses. The future of such a call isn't `Send`, unless the trait declares the method as `-> impl Future<Output = u32> + Send`.

r[async.override] differs
An impl can't replace a method that has a body in the trait and is `async` or returns an `impl Future`: ``error: delete this override: the trait's method is `final` ``.

r[future.polled-again] differs
An `async fn`'s future that is polled again after it was ready ends the program with the status of a panic, 132 on Linux, and the panic hook doesn't run. `catch_unwind` doesn't catch it. In Rust the hook runs and the panic can be caught.

No message says why. An `async` block and `future::ready` do the same. Today `catch_unwind` catches no panic at all, unless the program was built to unwind.

r[future.poll-in-place] differs
`future.poll(&mut context)` works on a variable without a `Pin`, and pins it where it is. Unless the type is `Unpin`, there are two limits. The variable can't move or be awaited from then on: ``error[pinned-value]: a pinned value can't be moved or borrowed as `&mut` ``. And a closure can't do this to a variable that it captures, but takes a `pin!(..)`.

r[future.impl-unpin] differs
A returned `impl Future` is `Unpin` only if it says so, as in `-> impl Future<Output = u32> + Unpin`. In Rust its real type decides.

r[future.pin-field] differs
A future that holds another can mark that field with `pin`, as in `pin inner: F`, and then poll it as `self.inner.poll(context)`. Three ways that Rust has are refused: `map_unchecked_mut`, `get_unchecked_mut` and `Pin::new_unchecked`.

r[async.missing] differs
Some of Rust's library isn't there: `Waker::new`, `data` and `vtable`, `Ready::into_inner`, `<` between two `Poll`s, `map_ok` of a `Poll<Option<Result<T, E>>>`, `Pin::into_inner`, `as_pin_mut`, and an `await` of an `AssertUnwindSafe` or of a `Box<dyn Future<Output = u32> + Unpin>`. This isn't the whole list.

r[async.plain] differs
Without `#![dialect(Rust)]`, an `impl Future` needs a `finish` too, and a local variable that can't be dropped can't be kept across an `await`.

Rust also warns of a future that nothing awaits. Rattle says nothing.

## What runs, and when

r[async.lazy]
A call of an `async fn` or an `async` closure runs nothing of its body, and neither does an `async` block. The body starts at the first poll, which an `await` does.

r[await.resume]
At a future that isn't ready, an `await` ends the poll of its function with `Poll::Pending`. The next poll goes on from there.

r[await.order]
Two `await`s run one after the other, even if both futures were made before. To interleave them, poll both, as `both` does in the program.

r[await.where]
`await` needs an `async` function, block or closure around it, and a plain closure inside one doesn't count: ``error: `await` needs an `async` function or block``. Without the `await`, the value is still a future: ``error: expected `u32`, found `future` ``.

r[await.reference]
An `await` uses the future up, and a second one is refused with `error[moved-value]`. A future that is pinned, by `pin!` or `Box::pin`, can be awaited through a `&mut`, also after somebody polled it.

r[await.into]
`await` also takes a value whose type has an `IntoFuture`.

## Blocks

r[async.capture]
An `async` block borrows what it only reads or changes, and takes what its body moves. `async move` takes all. A block that borrows a local variable can't be returned: `error[short-lived-value]`. The future of an `async fn` borrows what its arguments borrow, so it can't outlive that either.

r[async.leave]
`return` and `?` leave the `async` block, and not the function around it. Where nothing else tells the error type of a `?`, the block has to, as in `Ok::<bool, ParseIntError>(true)`, or the error is `error: this needs a type annotation`. A `break` can't leave the block.

r[async.recursion]
An `async fn` can't await itself: ``error: this type contains itself, or this `async fn` awaits itself``. Through a `Box` it can, as in `Box::pin(fibonacci(n - 1)).await`.

r[closure.async]
A call of `async |n| ..` gives a future. A closure that only reads what it borrows can be called many times.

r[closure.lent]
Under `F: Fn(&u32) -> R` the future can't hold the reference: `error[not-every-lifetime]: this has to work for every lifetime, and doesn't`. A closure that returns a `Pin<Box<dyn Future<Output = usize> + 'a>>` can.

r[async.trait]
A trait may have `async` methods, with or without a body. An impl may also write `async fn` for a method that the trait declares as `-> impl Future<Output = u32>`.

## When values are dropped

r[future.drop]
Dropping a future stops it where it is. The rest of the body never runs, and its variables and then its arguments are dropped, the last one first. A future that was never polled drops its arguments first to last. A finished one has dropped all already.

r[await.drop]
A future that is moved into an `await` is dropped as soon as it is ready. A temporary that was made for its call lives to the end of the statement.

## Futures and threads

r[async.send]
A future is `Send` if its arguments, or what its block captured, are, and all that it holds across an `await`: ``error: this holds a value from `holds`, but `Rc<i32, Global>` doesn't implement `Send` ``.

r[async.send-borrowed]
A variable that was borrowed counts to the end of its block, even after a `drop(guard)`. The guard in `if let Some(last) = total.lock().unwrap().pop()` counts in the whole body, and the one in `wait(total.lock().unwrap().len()).await` during the `await`. An inner block, or a `let` above, cures that.

## Writing a future

r[future.write]
A type becomes a future by an `impl Future` with a `poll`. If that gives `Poll::Pending`, it has to have the context's `Waker` called once it can go on.

r[future.run]
An executor polls, and sleeps until the waker is called. `run` in the first program does it with `thread::park`.

r[waker.wake]
`Waker::from` makes a waker of an `Arc` whose type has a `Wake`, and `wake` calls its method, from any thread.

r[waker.clone]
A clone wakes the same task, and `will_wake` says so, except for a waker from `Waker::from_raw`. `wake_by_ref` keeps the waker.

r[future.ready]
`future::ready` is ready at once, `pending` never is, and `poll_fn` makes a future of a closure. `task::ready!` returns from a `poll` if the inner one is pending.

r[future.pin]
The future of an `async fn` isn't `Unpin`, so `Pin::new(&mut future)` is refused.

r[future.box]
A `Pin<Box<dyn Future<Output = usize> + Send>>` can hold any `Send` future with that output that borrows nothing, so a `Vec` can hold different ones. For one that borrows, add `+ 'a`.

## Contracts

[The guide](../REFERENCE.md#contracts) has the contracts of an `async fn`, and [the library's README](../../library/std/README.md) says more of `Waker`.
