//! The web view for a host program that has its own window and its own loop, such as a game (issue 346).
//!
//! `Offscreen` never shows a window and never runs `NSApplication`: the host asks it to `draw` into a buffer that
//! the host owns, and passes on the mouse and the keys. The program's own menu, delegate and place in the Dock stay
//! as they are. Waits by running the main thread's run loop, so what else the host put there runs too; it takes no
//! event from the host's own windows.

use super::*;
use std::marker::PhantomData;
use std::time::{Duration, Instant};

/// How long one call waits for the page before it gives up.
pub const PATIENCE: Duration = Duration::from_secs(10);

// As in the parent: one declaration for each shape.
#[allow(clashing_extern_declarations)]
unsafe extern "C" {
    #[link_name = "objc_msgSend"]
    fn send_float(to: Id, sel: Sel, a: f64) -> Id;
    #[link_name = "objc_msgSend"]
    fn send_for_float(to: Id, sel: Sel) -> f64;
    #[link_name = "objc_msgSend"]
    fn send_mouse(
        to: Id, sel: Sel, kind: usize, at: Point, flags: usize, time: f64, window: isize, context: Id, number: isize,
        clicks: isize, pressure: f32,
    ) -> Id;
    #[link_name = "objc_msgSend"]
    fn send_key(
        to: Id, sel: Sel, kind: usize, at: Point, flags: usize, time: f64, window: isize, context: Id, text: Id,
        plain: Id, repeat: bool, code: u16,
    ) -> Id;
}

/// A page that is only ever drawn into the host's memory. Dropping it stops the page and drops its program, and
/// panics while that program runs. It stays on the main thread, where it was made.
pub struct Offscreen {
    /// The first window that the program opened. Looked up for each call, since the program can close it.
    window: u64,
    width: usize,
    height: usize,
    /// Whether the mouse button is down, which turns a move into a drag.
    down: bool,
    /// Neither `Send` nor `Sync`.
    main_thread: PhantomData<*mut ()>,
}

/// What the window says to WebKit, which gives the keyboard only to a page whose window has it, and stops the
/// animations of one that nobody can see. The window itself is never put on the screen.
unsafe extern "C" fn yes(_: Id, _: Sel) -> bool {
    true
}

/// `occlusionState`: NSWindowOcclusionStateVisible.
unsafe extern "C" fn seen(_: Id, _: Sel) -> usize {
    1 << 1
}

/// `noResponderFor:`: a key that the page has no use for. AppKit would beep.
unsafe extern "C" fn unused(_: Id, _: Sel, _: Sel) {}

/// The class of the window. Made on the first call.
pub(super) fn window_class() -> Class {
    let name = c"OpenRattleOffscreenWindow";
    // SAFETY: a class pair is registered once, after its methods, which have the documented types.
    unsafe {
        if class(name).is_null() {
            let new = objc_allocateClassPair(class(c"NSWindow"), name.as_ptr(), 0);
            for method in [c"isKeyWindow", c"canBecomeKeyWindow", c"isVisible"] {
                class_addMethod(new, sel(method), yes as Method, c"B@:".as_ptr());
            }
            class_addMethod(new, sel(c"noResponderFor:"), unused as Method, c"v@::".as_ptr());
            class_addMethod(new, sel(c"occlusionState"), seen as Method, c"Q@:".as_ptr());
            objc_registerClassPair(new);
        }
        class(name)
    }
}

/// The method that takes a web view's white background away. WebKit has it but does not document it, so `open` looks
/// for it first.
pub(super) fn background() -> Sel {
    sel(c"_setDrawsBackground:")
}

