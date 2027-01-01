// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The operators that a text's header brings, with their fixities, for `antt fmt`. They are read off the texts of the modules that the header names. Nothing is checked.

use super::entry::GuestUse;
use super::texts::InHand;
use super::tree::{Found, Header, Heads, Tree, UsePath};
use super::{
    AXIOM_MODULE_NAME, AXIOM_SRC, DERIVE_MODULE_NAME, DERIVE_SRC, Modules, NoModules,
    PRIM_MODULE_NAME, PRIM_SRC, ProjectModules, Resolve, is_builtin_module, native_modules,
};
use crate::cst::{ConDecl, Cst, Decl, Expr, FieldDecl, Item};
use crate::hash::{TextMap, TextSet};
use crate::project::{ModuleRef, Project};
use crate::scope::ModuleExports;
use crate::token::{Rw, TokIx, TokKind, Tokens};
use antt_terms::StackBudget;
use antt_terms::native::NativeSet;
use antt_text::atoms;
use antt_text::show::{Assoc, Fixity};
use std::collections::VecDeque;
use std::rc::Rc;

/// An operator's name, and its fixity if it has one. Written behind a module, its first part includes the module: `◌X.*◌`. An entry with no hole is a dotted name of which it is not known whether it begins an operator.
pub type Operator = (String, Option<Fixity>);

/// Whether the dotted `name` is the first part of one of `all`, or may be.
pub(crate) fn may_begin_one(all: &[Operator], name: &str) -> bool {
    (all.iter()).any(|it| atoms::atoms(&it.0).next() == Some(name))
}

/// What a fixity line states that begins with these two tokens.
pub(crate) fn fixity(word: TokKind, level: TokKind) -> Option<Fixity> {
    let assoc = match word {
        TokKind::Rw(Rw::Infix) => Assoc::Non,
        TokKind::Rw(Rw::Infixl) => Assoc::Left,
        TokKind::Rw(Rw::Infixr) => Assoc::Right,
        _ => return None,
    };
    match level {
        TokKind::Numeral(level) => Some(Fixity { assoc, level }),
        _ => None,
    }
}

/// A module, and the names to follow in its table.
type Way = (String, Vec<String>);

/// What a module's text says of operators.
#[derive(Default)]
struct Said {
    /// its key in [`Reader::said`]: the module's name, or none for the text in hand
    kept_as: String,
    /// the names of its named blocks, behind which nothing is sure
    blocks: TextSet<String>,
    /// the names that lines below its header bring
    late: TextSet<String>,
    module: String,
    has_children: bool,
    /// a host fills it, or its text is empty, as a host may hand over for a module that it makes
    unseen: bool,
    /// those that it declares
    own: TextMap<String, Option<Fixity>>,
    /// the names that it declares, private ones too
    declares: TextSet<String>,
    /// the fields and the constructors of its types, as `Type.◌op◌`
    members: TextMap<String, Option<Fixity>>,
    /// the names on its fixity lines, in whatever block ([`stated`])
    stated: TextMap<String, Option<Fixity>>,
    /// first non-block item-bringing row index for each local name
    item_rows: TextMap<String, usize>,
    header: Header,
    found: Vec<Found>,
    heads: Heads,
}

fn index_item_rows(header: &Header, found: &[Found]) -> TextMap<String, usize> {
    let mut rows = TextMap::default();
    for (index, (path, led)) in header.paths.iter().zip(found).enumerate() {
        if path.block.as_ref().is_none_or(String::is_empty) && brings_an_item(path, led) {
            rows.entry(path.local.clone()).or_insert(index);
        }
    }
    rows
}

impl Said {
    /// The header's leaves, but for those in named blocks; of the text in hand, also all that stand below the header.
    fn rows(&self) -> impl DoubleEndedIterator<Item = (&UsePath, &Found)> + Clone {
        let all = self.header.paths.iter().zip(&self.found);
        all.filter(|it| it.0.block.as_ref().is_none_or(String::is_empty))
    }

    /// What its fixity lines state of an operator that its `use` lines bring.
    fn restated(&self, name: &str) -> Option<Fixity> {
        let fixity = self.stated.get(name).copied()??;
        self.rows().any(|it| it.0.local == name).then_some(fixity)
    }

