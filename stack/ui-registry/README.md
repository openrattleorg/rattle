# ui-registry

Ready-made components copied into a project as source files, which are then the project's own to change. A registry is a folder with the files and a catalog, made from a crate of components and read from the disk or over HTTPS. Tracking: [#887](https://github.com/openrattleorg/rattle/issues/887).

**There is no public registry.** The address is always an argument, and so are the certificates to trust.

```sh
stack/test.sh ui-registry                       # builds $STACK_OUT/ui_registry too

# A registry of the components of ui-primitives, in a new folder:
$STACK_OUT/ui_registry publish ui-primitives stack/ui-primitives/src registry

$STACK_OUT/ui_registry list registry
$STACK_OUT/ui_registry add registry date_picker my-app
```

Serve the folder as it is, from any server with HTTPS, and give its address in place of the folder. `--roots` names a PEM file with the certificates to trust, since nothing here reads the system's:

```sh
$STACK_OUT/ui_registry add https://HOST/registry date_picker my-app --roots roots.pem
```

`add` writes `my-app/components/`: the component and every file it uses, and a `mod.rt` when there is none. It says which crates the project has to have (`ui`, and `datetime` for the calendar).

| Rule | Why |
|---|---|
| The catalog is made from the source each time and is not kept in the repository | It cannot be out of date |
| Every file is fetched, and its SHA-256 compared, before the first is written | A file that cannot be fetched, or is another one, leaves the project as it was. A disk that fills up while the files are written can still leave a part of them |
| A file that is there and differs stops the install, and is named | Changes made in the project are not lost |
| `--replace` writes over such files, `--keep` leaves them and writes the others | The choice is the user's |
| A `mod.rt` that is there is never changed, also with `--replace`: the lines it lacks are printed | It is the project's own |
| Only plain lower-case `.rt` paths, and nothing through a link | Nothing is written outside `components/` |
| `https://` only, and no redirect is followed | The files come from the place that was named |

## What the checksums do not say

The catalog and the files come from the same place, so a checksum finds a file that was cut, mixed up or changed after the catalog was made. It does not say who made the catalog: for that there is only the server's certificate. Whoever controls the server decides what is installed, so read what `add` wrote, as with any code from elsewhere.

## A crate to publish

`publish NAME SOURCE OUT` takes the folder of any crate's `lib.rt`. A component is a public module that uses `ui::element`, and its first sentence is what `list` shows. Its files name what they need by module (`crate::part::Part`), which the copy turns into `super::`, and a file without a dialect of its own gets the one of its crate, so that it works in any module of a project. A path to a re-export of `lib.rt` (`crate::Key`) is an error, because the copy has no such `lib.rt`. So is a path from `crate::` inside of a module that is written out in the file. Paths are read line by line and not with a parser: a file has its modules as `mod name;` on a line of its own, and its crates as `use name::…`.

## Tests

`stack/test.sh ui-registry` runs them. The registry on a server is one on loopback that speaks TLS 1.3 with a certificate made in the test. One test reads the catalog of `ui-primitives`, so a component there that names something of its crate's root is found. That every component builds alone in a project, with no other crate than those the catalog names, was tried by hand on 2 January 2027 with rustc; no test repeats it. `stack/controls.py ui-registry` breaks each rule on purpose and checks that exactly its tests fail.

Plain Rust, not proved. A project that another process changes during an install is not guarded against.
