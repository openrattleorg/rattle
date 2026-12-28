// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A generated module.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::hash::Hash;
use std::hash::Hasher;
use std::sync::Arc;
use std::sync::OnceLock;

use antt_elab::artifact::sha256;
use antt_elab::ast::Passes;
use antt_elab::names::Name;
use antt_elab::plugin::BuiltImport;
use antt_elab::plugin::BuiltModule;
use antt_elab::plugin::BuiltUse;
use antt_elab::plugin::Stretch;
use antt_elab::session::entry::LeafForm;
use antt_elab::span::Handle;
use antt_terms::level::Level;
use antt_terms::level::LevelParam;
use antt_terms::store::FixedState;
use antt_text::hash::Sha256;

use crate::floors::Floor;
use crate::imports::Imports;
use crate::levels::Levels;
use crate::levels::Signature;
use crate::order::cycles_in_order;
use crate::packed::Packed;
use crate::packed::Shared;
use crate::packer::Packer;
use crate::project::Path;
use crate::report::NO_LOCATION;
use crate::term::Snippet;
use crate::term::Term;
use crate::threads;

pub(crate) type Citation = (Path, String, Option<Levels>);

pub(crate) struct Definition {
    pub name: String,
    pub ty: Packed,
    pub body: Packed,
    pub opaque: bool,
    pub location_id: u32,
    pub signature: Signature,
    /// The further levels whose numbers it mentions, and those whose numbers it takes.
    pub numbered: BTreeSet<u32>,
    /// Whether it may name a further level, other than in a citation.
    pub names_levels: bool,
    pub numbers: BTreeMap<u32, String>,
    /// The items that it cites, each with the levels that are written.
    cited: Box<[Arc<Citation>]>,
    snippets: Vec<Snippet>,
    sum_of_terms: OnceLock<Sum>,
}

/// `cited` and `snippets` follow from the terms, for which their sum stands.
impl Hash for Definition {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let Definition {
            name,
            ty,
            body,
            opaque,
            location_id,
            signature,
            numbered,
            names_levels,
            numbers,
            cited: _,
            snippets,
            sum_of_terms: _,
        } = self;
        (name, self.sum_of_terms().digest, opaque, location_id).hash(state);
        (signature, numbered, names_levels, numbers).hash(state);

        // The sum tells how many there are.
        if !snippets.is_empty() {
            let ids = ty.snippet_ids().chain(body.snippet_ids());
            ids.for_each(|location_id| location_id.hash(state));
        }
    }
}

impl Definition {
    /// It leaves out the snippets' location ids, which are all that changes in the terms.
    fn sum_of_terms(&self) -> &Sum {
        self.sum_of_terms.get_or_init(|| {
            let mut bytes = Bytes::default();
            self.ty.hash_unplaced(&mut bytes);
            self.body.hash_unplaced(&mut bytes);
            bytes.sum()
        })
    }

    /// The names of its constructors, if it is a data type.
    pub fn constructors(&self) -> impl Iterator<Item = &String> {
        let fields = match self.body.after_lambdas() {
            Some(Term::Data(fields)) => &fields.0[..],
            _ => &[],
        };
        fields.iter().map(|(name, _)| name)
    }

    pub fn constructors_of_several_fields(&self) -> Vec<String> {
        if self.constructors().next().is_none() {
            return Vec::new();
        }

        let body = self.body.unpack();
        let mut inside = &body;
        while let Term::Lambda(_, rest) = inside {
            inside = rest;
        }
        let Term::Data(fields) = inside else {
            return Vec::new();
        };
        let has_several =
            |ty: &Term| matches!(ty, Term::Pi(_, _, rest) if matches!(**rest, Term::Pi(..)));
        let several = fields.0.iter().filter(|(_, ty)| has_several(ty));
        several.map(|(name, _)| name.clone()).collect()
    }

    /// Whether it has a further level, or a snippet that names the logic's, by a word or through an import.
    pub fn names_a_level(&self, imports: &Imports) -> bool {
        let is_break = |it: char| !it.is_alphanumeric() && it != '_';
        let names = |it: &Snippet| {
            !it.level.is_empty() && it.text.split(is_break).any(|word| word == it.level)
                || imports.give_logic_level(it)
        };
        !self.signature.further.is_empty() || self.snippets.iter().any(names)
    }

    pub fn cited(&self) -> impl Iterator<Item = &Citation> {
        self.cited.iter().map(|it| &**it)
    }

