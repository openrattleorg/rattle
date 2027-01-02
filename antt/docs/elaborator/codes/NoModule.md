# The findings of the kind `NoModule`

*Made by `tools/codes-page/codes.py --write` from the declarations in the sources. `devloop.sh` fails if they differ, so do not edit it by hand.*

Declared in `crates/antt-elab/src/matter/no_module.rs`. What the columns are: `README.md`.

| Code | Variant | What was found | Fields |
|---|---|---|---|
| `file-in-no-library-of-its-project` | `FileInNoLibraryOfItsProject` | A project file governs the file, and the file lies under the `src` of none of its libraries. `project_file`: where antt found it: always an absolute path. `libraries`: the libraries that it lists, in its order, under none of which the file lies; no word says them. | `file: Box<FilePath>`; `project_file: Box<FilePath>`; `libraries: Vec<NamedItem>` |
| `file-is-spelled-otherwise` | `FileIsSpelledOtherwise` | The file was asked for under a name that its folder holds in other capitals, so that no import reads it as this module. | `file: Box<FilePath>`; `why: Box<NotYet>` |
| `host-says-that-the-file-is-no-module` | `HostSaysThatTheFileIsNoModule` | A host that says itself which module a text is (`ide::Surface::with_resolver`) says that this one is none. `why`: why, in the host's words, which are the whole sentence. | `file: Box<FilePath>`; `why: Box<NotYet>` |
| `module-has-two-files` | `ModuleHasTwoFiles` | The module that the file's place makes it has a file in both of its places. | `file: Box<FilePath>`; `why: Box<NotYet>` |
| `no-mod-lines-lead-to-the-file` | `NoModLinesLeadToTheFile` | The file's place makes it a module of a library, and no chain of `mod` lines leads to it from the library's root module. `library`: the library under whose `src` it lies; no word says it by itself. `module`: the module that its place makes it. `why`: which line is wanting, and where. | `file: Box<FilePath>`; `library: Box<NamedItem>`; `module: Box<NamedModule>`; `why: Box<NotYet>` |
| `no-project-file` | `NoProjectFile` | No project file governs the file. | `file: Box<FilePath>` |
| `path-is-no-module-name` | `PathIsNoModuleName` | The file lies under a library's `src`, and its path there is no module's name. | `file: Box<FilePath>`; `library: Box<NamedItem>` |
| `project-file-cannot-be-used` | `ProjectFileCannotBeUsed` | What governs the file could not be found out: a project file cannot be read, or is ill made. | `file: Box<FilePath>`; `why: Box<NotYet>` |
| `unusable-module-name` | `UnusableModuleName` | The file's place gives it a name that no `use` line could write. `file`: its path, which the sentence does not print: it says "this file". `module`: the module that its place would make it, spelled by its name inside the library. | `file: Box<FilePath>`; `library: Box<NamedItem>`; `module: Box<NamedModule>`; `why: Box<NotYet>` |
