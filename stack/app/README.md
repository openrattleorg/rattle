# app

The `app` command creates, serves and bundles a web app (issue #264), and
packages a desktop program as a macOS app, a Linux `.deb` or `.rpm`, or a Windows
`.msi` (issue #355). It uses `files` to serve, `server` for the socket and `assets`
for the hashed names, `compress` and `crypto` for a Linux or Windows package, and
`image` for a Windows icon. Standard library only.

```
app new shop                # writes shop/: index.html, assets/, README.md
app serve shop              # http://127.0.0.1:8000/ while you change it
app serve shop --port 9000
app bundle shop             # writes shop/dist/ to put on a host
app bundle shop --out site
app package target/shop --dmg   # writes dist/Shop.app and dist/Shop-1.0.dmg
app package target/shop --deb   # writes dist/com.example.shop_1.0_amd64.deb
app package target/shop --rpm   # writes dist/com.example.shop-1.0-1.x86_64.rpm
app package shop.exe --msi      # writes dist/Shop-1.0-x64.msi
app completions zsh         # the script that completes all this in a shell
app doctor                  # looks for the tools a build with ui needs
```

An app's folder has its pages at the top (`index.html` and any other
`.html`) and everything they load under `assets/`.

- `new` refuses a name that is not lowercase letters, digits and inner
  hyphens starting with a letter, and a folder that is already there.
- `serve` listens on 127.0.0.1 only. A path that ends in `/` gets that
  folder's `index.html`; everything else is `files`, which never leaves the
  folder and hides dot files. A request for another host than `localhost`,
  `*.localhost`, `127.0.0.1` or `[::1]` gets a 403, so that a web page can't
  read the folder through a name that its owner points at 127.0.0.1.
- `serve` reloads hot (issue #263). Each page gets a small script that
  listens on `/__app/changes`; the server looks at the folder four times a
  second. A changed style sheet is swapped in place, a changed page patches
  only the text and attributes that changed (so what your scripts did stays),
  and any other change, or a file that comes or goes, reloads the page. So does
  a style sheet that the page doesn't link itself, such as one that another
  sheet imports. Dot files and `dist/` are not watched.
- `bundle` writes `assets/` under hashed names, its style sheets and scripts
  minified (`assets --minify-css --minify-js`), then each page with its
  `src`, `href`, `srcset`, `imagesrcset`, `poster` and `url(...)` in a `style`
  to `assets/...` pointed at the hashed files, and an import map before its
  first script so a module's own imports find them too. `.`, `..` and `%XX`
  in such a name are followed, as a browser does. A page that names a missing
  asset stops the bundle before any page is written. The bundle expects the
  site at the root of its host, as the import map names `/assets/`.
- `completions bash|zsh|fish` prints a script (issue #1161) that completes the
  commands, their options, folders and the shells' names. For bash, add
  `eval "$(app completions bash)"` to `~/.bashrc`. For zsh, add
  `eval "$(app completions zsh)"` to `~/.zshrc` after `compinit`. For fish,
  write it to `~/.config/fish/completions/app.fish`.
- `doctor` looks for what an app written with `ui` needs: the Rattle compiler
  and Python. Under each missing tool is the way to get it; it installs nothing
  itself. Chrome, which only the browser tests use, may be missing. The exit
  status is 1 when a needed tool is missing. An app of plain pages needs none of
  them. A program built with Rattle can't start others yet, so today `doctor`
  says that and ends.

## A macOS app

`app package PROGRAM` makes a program you have built into an app that opens from
Finder. It reads `app.json` (or `--config FILE`), whose paths are from the folder
it is in:

```json
{
  "name": "Shop",
  "id": "com.example.shop",
  "version": "1.0",
  "icon": "icon.png",
  "resources": "files",
  "macos": "13.0",
  "copyright": "Copyright 2026 Example"
}
```

The first three are required. The icon is a square PNG of 128, 256, 512 or 1024
pixels; the files of `resources` go into `Contents/Resources`, which the program
finds beside its own folder (`../Resources`); `macos` is the oldest version it
runs on, 11.0 if not given. A key it does not know is an error.

Two more keys declare a permission, each with the reason that macOS shows when it asks
the user:

| Key | What it adds to the app |
|---|---|
| `camera` | `NSCameraUsageDescription`, and the camera entitlement in the signature |
| `microphone` | `NSMicrophoneUsageDescription`, and the audio input entitlement |

Without the key macOS does not ask: it ends a program that tries. A component asks and
looks at the answer with [`ui_desktop::native`](../ui-desktop/README.md). A `.deb`,
`.rpm` or `.msi` has no such permissions, so there the two keys do nothing.

| Option | What |
|---|---|
| `--out OUT` | The folder to write into, `dist` if not given |
| `--dmg` | Also a compressed disk image, the app beside a link to Applications |
| `--sign IDENTITY` | Signs with this identity of your keychain, with the hardened runtime and a timestamp. Without it the app is signed for no one (ad hoc): it runs on your Mac, and others are warned |

The app is made beside its place and moved there once it is whole and its
signature checks, so a failure leaves the earlier app. Only an app with the same
`id` is ever replaced. A link among the resources is refused, and so is a link anywhere on the way to
them or to the icon. `icon` and `resources` are places inside the folder of `app.json`: a path that starts with a slash or
a drive, or has `..` in it, is an error (a cloned project's `app.json` is not to pull your files into an app).

It does not send the app to Apple to be notarised, which others' Macs ask for
before they open it without a warning, and it does not build the program or join two
into one for both kinds of Mac (`lipo` does). On Linux and Windows it writes the
app unsigned and refuses `--sign` and `--dmg`.

## A Linux package

`app package PROGRAM --deb` makes a package that Debian, Ubuntu and the systems made
from them install. It works on any system, runs no other tool and downloads
nothing. It reads the same `app.json`, with two more keys that a `.deb` needs and
one it may have:

```json
{
  "maintainer": "Example <shop@example.com>",
  "description": "Sells tea",
  "depends": "libc6 (>= 2.34), libssl3"
}
```

`depends` names the Debian packages your program needs; `app` does not look for them,
so without the key the package asks for none. The processor (amd64, arm64, riscv64,
i386 or armhf) is read from the program, which has to be built for Linux.

| Where | What |
|---|---|
| `/usr/lib/ID/bin/PROGRAM` | The program, with a link to it in `/usr/bin` |
| `/usr/lib/ID/Resources/` | The files of `resources`: `../Resources` from the program's own folder, as on macOS |
| `/usr/share/applications/` | Its entry in the desktop's menu |
| `/usr/share/icons/`, `/usr/share/pixmaps/` | Its icon, as it is |

A program started through the link finds its own folder with
`std::env::current_exe`, which gives the real path on Linux.

The package's name is the `id` in lowercase. No script runs when it is installed or
removed. The same input gives the same bytes: every file has the date 1 January 2000
and belongs to root. The package is not signed; a package archive signs its list of
packages, not each one.

`app package PROGRAM --rpm` makes the same package for Fedora, openSUSE and the
systems made from them. It asks for `description` and `license`, and the needs have
their own key, since these systems name their packages differently:

```json
{
  "description": "Sells tea",
  "license": "Apache-2.0",
  "requires": "glibc >= 2.34, openssl-libs"
}
```

One `app.json` can have the keys of both. The files lie in the same places. Of the
folders the package owns only `/usr/lib/ID` and `/usr/share/doc/ID`, as the others
are the system's. The processor is x86_64, aarch64, riscv64, i686 or armv7hl, and the
release is always 1. `rpm` from version 4.14 checks the package's SHA-256 digests; there is no MD5
or SHA-1 one for older versions. The package is not signed, so a system set
to install only signed packages refuses it.

## A Windows package

`app package PROGRAM --msi` makes a package that Windows Installer installs, for
everyone who uses the computer. It works on any system, runs no other tool and
downloads nothing. It reads the same `app.json` and asks for `maintainer`, whose name
without the e-mail address Windows shows as the publisher; `description` is shown too
if it is there. The program's name has to end in `.exe`, and its processor (x64, arm64
or x86) is read from it.

| Where | What |
|---|---|
| `Program Files\NAME\bin\PROGRAM.exe` | The program |
| `Program Files\NAME\Resources\` | The files of `resources`: `..\Resources` from the program's own folder, as on macOS |
| The Start menu | A shortcut, with the icon |
| The list of installed apps | Its name, version, publisher and icon, and the way to remove it |

To install into another folder: `msiexec /i Shop-1.0-x64.msi INSTALLDIR="D:\Shop"`.

- A package replaces the one with the same `id` that is installed: an older version, or
  another build of the same one. Over a newer version it refuses to install.
- Windows compares three numbers, the first two up to 255 and the third up to 65535; a
  larger number is an error.
- A name or path that Windows can't hold is an error: `aux.txt`, `a:b`, a name that ends
  in a dot, two files whose names differ only in capitals, or a path that is too long.
- No program or script of the package runs when it is installed or removed. The same
  input gives the same bytes, dated 1 January 2000.
- The package is not signed, so Windows warns that it does not know the publisher.

## An Android APK

`app package PROGRAM --apk` packages a built browser-target WebAssembly
program for Android. It reads the same `app.json` settings as the desktop
packages and writes `dist/ID-VERSION.apk`. The program must implement the `ui-web` host ABI and target
`wasm32-unknown-unknown`; this command packages an existing program and does
not compile it. Rattle does not yet compile programs for the browser (#779).

For example, with `app.json` beside the project:

`app package target/shop.wasm --apk`

Rattle cannot yet start a process (#779), so an app built with Rattle cannot
invoke this wrapper. For now, run the builder directly from the repository
root:

```sh
python3 -B stack/ui-web/android/build.py dist \
  --program target/shop.wasm \
  --app-name Shop \
  --app-id com.example.shop \
  --version 1.0.0
```

The Android application ID must have lowercase package-name parts separated by
dots; each part starts with a letter and contains lowercase letters, numbers or
underscores. The full ID is limited to 155 characters. Android version-code fields
must each be at most 999. The optional
128, 256, 512 or 1024 pixel PNG icon becomes the launcher icon. Files under
`resources` are included under `Resources/` in the APK and can be
loaded from the app with paths such as `/Resources/data.json`.

Requirements are Python 3, a JDK with `javac` and `keytool`, Android
SDK platform `android-36`, and build-tools `36.0.0` (including
`aapt2`, `d8`, `zipalign` and `apksigner`). Set
`ANDROID_HOME` to the SDK root. The APK gets a generated temporary debug
key by default, which is suitable for local installation and testing. For a
release key, pass the keystore and alias and name environment variables that
hold the passwords:

`app package target/shop.wasm --apk --keystore release.p12 --keystore-type PKCS12 --key-alias shop --ks-pass-env RATTLE_STORE_PASSWORD --key-pass-env RATTLE_KEY_PASSWORD`

The passwords are read from those environment variables and are not passed on
the command line to Android's signer. Use `JKS` when that is the
keystore's format. The command verifies the completed APK signature before
writing the final artifact. The emulator test is
`python3 -B stack/ui-web/test_android.py`; it packages a small test Wasm fixture with metadata, icon and resources,
installs the APK, opens it in Android WebView, fetches a packaged resource,
rotates the device, and verifies the app ID, version and label.

iOS packaging is still to come.

## A GitHub release

[`release.yml`](release.yml) is a workflow for your app's own repository. It
publishes what you built as a GitHub release, beside a `SHA256SUMS` file in
the format `sha256sum --check` reads. Copy it to `.github/workflows/release.yml`
there, change its `Build` step to your build, and list the files to publish
in `FILES`. Then push a tag that starts with `v`:

```
git tag v1.0
git push origin v1.0
```

It writes the sums, makes a draft release and uploads the files and
`SHA256SUMS` to it. Then it downloads them back and checks every sum, and
only then publishes the release. It stops in these cases:

- **Before any release is made:** a file in `FILES` is missing or empty,
  `FILES` names nothing, or two files have the same name (a release names
  each file by its own name).
- **Leaving the release a draft:** a file or `SHA256SUMS` is missing from
  the release, or something differs from what was built.

A draft that was left behind is yours to look at and delete, and a
second run with the same tag stops until you do.

As it stands, its `Build` step fails on purpose: no Rattle compiler can be
downloaded yet, so it doesn't guess at your build (#1371). It doesn't sign
anything. `python3 -B stack/app/release_test.py` runs its steps with a stand-in
for `gh`, and `stack/test.sh` runs that too.

## Library API

The public modules declared in [`src/lib.rt`](src/lib.rt) are
[`args`](src/args.rt), [`cabinet`](src/cabinet.rt),
[`complete`](src/complete.rt), [`compound`](src/compound.rt), [`deb`](src/deb.rt),
[`doctor`](src/doctor.rt), [`msi`](src/msi.rt),
[`package`](src/package.rt), [`page`](src/page.rt),
[`rpm`](src/rpm.rt), [`run`](src/run.rs),
[`template`](src/template.rt), and [`watch`](src/watch.rt). The CLI is one
caller; these modules can also be used directly. A small pure starting point
is `args::parse`/`Command` and `template::valid_name`:

```rust
use app::args::{self, Command};
use app::template;

fn main() {
    let command = args::parse(&["new", "shop"]).unwrap();
    assert_eq!(command, Command::New { name: "shop".to_string() });

    assert!(template::valid_name("shop"));
    assert!(!template::valid_name("Shop"));
}
```

See [`args::parse` and `Command`](src/args.rt) for command parsing and
[`template::valid_name`](src/template.rt) for name validation.
[`run::create`](src/run.rs) is the filesystem entry point for `new`.

Build and test: `stack/test.sh app`. Negative controls: `stack/controls.py app`.
In a real browser, once Rattle builds for it: `python3 -B stack/app/test.py` serves a new app to
headless Chrome, sees that its button takes no click before its script listens,
edits the page before it has asked for changes (the edit shows),
clicks its counter, then edits the page's text (the counter
keeps its clicks, nothing reloads), its style sheet (swapped in place) and
its shape (the page reloads).
On a Mac, once Rattle builds for it: `python3 -B stack/app/package.py` packages a program, asks `codesign`,
`plutil` and `sips` about the app, and runs it from its mounted disk image.
With `ar` and each `tar` of this machine: `python3 -B stack/app/deb.py` makes a `.deb`
and reads it back; with `file` and `bsdtar`, `python3 -B stack/app/rpm.py` does so for a `.rpm`. On Debian and Ubuntu a test also has `dpkg-deb` unpack one and runs it, and on a Linux with `rpm` another asks it about a `.rpm`.
With `msiinfo`, `msiextract` and `cabextract`, `python3 -B stack/app/msi.py` makes a `.msi` and
reads it back. With `--install`, on Windows, it has Windows install, repair, replace and
remove one; no runner does that until Rattle builds for Windows.
