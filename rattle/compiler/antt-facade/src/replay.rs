// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Replays a generated module into antt's builder.

mod citing;
mod importing;
mod matching;
mod terms;

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

use antt_elab::ast::BinderKind;
use antt_elab::ast::GlobalId;
use antt_elab::ast::Passes;
use antt_elab::build::ArgPat;
use antt_elab::build::Bind;
use antt_elab::build::Group;
use antt_elab::build::Level;
use antt_elab::build::Lhs;
use antt_elab::build::Node;
use antt_elab::build::Pat;
use antt_elab::build::PatHead;
use antt_elab::build::Var;
use antt_elab::build::mutual;
use antt_elab::names::Name;
use antt_elab::names::NameRef;
use antt_elab::names::NameTable;
use antt_elab::plugin::Filling;
use antt_elab::plugin::Refusal;
use antt_elab::session::entry::Built;
use antt_elab::session::entry::Declared;
use antt_elab::session::entry::DeclaredKind;
use antt_elab::session::entry::GuestBrings;
use antt_elab::session::entry::GuestScope;
use antt_elab::session::entry::GuestUse;
use antt_elab::span::Handle;
use antt_elab::span::Span;
use antt_terms::store::FixedState;

use self::citing::Found;
use self::citing::fixed_levels;
use crate::HOST;
use crate::levels::Signature;
use crate::library::Roots;
use crate::module::Definition;
use crate::module::Module;
use crate::packed::Subterm;
use crate::project::Path;
use crate::report::NO_LOCATION;
use crate::term::Snippet;
use crate::term::Term;

/// What messages call a module's level parameter.
const LEVEL: &str = "𝓁";

/// What messages call a module's instance.
const INSTANCE: &str = "this_target";

/// What messages call a variable that is bound by `_`.
const UNNAMED: &str = "unnamed-variable";

/// The tactics that a snippet can call.
const PROVERS: [&str; 2] = ["cc", "omega"];

static NO_LEVELS: LazyLock<Signature> = LazyLock::new(Signature::default);

pub(crate) fn replay<'t>(
    module: &Module,
    roots: &Roots,
    filling: Filling<'_, 't>,
    names: NameTable<'_, 't>,
) -> Result<(), Refusal> {
    let mut replay = Replay {
        module,
        roots,
        snippets: module.snippets(),
        filling,
        names,
        scope: GuestScope {
            tactics_refused: choosing_tactics(),
            ..GuestScope::default()
        },
        generics: Vec::new(),
        large_uses: Vec::new(),
        defined: BTreeMap::new(),
        found: HashMap::default(),
        cycle: BTreeMap::new(),
        line: None,
        block: None,
        signature: &NO_LEVELS,
        numbers: BTreeMap::new(),
        texts_with_cases: Vec::new(),
    };

    if module.has_level && !module.has_no_line {
        replay.take_level()?;
    }
    if let Some((from, item)) = &module.instance {
        replay.take_instance(from, item)?;
    }
    for opened in &module.opened {
        replay.open(opened)?;
    }
    for named in &module.used {
        replay.use_module(named)?;
    }

    // antt can't go back under the module's line or into its block, and what is outside cites nothing inside.
    let mut cycles = module.groups(1);
    cycles.sort_by_key(|cycle| {
        let first = cycle.first().map(|it| &it.signature);
        first.map(|it| (!it.has_no_level, !it.has_no_instance))
    });
    for cycle in cycles {
        replay.submit(&cycle)?;
    }
    Ok(())
}

/// A definition's name and its constructors', each with its spelling.
struct Declaring<'m, 't> {
    own: (&'m str, Declared<'t>),
    constructors: Vec<(&'m str, Declared<'t>)>,
}

impl<'m, 't> Declaring<'m, 't> {
    fn name(&self) -> NameRef<'t> {
        self.own.1.name
    }

    fn all(&self) -> impl Iterator<Item = &(&'m str, Declared<'t>)> {
        [&self.own].into_iter().chain(&self.constructors)
    }
}