    /// All the names that it declares.
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.constructors().chain([&self.name])
    }

    pub fn snippet_ids(&self) -> impl Iterator<Item = u32> {
        self.snippets.iter().map(|it| it.location_id)
    }

    /// Gives each snippet another location id.
    pub fn relocate_snippets(&mut self, mut relocate: impl FnMut(u32) -> u32) {
        if self.snippets.is_empty() {
            return;
        }
        self.snippets.clear();
        for term in [&mut self.ty, &mut self.body] {
            self.snippets.extend(term.relocate_snippets(&mut relocate));
        }
    }

    /// It keeps their order, which a fingerprint sees.
    fn shift_locations(&mut self, offset: u32) {
        if self.location_id != NO_LOCATION {
            self.location_id += offset;
        }
        if self.snippets.is_empty() {
            return;
        }
        for snippet in &mut self.snippets {
            snippet.location_id += offset;
        }
        for term in [&mut self.ty, &mut self.body] {
            term.relocate_snippets(|location_id| location_id + offset);
        }
    }

    pub fn cited_in(&self, module: &Path) -> impl Iterator<Item = &String> {
        let cited = self.cited().filter(move |(path, ..)| path == module);
        cited.map(|(_, item, _)| item)
    }
}

/// A set of public definitions, in any order. Only data types, or functions by cases, may cite each other in a cycle.
#[derive(Default, Hash)]
pub struct Module {
    pub(crate) path: Path,
    pub(crate) has_level: bool,
    /// The type of the instance that its definitions take.
    pub(crate) instance: Option<(Path, String)>,
    /// `mod NAME {𝓁 ≥ floor} where`. Only a piece has one.
    pub(crate) floor: u32,
    /// Its definitions have further levels, and each takes the logic's as one of its own.
    pub(crate) has_no_line: bool,
    /// In such a piece, the items that it cites of the pieces below it, each with antt's name for its piece.
    pub(crate) below: BTreeMap<String, String>,
    /// Of each cited item that has further levels.
    pub(crate) cited_floors: BTreeMap<(Path, String), Floor>,
    pub(crate) greater_number: Option<(Path, String)>,
    /// The imports that an author wrote.
    pub(crate) authors: BTreeSet<Path>,
    /// Those that are read from folders.
    pub(crate) folders: BTreeSet<Path>,
    /// Those that are generated in the same project, and have few items.
    pub(crate) small: BTreeSet<Path>,
    signature: Signature,
    /// Each module that this one mentions, with antt's own name for it.
    pub(crate) imports: BTreeMap<Path, String>,
    /// The modules whose items are in scope in snippets.
    pub(crate) opened: Vec<Path>,
    /// The modules that snippets may name.
    pub(crate) used: Vec<Path>,
    /// Other modules' items that this one exports too.
    pub(crate) passed_on: BTreeSet<(Path, String)>,
    /// Those of them that take no level. Their own module may take none either.
    pub(crate) passed_on_with_no_level: BTreeSet<String>,
    /// Other modules' items that each of this one's bodies sees through.
    pub(crate) unfolded: Vec<(Path, String)>,
    /// The names that the snippet with each location id gets from no opened module.
    pub(crate) withheld: BTreeSet<(u32, String)>,
    pub(crate) authors_imports: Arc<Imports>,
    pub(crate) definitions: Vec<Definition>,
    /// Whether one of the parts that it was built from was repeated or missing.
    pub(crate) has_wrong_parts: bool,
    pub(crate) nodes: Shared<Term>,
    pub(crate) citations: Shared<Citation>,
}

impl Module {
    /// Gives the module a level parameter `𝓁`. Built terms pass it on, and snippets have to write it.
    pub fn take_level(&mut self) {
        self.has_level = true;
    }

    /// Gives each definition that takes the level an instance of this type too, unless its signature
    /// leaves that out. antt passes it on, in built terms and in snippets.
    pub fn take_instance(&mut self, module: Path, item: &str) {
        self.imports.entry(module.clone()).or_default();
        self.instance = Some((module, item.to_string()));
    }

    /// Puts the items that `module` exports in scope in every snippet. The module has to be trusted,
    /// since a name in scope can change how any text is read.
    pub fn open(&mut self, module: Path) {
        self.imports.entry(module.clone()).or_default();
        self.opened.push(module);
    }

    /// Lets every snippet write `c.item` for an item of the module `a.b.c`. No item comes into scope.
    ///
    /// So in a pattern, an item without its `c.` is a variable and matches anything. That is usually
    /// refused for a constructor or a `pattern abbrev`. A renamed constructor or a plain definition is
    /// refused only if its name is in capitals.
    pub fn use_module(&mut self, module: Path) {
        self.imports.entry(module.clone()).or_default();
        self.used.push(module);
    }

