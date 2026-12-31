# Threads, locks and channels

`std::thread`, `std::sync` and `std::sync::mpsc` have the names of Rust, and most programs mean the same. The great difference is a panic: it ends the whole program, whatever thread it is in. [One program](../../tests/language/reference/threads/main.rt) shows what holds as in Rust, [another](../../tests/language/reference/threads/differs) shows what doesn't, three more end early ([a panic](../../tests/language/reference/threads/panic), [a bad index](../../tests/language/reference/threads/bad_index), [too many threads](../../tests/language/reference/threads/refused_spawn)), and [a folder of refusals](../../tests/errors/reference) shows the errors.

| | Rust | Rattle |
|---|---|---|
| A panic in a thread | ends that thread | ends the program |
| `join()` after it | gives `Err` | is never reached |
| A lock that was held during it | is poisoned | is gone with the program |
| `thread::spawn` when there is no room | panics | ends the program with another status |
| Thread locals of the main thread | are usually dropped at the end | are never dropped |
| A lock around a slice, or `Box<Mutex<dyn Trait>>` | works | is refused |
| `let _ = count.lock().unwrap();` | is refused by a lint | is accepted, and guards nothing |

## Where Rust does otherwise

These describe the compiler of today.

r[thread.panic] differs
A `panic!` in any thread runs the hook of `panic::set_hook` in that thread, and then ends the program with the status of a panic, 132 on Linux. No destructor runs, and neither `join` nor `catch_unwind` gets anything to handle. Other threads go on only while the hook runs. So what may go wrong in a worker should be a `Result` that its closure returns.

If two threads panic at once, only the first runs the hook. The second prints the usual message, and may cut the hook short.

r[thread.bad-index] differs
A bad index doesn't run the hook, and text from `print!` that has no line end yet is lost. An overflow and the `unwrap` of a `None` skip the hook too.

r[thread.join-error] differs
The error type of `join` is `Infallible`, which has no value. `join().unwrap()` works as in Rust, and `let Ok(value) = handle.join();` needs no `else`. Code that uses the error as a `Box<dyn Any + Send>` is refused, as in `resume_unwind(error)` or `error.downcast_ref()`. An arm `Err(_)` is fine.

r[thread.refused-spawn] differs
When the system has no room for a thread, `thread::spawn` ends the program with status 133 on Linux. In Rust it panics. `Builder::spawn` gives an `Err` in both.

A build with `--unproved` may then say that a thread `has overflowed its stack`, which isn't the cause.

r[lock.poison] differs
No lock is ever poisoned. `lock`, `read` and `write` still give a `Result`, which is always `Ok`, so code that handles a `PoisonError` compiles.

r[lock.unsized] differs
A lock can't hold a slice. It can hold a trait object only behind an `Arc`, an `Rc` or a `&`, and not behind a `Box` or a `&mut`: ``error: this has no size, so it has to be behind a reference, or in a type such as `Box` ``.

r[lock.unused] differs
`let _ = count.lock().unwrap();` drops the guard at once. Rust has a lint that refuses it. `let _guard = ..` keeps the lock to the end of the block.

r[local.main] differs
The main thread never drops the values of its thread locals. Other threads do.

r[scope.locals] differs
When a `scope` ends, the thread locals of its threads have been dropped. Rust doesn't promise that.

r[thread.main-name] differs
The main thread has no name, so `thread::current().name()` gives `None` there. In Rust it gives `Some("main")`.

r[thread.missing] differs
Some functions of Rust aren't there: `Arc::new_cyclic`, `Arc::pin`, `Arc::new_uninit`, `LazyLock::default`, an atomic's `update` and `compare_and_swap`, and others. The error is ``error: this type or trait has no member `new_cyclic` ``.

r[thread.plain] differs
All this is about the Rust dialect. Without `#![dialect(Rust)]`, `join` gives the value and `lock` the guard, with no `Result` around them, and there is no `mpsc`.

## Threads

r[thread.spawn]
`thread::spawn` runs a closure or a function in a new thread, and `join` waits for its end and gives what it returned. `is_finished` doesn't wait.

r[thread.move]
The thread may outlive the function that started it. So a closure that borrows from there is refused with `error[short-lived-value]: a value is dropped while it is borrowed`, and needs a `move`.

r[thread.detach]
Dropping a handle leaves its thread running. When `main` returns, the program ends, whatever other threads are doing.

r[thread.name]
A `Builder` can name a thread. `thread::current()` gives the `name` and the `id`.

r[thread.park]
`thread::park` waits for an `unpark` of this thread, and one that came first counts. Rust lets `park` return without one, so call it in a loop that looks at a condition.

r[thread.refused]
`Builder::spawn` gives an `Err` when there is no room for the thread, and drops the closure.

r[scope.borrow]
A thread in a `thread::scope` may borrow what lives outside the scope. Many may read a variable, or one may write it: a second writer is refused with `error[borrow-conflict]`.

```rattle from=rattle/tests/language/reference/threads/main.rt
let sum: i32 = thread::scope(|scope| {
    scope.spawn(|| last = numbers[3]);
    let halves: Vec<_> = numbers.chunks(2).map(|half| scope.spawn(move || half.iter().sum::<i32>())).collect();
    halves.into_iter().map(|half| half.join().unwrap()).sum()
});
```

