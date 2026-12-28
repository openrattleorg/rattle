// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Replays one term.

use antt_elab::ast::BinderKind;
use antt_elab::ast::GlobalId;
use antt_elab::build::ArgPat;
use antt_elab::build::Argument;
use antt_elab::build::Bind;
use antt_elab::build::Case;
use antt_elab::build::Group;
use antt_elab::build::LamBind;
use antt_elab::build::Let;
use antt_elab::build::LetBind;
use antt_elab::build::Level;
use antt_elab::build::Node;
use antt_elab::build::PatHead;
use antt_elab::build::Var;
use antt_elab::names::Name;
use antt_elab::names::NameRef;
use antt_elab::plugin::Refusal;
use antt_elab::scope::GlobalKind;
use antt_elab::scope::Import;
use antt_elab::session::entry::GuestUse;
use antt_elab::span::Handle;
use antt_elab::span::Span;
use antt_elab::tactic::Place;
use antt_elab::tactic::Shape;
use antt_elab::tactic::shape_with;

use super::Replay;
use super::UNNAMED;
use super::name;
use crate::HOST;
use crate::levels::Levels;
use crate::module::arithmetic_module;
use crate::module::tactics_module;
use crate::outline::unescaped;
use crate::packed::Named;
use crate::packed::Subterm;
use crate::positions::has_dollar_pattern;
use crate::project::Path;
use crate::term::Snippet;
use crate::term::Term;