    /// Exports another module's item too, so that an interface with this module also has that item.
    /// It can't define that name too. If it has a level, it passes the item on at that level.
    pub fn pass_on(&mut self, module: Path, item: &str) {
        self.imports.entry(module.clone()).or_default();
        self.passed_on.insert((module, item.to_string()));
    }

    /// Gives every function of this module the line `unfolding item`. antt refuses that unless the
    /// item is `unfoldable`.
    pub fn unfold(&mut self, module: Path, item: &str) {
        self.imports.entry(module.clone()).or_default();
        self.unfolded.push((module, item.to_string()));
    }

    /// Keeps an opened module's item of this name out of one snippet's scope.
    pub fn withhold(&mut self, location_id: u32, name: &str) {
        self.withheld.insert((location_id, name.to_string()));
    }

    /// The definitions that follow have this signature.
    pub fn set_signature(&mut self, signature: Signature) {
        if !signature.further.is_empty() {
            self.imports.entry(numbers_module()).or_default();
        }
        self.signature = signature;
    }

    pub fn define(&mut self, name: &str, ty: Term, body: Term, opaque: bool, location_id: u32) {
        let mut terms = Packer::of(self);
        terms.push_whole(ty);
        terms.push_whole(body);
        self.define_sent(name, &mut terms, opaque, location_id);
    }

    /// The same, with the two terms that were sent.
    pub fn define_sent(&mut self, name: &str, terms: &mut Packer, opaque: bool, location_id: u32) {
        let (ty, body, cited) = terms.take_pair();
        let (mut snippets, mut numbered, mut names_levels) = (Vec::new(), BTreeSet::new(), false);
        for term in [&body, &ty] {
            self.collect(term, (&mut snippets, &mut numbered, &mut names_levels));
        }
        for same_module in cited.chunk_by(|a, b| a.0 == b.0) {
            self.import(&same_module[0].0);
        }
        for snippet in &snippets {
            Arc::make_mut(&mut self.authors_imports).add_snippet(snippet.location_id);
        }
        self.definitions.push(Definition {
            name: name.to_string(),
            ty,
            body,
            opaque,
            location_id,
            signature: self.signature.clone(),
            names_levels: names_levels || !snippets.is_empty() || !numbered.is_empty(),
            numbered,
            numbers: BTreeMap::new(),
            cited: cited.into(),
            snippets,
            sum_of_terms: OnceLock::new(),
        });
    }

    /// Does most of the work of hashing it now, on this thread.
    pub(crate) fn sum_terms(&self) {
        for definition in &self.definitions {
            definition.sum_of_terms();
        }
    }

    /// An empty module that shares this one's copies of nodes and citations.
    pub(crate) fn new_part(&self) -> Module {
        Module {
            nodes: self.nodes.clone(),
            citations: self.citations.clone(),
            ..Module::default()
        }
    }

    /// As if it had been given the part's signatures and definitions, with `offset` added to their location ids.
    pub(crate) fn add_part(&mut self, part: Module, offset: u32) {
        for import in part.imports.into_keys() {
            self.imports.entry(import).or_default();
        }
        for mut definition in part.definitions {
            definition.shift_locations(offset);
            for snippet in &definition.snippets {
                Arc::make_mut(&mut self.authors_imports).add_snippet(snippet.location_id);
            }
            self.signature = definition.signature.clone();
            self.definitions.push(definition);
        }
    }

    /// Notes a term's snippets, from last to first, and what it says of levels and tactics.
    fn collect(
        &mut self,
        term: &Packed,
        (snippets, numbered, names_levels): (&mut Vec<Snippet>, &mut BTreeSet<u32>, &mut bool),
    ) {
        let mut has_snippets = false;
        for node in term.nodes() {
            match node {
                Term::Snippet(_) => has_snippets = true,
                Term::UniverseAt(level) => *names_levels |= !level.above_further.is_empty(),
                Term::LevelNumber(level) => numbered.extend(level.above_further.keys()),
                Term::Tactic(..) => {
                    self.import(&tactics_module());
                    self.import(&arithmetic_module());
                }
                Term::Global(..)
                | Term::GlobalAt(..)
                | Term::Local(_)
                | Term::Innermost(_)
                | Term::Variable(_)
                | Term::Number(_)
                | Term::Apply(..)
                | Term::Lambda(..)
                | Term::Pi(..)
                | Term::Let(..)
                | Term::LetInstance(..)
                | Term::RecordType(_)
                | Term::Telescope(_)
                | Term::Record(_)
                | Term::Project(..)
                | Term::Pair(..)
                | Term::OrElse(..)
                | Term::Cases(..)
                | Term::Universe(_)
                | Term::UniverseAboveLevel(_)
                | Term::UniverseOfBody
                | Term::OwnUniverse
                | Term::UniverseAboveBothLevels
                | Term::InstancePi(..)
                | Term::Opened(_)
                | Term::Data(_)
                | Term::Declared(_)
                | Term::Missing => {}
            }
        }

        if has_snippets {
            snippets.extend(term.preorder().rev().filter_map(|node| match node {
                Term::Snippet(snippet) => Some(snippet.clone()),
                _ => None,
            }));
        }
    }