struct Replay<'m, 'e, 's, 't> {
    module: &'m Module,
    roots: &'m Roots,
    snippets: Vec<&'m Snippet>,
    filling: Filling<'e, 't>,
    names: NameTable<'s, 't>,
    /// The opened modules' names and the enclosing binders.
    scope: GuestScope<'t>,
    /// The group's variables that are generics, each with its identity.
    generics: Vec<(Var<'t>, String)>,
    /// The generated modules among those in scope, but for the small ones.
    large_uses: Vec<GuestUse>,
    /// This module's items so far. Constructors may share a name.
    defined: BTreeMap<&'m str, Vec<GlobalId>>,
    /// What the module's nodes cite, by their addresses.
    found: HashMap<*const Term, Rc<Found<'m>>, FixedState>,
    /// The definitions that are being built.
    cycle: BTreeMap<&'m str, NameRef<'t>>,
    /// The module's level, and its `mod NAME {𝓁} where` header.
    line: Option<(NameRef<'t>, antt_elab::build::Module<'t>)>,
    /// The `mod _ ⦃..⦄` block that binds the module's instance.
    block: Option<antt_elab::build::Module<'t>>,
    /// Of the definition that is being built.
    signature: &'m Signature,
    /// The variables for its levels' numbers, which no index counts.
    numbers: BTreeMap<u32, Var<'t>>,
    /// Where the authors' text with cases lies that the group has so far.
    texts_with_cases: Vec<Span>,
}

impl<'m, 't> Replay<'m, '_, '_, 't> {
    /// antt's name for another module.
    fn import(&mut self, module: &Path) -> Result<&'m str, Refusal> {
        let at = self.names.place(Handle(NO_LOCATION));
        let found = self.module.imports.get(module).map(String::as_str);
        found.ok_or_else(|| Refusal::new(at, format!("`{module}` can't import itself")))
    }

    fn open(&mut self, module: &Path) -> Result<(), Refusal> {
        let import = self.import(module)?;
        let Some(Ok(exports)) = self.filling.import(import).cloned() else {
            let at = self.names.place(Handle(NO_LOCATION));
            return Err(Refusal::new(at, format!("can't import `{module}`")));
        };

        for mut item in exports.names.iter().cloned() {
            item.passes = fixed_levels(&item.passes).at((1, 0), &Passes::default());
            self.scope.globals.push(item);
        }
        Ok(())
    }

    fn use_module(&mut self, module: &Path) -> Result<(), Refusal> {
        let at = self.names.place(Handle(NO_LOCATION));
        let path = module
            .names()
            .iter()
            .map(|part| name(part, at))
            .collect::<Result<_, _>>()?;

        let brings = GuestBrings::Module { rename: None };
        let line = GuestUse::new(path, false, brings);

        self.import(module)?;
        if self.module.is_generated(module) && !self.module.small.contains(module) {
            self.large_uses.push(line.clone());
        }
        self.scope.uses.push(line);
        Ok(())
    }

    fn submit(&mut self, cycle: &[&'m Definition]) -> Result<(), Refusal> {
        let mut declared = Vec::new();
        for definition in cycle {
            declared.push(self.declare(definition)?);
        }
        self.cycle = declared
            .iter()
            .map(|names| (names.own.0, names.name()))
            .collect();

        self.texts_with_cases.clear();
        let block = self.block(cycle, &declared).and_then(|built| {
            self.check_matches(&built, &self.texts_with_cases)?;
            Ok(built)
        });
        let minted = match block {
            Ok(built) => self.filling.submit_ahead(&self.names, &built).minted,
            Err(refusal) => {
                let names = declared.iter().flat_map(Declaring::all);
                let names = Vec::from_iter(names.map(|(_, it)| it.clone()));
                self.filling
                    .submit_refused(&self.names, &names, refusal.into())
                    .minted
            }
        };

        for (spelling, it) in declared.iter().flat_map(Declaring::all) {
            let ids = minted
                .iter()
                .filter(|(name, _)| *name == it.name)
                .map(|(_, id)| id);
            self.defined.entry(spelling).or_default().extend(ids);
        }
        Ok(())
    }

    fn declare(&mut self, definition: &'m Definition) -> Result<Declaring<'m, 't>, Refusal> {
        let at = self.names.place(Handle(definition.location_id));
        let kind = match definition.body.after_lambdas() {
            Some(Term::Data(_)) => DeclaredKind::Sort,
            Some(Term::Declared(_)) => DeclaredKind::Record,
            _ => DeclaredKind::Def,
        };

        let mut declare = |spelling: &'m String, kind| -> Result<_, Refusal> {
            let declared = Declared {
                name: self.names.given(&name(spelling, at)?, HOST, at)?,
                kind,
                private: false,
                fixity: None,
            };
            Ok((spelling.as_str(), declared))
        };
        Ok(Declaring {
            own: declare(&definition.name, kind)?,
            constructors: definition
                .constructors()
                .map(|name| declare(name, DeclaredKind::Con))
                .collect::<Result<_, _>>()?,
        })
    }