/// What comes next in building a term.
enum Step<'a, 't> {
    Needs(Waiting<'a, 't>, Subterm<'a>),
    /// The term stands for another.
    Is(Subterm<'a>),
    Built(Node),
}

/// A term that waits for the child that the variant names. It holds the earlier children as nodes
/// and the later ones as terms.
enum Waiting<'a, 't> {
    Function(Subterm<'a>),
    Argument(Node),
    LambdaBody(Var<'t>),
    Domain(&'a str, BinderKind, Subterm<'a>),
    /// With the number of variables in scope outside the Π.
    Codomain(Bind<'t>, usize),
    LetValue(&'a str, fn(Var<'t>) -> LetBind<'t>, Subterm<'a>),
    LetBody(LetBind<'t>, Node),
    /// The last part says whether it is a telescope.
    FieldType(Vec<(Var<'t>, Node)>, Name, Var<'t>, Named<'a>, bool),
    FieldValue(Vec<(NameRef<'t>, Node)>, NameRef<'t>, Named<'a>),
    Projected(&'a str),
    /// With its constructor, its patterns, and the number of variables in scope outside it.
    CaseBody(Cases<'a, 't>, PatHead<'t>, Vec<ArgPat<'t>>, usize),
    Listed(Tactic<'a>, Vec<Node>, Named<'a>),
    First(Subterm<'a>),
    Second(Node),
}

struct Cases<'a, 't> {
    module: &'a Path,
    built: Vec<Case<'t>>,
    rest: Named<'a>,
}

struct Tactic<'a> {
    name: &'a str,
    id: GlobalId,
    shapes: &'static [Shape],
    /// Whether it builds its proofs from a set of lemmas.
    has_set: bool,
}

impl<'t> Replay<'_, '_, '_, 't> {
    /// After a refusal the scope is stale, until the next group.
    pub(super) fn term(
        &mut self,
        group: &mut Group<'t>,
        term: Subterm<'_>,
        at: Span,
    ) -> Result<Node, Refusal> {
        let mut waiting = Vec::new();
        let mut step = self.enter(group, term, at)?;
        loop {
            step = match step {
                Step::Needs(parent, child) => {
                    waiting.push(parent);
                    self.enter(group, child, at)?
                }
                Step::Is(other) => self.enter(group, other, at)?,
                Step::Built(node) => match waiting.pop() {
                    Some(parent) => self.resume(group, parent, node, at)?,
                    None => return Ok(node),
                },
            };
        }
    }

    fn enter<'a>(
        &mut self,
        group: &mut Group<'t>,
        term: Subterm<'a>,
        at: Span,
    ) -> Result<Step<'a, 't>, Refusal> {
        let refuse = |message| Err(Refusal::new(at, message));
        let (node, first) = (term.node(), term.first_child());
        Ok(match node {
            Term::Global(module, item) => {
                Step::Built(self.global_at(group, node, (module, item), None, at)?)
            }
            Term::GlobalAt(module, item, Levels(written)) => {
                Step::Built(self.global_at(group, node, (module, item), Some(written), at)?)
            }
            Term::LevelNumber(level) => Step::Built(self.level_number(group, level, at)?),
            Term::UniverseAt(level) => {
                let level = self.level(group, level, at)?;
                Step::Built(group.universe(level, at))
            }
            Term::Innermost(index) => match self.scope.locals.iter().nth_back(*index) {
                Some((_, var)) => Step::Built(group.local(*var, at)),
                None => return refuse(format!("variable {index} isn't bound")),
            },
            Term::Local(level) => match self.scope.locals.get(*level) {
                Some((_, var)) => Step::Built(group.local(*var, at)),
                None => return refuse(format!("variable {level} isn't bound")),
            },
            Term::Variable(spelling) => {
                let wanted = name(spelling, at)?;
                match self.scope.locals.iter().rfind(|(name, _)| *name == wanted) {
                    Some((_, var)) => Step::Built(group.local(*var, at)),
                    None => return refuse(format!("`{spelling}` isn't bound")),
                }
            }
            Term::Number(number) => Step::Built(group.numeral_of(*number, at)),
            Term::Apply(..) => Step::Needs(Waiting::Function(term.second_child()), first),
            Term::Lambda(binder, _) => {
                Step::Needs(Waiting::LambdaBody(self.bind(binder, at)?), first)
            }
            Term::Pi(binder, ..) => Step::Needs(
                Waiting::Domain(binder, BinderKind::Explicit, term.second_child()),
                first,
            ),
            Term::InstancePi(binder, ..) => Step::Needs(
                Waiting::Domain(binder, BinderKind::Instance, term.second_child()),
                first,
            ),
            Term::Let(binder, ..) => Step::Needs(
                Waiting::LetValue(binder, LetBind::Name, term.second_child()),
                first,
            ),
            Term::LetInstance(..) => Step::Needs(
                Waiting::LetValue("_", LetBind::Instance, term.second_child()),
                first,
            ),
            Term::RecordType(fields) => {
                self.record_type(group, Vec::new(), term.fields(fields), false, at)?
            }
            Term::Telescope(fields) => {
                self.record_type(group, Vec::new(), term.fields(fields), true, at)?
            }
            Term::Record(fields) => self.record(group, Vec::new(), term.fields(fields), at)?,
            Term::Project(_, field) => Step::Needs(Waiting::Projected(field), first),
            Term::Snippet(snippet) => Step::Built(self.snippet(group, snippet)?),
            Term::Tactic(tactic, fields) => {
                let tactic = self.tactic(tactic, at)?;
                self.call(group, tactic, Vec::new(), term.fields(fields), at)?
            }
            Term::Cases(module, fields) => {
                let (built, rest) = (Vec::new(), term.fields(fields));
                self.next_case(
                    group,
                    Cases {
                        module,
                        built,
                        rest,
                    },
                    at,
                )?
            }
            Term::Pair(..) => Step::Needs(Waiting::First(term.second_child()), first),
            Term::OrElse(..) => match first.head().node() {
                Term::Global(module, item) if self.find(module, item, at).is_err() => {
                    Step::Is(term.second_child())
                }
                _ => Step::Is(first),
            },
            Term::Universe(level) => Step::Built(group.universe(Level::num(*level), at)),
            Term::UniverseAboveLevel(steps) => {
                let level = group.level_plus(Level::param(self.logic()), u64::from(*steps), at);
                Step::Built(group.universe(level, at))
            }
            Term::UniverseOfBody => Step::Built(group.universe(Level::blank(), at)),
            Term::OwnUniverse => Step::Built(group.universe(Level::param(self.logic() + 1), at)),
            Term::UniverseAboveBothLevels => {
                let (logic, own) = (self.logic(), self.logic() + 1);
                let both = group.level_max(Level::param(own), Level::param(logic), at);
                let level = group.level_plus(both, 1, at);
                Step::Built(group.universe(level, at))
            }
            Term::Data(_) | Term::Declared(_) | Term::Opened(_) => {
                return refuse("a declaration is inside a term".to_string());
            }
            Term::Missing => return refuse("a compiler bug left this term incomplete".to_string()),
        })
    }

    /// Goes on with a term, now that the child it waited for is built.
    fn resume<'a>(
        &mut self,
        group: &mut Group<'t>,
        parent: Waiting<'a, 't>,
        child: Node,
        at: Span,
    ) -> Result<Step<'a, 't>, Refusal> {
        Ok(match parent {
            Waiting::Function(argument) => Step::Needs(Waiting::Argument(child), argument),
            Waiting::Argument(function) => {
                Step::Built(group.app(function, Argument::Explicit(child), at))
            }
            Waiting::LambdaBody(var) => {
                self.scope.locals.pop();
                Step::Built(group.lam(vec![LamBind::Name(var)], child, at))
            }
            Waiting::Domain(binder, kind, codomain) => {
                let outer = self.scope.locals.len();
                let name = if binder.is_empty() && matches!(kind, BinderKind::Instance) {
                    let unnamed = self.bind("_", at)?;
                    self.scope.locals.pop();
                    unnamed
                } else {
                    self.bind(binder, at)?
                };
                let ty = child;
                Step::Needs(
                    Waiting::Codomain(Bind::Named { name, kind, ty }, outer),
                    codomain,
                )
            }
            Waiting::Codomain(bind, outer) => {
                self.scope.locals.truncate(outer);
                Step::Built(group.pi(vec![bind], child, at))
            }
            Waiting::LetValue(binder, pat, body) => {
                Step::Needs(Waiting::LetBody(pat(self.bind(binder, at)?), child), body)
            }
            Waiting::LetBody(pat, value) => {
                self.scope.locals.pop();
                let whole = Let {
                    pat,
                    ty: None,
                    value,
                    body: child,
                };
                Step::Built(group.let_(whole, at))
            }
            Waiting::FieldType(mut built, name, var, rest, is_telescope) => {
                built.push((var, child));
                if is_telescope {
                    self.scope.locals.push((name, var));
                }
                self.record_type(group, built, rest, is_telescope, at)?
            }
            Waiting::FieldValue(mut built, field, rest) => {
                built.push((field, child));
                self.record(group, built, rest, at)?
            }
            Waiting::Projected(field) => {
                let field = self.names.given(&name(field, at)?, HOST, at)?;
                Step::Built(group.proj(child, field, at))
            }
            Waiting::Listed(tactic, mut list, rest) => {
                list.push(child);
                self.call(group, tactic, list, rest, at)?
            }
            Waiting::CaseBody(mut cases, con, pats, outer) => {
                self.scope.locals.truncate(outer);
                cases.built.push(Case {
                    con,
                    at,
                    pats,
                    body: child,
                });
                self.next_case(group, cases, at)?
            }
            Waiting::First(second) => Step::Needs(Waiting::Second(child), second),
            Waiting::Second(first) => Step::Built(group.tuple(vec![first, child], at)),
        })
    }

    /// In a telescope, the fields that are built are the innermost variables.
    fn record_type<'a>(
        &mut self,
        group: &mut Group<'t>,
        built: Vec<(Var<'t>, Node)>,
        mut rest: Named<'a>,
        is_telescope: bool,
        at: Span,
    ) -> Result<Step<'a, 't>, Refusal> {
        let Some((field, ty)) = rest.next() else {
            if is_telescope {
                let outer = self.scope.locals.len().saturating_sub(built.len());
                self.scope.locals.truncate(outer);
            }
            return Ok(Step::Built(group.record_type(built, at)));
        };

        let name = name(field, at)?;
        let var = Var::given(&mut self.names, &name, HOST, at)?;
        let waiting = Waiting::FieldType(built, name, var, rest, is_telescope);
        Ok(Step::Needs(waiting, ty))
    }

    fn next_case<'a>(
        &mut self,
        group: &mut Group<'t>,
        mut cases: Cases<'a, 't>,
        at: Span,
    ) -> Result<Step<'a, 't>, Refusal> {
        let Some((constructor, term)) = cases.rest.next() else {
            return Ok(Step::Built(group.elim(None, Vec::new(), cases.built, at)));
        };

        let (outer, (binders, body)) = (self.scope.locals.len(), term.without_lambdas());
        let pats = self.patterns(&binders, at)?;

        let con = PatHead::Con(self.find(cases.module, constructor, at)?.1);
        Ok(Step::Needs(
            Waiting::CaseBody(cases, con, pats, outer),
            body,
        ))
    }

    fn record<'a>(
        &mut self,
        group: &mut Group<'t>,
        built: Vec<(NameRef<'t>, Node)>,
        mut rest: Named<'a>,
        at: Span,
    ) -> Result<Step<'a, 't>, Refusal> {
        let Some((field, value)) = rest.next() else {
            return Ok(Step::Built(group.record_lit(built, at)));
        };

        let field = self.names.given(&name(field, at)?, HOST, at)?;
        Ok(Step::Needs(Waiting::FieldValue(built, field, rest), value))
    }

    fn snippet(&mut self, group: &mut Group<'t>, snippet: &Snippet) -> Result<Node, Refusal> {
        let all = self.scope.locals.clone();
        self.scope
            .locals
            .retain(|(name, _)| name.canonical() != UNNAMED);

        self.scope.levels.clear();
        let at = self.names.place(Handle(snippet.location_id));
        for (index, parameter) in self.signature.further.iter().enumerate() {
            let spelling = name(&parameter.name, at)?;
            self.scope.levels.push((spelling, index as u32));
        }
        if !snippet.level.is_empty() && !self.signature.has_no_level {
            let spelling = name(&snippet.level, at)?;
            self.scope.levels.push((spelling, self.logic()));
        }

        let applied = self.apply_imports(group, snippet);

        let is_withheld = |item: &mut Import| {
            let key = (snippet.location_id, item.spelling.clone());
            self.module.withheld.contains(&key)
        };
        let withheld = Vec::from_iter(self.scope.globals.extract_if(.., is_withheld));

        let (opened, used) = (self.scope.globals.len(), self.scope.uses.clone());
        let imported = applied.and_then(|(lines, all_given)| {
            self.bring_in(snippet.location_id, &lines)?;
            Ok(all_given)
        });

        // For each snippet, antt lists every item of each module in scope. So leave out a large generated
        // module that the text doesn't name. Text with cases keeps them all, since antt searches them for
        // what a pattern's variable may have been meant to be.
        if !snippet.text.contains('↦') {
            let is_named = |name: &Name| snippet.text.contains(name.canonical());
            let is_needed = |it: &GuestUse| {
                !self.large_uses.contains(it) || it.path.last().is_some_and(is_named)
            };
            self.scope.uses.retain(is_needed);
        }

        let node = imported.and_then(|all_given| {
            let mut body = self.read(group, snippet)?;
            for given in all_given.into_iter().rev() {
                let binding = Let {
                    pat: LetBind::Arguments(given.variable),
                    ty: None,
                    value: given.value,
                    body,
                };
                body = group.let_below_implicits(binding, given.at);
            }
            Ok(body)
        });
        self.scope.locals = all;
        self.scope.uses = used;
        self.scope.instances.clear();
        self.scope.globals.truncate(opened);
        self.scope.globals.extend(withheld);
        node
    }

    /// Reads an author's text in the present scope.
    pub(super) fn read(&mut self, group: &mut Group<'t>, snippet: &Snippet) -> Result<Node, Refusal> {
        let at = self.names.place(Handle(snippet.location_id));

        // The checks of a clause's words would read it as two.
        if snippet.text.contains("r#") {
            let message = "a name with `r#` can't be in a clause yet; rename it";
            return Err(Refusal::new(at, message));
        }

        if let Some(name) = self.variable_like_a_library(&unescaped(&snippet.text)) {
            let message = format!("`{name}` begins a library's path, so rename this variable");
            return Err(Refusal::new(at, message));
        }

        let text = self
            .filling
            .stretch(self.snippets.partition_point(|other| *other < snippet));
        if snippet.text.contains('↦') {
            self.texts_with_cases.push(text);
        }
        let node = self.filling.term(&mut self.names, group, text, &self.scope);

        // A macro's `$name` reads as its value, even in a pattern.
        if node.is_ok() && has_dollar_pattern(snippet, self.filling.stack()) {
            let message = "a `$name` would match anything in a pattern; compare with it instead";
            return Err(Refusal::new(at, message));
        }
        node
    }

    fn tactic<'a>(&mut self, name: &'a str, at: Span) -> Result<Tactic<'a>, Refusal> {
        let (id, _) = self.find(&tactics_module(), name, at)?;
        let Some(&GlobalKind::Tactic(shapes, besides)) = self.filling.global(id).map(|it| &it.kind)
        else {
            return Err(misused(name, at));
        };
        Ok(Tactic {
            name,
            id,
            shapes,
            has_set: besides.set.is_some(),
        })
    }

    fn call<'a>(
        &mut self,
        group: &mut Group<'t>,
        tactic: Tactic<'a>,
        mut list: Vec<Node>,
        mut rest: Named<'a>,
        at: Span,
    ) -> Result<Step<'a, 't>, Refusal> {
        if let Some((_, term)) = rest.next() {
            return Ok(Step::Needs(Waiting::Listed(tactic, list, rest), term));
        }
        if list.len() > 1 {
            list = vec![group.tuple(list, at)];
        }

        let places = Vec::from_iter(list.iter().map(|_| Place::List));
        let shape = shape_with(tactic.shapes, &places).ok_or_else(|| misused(tactic.name, at))?;
        let call = group.tactic(tactic.id, shape, at, list, at);
        if !tactic.has_set {
            return Ok(Step::Built(call));
        }
        let (arithmetic, _) = self.find(&arithmetic_module(), "arith", at)?;
        Ok(Step::Built(group.with_its_own_set(call, arithmetic, at)))
    }
}

fn misused(tactic: &str, at: Span) -> Refusal {
    Refusal::new(at, format!("`{tactic}` isn't a tactic that takes that"))
}