    /// Where a leaf of this header leads. Its first name may stand for an item that another leaf brings, as in `use M.{R}` and `use R.{◌+◌}`. If it stands for an item and
    /// for a module, there are two ways, and the item's, which is to be tried first, is the last.
    fn ways(&self, path: &UsePath, found: &Found) -> Result<Vec<Way>, String> {
        let nearer = path.places.last().and_then(|place| self.heads.get(place));
        // (A line among the declarations may begin at a named block. What else the text declares is no module and covers none, so it counts only where the line leads nowhere.)
        let first = antt_text::show::first_name(&path.whole);
        let (a_block, declared) = (self.blocks.contains(first), self.declares.contains(first));
        let own = match found.module {
            Ok(_) => a_block && declared,
            Err(_) => a_block || declared,
        };
        if own && path.block.is_some() && !path.rooted {
            let rest = path.whole.split('.').map(String::from).collect();
            return Ok(vec![(self.kept_as.clone(), rest)]);
        }
        let way = |through: Option<&String>, found: &Found, names: usize| {
            let below = through.and_then(|it| it.strip_prefix(&found.written)?.strip_prefix('.'));
            let rest = below.into_iter().flat_map(|it| it.split('.'));
            let rest = rest.chain(path.whole.split('.').skip(names));
            let module = found.module.clone().map_err(|why| why.words())?;
            Ok((module, rest.map(String::from).collect()))
        };
        let item = nearer.and_then(|it| it.item.as_ref());
        let brings_it = item
            .and_then(|_| self.item_rows.get(first).copied())
            .and_then(|at| self.header.paths.get(at).zip(self.found.get(at)));
        let own = way(nearer.map(|it| &it.path), found, found.names);
        let behind_the_item = brings_it.map(|(_, led)| way(item, led, 1));
        [own].into_iter().chain(behind_the_item).collect()
    }

    /// The module whose names a glob of this header brings. `None`: it leads to no module below this one, so the checker refuses it and it brings nothing (docs/packaging.md §1.1).
    fn globbed<'f>(&self, found: &'f Found) -> Result<Option<&'f String>, String> {
        let below =
            |it: &&String| **it != self.module && ModuleExports::seen_whole_from(&self.module, it);
        match &found.module {
            // (one that ends at a named block leads to the block's module, of which nothing is sure)
            Ok(_) => Ok((found.denotes.as_ref().or(found.ends_in.as_ref())).filter(below)),
            Err(why) if self.has_children => Err(why.words()),
            Err(_) => Ok(None),
        }
    }
}

fn brings_an_item(path: &UsePath, found: &Found) -> bool {
    path.groups > 0 && !found.all
}

/// Why a text is not formatted. `at`: what could not be followed.
fn stopped(at: &str, why: &str) -> String {
    format!(
        "lines are broken by the fixities of operators, which antt reads off the modules that `use` lines name. Mend what stops it at {at}: {why}"
    )
}

struct Reader<'r, 'm> {
    tree: Tree,
    resolve: &'r mut Resolve<'m>,
    /// every extension that the host has, enabled or not: a layout does not turn on which are
    natives: NativeSet,
    stack: StackBudget,
    said: TextMap<String, Rc<Said>>,
    /// it is not known which module the text in hand is
    astray: bool,
}

/// The operators that are in scope in `src`, the text of `module`, by its header and the prelude, less those that the text cannot be using. Of `natives` only the registry counts.
/// `Err`, in words for the text's writer: the text spells a part of an operator whose declaration cannot be found or read. Or it declares something, and one of its globs
/// cannot be followed to its end: any name may be a part of an operator from there. `src` may be newer than what `resolve` has for `module`, and counts in its place.
pub fn brought(
    module: &str,
    src: &str,
    resolve: &mut Resolve<'_>,
    natives: NativeSet,
    stack: StackBudget,
) -> Result<Vec<Operator>, String> {
    let text = std::sync::Arc::<str>::from(src).into();
    let resolve = &mut InHand::new(resolve, module, &text);
    brought_to((module, true), src, resolve, natives, stack)
}

