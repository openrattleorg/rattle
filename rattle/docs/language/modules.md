# Modules, paths and visibility

A module groups items under a name, and `pub` decides which of them other modules can see. Modules, paths, `use` and visibility work as in Rust, so this page lists what a program may rely on and what the compiler refuses. What one crate sees of another is on [the page on crates](crates.md). [One program](../../tests/language/reference/modules/main.rt) with [a module in its own file](../../tests/language/reference/modules/helper.rt) shows them running, and [a folder of refusals](../../tests/errors/reference) shows the errors.

## Modules

r[module.inline]
`mod name { .. }` declares a module in place. A function, struct or constant in it is private to it and the modules inside it, unless it says `pub`.

r[module.nested]
A module may hold modules. `super::` names the module around, and `self::` the module itself.

r[module.file]
In the crate's root file, `mod name;` takes the module from `name.rt` beside it. In any other file `a.rt`, `mod b;` takes it from `a/b.rt`. A module in a file may declare more modules inline, and reach them as `name::inner::item`. A file that isn't there is refused with ``can't read ./absent.rt: No such file or directory``. [The guide](../REFERENCE.md) also covers `#[path]` and `NAME.windows.rt`.

r[module.pub-crate]
`pub(crate)` makes an item visible in the whole crate, and nowhere else.

## Privacy

r[module.private]
A private item or field is visible in the module that declares it and in the modules inside it. A module outside it that names it is refused with ``` `secret` is private ``` for a function, and `a field here is private` for a field, in a read or in a struct literal. A struct with a private field can be made only by code in its own module or one inside it.

## Paths and `use`

r[module.path]
A path starts at `crate::`, `self::`, `super::`, a crate name such as `std`, or a name in scope. A name of a module's item isn't in scope in the module around it unless a path or a `use` brings it in: `square(2)` beside `mod shapes` is refused with ``nothing named `square` is in scope``.

r[module.use]
`use path::name;` brings a name in scope, `as` renames it, and `use path::{a, b}` brings several. A name that the module doesn't have is refused with ``nothing named `circle` is in scope``.

r[module.glob]
`use path::*;` brings in every public name of a module.

r[module.reexport]
`pub use` makes a name part of the module that writes it, so another module can reach it through there.

## Constants and statics

r[module.consts]
A `const` is a value that is inlined where it is used, and a `static` is one place in memory that every use shares. [The page on constants](constants.md) says what each may hold, and [the page on `unsafe`](unsafe.md) says what a `static mut` needs.
