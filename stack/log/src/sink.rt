//! Where lines go, from many threads.
//!
//! Owns: `Sink`.
//! Never absorbs: what a line says, which is `logger`.
//! A sink is a writer behind a lock, shared by clones. `write_line` takes one
//! line (no line break in it), adds the `\n` and writes both in one
//! `write_all` while it holds the lock, so a line from one thread is never in
//! the middle of another's, and then it flushes.
//!
//! What happens when writing fails is decided here, once. Writing a log line
//! is never worth the program: an error (disk full, closed pipe, any other)
//! or a panic in the writer is caught, the line is lost, and `lost` counts
//! it. The sink keeps trying with the next line, since a disk may get space
//! and a reader may come back; it never retries the same line. A failed write
//! may have written the start of the line, so the next write begins with a
//! line break: the cut line stays one broken line, and the line after it is
//! whole. That may leave an empty line, which readers of lines skip.
//! What is not decided here: a reader that stops reading from a full pipe
//! blocks every writer, as with any synchronous log. Lines are whole among
//! the threads of one process; two processes on one file need `O_APPEND`.

use std::io::{self, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone)]
pub struct Sink(Arc<Shared>);

struct Shared {
    out: Mutex<Out>,
    lost: AtomicU64,
}

struct Out {
    writer: Box<dyn Write + Send>,
    /// The last write failed, so the output may end in half a line.
    cut: bool,
}

impl Sink {
    pub fn new(writer: impl Write + Send + 'static) -> Sink {
        Sink(Arc::new(Shared { out: Mutex::new(Out { writer: Box::new(writer), cut: false }), lost: AtomicU64::new(0) }))
    }

    /// Standard error, which `eprintln!` also writes. (A panic in a handler
    /// is printed there by Rust itself, not by this crate.)
    pub fn stderr() -> Sink {
        Sink::new(io::stderr())
    }

    pub fn stdout() -> Sink {
        Sink::new(io::stdout())
    }

    /// How many lines were lost because writing failed.
    pub fn lost(&self) -> u64 {
        self.0.lost.load(Ordering::SeqCst)
    }

    fn lock(&self) -> MutexGuard<'_, Out> {
        self.0.out.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn write_line(&self, line: &str) {
        let mut bytes = Vec::with_capacity(line.len() + 2);
        let mut out = self.lock();
        if out.cut {
            bytes.push(b'\n');
        }
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
        let written = catch_unwind(AssertUnwindSafe(|| {
            out.writer.write_all(&bytes)?;
            out.writer.flush()
        }));
        let failed = !matches!(written, Ok(Ok(())));
        out.cut = failed;
        if failed {
            self.0.lost.fetch_add(1, Ordering::SeqCst);
        }
    }
}
