# foreign-gtk

Windows with the system's web view on Linux, through GTK 3 and WebKitGTK 4.1. [`ui-desktop`](../ui-desktop/README.md) is
its only user and decides what the page is answered. Issue: [#1464](https://github.com/openrattleorg/rattle/issues/1464).

| Call | What it does |
|---|---|
| `run(app, program) -> Result<(), Error>` | Opens the first window and returns after the last closes. On the main thread only |
| `quit()` | Closes every window and ends `run`, also while a script's alert is open |
| `wake()` | Wakes the GTK thread to deliver completed work |
| `running()` | Whether `run` runs on this thread |

What `program` hears and answers is in `foreign::program`, the same on every system. This crate is apart from `foreign`
because `crypto` uses that one: a program with this crate needs the system's C library, and a server must not.

The first call to `run` loads WebKitGTK and GTK with `dlopen`. It returns `NoFramework` if they are not installed or older than
2.40, `NoDisplay` if GTK cannot open a display, and `NoSandbox` if WebKitGTK's sandbox is switched off. The view keeps
nothing after the program ends. Global shortcuts use XCB on the default X screen. The GTK backend returns
`Refusal::Failed` for a shortcut request outside an X11 window run. Child windows share the run's WebKit context and have their own app state, assets and appearance.
The `panel` module presents native open, save and folder choosers. GTK draws menu bars and context menus and handles their accelerators.

`picture` takes WebKit snapshots through Cairo. `offscreen::Offscreen` draws a live web view into memory and accepts
pointer and keyboard input. Both require an X11 or Wayland connection.

The unit tests cover the request body limit, link clicks and X11 shortcut matching. `stack/ui-desktop/test.py` tests a
real window, with its start, input and end. Nothing here is proved. The crate is for Linux only: a build
of `ui-desktop` for another system leaves it out.