/// [`brought`]. Unless `its_own`, `src` only stands where `module` does, whose children are those of its own text, and nothing is sure that is read off a file.
fn brought_to(
    (module, its_own): (&str, bool),
    src: &str,
    resolve: &mut Resolve<'_>,
    natives: NativeSet,
    stack: StackBudget,
) -> Result<Vec<Operator>, String> {
    // (a text that does not parse is the formatter's to refuse)
    let Ok((toks, cst)) = crate::parse_file_with(src, stack, &resolve.plugins()) else {
        return Ok(Vec::new());
    };
    let mut reader = Reader::new(resolve, natives, stack);
    reader.astray = !its_own;
    let (above, below) = (cst.uses(), cst.uses_in_the_body());
    let (from, to) = (above.len(), above.len() + below.len());
    let mut header = Header::with_the_leaves(src, &toks, &cst, &[above, below].concat());
    // (the header's paths don't go by what is brought below it, which counts as one block with no name)
    (header.paths[from..to].iter_mut()).for_each(|it| it.block = Some(String::new()));
    if its_own && reader.resolve.children_given(module).is_none() {
        reader.tree.seed(module, &header.mods);
    }
    let mut said = reader.said((module, false), header, (src, &toks, &cst));
    Rc::get_mut(&mut said).expect("just made").kept_as.clear();
    reader.said.insert(String::new(), Rc::clone(&said));
    if said.header.alone {
        return Ok(Vec::new());
    }
    let of_kind = |kind: TokKind| toks.toks.iter().filter(move |t| t.kind == kind);
    let names: TextSet<&str> = of_kind(TokKind::Name).map(|t| t.span.text(src)).collect();
    // (the names in a body of imported syntax are seen by its plug-in alone)
    let hides_names = of_kind(TokKind::SyntaxBody).next().is_some();
    let on_its_line = |path: &UsePath| {
        let at = path.places.last().map_or(0, |place| place.start);
        let (line, _) = crate::span::LineMap::new(src).line_col(src, at);
        match (path.whole.strip_suffix(".*")).filter(|_| path.local.is_empty()) {
            Some(module) => format!("the glob of `{module}` (line {line})"),
            None => format!("`{}` (line {line})", path.whole),
        }
    };
    let spelled = |part: &str| hides_names || names.contains(part);
    let mut all = reader.passed_on(Rc::clone(&said), &spelled, &on_its_line)?;
    all.extend(reader.behind_modules(&said, (src, &toks, &cst), &names));
    Ok(all)
}

/// [`brought`] for the terms of a host's text, into which the leaves of its `use` trees bring names ([`crate::plugin::use_tree_at`]). `module` is the one that the host fills from
/// that text. A leaf may name a record's field, `lib.M.{Record.◌op◌}`. The terms are not at hand, so every operator is looked for.
pub fn brought_by_leaves(
    module: &str,
    leaves: &[GuestUse],
    resolve: &mut Resolve<'_>,
    natives: NativeSet,
    stack: StackBudget,
) -> Result<Vec<Operator>, String> {
    let mut reader = Reader::new(resolve, natives, stack);
    let header = Header::of_items_among(leaves);
    let found = reader.tree.find_all(&header, module, reader.resolve);
    let item_rows = index_item_rows(&header, &found);
    let said = Rc::new(Said {
        kept_as: String::new(),
        blocks: TextSet::default(),
        late: TextSet::default(),
        module: module.to_string(),
        has_children: false,
        unseen: false,
        own: TextMap::default(),
        declares: TextSet::default(),
        members: TextMap::default(),
        stated: TextMap::default(),
        item_rows,
        header,
        found,
        heads: Heads::default(),
    });
    reader.passed_on(said, &|_| true, &|path| format!("`{}`", path.whole))
}

/// [`brought`] for the file at `path`, in the project that governs it. No `mod` line has to lead to the file, and one that lies outside the project's sources is read as
/// the root module's text is. With no project only the built-in modules can be read. `Err` also where the file's own project file, which names the edition, is refused.
pub fn of_file(
    path: &std::path::Path,
    src: &str,
    natives: NativeSet,
    stack: StackBudget,
) -> Result<Vec<Operator>, String> {
    Project::own_file_is_read(path)?;
    let alone = || brought_to(("Main", false), src, &mut NoModules, natives, stack);
    let project = match Project::locate(path) {
        Ok(Some(project)) => project,
        Ok(None) => return alone(),
        Err(why) => return alone().map_err(|_| stopped("the project file", &why)),
    };
    let own = (project.module_of(path)).filter(|module| project.usable_module(module).is_ok());
    let module = own.clone().unwrap_or(ModuleRef {
        library: 0,
        name: String::new(),
    });
    let name = project.name_of(&module);
    let mut modules = ProjectModules::new(project, module.library);
    if own.is_none() {
        return brought_to((&name, false), src, &mut modules, natives, stack);
    }
    // (it may have no file yet)
    if let Some(kept) = modules.kept() {
        kept.keeps_texts(true);
        kept.keep_text(&name, path, &src.into());
    }
    brought(&name, src, &mut modules, natives, stack)
}

/// The operators that a text declares for its module, sorted.
pub(crate) fn declared(src: &str, toks: &Tokens, cst: &Cst) -> Vec<Operator> {
    let (names, stated) = (cst.declares().into_iter(), stated(src, toks));
    let names = names.map(|name| toks.text(src, name));
    let own: TextSet<&str> = names.filter(|name| atoms::has_a_hole(name)).collect();
    let operator = |name: &str| (name.to_string(), stated.get(name).copied().flatten());
    own.into_sorted().map(operator).collect()
}

