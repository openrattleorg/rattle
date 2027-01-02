# assets

A site's static files with the hash of their content in their names, so a browser may keep each one for good, and a new build never shows a stale one. Issue: [#323](https://github.com/openrattleorg/rattle/issues/323). This is its build-time half: the compile-time check that a referenced file exists waits for build scripts ([#232](https://github.com/openrattleorg/rattle/issues/232)), and AVIF comes in a later step.

```sh
export STACK_OUT="$PWD/out"
stack/test.sh assets                        # builds $STACK_OUT/assets too
"$STACK_OUT/assets" public site/assets        # public/css/app.css -> site/assets/css/app.3f2a9c1e5b7d0a42.css
"$STACK_OUT/assets" --minify-css --minify-js public site/assets   # the same, with sheets and scripts minified
"$STACK_OUT/assets" --image-widths 480,960,1920 public site/assets   # each PNG and JPEG at those widths too
"$STACK_OUT/assets" --import-map /assets site/assets/assets.json
"$STACK_OUT/assets" --srcset /assets img/photo.jpg site/assets/assets.json
```

Serve the folder, which never changes under a name, and link to the hashed names from the pages:

```rust
use assets::Manifest;
use files::Files;

let manifest = Manifest::read(Path::new("site/assets/assets.json"))?;
let router = Files::new("site/assets", "/assets")?.immutable(true).mount(Router::new());
let page = format!(
    r#"<script type="importmap">{}</script>
<link rel="stylesheet" href="{}">
<script type="module" src="{}"></script>"#,
    manifest.import_map("/assets").unwrap(),
    manifest.url("/assets", "css/app.css").unwrap(),
    manifest.url("/assets", "js/app.js").unwrap(),
);
```

| What it does | Why |
|---|---|
| Names each file by the first 64 bits of the SHA-256 of its bytes: `app.css` becomes `app.HASH.css`, `LICENSE` becomes `LICENSE.HASH` | The same bytes always get the same name, and different bytes, in practice, never do |
| Rewrites the `url(...)`, `@import` and `image-set(...)` references of each style sheet to the hashed names, relative to the sheet as before (`../img/bg.png?v=2` becomes `"../img/bg.HASH.png?v=2"`) | A sheet that names an old file would show it for a year |
| Hashes a sheet after the files it names, as it was written | A changed image renames the sheets that lead to it, and only those |
| Leaves JavaScript modules as they are, and gives an import map that sends `/assets/js/util.js` to `/assets/js/util.HASH.js` (and `.mjs`, `.css` and `.json` modules too) | A module keeps `import "./util.js"`: no JavaScript parser, and no hash that has to change with every module it imports |
| Writes each file beside its place and moves it there, and `assets.json` last | A host never serves half a file, or a manifest that names a file not there yet |
| Keeps the files of earlier builds in the output folder | A page that is still open keeps finding what it names. Clear the folder when you choose |

The references in a sheet are found by the tokenizer of CSS Syntax Level 3, so `url(` in a comment, in a string, in a longer name (`myurl(`), after `#` or a number is not one, an `@import` inside a block is not one, and escapes (`url(a\.png)`, `\68 .png`) are decoded first. Left as they are: an empty URL, a fragment (`url(#clip)`), a path from the root of the site (`/x.png`), a network path (`//host/x`), and anything with a scheme (`data:`, `https:`).

## Minifying style sheets

With `--minify-css` (`build_with(.., Options { minify_css: true })`, which `app bundle` uses), each sheet is minified after its references are rewritten and before it is hashed. `css::minify` works on the same tokenizer and never changes a token, only what lies between them:

| Taken out | Kept |
|---|---|
| Comments | Those that start with `/*!`, which by custom hold a license. A comment between two tokens that would run together without it (`a/**/b`, `1px/**/2px`) stays as `/**/` |
| Whitespace beside `{ } ; , ( ) [ ]`, after `:` and after a function's `(` | A space that is a combinator or keeps tokens apart: `a :hover`, `a b`, `and (`, `1px -2px`, `calc(1px + 2px)`. Any other run of whitespace becomes one space |
| A `;` just before `}` | |
| | What a browser keeps as written, copied as it is: a custom property's declaration (`--x:  a   b`, which a script reads as written), a declaration with `var(`, `env(` or `attr(`, and the condition of `@supports` |
| | A byte order mark, and whitespace before `@charset` (which makes it no charset rule) |

A sheet with a string cut by a newline or a broken `url(` is left as it is: its error recovery is not worth the risk. Values are not rewritten (`0px` stays `0px`, `#ffffff` stays `#ffffff`): that would need to know each property.

`test.py` checks the promise in Chrome: a sheet of awkward cases and the one in `ui-web/examples/profile.html` read into the same rules, compared by `cssText`, minified or not.

## Minifying scripts

With `--minify-js` (`Options { minify_js: true }`, which `app bundle` uses too), each `.js`, `.mjs` and `.cjs` file is minified before it is hashed. `js::minify` reads it into the tokens of ECMA-262 section 12 and writes the same tokens back:

| Taken out | Kept |
|---|---|
| Comments | `/*! ... */`, which by custom holds a license, and a `#!` line |
| Whitespace that keeps no two tokens apart | A space between two words, or where the tokens would run together (`a+ +b`, `1 .toString()`, `a/ /re/`) |
| A line end where no semicolon could be inserted: after `{ ; , ( [` or before `} ) ] ; ,` | Every other line end, so automatic semicolon insertion reads the script as before (`return` then a line end returns nothing) |

Whether a `/` divides or starts a regular expression is read from the token before it: a value before it divides, an operator or `return`, `typeof` and the like start one, and the `)` of `if (...)`, `while`, `for` and `with` starts one. Where that does not settle it, the script is **left as it is**: a `/` after `}`, `++`, `--` or a word that is a keyword only in some places (`of`, `yield`, `await`, `let`, ...), and one that starts a line after a name or a string (after `var x` it starts a regular expression, after `y = x` it divides). So is a script with an HTML-like comment (`<!--`, `-->`), brackets that do not match, or a string, template, comment or regular expression that never ends. And the output is read again: if it does not give the same tokens, the script is left as it is too.

Names are not shortened and nothing is rewritten: that needs scopes, and is a job for a later step.

`test.py` checks the promise with acorn, the parser inside Node: every script of this repository outside its `third_party` folders, and a script of awkward cases minify to the same syntax trees, and the awkward one prints the same when it runs. The site's modules run minified in Chrome. Once, by hand, the 1,075 scripts that ship with Node's global packages (npm, TypeScript, Prettier, ESLint and others, 6.0 MB) gave the same syntax trees too, at 3.7 MB, and none was left as it was for want of certainty.

## Pictures at several widths

With `--image-widths 480,960,1920` (`Options { image_widths: vec![480, 960, 1920], .. }`), each PNG and JPEG is also written at every one of those widths that is less than its own, by [`image`](../image/README.md), and each copy is hashed like any file. A 1200 pixel `img/photo.jpg` gives `img/photo.480w.jpg` and `img/photo.960w.jpg`; the name at its own width, `img/photo.1200w.jpg`, names the picture itself in the manifest, so nothing is written twice. `manifest.srcset("/assets", "img/photo.jpg")` (or `assets --srcset`) lists them all, smallest first, for an `<img>`:

```rust
let img = format!(
    r#"<img src="{}" srcset="{}" sizes="(min-width: 60em) 50vw, 100vw" alt="...">"#,
    manifest.url("/assets", "img/photo.jpg").unwrap(),
    manifest.srcset("/assets", "img/photo.jpg").unwrap(),
);
```

| What it does | Why |
|---|---|
| Makes a picture smaller in linear light, with colour weighted by alpha | A smaller copy looks like the original: averaging the sRGB numbers darkens fine detail, and a transparent pixel's colour would show at the edges |
| Keeps a picture's format: a PNG copy is a PNG, a JPEG copy a JPEG at `--jpeg-quality` (82 unless given) | The copy shows where the original did. AVIF and WebP come later |
| Keeps the ICC profile, and turns a JPEG upright by its EXIF orientation | A Display P3 photo stays P3, and a photo taken on its side is shown upright, as browsers show the original |
| Never makes a picture larger, and leaves the original as it is | The original is the largest width, byte for byte |
| Leaves as it is a picture it cannot read as a browser does: an animated PNG, a PNG with a gamma or primaries other than sRGB's and no `sRGB` or `iCCP` chunk, a CMYK or arithmetic-coded JPEG, a file whose content is not what its name says | A copy would look different, or lose frames: such a picture gets no copies and no `srcset` |

A sheet may name a copy, `url(img/photo.480w.jpg)`, and it is rewritten like any reference.

`test.py` builds a photo and a PNG with alpha from this repository at 160, 320 and 640 pixels: an `<img>` with their `srcset` and `sizes="320px"` makes Chrome pick and load the 320 pixel copy (18 KB of the 506 KB photo), which looks like Chrome's own smaller drawing of the original.

## What is refused

Nothing is written when any of these holds:

- A sheet names a file of the folder that is not there (`Missing`), or one above the folder (`Outside`), or has a `%` without two hex digits (`BadReference`). A broken link is found at build time, not by a visitor.
- Sheets that name each other in a circle, a sheet that names itself included (`Circle`): no order of hashing exists.
- A name that needs escaping in a URL (`BadPath`: anything but letters, digits and `-._~`), a folder reached through a link (`LinkedFolder`), which could lead in a circle, and a link to a file (`LinkedFile`), which could put a file of yours on the site.
- An output folder that is the source folder, or inside it, or holds it (`Overlap`).
- With `image_widths`, a PNG or JPEG that is damaged (`Image`), and a file whose name a copy would take (`Clash`: `photo.480w.jpg` beside `photo.jpg` when 480 is asked for).

Names that start with a dot, and everything below them, are left out: `.git` and `.env` are not assets.

## Not here yet

Shortening names in scripts, AVIF and WebP copies, and the compile-time check. Workers (`new Worker("./w.js")`) and `fetch` do not go through an import map: give them `manifest.url(...)`.

## Run the tests

```sh
stack/test.sh image assets files app
python3 stack/assets/test.py     # loads a built site in headless Chrome, compares minified sheets there and minified scripts with Node, picks a picture from its srcset
python3 -B stack/image/test.py   # reads random PNGs and JPEGs as Pillow and ImageMagick do
stack/controls.py compress image assets files app
```
