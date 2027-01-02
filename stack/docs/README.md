# docs

The `docs` command writes API pages from a crate's doc comments (issue
#246), as rustdoc does for Rust. It reads the text only, so it works on a
crate that does not compile yet.

```
docs stack/http              # writes doc/index.html and one page per module
docs stack/http site/api     # or to a folder you name
```

- It starts at `src/lib.rt` (or `src/main.rt`) and follows each `pub mod
  NAME;` to `NAME.rt`, `NAME.rs` or `NAME/mod.rs`. A private module gets no page.
- A file's `//!` lines are its module's text. Each public item at the top
  of a file (fn, struct, enum, trait, const, static, type, mod), and each
  `pub fn` of an inherent `impl`, is listed with its `///` lines and its
  declaration.
- Doc text keeps paragraphs, `- ` lists, fenced code, `code` spans and
  links. Everything else is shown as text: a doc comment can't put markup
  or a script on the page.
- `` [`Request`] ``, `[the parser](crate::parse)` and
  `[a maker][Self::new]` link to an item of the crate. The path is read
  from the module that the comment is in, as rustdoc reads it: `crate`,
  `self`, `super` and `Self` work, and `f()`, `fn@f` or `mod@f` chooses
  between two items of one name. A path that names nothing, or two things,
  stays text. `Type::Variant` and `Type::field` link to an enum variant
  or a public named struct field on the type's page. If a method and
  variant have the same name, `Type::name()` selects the method and
  `variant@Type::name` selects the variant. `field@` selects a field.
- `[text](https://...)` and `http://` are links. No other scheme is.
  A label of more than 300 characters, or an address of more than 1,000, is no link and stays text: a
  text of a million `[` is read in one pass.
- Every page has a search box (press `/`). It finds the modules and items
  whose path has every word you type, the best name first. It works on
  pages opened as files. `search-index.js` is the list and `search.js` the
  script; without scripts the pages have no box and are otherwise the same.
- A `pub mod` with no file stops the run before any page is written.

Not read yet: `#[path]`, `/** */` comments, or `pub use`. A path to a
private item, a name from `use` or another crate is no link yet, and
neither is `[text]: address`.

Build and test: `stack/test.sh docs`. One test runs the search script in
Node; without Node it is left out, except in CI. `docs/test.py` tries the
pages in Chrome. Negative controls: `stack/controls.py docs`.