    fn block(
        &mut self,
        cycle: &[&'m Definition],
        declared: &[Declaring<'m, 't>],
    ) -> Result<Built<'t>, Refusal> {
        let mut members = Vec::new();
        for (definition, names) in cycle.iter().zip(declared) {
            members.push(self.definition(definition, names)?);
        }

        match <[_; 1]>::try_from(members) {
            Ok([only]) => Ok(only),
            Err(members) => Ok(mutual(&[], members, false)?),
        }
    }

    fn definition(
        &mut self,
        definition: &'m Definition,
        names: &Declaring<'m, 't>,
    ) -> Result<Built<'t>, Refusal> {
        let at = self.names.place(Handle(definition.location_id));
        let (ty, body) = (definition.ty.tree(), definition.body.tree());
        let (written_type, whole_body) = (ty.root(), body.root());
        let (binders, body) = whole_body.without_lambdas();
        let own = match (written_type.codomain().node(), body.codomain().node()) {
            (Term::UniverseAboveBothLevels, _) | (_, Term::OwnUniverse) => {
                Some(self.names.given(&name("κ", at)?, HOST, at)?)
            }
            _ => None,
        };
        self.signature = &definition.signature;
        let mut group = self.new_group(own, at)?;

        if let Term::Data(constructors) = body.node() {
            let (parameters, sort) =
                self.parameters(&mut group, definition, written_type, &binders, at)?;
            for ((_, ty), (_, constructor)) in body.fields(constructors).zip(&names.constructors) {
                let ty = self.term(&mut group, ty, at)?;
                group.constructor_decl(&[constructor.name], ty);
            }
            return Ok(group.data(names.name(), parameters, sort)?);
        }

        if let Term::Declared(fields) = body.node() {
            let (parameters, sort) =
                self.parameters(&mut group, definition, written_type, &binders, at)?;
            for (field, ty) in body.fields(fields) {
                self.field(&mut group, field, ty, at)?;
            }
            return Ok(group.record(names.name(), parameters, sort)?);
        }

        let numbers = self.bind_numbers(&mut group, definition, at)?;
        let mut ty = self.term(&mut group, written_type, at)?;
        if !numbers.is_empty() {
            ty = group.pi(numbers, ty, at);
        }
        if definition.opaque {
            group.set_abstract();
        }
        for (module, item) in &self.module.unfolded {
            let (id, _) = self.find(module, item, at)?;
            group.unfold(id, at);
        }
        // antt refuses this in a `mutual` block.
        if self.cycle.len() == 1 {
            group.no_unfolding_help();
        }

