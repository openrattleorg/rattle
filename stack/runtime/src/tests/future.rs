use crate::{block_on, join, join_all, select, select_all, sleep, spawn, timeout, yield_now, Either};
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

/// Sets its flag when dropped, optionally waking a waiting future.
struct Dropped {
    flag: Rc<Cell<bool>>,
    wake: Option<Rc<RefCell<Option<Waker>>>>,
}

impl Dropped {
    fn new(flag: Rc<Cell<bool>>) -> Self {
        Self { flag, wake: None }
    }

    fn waking(flag: Rc<Cell<bool>>, wake: Rc<RefCell<Option<Waker>>>) -> Self {
        Self { flag, wake: Some(wake) }
    }
}

impl Drop for Dropped {
    fn drop(&mut self) {
        self.flag.set(true);
        if let Some(wake) = &self.wake
            && let Some(waker) = wake.borrow_mut().take()
        {
            waker.wake();
        }
    }
}

/// Panics if polled again after returning `Poll::Ready`.
struct OnceReady<T>(Option<T>);

impl<T: Unpin> Future for OnceReady<T> {
    type Output = T;

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<T> {
        let value = self.0.take().expect("future polled after it returned Poll::Ready");
        Poll::Ready(value)
    }
}

#[test]
fn join_waits_for_both_futures_together_and_never_repolls_a_finished_one() {
    let second_started = Rc::new(Cell::new(false));
    let first_waker = Rc::new(RefCell::new(None::<Waker>));
    let flag = Rc::clone(&second_started);
    let saved = Rc::clone(&first_waker);

    let result = block_on(timeout(
        Duration::from_secs(1),
        join(
            // Can only finish if `second` is polled while `first` is still pending.
            std::future::poll_fn(move |cx| {
                if flag.get() {
                    Poll::Ready("first")
                } else {
                    *saved.borrow_mut() = Some(cx.waker().clone());
                    Poll::Pending
                }
            }),
            std::future::poll_fn(move |_cx| {
                second_started.set(true);
                if let Some(waker) = first_waker.borrow_mut().take() {
                    waker.wake();
                }
                Poll::Ready(7)
            }),
        ),
    ))
    .expect("join did not poll both futures concurrently");
    assert_eq!(result, ("first", 7));

    // If `join` polled the first future again while waiting on the second, OnceReady panics.
    let (a, b) = block_on(join(OnceReady(Some(1)), async {
        yield_now().await;
        2
    }));
    assert_eq!((a, b), (1, 2));
}

#[test]
fn join_never_repolls_a_finished_second_future() {
    let first = async {
        yield_now().await;
        1
    };
    assert_eq!(block_on(join(first, OnceReady(Some(2)))), (1, 2));
}

#[test]
fn join_all_keeps_input_order_and_drops_each_future_when_it_finishes() {
    let fast_started = Rc::new(Cell::new(false));
    let fast_dropped = Rc::new(Cell::new(false));
    let slow_waker = Rc::new(RefCell::new(None::<Waker>));
    let middle_waker = Rc::new(RefCell::new(None::<Waker>));

    let outputs = block_on(async {
        let empty: Vec<u8> = join_all(std::iter::empty::<std::future::Pending<u8>>()).await;
        assert!(empty.is_empty());

        let slow_flag = Rc::clone(&fast_dropped);
        let slow_save = Rc::clone(&slow_waker);
        let slow: Pin<Box<dyn Future<Output = u64>>> = Box::pin(std::future::poll_fn(move |cx| {
            // Can only finish after `fast` returned Ready AND was dropped immediately.
            if slow_flag.get() {
                Poll::Ready(120)
            } else {
                *slow_save.borrow_mut() = Some(cx.waker().clone());
                Poll::Pending
            }
        }));

        let middle_flag = Rc::clone(&fast_started);
        let middle_save = Rc::clone(&middle_waker);
        let middle: Pin<Box<dyn Future<Output = u64>>> = Box::pin(std::future::poll_fn(move |cx| {
            if middle_flag.get() {
                Poll::Ready(60)
            } else {
                *middle_save.borrow_mut() = Some(cx.waker().clone());
                Poll::Pending
            }
        }));

        let fast_guard = Dropped::waking(Rc::clone(&fast_dropped), Rc::clone(&slow_waker));
        let fast_wake_middle = Rc::clone(&middle_waker);
        let fast: Pin<Box<dyn Future<Output = u64>>> = Box::pin(std::future::poll_fn(move |_cx| {
            // Keep the guard on the future itself so it drops only when `join_all` drops the future.
            let _keep_alive = &fast_guard;
            fast_started.set(true);
            if let Some(waker) = fast_wake_middle.borrow_mut().take() {
                waker.wake();
            }
            Poll::Ready(20)
        }));

        timeout(Duration::from_secs(1), join_all([slow, middle, fast]))
            .await
            .expect("join_all did not poll concurrently or drop the finished future early")
    });
    assert_eq!(outputs, vec![120, 60, 20]);
    assert!(fast_dropped.get());
}