/// The names on the text's fixity lines. Of several lines for one name the outermost counts: a block may give one to a parameter of that name. None counts if they associate differently.
fn stated(src: &str, toks: &Tokens) -> TextMap<String, Option<Fixity>> {
    let mut outermost = TextMap::<&str, (usize, Fixity)>::default();
    let (mut depth, mut unsure) = (0, TextSet::default());
    for (k, pair) in toks.toks.windows(2).enumerate() {
        match (pair[0].kind, fixity(pair[0].kind, pair[1].kind)) {
            (TokKind::VOpen, _) => depth += 1,
            (TokKind::VClose, _) => depth -= 1,
            (_, Some(stated)) => {
                let names = (k as u32 + 2..).map(TokIx);
                for name in names.take_while(|t| toks.kind(*t) == TokKind::Name) {
                    let name = toks.text(src, name);
                    let found = outermost.entry(name).or_insert((depth, stated));
                    unsure.extend((found.1.assoc != stated.assoc).then_some(name));
                    if depth < found.0 {
                        *found = (depth, stated);
                    }
                }
            }
            _ => {}
        }
    }
    let sure = |name, it| (!unsure.contains(name)).then_some(it);
    (outermost.into_sorted())
        .map(|(name, found)| (name.to_string(), sure(name, found.1)))
        .collect()
}

fn blocks(src: &str, toks: &Tokens, cst: &Cst) -> TextSet<String> {
    TextSet::from_iter(cst.decls.iter().filter_map(|d| match d {
        Decl::Module { name, .. } => Some(toks.text(src, (*name)?).to_string()),
        _ => None,
    }))
}