impl Offscreen {
    /// Starts `program`, whose first window is the page to draw. The program opens it with this `size`, rounded up.
    /// `App::title`, `App::visible` and most of `Window` mean nothing here, and any other window the program opens
    /// stays off the screen too.
    ///
    /// With `clear` the page has no background but its own, so the picture has holes where it draws nothing.
    pub fn open(app: &App<'_>, size: (f64, f64), clear: bool, program: Box<dyn Program>) -> Result<Self, Error> {
        let (width, height) = whole(size)?;
        begin(app, program, Mode::Hosted)?;
        // SAFETY: after `begin` the class exists.
        if clear && !unsafe { send_sel_for_bool(class(c"WKWebView"), sel(c"instancesRespondToSelector:"), background()) } {
            end();
            return Err(Error::NoFramework);
        }
        CLEAR.set(clear);
        // SAFETY: after `begin` the class exists and the thread is the main one. The pool is popped after the last use
        // of what is autoreleased in it.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            // AppKit needs its application object, which is left as the host made it, or as it comes.
            send(class(c"NSApplication"), sel(c"sharedApplication"));
            settle();
            objc_autoreleasePoolPop(pool);
        }
        let window = OPEN.with_borrow(|open| open.first().map_or(0, |first| first.window));
        Ok(Self { window, width, height, down: false, main_thread: PhantomData })
    }

    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Whether `quit` was not called yet and the program did not close the page's window.
    pub fn is_open(&self) -> bool {
        !ENDED.get() && named(self.window).is_some()
    }

    /// Runs the run loop until `done`, or until `PATIENCE` is over: `false`. Also `false` at once while the program runs,
    /// because the page waits for that answer.
    pub fn wait(&self, done: &dyn Fn() -> bool) -> bool {
        if PROGRAM.with(|program| program.try_borrow_mut().is_err()) {
            return false;
        }
        let end = Instant::now() + PATIENCE;
        while !done() {
            if Instant::now() >= end {
                return false;
            }
            // SAFETY: on the main thread, where `self` was made and has to stay. The pool holds the date.
            unsafe {
                let pool = objc_autoreleasePoolPush();
                let soon = send_float(class(c"NSDate"), sel(c"dateWithTimeIntervalSinceNow:"), 0.05);
                let run = send(class(c"NSRunLoop"), sel(c"currentRunLoop"));
                send_id_id(run, sel(c"runMode:beforeDate:"), string("kCFRunLoopDefaultMode"), soon);
                objc_autoreleasePoolPop(pool);
            }
        }
        true
    }

    /// Writes what the page looks like now over `rgba`, which has four bytes for each pixel, as in `Picture`. On an
    /// error `rgba` is as it was.
    pub fn draw(&mut self, rgba: &mut [u8]) -> Result<(), Error> {
        if rgba.len() != self.width * self.height * 4 || !self.is_open() {
            return Err(Error::NoPicture);
        }
        let done = self.shoot();
        let picture = TAKEN.take().filter(|_| done).ok_or(Error::NoPicture)?;
        rgba.copy_from_slice(&picture.rgba);
        Ok(())
    }

    /// Writes what the page looks like now over the `IOSurface` with this number, one of the host's that is as large as
    /// the page and has `BGRA` or `RGBA` pixels. On an error it is as it was.
    pub fn draw_to(&mut self, number: u32) -> Result<(), Error> {
        if !self.is_open() {
            return Err(Error::NoPicture);
        }
        let surface = Surface::find(number, self.size()).ok_or(Error::NoSurface)?;
        SURFACE.set(Some(surface));
        SHOWN.set(false);
        let done = self.shoot();
        SURFACE.set(None);
        if done && SHOWN.get() { Ok(()) } else { Err(Error::NoPicture) }
    }

    /// Has the page's picture taken and waits for it; `false` when none came.
    fn shoot(&self) -> bool {
        RUNS.set(RUNS.get() + 1); // an answer that comes after we gave up on it is not the next one's
        WANTED.set(Some((self.width, self.height)));
        TAKEN.set(None);
        take(self.window);
        let done = self.wait(&|| WANTED.get().is_none() || !self.is_open());
        WANTED.set(None);
        done
    }

    /// The mouse is at this point, from the top left; dragging while the button is down.
    pub fn move_to(&mut self, x: f64, y: f64) {
        const MOVED: usize = 5;
        const DRAGGED: usize = 6;
        if self.down {
            self.mouse(DRAGGED, c"mouseDragged:", x, y);
        } else {
            self.mouse(MOVED, c"mouseMoved:", x, y);
        }
    }

    /// The main button goes down at this point.
    pub fn press(&mut self, x: f64, y: f64) {
        const DOWN: usize = 1;
        self.down = true;
        self.mouse(DOWN, c"mouseDown:", x, y);
    }

    /// The main button comes up at this point.
    pub fn release(&mut self, x: f64, y: f64) {
        const UP: usize = 2;
        self.down = false;
        self.mouse(UP, c"mouseUp:", x, y);
    }

    fn mouse(&self, kind: usize, method: &CStr, x: f64, y: f64) {
        if x.is_nan() || y.is_nan() {
            return;
        }
        let Some(Open { shown, view, .. }) = named(self.window) else { return };
        // Far outside is as good as further outside, and WebKit gets a number that it can round.
        let near = |at: f64| at.clamp(-(MAX_SIDE as f64), 2.0 * MAX_SIDE as f64);
        // AppKit counts from the bottom left.
        let at = Point { x: near(x), y: self.height as f64 - near(y) };
        let new = sel(
            c"mouseEventWithType:location:modifierFlags:timestamp:windowNumber:context:eventNumber:clickCount:pressure:",
        );
        // SAFETY: on the main thread, with the documented types; both are live by the note on `Open`. An owner of a
        // tracking area that asks for moves has the method, because AppKit calls it there itself.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let number = send_for_int(shown, sel(c"windowNumber"));
            let event = send_mouse(class(c"NSEvent"), new, kind, at, 0, now(), number, null_mut(), 0, 1, 1.0);
            let to = if method == c"mouseMoved:" { mover(view) } else { view };
            send_id(to, sel(method), event);
            objc_autoreleasePoolPop(pool);
        }
    }

    /// A key goes down and up: `text` is what AppKit says it writes, `code` its place on the keyboard.
    pub fn key(&mut self, text: &str, code: u16) {
        // What AppKit sets for a key that has no character, such as an arrow.
        const FUNCTION: usize = 1 << 23;
        let flags = if text.chars().any(|key| ('\u{f700}'..='\u{f8ff}').contains(&key)) { FUNCTION } else { 0 };
        const DOWN: usize = 10;
        const UP: usize = 11;
        let new = sel(
            c"keyEventWithType:location:modifierFlags:timestamp:windowNumber:context:characters:charactersIgnoringModifiers:isARepeat:keyCode:",
        );
        let none = Point { x: 0.0, y: 0.0 };
        let Some(Open { shown, view, .. }) = named(self.window) else { return };
        // SAFETY: as in `mouse`.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            let (number, text) = (send_for_int(shown, sel(c"windowNumber")), string(text));
            for (kind, method) in [(DOWN, c"keyDown:"), (UP, c"keyUp:")] {
                let event =
                    send_key(class(c"NSEvent"), new, kind, none, flags, now(), number, null_mut(), text, text, false, code);
                send_id(view, sel(method), event);
            }
            objc_autoreleasePoolPop(pool);
        }
    }
}