    fn import(&mut self, module: &Path) {
        if !self.imports.contains_key(module) {
            self.imports.insert(module.clone(), String::new());
        }
    }

    pub fn fingerprint(&self) -> Fingerprint {
        Fingerprint(self.contents().sha256())
    }

    fn contents(&self) -> Bytes {
        let mut contents = Bytes::default();
        self.hash(&mut contents);
        contents
    }

    /// Puts the module at `path` in a project.
    pub(crate) fn place(&mut self, path: &Path, module_name: impl Fn(&Path) -> String) {
        self.path = path.clone();
        self.imports.remove(path);
        for (import, name) in &mut self.imports {
            *name = module_name(import);
        }
    }

    /// Returns a module in which a definition has the same scope as in this one, but for `below`,
    /// `cited_floors`, `withheld` and `authors_imports`, which are left empty.
    pub(crate) fn with_no_items(&self) -> Module {
        Module {
            path: self.path.clone(),
            has_level: self.has_level,
            instance: self.instance.clone(),
            floor: self.floor,
            has_no_line: self.has_no_line,
            below: BTreeMap::new(),
            cited_floors: BTreeMap::new(),
            greater_number: self.greater_number.clone(),
            authors: self.authors.clone(),
            folders: self.folders.clone(),
            small: self.small.clone(),
            signature: Signature::default(),
            imports: self.imports.clone(),
            opened: self.opened.clone(),
            used: self.used.clone(),
            passed_on: BTreeSet::new(),
            passed_on_with_no_level: BTreeSet::new(),
            unfolded: self.unfolded.clone(),
            withheld: BTreeSet::new(),
            authors_imports: Arc::default(),
            definitions: Vec::new(),
            has_wrong_parts: false,
            nodes: Shared::default(),
            citations: Shared::default(),
        }
    }

    /// Whether any definition is under a `mod NAME {𝓁} where` line.
    pub(crate) fn has_line(&self) -> bool {
        let mut all = self.definitions.iter();
        self.has_level && !self.has_no_line && all.any(|it| !it.signature.has_no_level)
    }

    pub(crate) fn passes_level_to(&self, passed_on: &str) -> bool {
        self.has_level && !self.passed_on_with_no_level.contains(passed_on)
    }

    pub(crate) fn is_generated(&self, import: &Path) -> bool {
        !self.authors.contains(import) && !self.folders.contains(import)
    }

    pub(crate) fn item_count(&self) -> usize {
        let own = self.definitions.iter().flat_map(Definition::names);
        own.count() + self.passed_on.len()
    }

    /// In sorted order, which is how antt numbers them.
    pub(crate) fn snippets(&self) -> Vec<&Snippet> {
        let all = self.definitions.iter().flat_map(|it| &it.snippets);
        let all = all.chain(self.authors_imports.terms());
        BTreeSet::from_iter(all).into_iter().collect()
    }

    /// The indices of the definitions that declare each name. Constructors may share one.
    pub(crate) fn by_name(&self) -> HashMap<&String, Vec<usize>, FixedState> {
        let mut by_name = HashMap::<_, Vec<usize>, _>::default();
        for (index, definition) in self.definitions.iter().enumerate() {
            for name in definition.names() {
                by_name.entry(name).or_default().push(index);
            }
        }
        by_name
    }

    /// Groups the definitions that cite each other, and puts each group after those that it cites.
    pub(crate) fn groups(&self, threads: usize) -> Vec<Vec<&Definition>> {
        let by_name = self.by_name();
        let cited_by = |definition: &Definition| {
            let own = definition.cited_in(&self.path);
            Vec::from_iter(own.filter_map(|item| by_name.get(item)).flatten().copied())
        };
        let edges = threads::map(&self.definitions, threads, cited_by);

        let members = |cycle: Vec<usize>| {
            cycle
                .iter()
                .map(|&index| &self.definitions[index])
                .collect()
        };
        cycles_in_order(&edges).into_iter().map(members).collect()
    }

