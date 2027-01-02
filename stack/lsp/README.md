# lsp

A language server for Rattle source files, `.rt` and `.rs` (issue
[#1163](https://github.com/openrattleorg/rattle/issues/1163)). An editor starts
the `lsp` program and speaks the
[Language Server Protocol](https://microsoft.github.io/language-server-protocol/)
with it over standard input and output. AnTT files have
[a server of their own](../../antt/docs/editor-setup.md).

| Feature | Where the answer comes from |
|---|---|
| Errors and warnings as you type | A command that you give, such as a step of the `rattle` compiler |
| Go to definition | Names and scopes, with the compiler's choice of method when available |
| Inlay hints for inferred scalar types | A successful `rattle analysis` check |
| Hover: the declaration and its doc comment | The same |
| Completion: variables, items, fields, methods, variants, keywords | Names and scopes |
| Find references | Names and scopes, over the workspace if the name is public, with the compiler's choice of method when available |
| Document symbols: fields in their type, methods in their `impl` | The text of the file |
| Workspace symbols: search for a declaration by name | The outlines of the files in the workspace |
| Rename | Names and scopes, and only where no place is in doubt |
| Signature help: the parameters of the call that you type | The text of the crate, and only where one function is certain |

## Errors

Put the command after `--`:

```
lsp -- rattle mir src/lib.rt --crate-name hello --output {out} --interface /path/to/core.interface
```

- It runs when typing pauses for 300 ms. A further change stops it and starts
  again.
- It runs in a copy of the workspace that has the editor's text of each open
  file, so nothing has to be saved. All other files are links, so the copy is
  cheap, but a command that writes to one of them writes to your workspace.
- In a folder with a `Rattle.json`, the `src` of each crate is a real copy and
  `target` is a new folder with only the packages that were downloaded, as
  `cargo rattle check` asks for. So each check starts anew, and your `target`
  stays as it is. A package at a path outside the workspace, as in
  `../dep`, isn't in the copy, so that check fails: run it in a terminal.
  Nor is a source behind a link that leads out of its `src`, also to another
  folder of the package: it is a link out of the copy, and `cargo rattle check`
  refuses it.
  If there are more than 5,000 files, 64 MiB or 128 folders in each other to
  copy, all but the open files are links, and the log says so: `cargo rattle
  check` then refuses them.
- `{out}` is a file that is thrown away with the copy.
- It reads what the compiler prints: `error: MESSAGE` or
  `error[CODE]: MESSAGE`, then ` --> FILE:LINE:COLUMN`.
- The command comes from your editor's settings alone. Nothing in a workspace
  can choose what runs, but the command itself reads the workspace's files.

Without a command, navigation uses names and scopes alone.

## Go to a method and see inferred types

When two types have a method called `len`, the compiler can tell which one
`x.len()` calls. To use its answer for go to definition, hover and find
references, and to see inferred types, run `analysis` as the check command.

```
lsp -- rattle analysis src/lib.rt --crate-name hello --output {analysis} --interface /path/to/core.interface
```

The server replaces the argument `{analysis}` with a temporary file name.
The compiler checks the crate and writes one line per place it can report.
Each line starts with a kind, a file, a start and an end, separated by tabs.
Offsets count bytes from zero after any leading UTF-8 byte order mark
and exclude the end. A `method` line gives
the span of the call, then the file, start and end of the method's name.
A `binding` line gives the span of a local name followed by its scalar type.
The server skips unknown kinds and ignores reports larger than 4 MiB.

In `let x = 1u8 + 1`, the editor can show `: u8` just after `x` without
changing the file. This works for simple `let` and `let mut` bindings.
Patterns, explicit type annotations and types such as references and structs
get no hints. Editors that support inlay hint refresh can show the new
types as soon as the check finishes.

After a successful check, the server uses these answers for hints and to
choose among the declarations it found itself. An edit discards them.
Before using an answer, the server also compares the names and file
metadata of closed source files under the crate folder with those at the
start of the check. It cannot detect edits to files outside that folder,
including files loaded through `--source-folder`. If a tracked file
changes, the server gives the usual candidates and schedules
another check. The comparison includes modules in hidden folders, `target`
and `node_modules`. If a folder cannot be read, a link leads to a source
or folder, or the walk exceeds 20,000 entries, the server keeps the usual
candidates. It checks the metadata of closed files over 8 MiB but does
not search them for declarations.

This covers ordinary calls to methods in the same crate. If a function calls a macro,
the compiler reports no method targets for that function, even for calls
outside the expansion. Those calls, calls through traits and calls with
explicit type arguments can still give several answers.

Find references works from either a method declaration or a call. For
example, a search for `A::len` leaves out calls known to use `B::len`.
Calls that the compiler could not distinguish remain possible references.
The compiler checks one configuration at a time, so a call can refer to a
different method under another `#[cfg]`.
Rename still needs to establish every use by name and scope.

## What it reads

The files below the workspace's folder, and what the editor has open. A request
about any other path gets no answer, also if a link in the workspace leads
there. Of an open file outside the workspace, the files beside it are not read.
Hidden folders, `target`, `node_modules` and links are not searched.

For a type parameter like `T` in `fn id<T>(x: T) -> T`, it looks in the nearest
function, impl, trait or type that declares it. Completion offers these parameters
inside that item.

Go to definition and hover follow `use a::B as C` from `C` to `B`, including
in nested groups and blocks. For `use a::inner as named`, `named::read`
looks for `read` in the imported module. An imported type can have an
`impl` elsewhere in the crate, even under a different alias. Paths that
start with `crate`, `self` or `super` use the module where the import is
written. An unqualified import can start at a module declared in the same
block. An import with `as _` binds no name.

A value can share a name with an imported type. For example, after
`use a::Record as C`, `let handler = C` can refer to a function `C` while
`let x: C` still names the type. After `use a::inner as cfg`, a parameter
named `cfg` takes precedence in `if cfg.enabled`, `send(1, cfg)`, `&mut cfg`
and `Options { value: cfg }`, while `cfg::read()` still uses the module.
A local rename is refused if the same
spelling could also refer to the import in that function, including in a
macro argument.

## Rename

A rename changes the text of one crate, so it must not guess. It is refused, with
the place and the reason, as soon as one place is in doubt:

- a field or method of a value, as in `p.x`, whose type only the compiler knows;
- a name with several declarations, or one that belongs to a trait;
- a type parameter, or a name that could also mean one;
- an import alias or a name reached through one;
- a module declared with `mod name;`, since renaming it would also require renaming its file;
- `P { x }`, which is a field and a variable at once, and `"{x}"` in a string;
- a name that a contract, a proof, a spec, an attribute or a macro's rule has;
- a name that another crate of the workspace has;
- a new name that is already used in one of the files that would change;
- a file that has the name, but is not UTF-8 or behind a link, which can make it
  part of another crate too;
- a file longer than 8 MiB, a folder that can't be opened, or more than 20,000
  files, as nobody can tell whether the name is there;
- a file outside the workspace, or one that the editor has open by another path
  (through a link, or with other capitals), as its unsaved text could be lost.

The answer has the version of each open file, so that the editor can refuse it if
you have typed since. An editor that can't take versions gets the changes alone.

Expect a refusal for most fields and for many methods. A name that only a macro's output has is not seen, so build the
crate after a rename.

## Signature help

A wrong list of parameters is worse than none, so there is an answer only if
the text of the crate says which one function is called:

- a function, by the rules of scope: blocks, modules, `use` with `as`, `{}` and
  `*`, `crate::`, `self::` and `super::`;
- `Type::name`, `Trait::name` and `Self::name`;
- a method of `self`, or of a variable whose type is written out, as in
  `x: &Point`.

There is none for a function of another crate, a method of any other value,
such as `a().b` or `let x = Point::new()`, a type alias or a generic parameter,
two declarations that differ (one for each system, say), a tuple struct or
variant, or a call in a macro other than the likes of `println!` and
`assert_eq!`. Items that a macro writes are not seen, so a method that a macro
adds to a type is not either.

## What it does not know

Without a compiler answer, `x.len` leads to every field and method `len` of the
crate. Completion after `x.` offers those of all types. After `self.` and
`Self::` only the type's own. Items that a macro writes, names renamed with `as`
in other files, and lifetime and const parameters are not found. When the crate
has no such name, the rest of the workspace is searched. The check needs symbolic links,
so it runs on macOS and Linux only.

References show each place that has the name and could mean it, which can be
too many. Better answers need the declaration of each name, the type of each
expression, and which name of AnTT each name in a contract or proof stands for.

## Find a symbol in the workspace

`workspace/symbol` searches the first folder the editor opened, including
unsaved text. Without a folder it returns an empty list. Type the letters
of a name in order, in either case. For example, `fb` finds `find_book`.
Exact names come first. The answer has at most 500 entries, even for an
empty query. Each entry leads to the name. The enclosing symbol helps
tell methods apart. The server omits that label if it exceeds 1 KiB.
Exact and partial matches each have a 4 MiB budget for names, URIs and
labels before JSON encoding.

Search runs in the background on the open documents as they were when
you asked. The server still handles edits and other requests while it reads
the folder. Send `$/cancelRequest` to stop a search between files.
The server accepts up to 16 outstanding searches. Further requests get
`RequestFailed` (−32803). Cancellation and shutdown answer outstanding
searches with `RequestCancelled` (−32800).

An unsaved buffer opened through a link inside the folder can supply
the text of a file found directly by the search. If both are open, the
direct path wins. Links never add files to the search.

On Unix, the worker caches outlines for up to 512 files of at most
64 KiB each. It compares inode, change time, modification time and size.
On other platforms it reads closed files again for each search.

Before reading a closed file or using its cached symbols, the server asks
the OS for the path of the open file. It skips the file if the path is
unavailable or differs from the one expected in the folder. On Linux this
needs `/proc/self/fd`. On Unix the server opens the file in nonblocking
mode so a named pipe cannot leave it waiting for a writer.

## Use it in an editor

Build it: `STACK_OUT=DIR stack/test.sh lsp` leaves the program at `DIR/lsp`. Open
the folder that the check command's paths start from. The settings below run a
program, so they belong in your own settings and not in a project's.

### VS Code

[editor/](editor) is an extension without dependencies. It gives `.rt` files
highlighting, and starts the program for errors, hover, go to definition,
find references, completion, signature help, rename and workspace symbol
search (Go to Symbol in Workspace). Open a folder containing a `.rt` file to search before opening
the file itself. To try the unpublished extension, run:

```
code --extensionDevelopmentPath=/path/to/rattle/stack/lsp/editor /path/to/project
```

In your user settings:

```json
"rattle-lsp.path": "/path/to/DIR/lsp",
"rattle-lsp.check": ["rattle", "mir", "src/lib.rt", "--crate-name", "hello", "--output", "{out}", "--interface", "/path/to/core.interface"]
```

For type hints, use `"analysis"` in place of `"mir"` and `"{analysis}"` in
place of `"{out}"` in the check above. Enable **Editor: Inlay Hints** in VS Code.

A workspace's settings can't change these two, and the program doesn't start in
a workspace that you have not trusted. Without a path there is only
highlighting. The command **Rattle language server: Restart** starts the program
again after you have built it, and its messages are in the output **Rattle
language server**. With more than one folder in a window, the first is the
workspace. A contract's AnTT gets a few colors only.

The Outline view shows the declarations in the open file, with fields under
their type and methods under their `impl`. Select a name to jump to it.

### Editors that take a command

To see errors, add `--` and the check command to the program's arguments.

Neovim 0.11, in `init.lua`:

```lua
vim.filetype.add({ extension = { rt = "rattle" } })
vim.lsp.config("rattle", { cmd = { "/path/to/DIR/lsp" }, filetypes = { "rattle" }, root_markers = { ".git" } })
vim.lsp.enable("rattle")
```

Helix, in `languages.toml`:

```toml
[language-server.rattle]
command = "/path/to/DIR/lsp"

[[language]]
name = "rattle"
scope = "source.rattle"
file-types = ["rt"]
roots = [".git"]
comment-token = "//"
language-servers = ["rattle"]
```

Emacs, with Eglot:

```elisp
(define-derived-mode rattle-mode prog-mode "Rattle")
(add-to-list 'auto-mode-alist '("\\.rt\\'" . rattle-mode))
(with-eval-after-load 'eglot
  (add-to-list 'eglot-server-programs '(rattle-mode "/path/to/DIR/lsp")))
```

Any other editor needs the same three things: the path, the ending `.rt` and the
folder.

A file is read with a budget of looking ahead (100 steps for each token, and 100,000 more), so that text
that is nothing but `let let let ...` costs a pass and not a minute; past the budget, the rest of the file has
no variables.

Nothing here is proved. Tests: `stack/test.sh lsp`. Negative controls:
`stack/controls.py lsp`.