/// Who wants to know that the mouse moved: a view says so with a tracking area, whose owner need not be the view.
///
/// # Safety
/// Inside a pool, on the main thread, with a live view.
unsafe fn mover(view: Id) -> Id {
    const MOVES: isize = 2; // NSTrackingMouseMoved
    // SAFETY: by the contract; `at` stays under the length of the array.
    unsafe {
        let areas = send(view, sel(c"trackingAreas"));
        (0..send_for_int(areas, sel(c"count")))
            .map(|at| send_int(areas, sel(c"objectAtIndex:"), at))
            .find(|area| send_for_int(*area, sel(c"options")) & MOVES != 0)
            .map(|area| send(area, sel(c"owner")))
            .filter(|owner| !owner.is_null())
            .unwrap_or(view)
    }
}

/// The time an event carries.
///
/// # Safety
/// After `begin`.
unsafe fn now() -> f64 {
    // SAFETY: `NSProcessInfo` is there once Foundation is, by the contract.
    unsafe { send_for_float(send(class(c"NSProcessInfo"), sel(c"processInfo")), sel(c"systemUptime")) }
}

impl Drop for Offscreen {
    fn drop(&mut self) {
        // WebKit is in the middle of a request then, and would go on with a view that is gone.
        assert!(PROGRAM.with(|program| program.try_borrow_mut().is_ok()), "an Offscreen was dropped by its own app");
        // SAFETY: the pool is popped after the last use of what is autoreleased in it.
        unsafe {
            let pool = objc_autoreleasePoolPush();
            close_all();
            objc_autoreleasePoolPop(pool);
        }
        end();
    }
}