    /// antt reads a passed-on item as a path, and a definition beside it could take its place.
    pub(crate) fn passes_on_only_names(&self) -> bool {
        if self.passed_on.is_empty() {
            return true;
        }
        let is_name = |item: &str| !item.contains('.') && Name::of_canonical(item).is_ok();
        let own = BTreeSet::from_iter(self.definitions.iter().flat_map(Definition::names));
        self.passed_on
            .iter()
            .all(|(_, item)| is_name(item) && !own.contains(item))
    }

    /// antt takes the module from its cache unless this changes. `roots` stands for how the project's
    /// paths begin, which decides what a snippet may say.
    pub(crate) fn identity(&self, roots: &Sum) -> String {
        let mut contents = self.contents();
        if self.definitions.iter().any(|it| !it.snippets.is_empty()) {
            roots.digest.hash(&mut contents);
        }
        contents.sha256()
    }

    /// Returns what antt needs to know before it asks for the definitions, with more `use` lines.
    pub(crate) fn header(&self, mut uses: Vec<BuiltUse>) -> BuiltModule {
        let stretch = |snippet: &Snippet| Stretch {
            bytes: snippet.text.clone(),
            column: snippet.column,
            handle: Handle(snippet.location_id),
        };
        let import = |name: &String| {
            let mut paths = self.imports.iter().filter(|(_, it)| *it == name);
            let written = paths.find_map(|(path, _)| self.authors_imports.location_id(path));
            BuiltImport::new(name, Handle(written.unwrap_or(NO_LOCATION)))
        };

        let pass_on = |(module, item): &(Path, String)| {
            let module = self.imports.get(module)?;
            let applied = (module.split('.').count() as _, level_of_the_line());
            Some(BuiltUse {
                applied: self.passes_level_to(item).then_some(applied),
                ..pub_use(module, item)
            })
        };
        uses.extend(self.passed_on.iter().filter_map(pass_on));
        let imports = BTreeSet::from_iter(self.imports.values().chain(self.below.values()));

        let sums = self.definitions.iter().map(Definition::sum_of_terms);

        BuiltModule {
            uses,
            stretches: self.snippets().into_iter().map(stretch).collect(),
            imports: imports.into_iter().map(import).collect(),
            work: sums.map(|it| it.length).sum(),
            ..BuiltModule::default()
        }
    }
}

pub(crate) fn level_of_the_line() -> Passes {
    Passes::new(vec![Some(Level::param(LevelParam(0), 0))])
}

/// `module` is antt's own name for one.
pub(crate) fn pub_use(module: &str, item: &str) -> BuiltUse {
    let path = format!("{module}.«{item}»");
    BuiltUse::new(path, None, true, false, Handle(NO_LOCATION)).of_form(LeafForm::Item)
}

pub(crate) fn numbers_module() -> Path {
    Path::new(["Prim", "Native", "Nat"].map(String::from).into())
}

pub(crate) fn tactics_module() -> Path {
    Path::new(vec!["Prim".to_string()])
}

/// It has `arith`, the lemmas that some tactics build their proofs from.
pub(crate) fn arithmetic_module() -> Path {
    Path::new(["Prim", "Native", "Nat", "Arith"].map(String::from).into())
}

/// The SHA-256 of all that a module holds.
pub struct Fingerprint(String);

impl Fingerprint {
    /// One of its four words.
    pub fn word(&self, index: usize) -> u64 {
        let text = self.0.trim_start_matches("sha256:");
        let digits = text.chars().filter_map(|digit| digit.to_digit(16));
        let word = digits.skip(16 * index).take(16);
        word.fold(0, |bits, digit| bits << 4 | u64::from(digit))
    }
}

/// Keeps all that is hashed into it.
#[derive(Default)]
pub(crate) struct Bytes(Vec<u8>);

/// The SHA-256 of some bytes, and how many they are.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sum {
    digest: [u8; 32],
    length: usize,
}

impl Sum {
    pub(crate) fn of(value: &impl Hash) -> Sum {
        let mut bytes = Bytes::default();
        value.hash(&mut bytes);
        bytes.sum()
    }
}

impl Bytes {
    pub(crate) fn sha256(&self) -> String {
        sha256(&self.0)
    }

    fn sum(&self) -> Sum {
        let mut hasher = Sha256::new();
        hasher.bytes(&self.0);
        Sum {
            digest: hasher.finish().0,
            length: self.0.len(),
        }
    }
}

impl Hasher for Bytes {
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    /// The last 64 bits of their SHA-256.
    fn finish(&self) -> u64 {
        let last = self.sum().digest.into_iter().skip(24);
        last.fold(0, |bits, byte| bits << 8 | u64::from(byte))
    }
}
