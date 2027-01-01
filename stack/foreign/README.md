# foreign

The calls into other languages that the stack needs and plain Rust cannot make. Each is one module with its
declarations, its `unsafe` blocks with their `SAFETY` comments, and safe functions around them; the crates that use it
stay free of `unsafe`. Issue: [#850](https://github.com/openrattleorg/rattle/issues/850). It is the first crate
in `test.sh`, uses no other crate, and has no dependency.

| Module | What | Notes |
|---|---|---|
| `path` (macOS and Windows) | `of_file(file) -> Option<PathBuf>` | The current path of an open file from `F_GETPATH` or `GetFinalPathNameByHandleW`. It can change again immediately. |
| `prng` (Windows only) | `process_prng(buf) -> bool` | `ProcessPrng` of `bcryptprimitives.dll`: one call fills the whole buffer; `true` unless the system says 0. An empty buffer is `true` with no call. Windows 8 or later, by the page |
| `browser` (Windows only) | `open_https(address) -> bool` | Opens an HTTPS URL through `ShellExecuteW` on a worker that can enter a COM single-threaded apartment. The launcher loads `shell32.dll` and `ole32.dll` when called. The webview uses the same launcher and loads its webview libraries when needed |
| `loopback` (Windows only) | `listen_exclusive(address) -> io::Result<TcpListener>` | A TCP listener on IPv4 or IPv6 loopback with `SO_EXCLUSIVEADDRUSE` set before binding |
| `webview` (macOS; on Windows without `picture` and `take`) | `run(app, program) -> Result<(), Error>`, `picture(app, size, program) -> Result<Picture, Error>`, `take(window)`, `quit()`, `wake()` | Windows with the system's web view (AppKit and WebKit, through the Objective-C runtime). `program` answers every request of their pages, hears what happens to them, which item of a menu was chosen and which shortcut of the whole system was pressed (`webview::hotkey`, through Carbon, which is loaded when the first is asked for), and says what to do with them and with the menus (`Act`, `webview::menu`); `app.follow` says which links they may follow. `picture` keeps them off the screen and returns the pixels of one page as they are when the program calls `take`. On macOS the main thread only; any other gets an error. On Windows any thread, but one program at a time. Another thread can only `wake` the program, which is then asked what it wants done |
| `webview::offscreen` (macOS only) | `Offscreen::open(app, size, clear, program) -> Result<Offscreen, Error>`, `draw(&mut [u8])`, `draw_to(surface)`, `press`, `release`, `move_to`, `key`, `wait` | The same for a host program that has its own window and loop: no window is shown, `draw` writes the pixels of the program's first window into the caller's memory, `draw_to` into an `IOSurface` of the caller's, which a Metal texture can share (`webview::surface`), `clear` takes the page's white background away, and the mouse and the keys come from the caller |
| `program` | `App`, `Window`, `Act`, `Program` and the types they are made of | What a program and its windows say to each other, on macOS, Windows and Linux. No calls |
| `platform` (macOS only) | `badge(label)`, `declared(key)`, `media_status(media)`, `ask_media(media)` | The Dock icon's label, whether `Info.plist` has a reason, and the permission for the camera and the microphone. `ask_media` is refused without that reason |
| `notify` (macOS only) | `in_app()`, `status()`, `ask()`, `show(name, title, body)` | Notices in the Notification Center (UserNotifications). Outside an app each does nothing and says so, because macOS ends a program that asks for its center there |
| `panel` (macOS only) | `show(window, panel, answer) -> Result<(), NotShown>`, `dismiss(window)` | A panel for opening or saving a file, over a window of `webview`. `answer` is called once with the paths, none if the user cancelled, or dropped by `dismiss` |
| `entitlement` (macOS only) | `has(key) -> bool` | Whether the program's signature has an entitlement, which opens a service of Apple's to it |
| `icloud` (macOS only) | `signed_in()`, `container(id)`, `coordinated(path, access, work)`, `known(path)`, `uploaded(path)` | The files that a program keeps in iCloud: whether somebody is signed in, where the folder is, reading and writing in turn with the system, the size and date of a file without fetching it, and whether it has sent a file. Without the entitlement there is no container |
| `gamekit` (macOS only) | `serving(work)`, `local(patience)`, `submit`, `board`, `achievements`, `known_achievements`, `report`, `proof` | Game Center for whoever is signed in to it on this Mac. Each call waits for GameKit's answer, at most `patience`, and is refused on the main thread, where GameKit gives it; `serving` keeps that thread free in a program without a window. To be called only by a program with the entitlement: `local` tells GameKit that a game has started, which may greet the player on the screen |

On Linux this crate supplies `program` and shared panel types. The window and GTK panels are in [`foreign-gtk`](../foreign-gtk/README.md): Rattle links every
function of a crate, so a `dlopen` here would make each program that uses `crypto` need the system's C library.
Other systems without a panel backend supply an `Unsupported` result from `panel::show`.

`ProcessPrng` is declared with `#[link(name = "bcryptprimitives", kind = "raw-dylib")]`, so the compiler writes the import
itself: no import library, no build script, no dependency. It is what Rust's own `std` takes its random keys from.
[`crypto::random`](../crypto/README.md#random-bytes) is its only user, and decides what a failure means (an error and a
zeroed buffer): this crate has no logic of its own to get wrong.

On macOS, `webview` opens the frameworks (CoreGraphics too, for a picture) with `dlopen` when it is called, IOSurface when
`draw_to` is called, and Metal never: the texture is the caller's. The switch for `clear` is a method that WebKit has but
does not document, so `open` with `clear` asks for it first and answers `NoFramework` without it.
`platform` also loads its frameworks when called. Every program that uses `crypto` links this crate too.
The web view and platform functions are used by
[`ui-desktop`](../ui-desktop/README.md), which decides what to answer.
The same holds for `entitlement` and `icloud`, which [`cloud-save`](../cloud-save/README.md) uses, and
`gamekit`, which [`games`](../games/README.md) uses together with `entitlement`.

On Windows `webview` loads its window and webview libraries with `LoadLibraryExW` when needed and finds the installed
WebView2 through the registry key that Edge's updater keeps. It then calls the library of that WebView2 itself, without
Microsoft's `WebView2Loader.dll`, which would have to be shipped with every program. Microsoft documents the loader and
not that function, so a later WebView2 could change it; `run` answers `NoFramework` when the function is gone.

## Tests

On Windows, once Rattle builds for it: an empty buffer, nine sizes up to 70,000 bytes (every 4 KiB must hold a nonzero
byte, and the end must be written), two fills that differ, and a fill of 33 MiB in one call with about half of its bits
set. That last check finds a broken source (zeros, a pattern), nothing finer. Then, with WebView2 but without a screen:
a second program is refused while one runs, on another thread too; the next one runs after a panic before the first
message (a later one ends the process), and after the thread of the last one has ended; `quit` closes a window and its
child without telling the program; and a program that ends while WebView2 starts leaves it the time to wake its process.
Then two windows, most of them on the screen, get each command that changes one, alone, together and in one go, also
while the user maximizes or minimizes them, and the test measures them with its own calls to Windows. Six of these are
about a second screen and check nothing without one. All leave WebView2's files in
`%LOCALAPPDATA%\foreign-tests`. On macOS,
`stack/test.sh foreign`: a window off the main thread is refused, and what it was given is dropped, and a picture of an
impossible size is refused; the window itself is tested by `stack/ui-desktop/test.py`. A picture made in memory is
drawn into surfaces with both orders of the colours: every byte is checked, the ends of the rows stay as they were, the
surface is unlocked and let go again, and one of another size or with other pixels is refused. Outside an app `platform` finds no
reason and asks nothing, and leaves the Dock icon alone without a window; `stack/ui-desktop/native.py` uses it in an app.
`icloud` reads, writes and removes files of the temporary folder through the system's own coordination: a reader waits
until the writer is done, and a call inside another is refused. A program without the entitlement gets no container,
and a copy of the test program, signed for this Mac alone with three entitlements that anyone may use, finds them.
iCloud itself was never used: that needs an app of a developer account. Nor was Game Center. `gamekit` opens GameKit
and compares the types of the methods and properties that it calls with those that macOS has; an object of the tests' own
plays the answers, and a test that needs the main thread runs in a process of its own.
`notify` asks and shows nothing in the tests either, since the test program is not in an app; what it would hand over is
read back, and its delegate is asked as macOS asks it. No test has macOS show a notice.
On Linux the crate makes no native calls and its test binary has no tests. Nothing here is proved.