r[scope.waits]
`scope` returns when all of its threads have ended, joined or not. A thread in it may start others.

r[scope.inner]
What is declared inside the scope's own closure can't be borrowed by its threads: `error[short-lived-value]: a borrowed value doesn't live long enough`. `move` helps.

## What may go to another thread

r[send.capture]
All that a thread captures or returns has to be `Send`, and an `Rc` isn't: ``error: this closure captures `shared`, but `Rc<i32>` doesn't implement `Send` ``.

r[send.sync]
A `&T` is `Send` if `T` is `Sync`. A `Cell` isn't, so threads can't share one, except in a `Mutex`. A static has to be `Sync` too: ``error: `Cell<u32>` doesn't implement `Sync` ``.

r[send.generic]
To give a `T` to `thread::spawn`, a function needs the bound `T: Send + 'static`. In a scope, `T: Send` is enough.

r[send.unsafe]
A struct with a raw pointer isn't `Send` without an `unsafe impl`. Even then, a closure that names only the field captures only that, and is refused. A method that takes `&self` captures the struct.

## Locks

r[lock.mutex]
`lock` waits until no other thread has the `Mutex`, and the guard unlocks it when dropped. `try_lock` gives `Err(TryLockError::WouldBlock)` instead of waiting. `get_mut` and `into_inner` need no lock.

A thread that locks the same mutex twice waits for ever, and nothing warns of it.

r[lock.guard]
A guard without a name lasts to the end of its statement. In `match queue.lock().unwrap().pop() { .. }`, and in a `while let` or an `if let`, that includes the body. A `let` above it cures that. No reference into the value outlives the guard, and a guard can't go to another thread.

```rattle from=rattle/tests/language/reference/threads/main.rt
let popped = queue.lock().unwrap().pop();
match popped {
    Some(n) => println!("{} {}", n, queue.try_lock().is_ok()),
    None => println!("empty"),
}
```

r[lock.read-write]
An `RwLock` has many readers at a time, or one writer. `RwLockWriteGuard::downgrade` makes the writer a reader, and no other writer gets in between.

r[wait.condvar]
`Condvar::wait_while` sleeps as long as its condition is true, and unlocks the mutex meanwhile. A notice that came earlier isn't missed, if the value was changed under the lock. `wait_timeout_while` also stops after a time.

r[wait.barrier]
`Barrier::new(n)` holds threads back in `wait` until `n` of them are there. One of them is told that it is the leader.

r[once.call]
`Once::call_once` runs one closure, and other callers wait until it is done. A `OnceLock` keeps the first value that it gets, and a `LazyLock` makes its own at the first use.

## Thread locals

r[local.each]
A `thread_local!` has a value for each thread, made at its first use there. It is dropped when the thread ends, before `join` returns.

## Channels

r[channel.send]
`mpsc::channel` gives a `Sender`, which can be cloned, and one `Receiver`. The messages of one sender arrive in order. Between senders there is no order that a program may rely on.

r[channel.end]
A `for` loop over the receiver ends when all senders are dropped, so a program that keeps one waits for ever. `try_recv` doesn't wait, and `recv_timeout` not for long. When the receiver is gone, `send` gives the message back in its error.

r[channel.bound]
`sync_channel(n)` holds at most `n` messages, and `send` waits for room. With 0, the sender and the receiver have to meet. `try_send` never waits: it gives `TrySendError::Full` if there is no room, which with 0 means that no receiver is waiting, and `TrySendError::Disconnected` if the receiver is gone.

r[channel.receiver]
Threads can't share a `Receiver`, not even in an `Arc`, since it isn't `Sync`. In an `Arc<Mutex<Receiver<T>>>` they can.

## Atomics and `Arc`

r[atomic.change]
An atomic changes through a shared reference, so it can be a `static`. `fetch_add` gives the old value, and wraps around without a panic. `compare_exchange` gives what was there, as `Ok` if it was the value expected.

r[atomic.order]
An order that the operation can't have is refused when the call names it: ``error: this orders a load, which can't release; use `Acquire` or `SeqCst` ``. In a variable, it panics when the call runs.

r[arc.count]
Each `Arc::clone` is one more owner, and the last one drops the value. `try_unwrap` gives it to a lone owner. A `Weak` keeps nothing alive, and its `upgrade` gives an `Option`.

r[arc.change]
An `Arc` lends its value for reading only: ``error: `Arc<Vec<i32, Global>>` doesn't implement `DerefMut` ``. `get_mut` lends it for a change if there is no other owner and no `Weak`. `make_mut` always does: it clones the value if there is another owner, and otherwise cuts off any `Weak`.

## Contracts

These programs are in the Rust dialect, which asks for no proof. In plain Rattle a mutex may have a level, and [a proof can show](../REFERENCE.md#threads) that a program has no deadlock. [The library's README](../../library/std/README.md#threads-and-locks) has the contracts, and [the page on Windows](../windows.md) says what threads cost there.
