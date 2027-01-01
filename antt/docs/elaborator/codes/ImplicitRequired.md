# The findings of the kind `ImplicitRequired`

*Made by `tools/codes-page/codes.py --write` from the declarations in the sources. `devloop.sh` fails if they differ, so do not edit it by hand.*

Declared in `crates/antt-elab/src/matter/implicit_required.rs`. What the columns are: `README.md`.

| Code | Variant | What was found | Fields |
|---|---|---|---|
| `implicit-argument-of-a-binder-sort` | `ImplicitArgumentOfABinderSort` | An implicit argument that is left out is a dimension, a cofibration or a proof. | `binder: NamedItem`; `head: NamedItem`; `is: BinderSort` |
| `instance-is-not-filled` | `InstanceIsNotFilled` | An instance argument is left out, and the look-up does not fill it. `wanted`: its type. `level`: that type says `IsProp` or `IsSet`. `for_a_host`: antt reads the term for a host: the `use` leaves that come with such a term bring no instance. `forced`: the types say what it is. `forced_to`: what they say, if the text can write that here. | `binder: NamedItem`; `head: Box<NamedItem>`; `wanted: ShownTerm`; `level: bool`; `for_a_host: bool`; `why: Box<NotFilled>`; `forced: bool`; `forced_to: Option<Box<ShownTerm>>` |
| `instance-of-an-opened-name` | `InstanceOfAnOpenedName` | An `open` line opens a name, or a projection of one, whose instance argument is left out. | `binder: NamedItem`; `head: NamedItem` |
| `instance-search-in-axiom-statement` | `InstanceSearchInAxiomStatement` | An instance argument is left out directly inside an `axiom` statement or the parameters of a `mod _` block that leads one, where synthesized instance lookups are forbidden. | `binder: NamedItem`; `head: NamedItem` |