#[test]
fn select_returns_the_first_to_finish_and_drops_the_loser() {
    let left_dropped = Rc::new(Cell::new(false));
    let right_dropped = Rc::new(Cell::new(false));
    let left_flag = Rc::clone(&left_dropped);
    let right_flag = Rc::clone(&right_dropped);
    block_on(async move {
        let left = select(
            async {
                yield_now().await;
                "fast"
            },
            async move {
                let _guard = Dropped::new(right_flag);
                sleep(Duration::from_secs(3600)).await;
                "never"
            },
        )
        .await;
        assert_eq!(left, Either::Left("fast"));
        assert!(right_dropped.get());

        let right = select(
            async move {
                let _guard = Dropped::new(left_flag);
                sleep(Duration::from_secs(3600)).await;
                "never"
            },
            async {
                yield_now().await;
                9
            },
        )
        .await;
        assert_eq!(right, Either::Right(9));
        assert!(left_dropped.get());
    });
}

#[test]
fn select_alternates_poll_order_after_a_pending_poll() {
    let ready = Rc::new(Cell::new(false));
    let left_ready = Rc::clone(&ready);
    let right_ready = Rc::clone(&ready);
    let outcome = block_on(select(
        std::future::poll_fn(move |_cx| {
            if left_ready.get() { Poll::Ready("first") } else { Poll::Pending }
        }),
        std::future::poll_fn(move |cx| {
            if right_ready.get() {
                Poll::Ready("second")
            } else {
                // Both futures become ready before the next poll; flipping the
                // starting branch means the second one is polled first.
                right_ready.set(true);
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }),
    ));
    assert_eq!(outcome, Either::Right("second"));
}

#[test]
fn select_all_returns_the_winner_and_drops_every_loser() {
    let dropped_a = Rc::new(Cell::new(false));
    let dropped_c = Rc::new(Cell::new(false));
    let flag_a = Rc::clone(&dropped_a);
    let flag_c = Rc::clone(&dropped_c);
    let winner = block_on(async move {
        let a: Pin<Box<dyn Future<Output = u32>>> = Box::pin(async move {
            let _guard = Dropped::new(flag_a);
            sleep(Duration::from_secs(3600)).await;
            0
        });
        let b: Pin<Box<dyn Future<Output = u32>>> = Box::pin(async {
            yield_now().await;
            42
        });
        let c: Pin<Box<dyn Future<Output = u32>>> = Box::pin(async move {
            let _guard = Dropped::new(flag_c);
            sleep(Duration::from_secs(3600)).await;
            2
        });
        select_all([a, b, c]).await
    });
    assert_eq!(winner, (42, 1));
    assert!(dropped_a.get());
    assert!(dropped_c.get());
}

#[test]
fn select_all_rotates_start_index_after_a_pending_poll() {
    let ready = Rc::new(Cell::new(false));
    let make = |id: usize| {
        let ready = Rc::clone(&ready);
        std::future::poll_fn(move |cx| {
            if ready.get() {
                Poll::Ready(id)
            } else {
                if id == 2 {
                    ready.set(true);
                    cx.waker().wake_by_ref();
                }
                Poll::Pending
            }
        })
    };
    let winner = block_on(select_all([make(0), make(1), make(2)]));
    assert_eq!(winner, (1, 1));
}

#[test]
#[should_panic(expected = "runtime: select_all with no futures")]
fn select_all_with_no_futures_panics() {
    block_on(select_all(std::iter::empty::<std::future::Pending<()>>()));
}

#[test]
fn select_dropping_a_join_handle_lets_the_spawned_task_run_on() {
    let release = Rc::new(Cell::new(false));
    let ran = Rc::new(Cell::new(false));
    let observed_ran = Rc::clone(&ran);
    let task_waker = Rc::new(RefCell::new(None::<Waker>));
    let task_release = Rc::clone(&release);
    let task_ran = Rc::clone(&ran);
    let save_waker = Rc::clone(&task_waker);

    block_on(async move {
        let handle = spawn(async move {
            std::future::poll_fn(move |cx| {
                if task_release.get() {
                    Poll::Ready(())
                } else {
                    *save_waker.borrow_mut() = Some(cx.waker().clone());
                    Poll::Pending
                }
            })
            .await;
            task_ran.set(true);
        });
        let outcome = select(handle, yield_now()).await;
        assert!(matches!(outcome, Either::Right(())));
        assert!(!observed_ran.get(), "the task should still be waiting when its handle is dropped");
        // Release the task and yield: the task is queued ahead of this yield.
        release.set(true);
        if let Some(waker) = task_waker.borrow_mut().take() {
            waker.wake();
        }
        yield_now().await;
    });
    assert!(ran.get(), "dropping the losing JoinHandle must not cancel the spawned task");
}

#[cfg(any(unix, windows))]
#[test]
fn select_dropping_a_read_loses_no_bytes() {
    use crate::net::TcpListener;
    use std::io::Write;
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let peer = std::thread::spawn(move || {
            let mut socket = std::net::TcpStream::connect(address).unwrap();
            // Wait until `select` has dropped the pending read before sending.
            if rx.recv().is_ok() {
                socket.write_all(b"hi").unwrap();
            }
        });
        let (stream, _) = listener.accept().await.unwrap();
        let mut buffer = [0; 2];
        let raced = select(stream.read(&mut buffer), sleep(Duration::from_millis(15))).await;
        assert!(matches!(raced, Either::Right(())));
        tx.send(()).unwrap();
        timeout(Duration::from_secs(5), stream.read_exact(&mut buffer)).await.unwrap().unwrap();
        assert_eq!(&buffer, b"hi");
        peer.join().unwrap();
    });
}