        let mut cited = definition.cited_in(&self.module.path);
        match body.node() {
            // antt finds a recursion's measure only in a clause's patterns.
            Term::Cases(module, cases) if cited.any(|it| self.cycle.contains_key(&**it)) => {
                for case in body.fields(cases) {
                    let numbers = self.number_patterns(definition, at)?;
                    self.clause(&mut group, numbers, &binders, module, case, at)?;
                }
            }
            _ if !definition.numbers.is_empty() => {
                let (pats, head_parts) = (self.number_patterns(definition, at)?, vec![at]);
                let body = self.term(&mut group, whole_body, at)?;
                group.clause(Lhs::Patterns { pats, head_parts }, body, Vec::new(), at);
            }
            _ => {
                let body = self.term(&mut group, whole_body, at)?;
                group.clause(Lhs::Alias, body, Vec::new(), at);
            }
        }
        Ok(group.function(names.name(), ty)?)
    }

    fn clause(
        &mut self,
        group: &mut Group<'t>,
        mut pats: Vec<ArgPat<'t>>,
        parameters: &[&str],
        module: &Path,
        (constructor, term): (&str, Subterm<'_>),
        at: Span,
    ) -> Result<(), Refusal> {
        let (outer, (binders, body)) = (self.scope.locals.len(), term.without_lambdas());
        pats.extend(self.patterns(parameters, at)?);
        let fields = self.patterns(&binders, at)?;

        let con = PatHead::Con(self.find(module, constructor, at)?.1);
        pats.push(ArgPat::explicit(group.pat_con(con, fields, at)));

        let (body, head_parts) = (self.term(group, body, at)?, vec![at]);
        group.clause(Lhs::Patterns { pats, head_parts }, body, Vec::new(), at);
        self.scope.locals.truncate(outer);
        Ok(())
    }

    fn patterns(&mut self, binders: &[&str], at: Span) -> Result<Vec<ArgPat<'t>>, Refusal> {
        let each = |binder: &&str| Ok(ArgPat::explicit(Pat::var(self.bind(binder, at)?)));
        binders.iter().map(each).collect()
    }

    fn take_instance(&mut self, module: &Path, item: &str) -> Result<(), Refusal> {
        let at = self.names.place(Handle(NO_LOCATION));
        let (class, _) = self.find(module, item, at)?;

        let mut header = self.filling.builder().module_group(&[]);
        let parameter = Bind::Named {
            ty: header.global(class, at),
            name: Var::given(&mut self.names, &name(INSTANCE, at)?, HOST, at)?,
            kind: BinderKind::Instance,
        };
        self.block = Some(header.module_header(vec![parameter], at)?);
        Ok(())
    }

    /// Starts the module with `mod NAME {𝓁} where`.
    fn take_level(&mut self) -> Result<(), Refusal> {
        let at = self.names.place(Handle(NO_LOCATION));
        let spelling = name(LEVEL, at)?;
        let level = self.names.given(&spelling, HOST, at)?;

        let mut header = self.filling.builder().module_line(&[level]);
        if self.module.floor > 0 {
            header.level_at_least(0, Level::num(self.module.floor), at);
        }
        let line = header.module_header(Vec::new(), at)?;
        self.line = Some((level, line));
        Ok(())
    }

    /// Takes a Π off a declaration's type for each of its λs, and leaves their variables in scope.
    /// Unnamed instances may come before those.
    fn parameters(
        &mut self,
        group: &mut Group<'t>,
        definition: &Definition,
        mut ty: Subterm<'_>,
        binders: &[&str],
        at: Span,
    ) -> Result<(Vec<Bind<'t>>, Node), Refusal> {
        let mut parameters = self.bind_numbers(group, definition, at)?;
        while let Term::InstancePi(binder, ..) = ty.node()
            && binder.is_empty()
        {
            parameters.push(Bind::Named {
                ty: self.term(group, ty.first_child(), at)?,
                name: self.bind(&format!("instance-{}", parameters.len()), at)?,
                kind: BinderKind::Instance,
            });
            self.scope.locals.pop();
            ty = ty.second_child();
        }

        for binder in binders {
            if !matches!(ty.node(), Term::Pi(name, ..) if name == binder) {
                let message = format!("a declaration's type lacks `{binder}`");
                return Err(Refusal::new(at, message));
            }
            parameters.push(Bind::Named {
                ty: self.term(group, ty.first_child(), at)?,
                name: self.bind(binder, at)?,
                kind: BinderKind::Explicit,
            });
            ty = ty.second_child();
        }
        Ok((parameters, self.term(group, ty, at)?))
    }

    /// Adds a field to a declared record, and leaves it in scope.
    fn field(
        &mut self,
        group: &mut Group<'t>,
        field: &str,
        ty: Subterm<'_>,
        at: Span,
    ) -> Result<(), Refusal> {
        let (ty, is_opened) = match ty.node() {
            Term::Opened(_) => (ty.first_child(), true),
            _ => (ty, false),
        };

        let ty = self.term(group, ty, at)?;
        group.field_decl(self.bind(field, at)?, ty, None);
        if is_opened {
            group.last_field_is_opened(true);
        }
        Ok(())
    }

    /// Puts a new variable in scope. A generic's identity follows its name after a dot, which no name has.
    fn bind(&mut self, binder: &str, at: Span) -> Result<Var<'t>, Refusal> {
        let (binder, identity) = binder.split_once('.').unwrap_or((binder, ""));
        let spelling = if binder == "_" { UNNAMED } else { binder };
        let name = name(spelling, at)?;

        let var = Var::given(&mut self.names, &name, HOST, at)?;
        self.scope.locals.push((name, var));
        if !identity.is_empty() {
            self.generics.push((var, identity.to_string()));
        }
        Ok(var)
    }
}

fn name(spelling: &str, at: Span) -> Result<Name, Refusal> {
    Name::of_canonical(spelling).map_err(|error| error.at(at).into())
}

/// A snippet can't call these by any name or path, since `search i` would pass for a call and mean
/// whatever it found. A tactic that antt gains is among them until it is listed here.
fn choosing_tactics() -> Vec<Name> {
    let forms = ["cap", "first_of", "V", "vin", "vproj", "in_s", "out_s"];

    antt_elab::session::prim_tactics()
        .filter(|(name, _)| !forms.contains(name) && !PROVERS.contains(name))
        .filter_map(|(name, _)| Name::atom(name).ok())
        .collect()
}