fn members(
    src: &str,
    toks: &Tokens,
    cst: &Cst,
    own: &TextMap<String, Option<Fixity>>,
) -> TextMap<String, Option<Fixity>> {
    let stated = stated(src, toks);
    let at_the_top = cst.file.iter().map(|d| (*d, String::new()));
    let (mut found, mut work) = (TextMap::default(), Vec::from_iter(at_the_top));
    let text = |name: TokIx| toks.text(src, name);
    while let Some((d, block)) = work.pop() {
        let mut inside = |name: TokIx| {
            let fixity = stated.get(text(name)).copied().flatten();
            (!block.is_empty()).then(|| found.insert(format!("{block}{}", text(name)), fixity));
        };
        match cst.decl(d) {
            Decl::Marked { inner, .. } => work.push((*inner, block)),
            Decl::Module {
                name: Some(name),
                body,
                ..
            } => {
                let block = format!("{block}{}.", text(*name));
                work.extend(body.items.iter().map(|d| (*d, block.clone())));
            }
            Decl::Module { body, .. } | Decl::Mutual(body) => {
                work.extend(body.items.iter().map(|d| (*d, block.clone())))
            }
            Decl::Sig { name, .. } => inside(*name),
            Decl::Data(data) => {
                for con in &data.cons.items {
                    let ConDecl::Con { names, .. } = con else {
                        continue;
                    };
                    for name in names.iter().map(|name| text(*name)) {
                        let stated = own.get(name).or(stated.get(name)).copied().flatten();
                        found.extend(
                            (!block.is_empty()).then(|| (format!("{block}{name}"), stated)),
                        );
                        found.insert(format!("{block}{}.{name}", text(data.name)), stated);
                    }
                }
            }
            Decl::Record(record) => {
                let field = |name: TokIx| format!("{block}{}.{}", text(record.name), text(name));
                for item in &record.fields.items {
                    match item {
                        FieldDecl::Field { name, .. } => _ = found.entry(field(*name)).or_default(),
                        FieldDecl::Fixity(line) => {
                            let stated = fixity(toks.kind(line.kw), toks.kind(line.level));
                            found.extend(line.names.iter().map(|name| (field(*name), stated)));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    found
}

impl<'r, 'm> Reader<'r, 'm> {
    fn new(resolve: &'r mut Resolve<'m>, natives: NativeSet, stack: StackBudget) -> Self {
        let registry = natives.registry();
        Reader {
            tree: Tree::new(stack),
            resolve,
            natives: (registry.select(&registry.names().join(","))).unwrap_or_default(),
            stack,
            said: TextMap::default(),
            astray: false,
        }
    }

    /// Whether `path` may lead elsewhere from where the text is checked.
    fn may_stray(&self, path: &UsePath) -> bool {
        self.astray && antt_text::show::first_name(&path.whole) != PRIM_MODULE_NAME
    }

    fn said(
        &mut self,
        (module, built): (&str, bool),
        header: Header,
        (src, toks, cst): (&str, &Tokens, &Cst),
    ) -> Rc<Said> {
        let given = self.resolve.children_given(module);
        let own = declared(src, toks, cst).into_iter().collect();
        let found = self.tree.find_all(&header, module, self.resolve);
        let item_rows = index_item_rows(&header, &found);
        Rc::new(Said {
            kept_as: module.to_string(),
            blocks: blocks(src, toks, cst),
            late: (cst.uses_in_the_body().iter())
                .filter_map(|it| Some(toks.text(src, it.local()).rsplit('.').next()?.to_string()))
                .collect(),
            module: module.to_string(),
            has_children: !given.as_ref().unwrap_or(&header.mods).is_empty(),
            unseen: built || cst.file.is_empty(),
            declares: (cst.declares().into_iter())
                .map(|name| toks.text(src, name).to_string())
                .collect(),
            members: members(src, toks, cst, &own),
            stated: stated(src, toks),
            own,
            found,
            item_rows,
            heads: Heads::clone(&self.tree.heads(module)),
            header,
        })
    }

    fn built_in(&self, module: &str) -> Option<&'static str> {
        match module {
            PRIM_MODULE_NAME => Some(PRIM_SRC),
            AXIOM_MODULE_NAME => Some(AXIOM_SRC),
            DERIVE_MODULE_NAME => Some(DERIVE_SRC),
            super::COF_MODULE_NAME => Some(""),
            _ => (native_modules(self.natives).iter())
                .find_map(|(_, m)| (m.name == module).then_some(m.source)),
        }
    }

    fn of(&mut self, module: &str) -> Result<Rc<Said>, String> {
        if let Some(said) = self.said.get(module) {
            return Ok(Rc::clone(said));
        }
        let (built, src, path): (_, std::sync::Arc<str>, _) = match self.built_in(module) {
            Some(src) => (false, src.into(), None),
            None if is_builtin_module(module) => {
                return Err(format!("no native extension ships a module `{module}`"));
            }
            // (what stands round a leaf marked `syntax` comes here unchecked, and may be no module's name)
            None => match self.resolve.no_module(module) {
                Some(why) => return Err(format!("module `{module}`: {why}")),
                None => (self.resolve.read(module)).map(|it| (it.is_built(), it.src, it.path))?,
            },
        };
        let (toks, cst) = crate::parse_file_with(&src, self.stack, &self.resolve.plugins())
            .map_err(|mut e| {
                crate::project::quote_nothing_through_a_link(&mut e.message, path.as_deref());
                format!("{module}:{}", e.render(&src))
            })?;
        let header = Header::of_cst(&src, &toks, &cst);
        let said = self.said((module, built), header, (&src, &toks, &cst));
        self.said.insert(module.to_string(), Rc::clone(&said));
        Ok(said)
    }

    /// [`Said::globbed`]. Refused if it ends at a row for another module's named block.
    fn globbed(&mut self, said: &Said, found: &Found) -> Result<Option<String>, String> {
        let below = said.globbed(found)?.cloned();
        match below.as_ref().filter(|_| found.denotes.is_none()) {
            Some(it) if self.of(it)?.blocks.is_empty() => {
                let it = crate::names::written(it);
                Err(format!(
                    "the glob leads to a block that `{it}` passes on, which the formatter can't read"
                ))
            }
            _ => Ok(below),
        }
    }

    /// The operators that the leaves of a text's header bring and of which some part is `spelled`; then those that its globs bring, which the leaves cover; then the prelude's.
    /// A glob brings those of its module, and those that the module's `pub` lines bring.
    fn passed_on(
        &mut self,
        text: Rc<Said>,
        spelled: &dyn Fn(&str) -> bool,
        named: &dyn Fn(&UsePath) -> String,
    ) -> Result<Vec<Operator>, String> {
        let (mut all, mut seen) = (Vec::new(), TextSet::default());
        // each module with the glob of the text that leads to it
        let mut todo = vec![(Rc::clone(&text), None)];
        while let Some((said, glob)) = todo.pop() {
            if glob.is_some() && !said.blocks.is_empty() {
                all.extend(
                    said.members
                        .sorted()
                        .filter_map(|it| Some((it.0.rsplit('.').next()?.to_string(), None)))
                        .filter(|it| atoms::has_a_hole(&it.0)),
                );
            }
            for (name, _) in glob.iter().flat_map(|_| said.own.sorted()) {
                let way = (said.module.clone(), vec![name.clone()]);
                all.push((name.clone(), self.fixity_of(vec![way]).unwrap_or(None)));
            }
            let rows = said.header.paths.iter().zip(&said.found).enumerate();
            for (k, (path, found)) in rows
                .filter(|(_, (it, _))| !it.syntax && it.block.as_ref().is_none_or(String::is_empty))
            {
                if glob.is_some() && !path.public {
                    continue;
                }
                let leaf = glob.unwrap_or(k);
                let stops = |why: String| stopped(&named(&text.header.paths[leaf]), &why);
                if path.local.is_empty() {
                    // (the lines of the text's own block are among these)
                    let first = antt_text::show::first_name(&path.whole);
                    if (path.rooted || !said.blocks.contains(first))
                        && let Some(below) = self.globbed(&said, found).map_err(stops)?
                        && seen.insert(below.clone())
                    {
                        todo.push((self.of(&below).map_err(stops)?, Some(leaf)));
                    }
                } else if atoms::has_a_hole(&path.local) && atoms::atoms(&path.local).any(spelled) {
                    let fixity = match said.restated(&path.local) {
                        Some(fixity) => Some(fixity),
                        None => match (said.ways(path, found)).and_then(|it| self.fixity_of(it)) {
                            // (below the header it may begin at a name that only its place explains)
                            Err(_) if path.block.is_some() => None,
                            read => read.map_err(stops)?,
                        },
                    };
                    // (a wrong reading of this one would change what a text means: `crate::fmt::lists`)
                    let sure = |it: &Fixity| {
                        path.local != crate::scope::LIST_CONS
                            || !self.may_stray(path)
                                && (said.ways(path, found))
                                    .and_then(|ways| self.all_associate(ways, it.assoc))
                                    == Ok(true)
                    };
                    all.push((path.local.clone(), fixity.filter(sure)));
                }
            }
        }
        all.extend(self.of(PRIM_MODULE_NAME)?.own.clone().into_sorted());
        Ok(all)
    }

    /// The operators that the text's dotted names begin. `names`: those that it writes with no dot.
    fn behind_modules(
        &mut self,
        text: &Said,
        (src, toks, cst): (&str, &Tokens, &Cst),
        names: &TextSet<&str>,
    ) -> Vec<Operator> {
        let items = cst.exprs().iter().flat_map(|term| match term {
            Expr::Seq(items) => &items[..],
            _ => &[],
        });
        let dotted = items.filter_map(|it| match it {
            Item::QName(t) => Some(*t),
            _ => None,
        });
        let read = |t: TokIx| {
            let names = toks.text(src, t);
            let first = crate::token::segments(src, toks.span(t)).next();
            let rooted = first
                .as_ref()
                .is_some_and(|s| s.kind == TokKind::Rw(Rw::Package));
            let names = match first.filter(|_| rooted) {
                Some(first) => &names[first.text.len() + 1..],
                None => names,
            };
            crate::scope::PathRead {
                names: names.to_string(),
                rooted,
                at: toks.span(t),
                after_a_refusal: false,
            }
        };
        let mut read = Vec::from_iter(dotted.map(read));
        read.retain(|it| !atoms::has_a_hole(&it.names));
        let mut header = text.header.clone();
        let below = |it| UsePath {
            block: Some(String::new()),
            ..it
        };
        (header.paths).extend(
            UsePath::all_read_as_paths(src, &read)
                .into_iter()
                .map(below),
        );
        let found = self.tree.find_all(&header, &text.module, self.resolve);
        let item_rows = index_item_rows(&header, &found);
        let with = Said {
            module: text.module.clone(),
            found,
            item_rows,
            heads: Heads::clone(&self.tree.heads(&text.module)),
            header,
            ..Said::default()
        };
        let (lines, mut all) = (text.header.paths.len(), Vec::new());
        // (with no block of names, one is in doubt if several lines bring it, or if a path of the header, a child or a library has it too)
        let header = Vec::from_iter(cst.uses().iter().map(|it| it.whole(src, toks)));
        let mut named = TextSet::from_iter(text.header.mods.iter().map(|it| &*it.name));
        let brought = text.header.paths.iter().map(|it| &*it.local);
        let mut twice = TextSet::from_iter(brought.filter(|it| !named.insert(*it)));
        twice.extend(header.iter().map(|it| antt_text::show::first_name(it)));
        let late = |it: &str, path: &UsePath| {
            let nearer = path.places.last().and_then(|place| with.heads.get(place));
            text.late.contains(it)
                && (toks.in_blocks.get().is_some()
                    || twice.contains(it)
                    || nearer.is_some_and(|it| it.covers_a_library))
        };
        for (path, found) in with.header.paths.iter().zip(&with.found).skip(lines) {
            let written = match path.rooted {
                true => crate::names::written_behind_package(&path.whole),
                false => crate::names::shown(&path.whole).into_owned(),
            };
            let first = antt_text::show::first_name(&path.whole);
            // (what leads to no module is a value's field, if the text can have bound the value)
            let a_value = !path.rooted && !named.contains(first) && names.contains(first);
            let those = match with.ways(path, found) {
                _ if text.blocks.contains(first) || late(first, path) => None,
                Ok(mut ways) => self.at_the_end_of(ways.swap_remove(0)),
                Err(_) => a_value.then(Vec::new),
            };
            let part = path.whole.rsplit('.').next().expect("a name");
            let whole = |(name, fixity): Operator| (name.replacen(part, &written, 1), fixity);
            let unsure = those.is_none() || self.may_stray(path);
            all.extend(those.into_iter().flatten().map(whole));
            all.extend(unsure.then_some((written, None)));
        }
        all
    }

    /// [`Self::beginning_with`] where the way ends, through rows that denote modules. None behind a declared item.
    fn at_the_end_of(&mut self, (mut module, mut rest): Way) -> Option<Vec<Operator>> {
        // (modules may pass a name round in a circle)
        for _ in 0..32 {
            let (first, more) = match &rest[..] {
                [] => return Some(Vec::new()),
                [part] => return self.beginning_with(&module, part),
                [first, more @ ..] => (first, more),
            };
            let said = self.of(&module).ok().filter(|it| !it.unseen)?;
            let rows = Vec::from_iter(said.rows().filter(|it| it.0.local == *first));
            let (path, found) = match (&rows[..], said.declares.contains(first)) {
                ([], true) if !said.blocks.contains(first) => return Some(Vec::new()),
                (&[row], false)
                    if !(brings_an_item(row.0, row.1)
                        && said.rows().any(|it| it.0.local.is_empty())) =>
                {
                    row
                }
                // (an item and a module may share a name)
                _ => return None,
            };
            let (to, there) = said.ways(path, found).ok()?.swap_remove(0);
            (module, rest) = (to, [&there, more].concat());
        }
        None
    }

    /// The operators in the table of `module` whose first part is `part`. `None`: the table cannot be read off texts, or has that name too, which the text may or may not see.
    fn beginning_with(&mut self, module: &str, part: &str) -> Option<Vec<Operator>> {
        let (mut todo, mut seen, mut all) =
            (vec![module.to_string()], TextSet::default(), Vec::new());
        let mut a_name = false;
        while let Some(below) = todo.pop() {
            let said = (self.of(&below).ok()).filter(|it| !it.unseen && it.blocks.is_empty())?;
            let brought = said.rows().map(|it| &it.0.local);
            a_name |= said.declares.contains(part) || brought.clone().any(|it| it == part);
            let names = said.own.sorted().map(|it| it.0).chain(brought);
            let begins = |name: &&String| atoms::atoms(name).next() == Some(part);
            for name in names.filter(|it| atoms::has_a_hole(it)).filter(begins) {
                let way = (module.to_string(), vec![name.clone()]);
                all.push((name.clone(), self.fixity_of(vec![way]).ok()?));
            }
            for (path, found) in said.rows() {
                if path.local.is_empty() && !path.syntax {
                    let globbed = self.globbed(&said, found).ok()?;
                    todo.extend(globbed.filter(|it| seen.insert(it.clone())));
                }
            }
        }
        (all.is_empty() || !a_name).then_some(all)
    }

    /// Whether every fixity line that could be meant for what a leaf names has this association: each line for the name that it has in a module, in each module on any way.
    /// The checker goes by one of them. No, too, if a module on a way is unseen, or a row is reached by two paths.
    fn all_associate(&mut self, mut todo: Vec<Way>, assoc: Assoc) -> Result<bool, String> {
        let mut seen = TextMap::default();
        while let Some((module, rest)) = todo.pop() {
            let (Some(first), Some(name)) = (rest.first(), rest.last()) else {
                continue;
            };
            let row = format!("{module}.{first}");
            match seen.insert(format!("{row}.{name}"), rest.clone()) {
                Some(before) if before == rest => continue,
                // (it may be growing without end)
                Some(_) => return Ok(false),
                None => {}
            }
            if rest.len() > 1 && self.built_in(&row).is_some() {
                todo.push((row, rest[1..].to_vec()));
                continue;
            }
            let said = self.of(&module)?;
            let otherwise = |it: &Option<Fixity>| it.is_none_or(|it| it.assoc != assoc);
            if said.unseen
                || !said.blocks.is_empty()
                || said.late.contains(name)
                || said.stated.get(name).is_some_and(otherwise)
            {
                return Ok(false);
            }
            todo.push((module, vec![name.clone()]));
            for (path, found) in said.rows() {
                if path.local.is_empty() {
                    todo.extend(self.globbed(&said, found)?.map(|it| (it, rest.clone())));
                } else if path.local == *first && !(rest.len() > 2 && brings_an_item(path, found)) {
                    // (not three names behind an item's row: no member has members)
                    let ways = said.ways(path, found)?.into_iter();
                    todo.extend(ways.map(|(to, there)| (to, [&there, &rest[1..]].concat())));
                }
            }
        }
        Ok(true)
    }

    /// The fixity of what a leaf names ([`Said::ways`]): an operator, or a type's member that is one. A plain name has none, and is not looked for.
    fn fixity_of(&mut self, mut todo: Vec<Way>) -> Result<Option<Fixity>, String> {
        let (from, wanted) = (todo[0].0.clone(), todo[0].1.join("."));
        if wanted.is_empty() {
            return Err("that is a module's path, and names no operator".to_string());
        }
        let (mut end, mut unread, mut plain) = (String::new(), None, false);
        let (mut seen, mut bare, mut on_the_way) = (TextSet::default(), VecDeque::new(), true);
        while let Some((module, rest)) = todo.pop().or_else(|| {
            on_the_way = false;
            bare.pop_front()
        }) {
            let (Some(first), Some(name)) = (rest.first(), rest.last()) else {
                continue;
            };
            let row = format!("{module}.{first}");
            // (a row is followed once for a name: modules may pass a name round in a circle)
            if !seen.insert(format!("{row}.{name}")) {
                continue;
            }
            // (no `mod` line declares a child of a native extension's module)
            if rest.len() > 1 && self.built_in(&row).is_some() {
                todo.push((row, rest[1..].to_vec()));
                continue;
            }
            let said = match self.of(&module) {
                Ok(said) => said,
                // (it may still be found behind another glob)
                Err(why) => {
                    unread = unread.or(Some(why));
                    continue;
                }
            };
            let path = rest.join(".");
            if on_the_way {
                end = format!("`{path}` in `{module}`");
            }
            plain |= !atoms::has_a_hole(name) || !said.blocks.is_empty();
            if let Some(fixity) = (said.members.get(&path)).or(said.own.get(&path)) {
                // (a constructor with no fixity line has that of those with which it shares its name)
                let shared = (fixity.is_none() && said.own.contains_key(name))
                    .then(|| {
                        said.rows()
                            .find(|(it, found)| it.local == *name && brings_an_item(it, found))
                    })
                    .flatten();
                match shared {
                    Some((path, found)) => todo.extend(said.ways(path, found)?),
                    None => return Ok(*fixity),
                }
                continue;
            }
            if let Some(fixity) = said.restated(&path) {
                return Ok(Some(fixity));
            }
            // (the last thing to try: a module may pass a type's constructor on under another name, and that name is then a member of the type)
            if rest.len() > 1 {
                bare.push_back((module.clone(), vec![name.clone()]));
            }
            // (a line in a named block of the header)
            let inside = said.header.paths.iter().zip(&said.found).filter(|(it, _)| {
                it.block.as_ref() == Some(first) && rest.get(1) == Some(&it.local)
            });
            for ways in inside.filter_map(|(path, found)| said.ways(path, found).ok()) {
                todo.extend(
                    (ways.into_iter()).map(|(to, there)| (to, [&there, &rest[2..]].concat())),
                );
            }
            let rows = said.rows();
            let mut named = Vec::from_iter(rows.clone().filter(|(it, _)| it.local == *first));
            // (an item and a module may share the name: the item's row is followed first)
            named.sort_by_key(|(path, found)| brings_an_item(path, found));
            let none = named.is_empty();
            let globs = none
                .then(|| rows.filter(|(path, _)| path.local.is_empty()))
                .into_iter()
                .flatten();
            for (path, found) in globs.rev().chain(named) {
                if path.local.is_empty() {
                    match self.globbed(&said, found) {
                        Ok(below) => todo.extend(below.map(|it| (it, rest.clone()))),
                        Err(why) => unread = unread.or(Some(why)),
                    }
                    continue;
                }
                match said.ways(path, found) {
                    Ok(ways) => todo.extend(
                        (ways.into_iter()).map(|(to, there)| (to, [&there, &rest[1..]].concat())),
                    ),
                    Err(why) => unread = unread.or(Some(why)),
                }
            }
        }
        // (a way led to a plain name, which a line renames to an operator, and no fixity line names that; or to a module whose blocks may have it)
        if plain && unread.is_none() {
            return Ok(None);
        }
        Err(
            unread.unwrap_or_else(|| match end == format!("`{wanted}` in `{from}`") {
                true => format!("`{from}` declares no `{wanted}`"),
                false => {
                    format!("`{wanted}` of `{from}` leads to no declaration: the way ends at {end}")
                }
            }),
        )
    }
}
