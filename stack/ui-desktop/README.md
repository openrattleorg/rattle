# ui-desktop

Desktop windows for [`ui-state`](../ui-state/README.md) apps ([#261](https://github.com/openrattleorg/rattle/issues/261)).
The app runs in the program itself as native code, with files, threads and sockets at hand, and the system's own web
view shows it. No browser is bundled, nothing is compiled to WebAssembly and no port is opened.

**macOS, Windows and Linux.** See the platform details for [Windows](#on-windows) and [Linux](#on-linux).

```rust
fn main() -> Result<(), ui_desktop::Error> {
    let window = Config::new("Counter").size(420.0, 240.0);
    ui_desktop::run::<Counter>(&window, || 0)
}
```

`Counter` is an ordinary app: the one in [examples/counter.rt](examples/counter.rt) would run in a browser through
[`ui-web`](../ui-web/README.md) with only its `main` changed. It cannot be run yet: Rattle builds no
programs for macOS or Windows so far.

| Setting | What |
|---|---|
| `Config::new(title)` | 800 by 600 points, resizable. The title is also the program's name in its menu |
| `size`, `min_size`, `resizable` | Of the page, without the title bar |
| `title_bar(false)` | No title bar and no buttons: a popup, or a page that draws its own |
| `position(x, y)` | From the top left of the main screen; near its middle otherwise |
| `child(true)` | For `open`: stays in front of the window that opens it, moves with it and closes with it, as a dialog does |
| `head(html)` | Styles, scripts and links for the page's `<head>`. Not escaped: never text from a user |
| `asset(path, type, bytes)` | A file the page loads at `path`, kept in the program with `include_bytes!`. Write spaces and accents as they are |
| `visible(false)` | Runs the page with no window on the screen, for a test |
| `quit()` | Closes every window from a handler; `run` returns |

## More windows

`open` starts another app in a window of its own, from a handler of an app that runs in one. Each has its own state;
`run` returns when the last one is closed.

```rust
("settings", _) => {
    let main = ui_desktop::this().unwrap();
    let config = Config::new("Settings").size(320.0, 200.0).child(true);
    state.settings = Some(ui_desktop::open::<Settings>(&config, move || SettingsState::new(main)).unwrap());
}
// On the root element: "data-on-window-closed" and "data-on-window-message", both naming "window".
("window", event) => match WindowEvent::read(&event) {
    Some(WindowEvent::Message { text, .. }) => state.theme = text,
    Some(WindowEvent::Closed { .. }) => state.settings = None,
    _ => {}
},
```

| On a `Window` | What |
|---|---|
| `set_title`, `set_size`, `set_position` | Points, of the page and from the top left of the main screen |
| `set_zoom(factor)` | 1 is the page's own size; between 0.1 and 10 |
| `set_color_scheme(scheme)` | Dark or light whatever the system is; `None` follows the system again |
| `set_on_top`, `set_full_screen`, `set_minimized`, `focus` | A window that is not `visible` ignores the last three |
| `send(text)` | Hands text to the app in that window |
| `ask_to_close()` | What its close button does, for a page that draws its own |
| `close()` | Closes it without asking |

They are done after the handler's answer, in order. A window that is gone by then is left alone.

| Listener on the app's root element | `WindowEvent` |
|---|---|
| `data-on-window-resize`, `data-on-window-move` | `Resized { width, height }`, `Moved { x, y }` |
| `data-on-window-change` | `Changed`: `environment()` says something else now, see below |
| `data-on-window-focus`, `data-on-window-blur` | `Focused`, `Blurred` |
| `data-on-window-close` | `CloseAsked`: the user wants to close it, and `Control::prevent_default` keeps it open |
| `data-on-window-closed` | `Closed { window }`: one that this app opened is gone, and its state is dropped |
| `data-on-window-message` | `Message { from, text }` |
| `data-on-menu` | `Menu { item }`: the user chose the item with this name, in a menu this app set or showed |
| `data-on-shortcut` | `Shortcut { name }`: the user pressed the keys this app registered under this name |
| `data-on-shortcut-refused` | `ShortcutRefused { name, why }`: they do not work, and the app holds nothing under this name |

An event that comes before the window's app has started waits for it; one that comes while the page is being replaced by
another is lost. A window whose app has not started, or did not answer the last time it was asked, closes at once.

## Its size, dark mode and reduced motion

An app can choose its layout by the size of its window, and follow the user's dark mode and wish for less motion.
`environment()` says how they are now for the window whose app runs, and `report` passes that to a
`ui_state::window::Window` of [`ui-state`](../ui-state/README.md), which wakes only the readers of what changed:

```rust
fn first() -> State {
    let mut window = Window::new(Size { width: 0.0, height: 0.0 });
    ui_desktop::report(&mut window); // the first page is already right
    let narrow = window.watch(Query::all([Condition::MaxWidth(500.0)]));
    State { window, narrow }
}
// in `view`, on the app's root element: data-on-window-change="changed"
// in `on_event`:
"changed" => ui_desktop::report(&mut state.window),
```

[examples/window.rs](examples/window.rs) is a whole app that does this. The event `window-change` comes after each
change, also one the app made itself with `set_size` or `set_color_scheme`. Each window has its own size and scheme,
and its app hears only of those. The size is that of the page, in points, without the title bar. A page's own CSS media
queries work as in a browser and need none of this.

## Features of macOS

A component calls a feature of the system through [`ui_desktop::native`](src/native.rs)
([#350](https://github.com/openrattleorg/rattle/issues/350)):

```rust
native::call(Badge("3".into()))      // a label on the Dock icon: Ok(Some("3")) is what macOS then shows
native::access(Permission::Camera)   // Undeclared, NotAsked, Refused, Blocked, Allowed or Unsupported
native::ask(Permission::Camera)      // macOS asks the user; look at `access` in a later event
```

A feature is a `Plugin`: a value with one method, `run`, and the list of permissions it `NEEDS`. `call` runs it
only when every one is `Allowed`, and otherwise says which is missing and why. An app adds its own the same way;
[examples/native.rt](examples/native.rt) has one that needs the camera.

The app says in its `app.json` why it wants a permission, and `app package` puts that into the app
([`camera` and `microphone`](../app/README.md#a-macos-app)). Without it, or outside an app, the permission is
`Undeclared` and `ask` does nothing, because macOS ends a program that asks without a reason.

### Notices

A notice is a plugin that needs `Permission::Notices`. That one needs no reason in `app.json`, only an app:

```rust
("remind", _) => native::ask(Permission::Notices), // macOS asks once, at a moment that you pick
("done", _) => {
    let notice = Notice { name: "order".into(), title: "Ready".into(), body: "Table 4".into() };
    state.said = native::call(notice); // Ok(true): macOS was given it. Err(denied) without the user's yes
}
```

| Good to know | |
|---|---|
| A notice with the `name` of an earlier one takes its place | So a count goes up and does not pile up |
| It shows while the app is in front too | macOS leaves that to the program, which says yes here; in a host with its own notification delegate, that one decides |
| `Ok(true)` does not say that anybody saw it | The user can turn banners off, or have a focus on; then it is in the list only |
| `access` asks another process | It takes a moment, and is `Unsupported` if macOS says nothing for two seconds |
| A click on it brings the app to the front, and the app hears nothing | No buttons, sounds or pictures, no later time and no taking back either |

### Opening and saving files

The system's own panels are plugins too ([`ui_desktop::dialog`](src/dialog.rs)). `call` shows one and returns; the
answer comes later, as an event with the name you give, on the app's root element:

```rust
("add", _) => state.shown = native::call(OpenFile::new("opened").message("Pictures to add").extensions(&["png"]).many()),
("export", _) => state.shown = native::call(SaveFile::new("saved", "Untitled.txt")),
// On the root element: "data-on-opened" and "data-on-saved", naming these.
("opened", event) => state.pictures.extend(dialog::paths(&event).unwrap_or_default()),
("saved", event) => if let Some([path]) = dialog::paths(&event).as_deref() { state.write_to(path) },
```

| | What |
|---|---|
| `OpenFile::new(event)` | One file; `many()` for several, `folders()` for a folder instead |
| `SaveFile::new(event, name)` | A place for a file, with a name to begin with. macOS and GTK ask before accepting a name that is taken |
| `message`, `extensions` | A line at the top and file-name endings for the panel |
| `dialog::paths(&event)` | What the user chose, empty if they cancelled |
| `Ok(Err(NotShown))` | `NoWindow`, `AlreadyOpen` (one panel at a time in all windows), `BadEvent`, or `Unsupported` where there are no native file panels, including Windows. No event is sent |
| `dialog::answer_with(user)` | For your tests: `user` gives the paths and no panel is shown |

Nothing is opened, read or written: the app does that with the path. The answer goes to the window
whose app asked. A panel closes without an answer when that window's page starts again or the window closes.
A panel made for a `visible(false)` window is cancelled without appearing.
GTK's chooser also takes a typed name. If that file isn't there, or has none of the endings of an `OpenFile`, the panel
counts as cancelled.

| What is there | What is not |
|---|---|
| The panels for files | A first folder, files and folders in one panel, a file input in the page on macOS |
| The Dock label; how the camera and the microphone stand, and asking for them | Taking a picture or a sound, location, Bluetooth |
| On macOS, notices that the app itself shows | An event for a click on one; those that a server sends; notices on Linux and Windows |
| macOS authorization and [Linux app-document requests](#on-linux) | iOS, Android and Windows permissions |
| A plugin's `NEEDS`, checked when it is called | Copying `NEEDS` into `app.json` by itself: you write the reason there |

## Work that takes a while, and calls to a server

A handler that blocks holds up its page. What the page itself is to answer, a handler awaits with
[`js::call_async`](../ui-web/README.md#call-javascript-with-typed-answers) in a future that it spawns; the window goes on
meanwhile. For any other work, `task::start` runs the work on a thread of its own and returns; when it is
done, the app gets an event with the name you give, on its root element, and takes the answer. That is how an app calls
a server function of [`rpc`](../rpc/README.md), which blocks until the server answered
([#1160](https://github.com/openrattleorg/rattle/issues/1160)):

```rust
("ask", _) => {
    let transport = HttpTransport::new("http://127.0.0.1:8080");
    state.asked = task::start("priced", move || price::call(&transport, "tea".to_owned())).ok();
}
// On the root element: "data-on-priced", naming this.
("priced", _) => if let Some(answer) = state.asked.as_ref().and_then(Task::take) { state.price = answer },
```

| | What |
|---|---|
| `task::start(event, work)` | From a handler, or while the app makes its first state. A `Task`, or `NotStarted`: `NoWindow`, `BadEvent` or `NoThread` |
| `task.take()` | The answer, once; `None` while the work goes on; `Err(Panicked)` if it panicked |
| Dropping the `Task` | Nobody waits any more: no event comes. The work itself goes on |

The event goes to the window whose app asked. The crate knows nothing of servers: the work can be anything, such as
reading a large file. Each piece of work has a thread, so start few at a time. What is not done when the program ends is
cut off, and `picture` does not wait for it.

[examples/server.rs](examples/server.rs) is an app and its server from one source: the body of a function is only in
the program built with `--cfg rpc_server`. Over the internet the app needs `https://`, for which `HttpTransport` takes
the certificates to trust in `options.tls`; it keeps no `Secure` cookies, so a sign-in that uses them does not work yet.

## Pictures

`picture` takes an app and a state as `run` does, shows no window, and returns what the page looks like, for a test
that compares pixels or for a screenshot:

```rust
let picture = ui_desktop::picture::<Counter>(&window, || 3)?;
assert_eq!(picture.pixel(10, 10), Some([200, 40, 0, 255])); // red, green, blue, opacity
std::fs::write("counter.png", picture.png())?;
```

It is taken once the app has drawn itself and its `<img>` images and fonts are there, one pixel for each point of
`size`, in sRGB and in the light appearance. An image that only a style names is not waited for if the app added the
element. On macOS an image that never finishes loading is waited for without end. Linux has the waits listed
[below](#on-linux). An app that can't start or quits first, or a side over 16,384 points, gives `Err(NoPicture)`.
System text rendering can vary between systems and displays. Compare boxes and colours with a small tolerance.
The picture shows the app's first state and hides its scrollbars, including on macOS with scrollbars set to Always.

## Inside another program

A program with a window and a loop of its own, such as a game, can show an app in its own picture: a menu, a tool
panel. `Offscreen` never opens a window. The host asks for a picture when it wants one, in memory that it owns, and
passes on the mouse and the keys that are meant for the app:

```rust
let mut panel = Offscreen::open::<Counter>(&Config::new("Counter").size(300.0, 200.0), || 0)?;
let mut pixels = vec![0; 300 * 200 * 4]; // the host's own, for its texture
// for each picture the host draws:
panel.move_to(mouse.x, mouse.y);
panel.click(20.0, 20.0);
panel.text("hello");
panel.key(Key::Enter);
panel.render(&mut pixels)?;
```

The page gets the same events as from a person, so focus, hover, typing and submitting work, and animations run. The
pixels are laid out as in `Picture`. The app only runs while the host is in `render` (or runs the main thread's run
loop), and input arrives in the order it was given, so what a click changes is in one of the next pictures. A small
panel took about a millisecond on the Mac it was tried on.

| Good to know | |
|---|---|
| `render` answers `Err(NoPicture)` and leaves the memory alone | It has another length, the app quit or can't start, or the page was silent for 10 seconds |
| `is_open()` is `false` once the app called `quit` | The host's own event loop goes on; drop the `Offscreen` |
| The host's menu, its delegate and its windows are left as they are | Its run loop does run inside `render`, so a timer of the host can fire there |
| On macOS the hidden window is in `NSApplication`'s list and says that it is visible | WebKit stops the animations of a page that is not. A host that goes through that list will meet it |
| One pixel for each point | No Retina sharpness yet |
| On Linux the page is opaque and its pixels go through memory | `see_through` changes nothing there yet, and `render_to` is `Err(NoSurface)` |
| Not there yet | The wheel, the other mouse buttons, a double click, keys held with Shift or Command, a new size |
| On macOS the page reads `event.buttons` as 0 during a drag | The system reports the real mouse there; `pointerdown` and `pointerup` are right |

### Straight to the graphics card, and see-through

This is for macOS. A game draws with the graphics card, so it needs the panel as a texture. The host makes an `IOSurface`, which is memory
that the program and the card share, and a Metal texture from it (`newTextureWithDescriptor:iosurface:plane:`).
`render_to` takes the surface's number and draws the app into it; the texture shows it with nothing to copy:

```rust
let config = Config::new("Menu").size(300.0, 200.0).see_through(true);
let mut panel = Offscreen::open::<Menu>(&config, || 0)?;
panel.render_to(surface)?; // from IOSurfaceGetID
```

| Good to know | |
|---|---|
| The surface is as large as the panel, with `BGRA` or `RGBA` pixels of eight bits for each colour | Any other is `Err(NoSurface)` and stays as it was |
| WebKit's picture is drawn into the surface by the processor | It saves the host the copy to the card; it is not drawn by the card |
| The card should not read a surface while it is drawn | A host that still shows the last picture gives two surfaces in turn |
| `see_through(true)` leaves holes where the page has no background | Colours come multiplied by the opacity: show `panel + picture * (1 - opacity)` |
| A window and a `picture` stay white there | Only an `Offscreen` has something behind it |
| WebKit has the switch for this but does not document it | With `see_through(true)` it is looked up first: `open` answers `Err(NoWebView)` on a macOS without it |

[examples/engine.rt](examples/engine.rt) is such a host, with Metal and a program for the card that puts the panel over
the game's picture. Built and run by hand, it reads back the pixels that the card wrote, checks them, and ends with the line `opaque`; no test runs it yet.

### What Windows and Linux need

On Windows `Offscreen::open` answers `Err(Unsupported)`. On Linux it draws into the host's memory only. None of this is built:

| System | Missing |
|---|---|
| Windows | WebView2 without a window (its composition controller), and its picture captured into a Direct3D 11 texture |
| Windows | A transparent background for that web view, and the host's mouse and keys passed to it |
| Linux | A transparent background, and the picture as a texture for Vulkan or OpenGL |

## Menus and a tray icon

A menu is a value. An app makes it again whenever what it shows changes, in a handler or in a
[`reactive`](../ui-state/README.md) effect that reads the signals; setting the menu that is there already does nothing.

```rust
graph.effect(move |cx| {
    let save = Item::new("Save", "save").shortcut(&command_s).unwrap().enabled(*cx.read(dirty)?);
    menu::set_menus(vec![Menu::new("File").item(save), Menu::edit(), Menu::window()]);
    None
});
// On the root element: "data-on-menu", naming "menu".
("menu", event) => if let Some(WindowEvent::Menu { item }) = WindowEvent::read(&event) { state.choose(&item) },
```

| In `menu` | What |
|---|---|
| `Menu::new(title)` | `item`, `separator` and `menu`, for a menu inside it, add to its end |
| `Item::new(label, name)` | `shortcut` for keys that work while the program is in front, `enabled`, `checked` |
| `Menu::edit()`, `Menu::window()` | What macOS does itself: copy and paste, minimize and close. The bar has these two until it is set |
| `set_menus(menus)` | The menu bar, after the program's own menu. One for the program: the last app that set it hears of its items |
| `set_tray(Some(Tray::new(title, menu)))` | An icon in the system's menu bar. `image` takes the bytes of a PNG, of which macOS uses the shape |
| `show_menu(menu)` | A menu at the pointer, for `data-on-contextmenu` with `Control::prevent_default` |
| `choose(name)` | Chooses an item as the user would, for a test. One that is not enabled does nothing |

Leave `Menu::edit()` out and Command-C does nothing in a text field. When the window whose app set them closes, the bar
has its first menus again and the tray icon goes. An app in a `picture` or in `offscreen` has no menus: these calls do
nothing there, and leave the host program's own menu alone.

## Shortcuts that work in every program

An app can ask for keys that reach it whatever program is in front. For keys that work only while this program is in
front, give an item of a menu a `shortcut`.

```rust
shortcuts::register("find", &Shortcut::new("k", COMMAND_SHIFT))?;
// On the root element: "data-on-shortcut" and "data-on-shortcut-refused", both naming "shortcut".
("shortcut", event) => match WindowEvent::read(&event) {
    Some(WindowEvent::Shortcut { .. }) => state.find(),
    Some(WindowEvent::ShortcutRefused { why, .. }) => state.say_why(why),
    _ => {}
},
```

| In `shortcuts` | What |
|---|---|
| `register(name, shortcut)` | Asks for the keys. A name that is there already gets the new ones. `Err(NoSuchKey)` for a key no shortcut can have |
| `unregister(name)` | Gives them back. Closing the window does too |
| `press(name)` | Does what a press of the keys does, for a test. Nothing for keys that were refused or given back |

| `Refusal` | Why the keys do not work |
|---|---|
| `Taken` | The system or another registration has reserved the keys |
| `NoKey` | The user's keyboard layout has no such key |
| `Failed` | The system said no for another reason |

The keys are reserved for the program while registered. On macOS the lookup uses the current keyboard layout. A registration can succeed there when another app uses the chord non-exclusively.
On macOS, an app in `offscreen` receives `Failed`, and one in a `picture` hears nothing.
Linux supports global shortcuts on the display's default X screen. The lookup uses the base level of the primary X11
keymap group, and `meta` maps to Super. On a US layout, register `"1"` with Shift for `!`. The registration keeps its
physical key until released.
Wayland and Linux offscreen registration return `Unsupported`.

## How it works

The page is drawn by `ui-web`'s own [`ui.js`](../ui-web/src/ui.js), so events, forms, focus, custom events, logs
(in the web view's console) and `ui_web::script` work as they do in a browser. In a browser `ui.js` calls the app's
WebAssembly exports; here [`desktop.js`](src/desktop.js) turns each call into a request for
`app://localhost/__app/...`, which the web view hands to this process. The requests are synchronous, so a handler can
still cancel a submit or a link, and a slow handler holds up the page, as it does in a browser.

| What it keeps | Why |
|---|---|
| Nothing listens on a port | No other program or site can talk to the app |
| The window opens only the program's own pages, in frames too | No site runs beside the app, where it could call it |
| A clicked `http`, `https` or `mailto` link opens in the user's own browser; every other scheme is refused | A page can't start other programs |
| A handler's cancel reaches the browser in time | A handled submit never leaves the page |
| Closing a window drops its app's state, and `run` returns after the last one | Files and sockets it owns are closed |
| Reloading the page, or going back to it, starts the app again from its first state | As in a browser |
| The app runs for the page itself, never for a copy of it in a frame | A window holds one app, and the page around the frame is using it |
| A second `run` while a window is open answers `Err(AlreadyRunning)` and leaves its app alone | Another window is for `open` |

If the user quits the program instead (Command-Q, the Dock, logging out), macOS ends the process: the app's state is
dropped first, no window is asked, and `run` does not return.

The calls to AppKit and WebKit, and on Windows to WebView2, are in [`foreign::webview`](../foreign/README.md), those to
GTK and WebKitGTK in [`foreign-gtk`](../foreign-gtk/README.md); this crate has no `unsafe`. Those libraries, the Objective-C runtime and the declarations in that module are trusted. These
are tests, not proofs.

## On Windows

The web view is WebView2, which is part of Windows 11. The program looks for it when `run` is called, and nothing of it
is shipped or linked: without it, or with one that does not start, `run` answers `Err(Error::NoWebView)`. It keeps its
files in `%LOCALAPPDATA%\PROGRAM NAME\WebView2`.

| Not there yet | What happens |
|---|---|
| Menus and the tray icon | Nothing is shown |
| Shortcuts that work in every program | Refused with `Failed` |
| `picture`, `Offscreen`, panels for files, permissions | An error or `Unsupported` |

Windows chooses where a window opens; without a title bar that is the top left of the main screen. With `position` it
moves from there at once, which can be seen. `alert` shows WebView2's own dialog, and a file input is left to WebView2
too (not tried).

A point is a pixel at a scale of 100%. A size counts with the scale of the screen that the window is on, a place with
that of the main screen, wherever the window is. A new size or place ends the maximized state. For a window that is
minimized or fills the screen, it waits until the window is back. But a full screen window with a place on another
screen goes to that screen at once and fills it.

A window that does not have the keyboard when it fills the screen isn't brought to the front, so the taskbar can cover
its edge until the user clicks it. The title bar is as dark or light as the system, or as `set_color_scheme` says;
before Windows 11 it may stay light (not tried). A window that is not `visible` changes too, but WebView2 doesn't tell
its page, so its app does not hear of a new size or scheme.

With some AMD drivers the pointer stands still while a window fills the screen, though it works: seen on a Radeon RX
7800 XT, and other WebView2 and Chromium apps have it too. Starting the program with
`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--disable-direct-composition` avoids it.

A program that ends before its first page is there takes up to half a second longer, with its windows gone: WebView2
starts a process asleep and wakes it from this program. On a very slow computer that can be too short, and the process
stays, asleep, until the user logs out.

A `child` window stays in front of the one that opens it and closes with it, but does not move with it. WebView2 says
that the user asked for a page, not that it was by a click on a link: for a few seconds after a click or a key, a script
of the page can open the browser too.

## On Linux

Install WebKitGTK 4.1 version 2.40 or later and run from an X11 or Wayland session. The runtime package
is `libwebkit2gtk-4.1-0` on Ubuntu and Debian, `webkit2gtk4.1` on Fedora, and `webkit2gtk-4.1` on Arch.
`run` opens the library on the main thread. The app and its assets are served from memory in an
ephemeral WebKit context with the sandbox enabled. A clicked HTTP, HTTPS or mail link goes to the
system's handler. The window manager asks the app whether to close that window. Closing the last window
ends `run` unless the app opens another in response. Calling `quit` closes all windows and ends `run`.

`NoSandbox` reports a refusal during the sandbox configuration check, before WebKit creates a page process.
A host can still deny that process at launch. Under Docker's default namespace policy on Debian 13, the
configuration check passed and the user saw an empty window. The app received no error or event for the
failed launch. A follow-up Linux load-error slice would report WebKitGTK's `web-process-terminated` and
`load-failed` signals.

Each window has its own app state, assets, viewport and appearance. An opener can create a transient
window with `Config::child(true)`. Reloading starts a fresh app in that window. The desktop bridge
handles page events, including cancelable form submissions, and a completed `task::start` wakes its window.

GTK reports size and focus in the usual window events. X11 positions and move events use coordinates relative
to the primary monitor. When GDK reports no primary monitor, they use the root origin. Placement is a request
to the window manager. On Wayland, the compositor chooses placement and the position setter has no
effect. An explicit `Window::set_color_scheme` sets the document's CSS `color-scheme` and the app's reported
appearance, including after reload. CSS `prefers-color-scheme` media queries read WebKitGTK's system preference.

Open, save and folder panels use the GTK native file chooser and answer asynchronously. A window's
panel is dismissed when that window closes or its app reloads. GTK filters the file list and adds the first
extension to a save suggestion that lacks an allowed one, but returns the name the user accepts after its
overwrite check. A selection with a path outside Unicode is reported as canceled.

GTK displays the shared menu bar in each window and sends its choices to the app that owns the menus.
When the bar changes height, GTK requests the window size needed to preserve each page's viewport.
The window manager can constrain the requested size.
Popup menus open at the pointer. Menu shortcuts use GTK accelerators and the Edit commands use WebKit
editing actions.

`picture` and `Offscreen` use a GTK window backed by memory. They need a connection to X11 or Wayland.
A release with unusable coordinates during a press uses the last accepted pointer position.
A picture gives the page up to 10 seconds to become ready, then up to 10 seconds to return the snapshot.
While waiting for WebKit, they dispatch events from the main GLib context, including callbacks from the host.
Their document uses a light CSS color scheme. WebKitGTK still supplies the system value to
`prefers-color-scheme` media queries.

For a visible GTK window with `Config::on_media_request`, the app's document can call `getUserMedia` for the
camera, microphone or both. The Rust handler receives the window and one `native::MediaRequest`. Ask the user,
then consume the request with `allow()` or `refuse()`. Dropping the request, leaving it unanswered for 30 seconds,
closing or reloading the window, and quitting the app all refuse it. `native::access` reports the latest answer in
this window's document. A window without a handler refuses document capture. `native::access` returns
`Unsupported` there and in pictures and offscreen apps.

The Xvfb fixture uses WebKitGTK mock devices. Physical camera and microphone access, device discovery and system
policy need a machine with the corresponding devices. The tray stays out of the Linux backend. GTK 3's status icon
API depends on an X11 tray protocol, and Wayland desktops differ in how they host status items. The Dock badge is a
macOS feature.

The feature report runs the Linux fixtures under Xvfb and Openbox. On Ubuntu or Debian, install
`libwebkit2gtk-4.1-0 xvfb xauth xdotool x11-utils openbox dbus-daemon gcc gstreamer1.0-plugins-base gstreamer1.0-plugins-good`.
The test builds the examples with the stack's Rattle compiler and uses `cc` for the hosted image.
The report goes to stdout and failure details go to stderr.

```sh
dbus-run-session -- xvfb-run -a sh -c \
    'python3 -B stack/ui-desktop/test.py --report 2>&3' 3>&2
```

The following results were measured on Ubuntu 24.04 with WebKitGTK 2.52.6. The file-panel checks open and
cancel real choosers and accept the corrected save suggestion. The stand-in checks the other selected paths.
Weston also ran the window startup and close checks and generated the same picture pixels. On Debian 13
under Docker's default policy, Bubblewrap could not create the namespace needed to start a sandboxed page.

| Feature | X11 result |
| --- | --- |
| Window and in-memory page | works |
| Click, repaint and typing | works |
| Cancel a form | works |
| Block page and frame navigation | works |
| Open a clicked link via the system | works |
| Window-manager close | works |
| App quit | works |
| Quit with a WebKit alert visible | works |
| Secondary window with independent state and assets | works |
| Transient child closes with opener | works |
| Submit a same-origin form | works |
| Reload the child | works |
| Focus the opener | works |
| Worker completion during animation | works |
| X11 window size and position | works |
| Light and dark appearance | works |
| Keep above | works |
| Enter and leave fullscreen | works |
| Minimize | works |
| Page zoom | works |
| App-requested window close | works |
| Dock badge | not on this system |
| Global shortcuts | works |
| Camera access | works |
| Microphone access | works |
| Open file panel | works |
| Save file panel | works |
| Choose folder panel | works |
| Cancel the native chooser | works |
| Accept the corrected save suggestion | works |
| Deliver panel paths from the stand-in | works |
| Release a hidden owner's chooser | works |
| Menu bar | works |
| Menu accelerator | works |
| Popup menu opens and delivers an item | works |
| Programmatic menu choice | works |
| Preserve two viewports when the menu bar changes | works |
| Unshown picture with loaded images and text | works |
| Offscreen pixels and animation | works |
| Offscreen click, drag, hover and typing | works |
| Offscreen release after unusable coordinates | works |
| Offscreen quit and restart | works |
| Startup without WebKitGTK | refused |
| Startup without a display | refused |
| Startup with an explicit WebKit sandbox opt-out | refused |
| Tray icon | not on this system |

## What it doesn't do yet

The remaining features on [Windows](#on-windows) and [Linux](#on-linux)
([#346](https://github.com/openrattleorg/rattle/issues/346), [what a panel needs there](#what-windows-and-linux-need)). A link with `target="_blank"` to one of the app's own
pages does nothing, and on macOS neither do a file input and `alert`. Work on another thread tells the app once, when it
is done: it can't yet report how far it is, and it can't be stopped.

## Tests

The scripts for macOS and Windows wait until Rattle builds programs for those systems.

```sh
stack/test.sh ui-desktop
stack/controls.py ui-desktop    # and foreign
python3 -B stack/ui-desktop/test.py          # macOS; for Linux see above
python3 -B stack/ui-desktop/native.py        # macOS
python -B stack/ui-desktop/click.py          # Windows; shows windows and takes the mouse for a second
```

The first tests every answer to the window without one, on any system. `click.py` opens a real window on Windows with
[examples/click.rt](examples/click.rt), clicks its button twice with the mouse and closes it by its X. Before that the
page tries to leave for another site, which must not get a request, and a message from the app must not pass for a click
of the user. `test.py` opens real windows on macOS, off the screen. In both,
[examples/window.rs](examples/window.rs) resizes its own and turns it from light to dark or back, and the test checks
what the app heard. [examples/ticks.rt](examples/ticks.rt) has a timer that ticks by itself, stops with its component
and starts again. Then comes one (`--show` puts it on the screen) with [examples/check.rt](examples/check.rt), where a script in the page clicks, types and submits,
runs a script of the app, loads assets, chooses items of the menu bar and of the tray icon's menu, registers, presses
and gives back a shortcut, asks for one that another program holds, opens a second window that is resized, moved, zoomed and refuses to close once, puts itself in a frame, tries to leave for another
site, goes to another page and back, and then has the app quit. Then it runs
[examples/dialog.rt](examples/dialog.rt) twice: a stand-in for the user chooses two files and cancels a save, and real
panels are made, unseen, and cancelled by the program, also in a second window that closes with its panel. A program
can't press a panel's Open button, so an answer with a file from a real panel is not tested. Then it takes pictures with
[examples/picture.rt](examples/picture.rt), one of them larger than most screens, and reads the files back with Python's
zlib and with macOS's own image reader. Then [examples/offscreen.rt](examples/offscreen.rt) is a host program: it draws
an app into its own memory, moves over a button, clicks it, types in a field and reads the pixels. After that it builds
[examples/server.rs](examples/server.rs) as a server and as an app, on this Mac and over plain `http://`: the server
holds its first answer back until the page has called three more times, and then come an answer, the function's own error,
a server that is not there, work that panics and a task that was dropped. CI does not run `test.py` yet; the unit tests
of `task`, which it does run, stand in for the page but not for the wake-up of the main thread.

`native.py` packages [examples/native.rt](examples/native.rt) with `app package` and runs it off the screen: a component
puts a label on the Dock icon and takes it away, and the camera is declared where the microphone is not. It never asks
for the camera, which would put a question on the screen, so the question itself and the answers `Allowed` and
`Refused` are not tested on a real Mac. It asks nothing about notices either: the unit tests
read back what would be handed to macOS, ask the program as macOS does whether to show one while it is in front, and see
that nothing is asked or shown outside an app. That a notice appears on the screen is not tested.
