// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Elaboration errors (spec §7.2): a closed set of kinds, each with the span it is reported at,
//! a message, which says what was found and, apart from it, any advice. A kernel rejection of an
//! elaborated term keeps the kernel's kind.

use crate::span::{LineMap, Span};

/// The error kinds of spec §7.2 that the built slices can raise. `name()` is the spelling the
/// report and the fixtures use.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ElabErrorKind {
    /// a lexical or grammatical error
    Parse,
    Layout,
    /// the text is nested deeper than the reader's stack can follow (the parser's refusal; the
    /// kernel's refusal of a too-deep value is `KernelRejected(ResourceLimit)`, the same name);
    /// also the kind of the editor's diagnostic when an analysis could not begin or go on
    ResourceLimit,
    /// the file is no module of a library, so nothing of it was elaborated (docs/packaging.md §2.2): no project file
    /// governs it, its project file cannot be read, it lies in none of the project's libraries, or its place there
    /// gives it a name that no `import` could write ([`crate::session::resolver_for`])
    NoModule,
    /// a name, fixity or pattern error found by the scope checker
    Scope,
    /// an implicit or level argument must be written
    ImplicitRequired,
    /// an implicit binder of a declaration that no use can give (spec §4.11)
    ImplicitNotDetermined,
    /// a λ, tuple, constructor, record literal, system, `hcom` or `elim` where a type cannot be
    /// read off the context, or a hole in such a position
    CannotInfer,
    ExpectedFunctionType,
    ExpectedRecord,
    ExpectedType,
    ConstructorOfWrongType,
    TypeMismatch,
    /// a λ into a path type, or a term into a cubical subtype, disagrees with the type's boundary
    /// on a face (spec §4.4, §4.8; compared by the elaborator before the kernel sees the term)
    BoundaryMismatch,
    /// a written or inferred level beyond the kernel's bound for levels in terms (`Level::INPUT_MAX`; the
    /// kernel's own refusal of one is `KernelRejected(LevelTooLarge)`, the same name)
    LevelTooLarge,
    /// a numeral above the bound (spec §4.5 "numerals") checked against a data type shaped like the
    /// natural numbers, where it would be written out in constructors
    NumeralTooLarge,
    /// a type that is being declared stands in a field's type where it may not: left of an arrow, above all
    NotStrictlyPositive,
    /// a `data` declaration is not in the grammar of signatures, or a face of a constructor's boundary not in that of faces (docs/kernel/signatures.md, hits.md)
    NotASignature,
    /// a `data` declaration's field holds the type being declared inside another type, `node : List T → T`. The occurrence may well be strictly positive: the theory of
    /// signatures has no form for it (docs/kernel/signatures.md R5)
    NestedRecursion,
    /// the kernel rejected the elaborated term; its own kind says why
    KernelRejected(antt_terms::ErrorKind),
    /// the declaration mentions one that was not admitted, or needs what is derived from one
    DependsOnUnadmitted,
    /// a surface form the elaborator does not translate yet; the message names it
    NotYetSupported,
    /// a surface form that antt refuses by design; the message names it
    Unsupported,
    // ---- refusals of the compiler of matches (spec §6; the findings under `crate::matter` say what each means) ----
    NotExactSplit,
    OverlappingClauses,
    MissingCases,
    NotStructural,
    ConstructorArity,
    ExpectedDataType,
    UnreachableClause,
    /// a clause stands under an index equation that unification cannot solve (matches §7.9), so the equation the
    /// clause states cannot be stated over its pattern variables
    IndexEquationNotSolved,
    /// a written clause does not hold by computation for the function compiled from the clauses
    /// (matches §13)
    ClauseNotConfirmed,
    /// a case of an `elim` on a named variable uses that variable (spec §4.10, as built: it is
    /// the case's constructor there and must be written so)
    ScrutineeInCase,
    // ---- the `rw` form's refusals (spec §4.13) ----
    /// no position of the goal as it computes is judgmentally the path's endpoint, or an instance of it; for `grw`, no place that
    /// it reaches is an instance of the rule's side
    RewriteNoOccurrence,
    /// abstracting the occurrences gives a motive the kernel rejects (a dependent occurrence, an
    /// incoherent square); the message shows the motive and the kernel's complaint
    RewriteMotiveIllTyped,
    /// the goal still mentions an unsolved metavariable, or neither the goal nor the list settles an
    /// argument that an equation leaves open; or an equation does not determine where `simp` would stop: the side
    /// to be found is a bare variable
    RewriteUndetermined,
    /// an entry taken for an equation is not a homogeneous path (a `PathP` over a real line, `Id`), or the
    /// list holds no equation, or an entry that is nothing a list holds
    RewriteNeedsPath,
    /// the goal is a pretype: a coercion needs a Kan type
    RewriteIntoPretype,
    /// a tactic's own refusal of a call (`No::in_words`)
    TacticRefused,
    /// `search` found no proof of the goal within its bounds; `cc`'s equations do not join the goal's two sides (spec §4.13)
    NoProofFound,
    /// the elaborator broke one of its own invariants
    Internal,
}

impl ElabErrorKind {
    pub fn name(&self) -> String {
        match self {
            ElabErrorKind::KernelRejected(k) => format!("{k:?}"),
            k => format!("{k:?}"),
        }
    }
}

/// A place in the source that a message names in prose, given as data too: the report's
/// `related` (docs/elaborator/s7 §7.2), for a program that reads the report and should not have to
/// parse a sentence for a position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Related {
    /// "`?0` is the implicit argument {A} of `f` (introduced at 3:9)": a metavariable (or level
    /// metavariable) the message shows, one the solver's reason is about, or the one a refusal
    /// names as not yet determined. It holds the printed name, what it is in the prose's own words
    /// (ending "(since solved to `ℓ + 1`)" for one solved to a compound level that a late failure
    /// still writes), and the text it was introduced for
    Introduced {
        name: String,
        describe: String,
        at: Span,
    },
    /// "the `_` at 24:20 was given its value when the text at 24:32–24:35 was checked": a written
    /// placeholder whose decided value the message shows, and the text whose check decided it
    Decided { placeholder: Span, by: Span },
    /// "clauses 1 and 2 of `f` both match the case …": a clause of the definition, other than the
    /// one the error is at, that the message names by its number (the whole clause)
    Clause { at: Span },
    /// "clause 1 of `pred` matches argument 1 with a constructor pattern, but clause 2 has the
    /// variable `n` there": a constructor pattern that a clause the message names by its number
    /// writes at that place
    Pattern { at: Span },
    /// "to compute this type further antt would have to unfold `unset`, which does not unfold here": an abstract definition
    /// that the refused text waited on, by its kernel name. It is no place in the source. It is what the refusal ASKED FOR:
    /// the session runs the declaration again with it unfolded, and says what came of that (spec §4.14, "What a refusal
    /// asked for"). (Where neither type of a mismatch could be written out, it is one that the text mentions, and the refusal MAY
    /// wait on it. So too where the walks over a mismatch's two sides find nothing: it is then what the refusal's own hint
    /// advises to unfold.)
    Abstract { definition: String },
    /// The same of a call's refusal that asks for none: one that its goal, its words or its types name. It is a guess, which no run tries
    Guessed { definition: String },
    /// "computed as far as they go, the two types differ only where one has `q.1 + 0` (expected) and the other has `q.1`
    /// (found)": the one pair of subterms in which the normal forms of the refusal's two sides differ. It
    /// is no place in the source. `sides`: each side's label and its half of the pair, a term. `places`: at how many places the two
    /// sides have it
    Unlike {
        sides: Box<[(String, crate::message::Part); 2]>,
        places: u32,
    },
    /// "compared part by part, the two types first differ where one has `1` (expected) and the other has `one` (found): the comparison
    /// waits for `one`, which does not unfold here": the judgment at which conversion found a mismatch's two types different.
    /// It is no place in the source. `sides`: each side's label and its half, a term; `None` where the pair cannot be read.
    /// `beneath`: the binders that the two halves are printed beneath and the refusal's place does not bind, as one writes them after a `λ`; empty
    /// where neither half shows one. `waits_for`: the abstract definitions that the two are stuck on, as the message names them
    RefusedAt {
        sides: Option<Box<[(String, crate::message::Part); 2]>>,
        beneath: String,
        waits_for: Vec<String>,
    },
    /// "`A` is not in scope here": a variable that a term of the message shows and that the text does not name where the refusal stands, by the
    /// name that it is shown by. It is no place in the source. A term that shows one does not paste back as it stands. Of a recursion's refusal, also one that only
    /// its data show, the case's label among them
    NotInScope { name: String },
    /// "beneath `(i' : 𝕀)`, on the face `i' = 0` this path constructor, η-expanded, is `pt A`": the binders that every term of the message stands beneath and that no text
    /// binds at the refusal's place, as one writes them after a `λ`: a dimension with its type, any other by its name alone. It is no place in the source
    Beneath { binders: String },
    /// An argument of the goal around the refusal. The message does not mention it, and it is there only if a host asks ([`crate::session::CheckOptions::parts_of_the_goal`])
    PartOfTheGoal(Box<PartOfTheGoal>),
    /// A part of the goal of which a tactic has found no proof, taken apart
    PartLeft(Box<PartLeft>),
    /// What heads a term of the refusal. The message does not mention it, and it is there only if a host asks ([`crate::session::CheckOptions::heads`], [`ElabError::head_of`])
    HeadOf(Box<HeadOf>),
}

/// A term that a refusal shows, and the call that it unfolds to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadOf {
    pub shown: std::sync::Arc<antt_text::show::Term>,
    /// none if the term is stuck, comes to another form, or takes too many steps
    pub call: Option<Call>,
}

/// A head, with what is applied to it and taken from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// a `Def` that the host names, a `DataTy`, a `RecordTy` or a `Type`
    pub head: antt_text::show::Node,
    /// in order: `(f a b).x` has two arguments and then a field
    pub then: Vec<Then>,
}

impl Call {
    /// The whole name of the item at the head, if it is no universe, and the levels.
    pub fn item(&self) -> (Option<&str>, &[antt_text::show::Level]) {
        use antt_text::show::{Item::Known, Node};
        match &self.head {
            Node::Def(Known(it), levels)
            | Node::DataTy(it, levels)
            | Node::RecordTy(it, levels) => (Some(&it.name), levels),
            Node::Type(level) => (None, std::slice::from_ref(level)),
            _ => (None, &[]),
        }
    }
}

/// A step of [`Call::then`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Then {
    /// Implicit ones count, and so do dimensions, faces and their proofs.
    Argument {
        /// none if the steps did not suffice, or for a parameter of a `module _` block that the definition does not use and the call came without
        term: Option<crate::message::Part>,
        /// the call that the argument unfolds to; not sought for the arguments of that call
        call: Option<Call>,
    },
    Field(String),
}

/// A part of a call's goal that has no proof.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartLeft {
    /// the variables that the goal or the search binds around it, outermost first, each with its type, computed as `computed` is or else as stated
    pub binders: Vec<(String, crate::message::Part)>,
    /// what is to be proved beneath them
    pub stated: crate::message::Part,
    /// that, computed as a hole's goal is, if it reads otherwise and was done within the display's steps
    pub computed: Option<crate::message::Part>,
    /// its normal form, as a hole's goal has one, if it reads otherwise again
    pub normal: Option<crate::message::Part>,
    /// the outermost declared record below the goal itself of which it is a part, computed likewise or else as stated, and how many of `binders` stand around that
    pub within: Option<(u32, crate::message::Part)>,
}

/// An argument of the type against which a term around the refusal was checked, or an argument within one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartOfTheGoal {
    /// the whole name of the item or constructor whose argument it is
    pub of: String,
    /// the argument's place, counted from 0; a constructor's fields alone count
    pub place: u32,
    /// the term that was checked against the type
    pub at: Span,
    /// the argument, with what was solved when the declaration ended; words in its place if it is too large to write out
    pub stated: crate::message::Part,
    /// the argument with its head unfolded and the rest computed as a hole's goal is, if that reads otherwise and was done within the display's steps
    pub computed: Option<crate::message::Part>,
}

/// "beneath `n (i : 𝕀)`, ", for a refusal all of whose terms stand beneath `binders`, which no text binds at its place: each by its name, and whether it is a dimension. And
/// the same as data, added to `places` ([`Related::Beneath`]). Nothing for no binder.
pub(crate) fn beneath_unwritten(binders: &[(String, bool)], places: &mut Vec<Related>) -> String {
    if binders.is_empty() {
        return String::new();
    }
    let binders: Vec<String> = (binders.iter())
        .map(|(name, dimension)| match dimension {
            true => format!("({name} : 𝕀)"),
            false => name.clone(),
        })
        .collect();
    let binders = binders.join(" ");
    places.push(Related::Beneath {
        binders: binders.clone(),
    });
    format!("beneath `{binders}`, ")
}

/// A clause a refusal's message quotes, with the places it names as data: what each `?N` the
/// message shows stands for and where a written `_` it shows got its value (`Elab::whose`), the
/// solver's reason for answering "different" (`Elab::because`), or the reason and then the
/// former for what it has not named ([`Legend::then`]). The text comes out only
/// inside the error it belongs to ([`Legend::finds`]) or together with the places.
///
/// Beside the text it holds the same as data ([`crate::matter::reason::Clause`]), for a refusal that is built as a [`crate::matter::Matter`] ([`Legend::into_reason`]). The text is made of the data
/// at once ([`Legend::of`]); a clause from code that is not converted yet is held as its parts, under a tag ([`Legend::new`]).
#[must_use]
#[derive(Clone, Default)]
pub struct Legend {
    text: crate::message::Parts,
    /// (Behind one pointer.)
    held: Option<Box<Held>>,
}

/// What a [`Legend`] holds beside its text: the places that it names, and the clauses as data.
#[derive(Clone, Default)]
struct Held {
    places: Vec<Related>,
    said: Vec<crate::matter::reason::Clause>,
}

impl Legend {
    fn made(
        text: crate::message::Parts,
        places: Vec<Related>,
        said: Vec<crate::matter::reason::Clause>,
    ) -> Legend {
        let held =
            (!places.is_empty() || !said.is_empty()).then(|| Box::new(Held { places, said }));
        Legend { text, held }
    }

    fn places(&self) -> &[Related] {
        self.held.as_ref().map_or(&[], |held| &held.places)
    }

    fn apart(self) -> (crate::message::Parts, Held) {
        (self.text, self.held.map(|held| *held).unwrap_or_default())
    }

    /// The clauses as data, and the places that they name.
    pub(crate) fn into_its_clauses(self) -> (crate::matter::reason::Reason, Vec<Related>) {
        let held = self.apart().1;
        (crate::matter::reason::Reason(held.said), held.places)
    }

    /// A clause from code that is not converted yet; `what`: which.
    pub(super) fn new(
        what: crate::matter::Outstanding,
        text: impl Into<crate::message::Parts>,
        places: Vec<Related>,
    ) -> Legend {
        let text = text.into();
        debug_assert!(!text.is_empty() || places.is_empty());
        let said = match text.is_empty() {
            true => Vec::new(),
            false => vec![crate::matter::reason::Clause::InWords {
                said: crate::matter::NotYet::of(what, text.clone()),
            }],
        };
        Legend::made(text, places, said)
    }

    /// The clause `said`, with the places that it names: its English is made here and now. Nothing, if it says nothing.
    pub(super) fn of(said: crate::matter::reason::Clause, places: Vec<Related>) -> Legend {
        let said = vec![said];
        let text = crate::matter::reason::in_words(&said);
        if text.is_empty() {
            return Legend::default();
        }
        Legend::made(text, places, said)
    }

    /// [`Legend::of`] IN A CHANGE THAT CONVERTS A CLAUSE: `old` is the expression that made the text before ([`ElabError::of_checked`]).
    pub(super) fn of_checked(
        said: crate::matter::reason::Clause,
        places: Vec<Related>,
        old: impl FnOnce() -> Legend,
    ) -> Legend {
        let form = crate::matter::Shaped::variant(&said);
        let new = Legend::of(said, places);
        if crate::message::AUDITED {
            crate::message::note_an_audit(format_args!("{form} CLAUSE-HELD-TO-ITS-OLD-WORDS"));
            let old = old();
            assert!(
                new.text.with_strings_joined() == old.text.with_strings_joined()
                    && new.places() == old.places(),
                "a converted clause says other than it did:\n new {:?} {:?}\n old {:?} {:?}",
                new.text,
                new.places(),
                old.text,
                old.places()
            );
        }
        new
    }

    /// A clause that names no place: a hint that may not bear on the refusal, and that advises to unfold nothing ([`crate::message::Part::MayDo`]).
    pub fn may_do(hint: String) -> Legend {
        let may = Box::new(crate::message::MayDo {
            hint,
            unfolds: Vec::new(),
            on_unfolding: false,
            on_natives: false,
        });
        Legend::new(
            crate::matter::Outstanding::HintInPlaceOfAReason,
            crate::message::Part::MayDo(may),
            Vec::new(),
        )
    }

    /// Nothing to say, and so no place named.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// The printed names ("?0", "?ℓ1") of the metavariables this clause's places are about.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.places().iter().filter_map(|p| match p {
            Related::Introduced { name, .. } => Some(name.as_str()),
            Related::Decided { .. }
            | Related::Clause { .. }
            | Related::Pattern { .. }
            | Related::Abstract { .. }
            | Related::Guessed { .. }
            | Related::Unlike { .. }
            | Related::RefusedAt { .. }
            | Related::NotInScope { .. }
            | Related::Beneath { .. }
            | Related::PartOfTheGoal(_)
            | Related::PartLeft(_)
            | Related::HeadOf(_) => None,
        })
    }

    /// This clause and then `more`, with `more`'s places after this one's: a reason, then what
    /// the other metavariables shown stand for. `more` is joined by "; " in place of the " — "
    /// it opens with, so that the two read as one passage.
    pub fn then(mut self, more: Legend) -> Legend {
        if self.is_empty() {
            return more;
        }
        if !more.is_empty() {
            self.text.push("; ");
            let (text, more) = more.apart();
            self.text.push(text.strip_prefix(" — ").unwrap_or(text));
            let held = self.held.get_or_insert_default();
            held.places.extend(more.places);
            held.said.extend(more.said);
        }
        self
    }

    /// This clause with `places` for its places.
    pub(super) fn naming(mut self, places: Vec<Related>) -> Legend {
        self.held.get_or_insert_default().places = places;
        self
    }

    /// This clause with `places` after its own places.
    pub(super) fn also_naming(mut self, places: Vec<Related>) -> Legend {
        if !places.is_empty() {
            self.held.get_or_insert_default().places.extend(places);
        }
        self
    }

    /// The error of the finding that `finding` makes around the clause as data; it carries the places that the clause names. (Out of line, for the reason that [`refused`] gives.)
    #[cold]
    #[inline(never)]
    pub(crate) fn finds<F: Into<crate::matter::Matter>>(
        self,
        span: Span,
        finding: impl FnOnce(crate::matter::reason::Reason) -> F,
    ) -> ElabError {
        let (reason, places) = self.into_reason();
        ElabError::of(span, finding(reason)).with_related(places)
    }

    /// The clause and its places, apart: for a caller that puts two clauses into one message, or makes the error later.
    #[must_use]
    pub fn into_parts(self) -> (crate::message::Parts, Vec<Related>) {
        let (text, held) = self.apart();
        (text, held.places)
    }

    /// The clause as data, and its places: for a refusal that is made of a finding. Where messages are audited ([`crate::message::AUDITED`]), the data is held to the text.
    #[must_use]
    pub(crate) fn into_reason(self) -> (crate::matter::reason::Reason, Vec<Related>) {
        let (text, held) = self.apart();
        if crate::message::AUDITED {
            crate::message::note_an_audit(format_args!(
                "reason HELD-TO-ITS-TEXT {}",
                held.said.len()
            ));
            assert!(
                crate::matter::reason::in_words(&held.said).with_strings_joined()
                    == text.with_strings_joined(),
                "a reason's data says other than its text:\n data {:?}\n text {:?}",
                held.said,
                text
            );
        }
        (crate::matter::reason::Reason(held.said), held.places)
    }
}

/// Why a comparison of two values failed: the solver's reason, and then what each `?N` that the refusal shows stands for (`Elab::because_and_whose`).
///
/// It has no way of its own into an error. The refusal is made by `Elab::noting_what_has_holes`, which is handed the two values too: an earlier declaration with a hole
/// does not compute, and may be all that keeps the two apart, and then the refusal says so. So whoever turns this reason into an error has to name the two
/// values. `Why::clause` is the one way round, for a reason that has none. (A comparison whose reason is never asked for is not held to this: a plain test by conversion, say.)
#[must_use]
#[derive(Clone)]
pub struct Why(Legend);

impl From<Legend> for Why {
    fn from(clause: Legend) -> Why {
        Why(clause)
    }
}

impl Why {
    /// The clause by itself: for `Elab::noting_what_has_holes`, for `Elab::and_whose`, which wraps it again, and for a reason that has no two values.
    pub(super) fn clause(self) -> Legend {
        self.0
    }
}

/// Two parts of a message as it shows them when it is spelled, and as they read plainly ([`crate::message::Part::plain`]).
fn as_shown_and_plainly(parts: [&crate::message::Part; 2]) -> [[String; 2]; 2] {
    [
        parts.map(|part| crate::message::antt_syntax::part(part).into_owned()),
        parts.map(|part| part.print().into_text()),
    ]
}

/// [`crate::report::where_they_differ`] of a mismatch's two types; `further_on`: [`crate::report::where_they_differ_further_on`].
fn where_the_types_differ(expected: &str, found: &str, further_on: bool) -> String {
    let sides = (("expected", expected), ("found", found));
    match further_on {
        true => crate::report::where_they_differ_further_on("types", sides.0, sides.1),
        false => crate::report::where_they_differ("types", sides.0, sides.1),
    }
}

/// Puts [`crate::report::where_they_differ`]'s clause on a refusal's two sides, if it has any, before what `message` found ([`ElabError::with_sides`],
/// [`ElabError::beginning_with_where_they_differ`]). It is made of the two alone, so it can be made again ([`crate::matter::Added::WhereTheSidesDiffer`]); and it is made twice: of the two
/// as the sentence shows them, in which a stuck eliminator may be shown as the call that left it, and of the plain prints, which is what the message reads plainly. Made of the plain prints
/// alone it could quote a raw `elim` that its reader sees nowhere. Whether the two are alike as far as they are quoted ([`Sides::alike_as_quoted`]).
pub(crate) fn begin_with_where_the_sides_differ(
    message: &mut crate::message::Message,
    compared: &crate::matter::Compared,
    [one, other]: [(&crate::matter::SideIs, &crate::message::Part); 2],
) -> bool {
    let prints = as_shown_and_plainly([one.1, other.1]);
    // (Two that agree as far as one of them was written out: of those the clause says nothing, and conversion is asked where it refused, as it is of two that
    // agree as far as they are printed. This is asked of the plain prints: what antt does next must not hang on how a stuck eliminator is displayed.)
    let stops = |print: &String| print.ends_with(antt_text::show::NOT_REACHED);
    let [shown, plain] = prints.each_ref().map(|[x, y]| {
        crate::report::where_they_differ(compared.words(), (one.0.words(), x), (other.0.words(), y))
    });
    let alike_as_quoted = plain.is_empty() && prints[1].iter().any(stops);
    message.begin_as_printed(shown, plain);
    alike_as_quoted
}

/// [`begin_with_where_the_sides_differ`] of two types, `quoted`, that the message's cap has cut; `further`: the two printed further ([`ElabError::with_sides_that_part_further_on`]). The
/// clause is made of those four values alone, so [`crate::matter::Added::WhereTheSidesDifferFurtherOn`] can make it again. Returns whether the two are alike as far as they are quoted
/// ([`Sides::alike_as_quoted`]).
pub(crate) fn begin_with_where_the_sides_differ_further_on(
    message: &mut crate::message::Message,
    quoted: [&crate::message::Part; 2],
    further: [&crate::message::Part; 2],
) -> bool {
    // (Of the longer texts there may be nothing to say where there is of the quoted ones: a name with a backtick further on. And that they agree as far as they
    // are printed says no more than it says of the quoted ones; how far that is is not known either: a print in full can stop before its cap.)
    let quoted = as_shown_and_plainly(quoted)
        .map(|[one, other]| where_the_types_differ(&one, &other, false));
    let further = as_shown_and_plainly(further)
        .map(|[one, other]| where_the_types_differ(&one, &other, true))
        .map(|clause| {
            Some(clause).filter(|it| !it.is_empty() && !crate::report::shows_nothing(it))
        });
    let alike_as_quoted = further[1].is_some() && crate::report::shows_nothing(&quoted[1]);
    let [quoted_as_shown, quoted_plainly] = quoted;
    let [shown, plain] = further;
    let (shown, plain) = (
        shown.unwrap_or(quoted_as_shown),
        plain.unwrap_or(quoted_plainly),
    );
    message.begin_as_printed(shown, plain);
    alike_as_quoted
}

/// The two types a mismatch's message shows ([`ElabError::sides`]).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sides {
    pub expected: Option<crate::message::Part>,
    pub actual: Option<crate::message::Part>,
    /// of a refusal at a resource limit inside the comparison of the two: they are shown with what that comparison had solved
    /// before it stopped, and not as they stood when it began
    pub as_solved: bool,
    /// of such a refusal: two calls of one definition that the comparison went on to compute because it did not find their arguments
    /// equal: the first such pair whose comparison a second run could not finish
    pub unfolded_first: Option<[crate::message::Part; 2]>,
    /// The two agree as far as the message quotes them, and the clause in front says where they part further on ([`ElabError::with_sides_that_part_further_on`]), or says
    /// nothing, since one of them was written out only so far ([`ElabError::with_sides`]). The
    /// run that asks conversion where it refused is still made, as it is where that clause has nothing to show (`report::says_nothing_of_where_they_differ`).
    pub alike_as_quoted: bool,
}

/// What stopped the task ([`ElabError::cut_short`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CutShort {
    /// a limit of the run
    ByALimit,
    /// the step ceiling of a tactic's call: no option moves it, so the refusal lasts as long as the texts do
    AtACeiling,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ElabError {
    pub kind: ElabErrorKind,
    pub span: Span,
    /// what was found, and what to write instead. Where it advises nothing, what was found may still
    /// end in advice
    pub message: crate::message::Message,
    /// the places the message's legend names ([`Related`]); empty for a message without one
    pub related: Vec<Related>,
    /// the type the error's text is matched or checked against, and the one that text itself has,
    /// each as the message prints it (the report's `expected` and `actual`; s7 §7.2 has the rule);
    /// `None` for a message that shows neither (boxed to keep `ElabError`, every `Err` here, small)
    pub sides: Option<Box<Sides>>,
    /// for `DependsOnUnadmitted`: the declaration that was not admitted (the report lists it in
    /// §7.1's `depends_on_unadmitted`); `None` for every other kind
    pub name: Option<Box<str>>,
    /// The number of the metavariable, or level metavariable, that the message names as not yet determined; `u32::MAX` where it names none. (No metavariable of a declaration's table has that
    /// number. Two marks elsewhere do, and neither is handed to [`Self::about`], whose callers have looked theirs up in the table.) (Four bytes
    /// where an `Option` takes eight: with `arena`'s four they make up what the `Option` took. Every `Err` here is to stay small, and so is
    /// the frame of each function that holds one: `tests::message::an_error_stays_small`.)
    pub(crate) open: u32,
    /// whether `open` numbers a level metavariable
    pub(crate) open_is_a_level: bool,
    /// a limit or a call's ceiling stopped the task, while this refusal's words were being made, or more was sought to say after it, or the call was at work: the session gave it
    /// afterward from what the task had noted, its kind and place or the finished refusal (`session::limit_built`). A block of functions reads the mark: its task says which member failed only as
    /// it returns an error, so for this one the session finds the member afterward, by the arena that the refusal says, or else by the place
    pub(crate) cut_short: Option<CutShort>,
    /// for a refusal that a limit raised: the limit. An error of a limit's kind always names it ([`Self::at_a_limit`])
    pub limit: Option<Limit>,
    /// the other refusals of the same declaration that were found beside this one: the further wrong fields of a record value or components of
    /// a tuple, in the order in which they were found, and the comparisons that waited and failed, each in its place by the text.
    /// The report lists them after this one ([`Self::with_the_others`]).
    pub(crate) also: Option<Box<Others>>,
    /// The arena that was in hand when it was raised, by its number ([`crate::ast::Ast::tree`]), where that is known: the innermost that it came
    /// out of. In a `mutual` block it says whose the error is. (Kept as the number's
    /// successor, and 0 where it is not known, which takes four bytes: every `Err` here is to stay small. [`Self::made_in`] reads it,
    /// [`Self::came_out_of`] sets it.)
    pub(crate) arena: u32,
}

/// [`ElabError::also`]'s list. (A type of its own, so that it can stand in a box, which keeps `ElabError`, every `Err` here, small.)
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct Others(Vec<ElabError>);

/// A limit that a task met, with the kernel's figures (`antt_terms::store::ResourceLimitExceeded`): which limit it was, what it stood at, and what the task had taken by then. The limit's own
/// sentence is made of these alone (`antt_text::words::in_words`), so whoever holds one can say the sentence, and a caller can read the figures.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LimitMet(antt_terms::store::ResourceLimitExceeded);

impl From<antt_terms::store::ResourceLimitExceeded> for LimitMet {
    fn from(figures: antt_terms::store::ResourceLimitExceeded) -> LimitMet {
        LimitMet(figures)
    }
}

impl LimitMet {
    /// Of a refusal of the kernel's that is a limit's sentence and nothing more: what a task that ends early gives (`Globals::in_task_with_cost` and its likes). `None` of any other: a
    /// refusal of an admitting call says first where it stood ("in the check of …").
    pub fn of(refused: &antt_terms::Error) -> Option<LimitMet> {
        match refused.parts() {
            [antt_terms::error::Part::Limit(met)] => Some(LimitMet(*met)),
            _ => None,
        }
    }

    pub fn limit(self) -> Limit {
        Limit::of(self.0.resource)
    }

    pub fn figures(self) -> antt_terms::store::ResourceLimitExceeded {
        self.0
    }
}

/// Which limit raised a refusal: the kernel's `store::Resource` without its figures. A refusal at any of them finds
/// nothing wrong in the text: antt could not tell (which verdict each gives: `session::Verdict`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Limit {
    Steps,
    Toil,
    /// a task's values (`--memory-limit`)
    Bytes,
    Rows,
    Stack,
    Ids,
    Arena,
    /// the machine's memory
    Memory,
    /// a body that was not loaded: the check starts over (`crate::by_need`), unless no step carried it
    Body,
}

impl Limit {
    /// Of several limits, the one of the lowest rank is the one that a verdict goes by (`session::Unadmitted::rejected`).
    pub(crate) fn rank(self) -> u8 {
        match self {
            Limit::Body => 0,
            Limit::Arena | Limit::Memory => 1,
            Limit::Stack => 2,
            Limit::Bytes | Limit::Rows | Limit::Ids => 3,
            Limit::Steps | Limit::Toil => 4,
        }
    }

    /// Whether a checked file can say that it serves this limit's very value alone (`crate::artifact::MadeUnder`; toil goes by the step limit).
    pub(crate) fn is_stated_in_a_file(self) -> bool {
        matches!(self, Limit::Steps | Limit::Toil | Limit::Bytes)
    }

    pub fn of(resource: antt_terms::store::Resource) -> Limit {
        use antt_terms::store::Resource;
        match resource {
            Resource::Steps => Limit::Steps,
            Resource::Toil => Limit::Toil,
            Resource::StoreBytes => Limit::Bytes,
            Resource::Rows => Limit::Rows,
            Resource::Stack => Limit::Stack,
            Resource::Ids => Limit::Ids,
            Resource::TermArena(_) => Limit::Arena,
            Resource::Memory => Limit::Memory,
            Resource::Body => Limit::Body,
        }
    }

    /// The report's spelling (s7 §7.2).
    pub fn name(self) -> &'static str {
        match self {
            Limit::Steps => "steps",
            Limit::Toil => "toil",
            Limit::Bytes => "memory-limit",
            Limit::Rows => "rows",
            Limit::Stack => "stack",
            Limit::Ids => "ids",
            Limit::Arena => "term-arena",
            Limit::Memory => "memory",
            Limit::Body => "body-not-loaded",
        }
    }
}

/// The kernel's refusal of the kind `kind`, which says `said`, as a datum.
pub(crate) fn refused_by_the_kernel(
    (kind, limit): (antt_terms::ErrorKind, Option<Limit>),
    said: crate::message::Parts,
) -> Box<crate::matter::kernel_rejected::Refused> {
    use crate::matter::{NotYet, Outstanding, ShownTerm};
    let shows = (said.as_slice().iter())
        .filter_map(ShownTerm::try_of)
        .collect();
    Box::new(crate::matter::kernel_rejected::Refused {
        kind,
        sentence: NotYet::of(Outstanding::SentenceOfTheKernel, said),
        shows,
        limit,
    })
}

impl ElabError {
    pub fn new(
        kind: ElabErrorKind,
        span: Span,
        message: impl Into<crate::message::Message>,
    ) -> ElabError {
        ElabError {
            kind,
            span,
            message: message.into(),
            related: Vec::new(),
            sides: None,
            name: None,
            open: u32::MAX,
            open_is_a_level: false,
            cut_short: None,
            limit: None,
            also: None,
            arena: 0,
        }
    }

    /// The error of `matter`, found at `span`: its kind and its words are the matter's ([`crate::matter`]).
    pub fn of(span: Span, matter: impl Into<crate::matter::Matter>) -> ElabError {
        let matter = matter.into();
        ElabError::new(matter.kind(), span, crate::message::Message::of(matter))
    }

    /// If this is what a tactic's own code found, and nothing says yet whose call it was: it was `tactic`'s ([`crate::matter::ByATactic::tactic`]). Else nothing.
    pub(crate) fn in_the_call_of(&mut self, tactic: impl FnOnce() -> crate::matter::NamedItem) {
        self.message.in_the_call_of(tactic);
    }

    /// The error's kind is no longer the one that its matter was found under: later code has classed it otherwise (a refusal that is told as antt's own fault, say). Whoever
    /// matches on the matter should ask this first. `false` of an error with no matter.
    pub fn reclassed(&self) -> bool {
        (self.message.matter()).is_some_and(|matter| matter.kind() != self.kind)
    }

    /// This error told anew: `finding` is given its message, whole, to hold as a field ([`crate::matter::HeldMessage`]), and what it gives is the error's matter from here on. The message
    /// is made of that, the kind is that finding's, and the host's handle goes with the message. All else stays: the place, the related places, the sides, what the error waits on.
    pub fn told_anew<M: Into<crate::matter::Matter>>(
        mut self,
        finding: impl FnOnce(crate::matter::HeldMessage) -> M,
    ) -> ElabError {
        let told_before = std::mem::take(&mut self.message);
        let hosts = told_before.hosts();
        let matter = finding(crate::matter::HeldMessage::of(
            self.kind.clone(),
            told_before,
        ))
        .into();
        self.kind = matter.kind();
        self.message = crate::message::Message::of(matter);
        if let Some(handle) = hosts {
            self.message.of_the_hosts(handle);
        }
        self
    }

    /// This error's message, whole, with the kind that it is of, to be a field of ANOTHER error's finding: for a tactic that has asked another for a proof, goes on without one, and quotes what
    /// the other said if it fails itself ([`crate::matter::Wording::what_it_found`]). All else of this error is dropped: its place, what it waits on. Where the error itself is to
    /// go on, with another meaning, tell it anew ([`ElabError::told_anew`]).
    pub fn held(self) -> crate::matter::HeldMessage {
        crate::matter::HeldMessage::of(self.kind, self.message)
    }

    /// [`ElabError::of`] IN A CHANGE THAT CONVERTS A PLACE: `old` is the expression that made the message before, kept beside the new one for the length of that change.
    /// Where messages are audited ([`crate::message::AUDITED`]) the two must say the same, part for part, but for where one string not yet split ends and the next begins. That is a second source, which the audit of a message against its own
    /// matter is not: a field that is wrong, and shows in the words, fails here. The commit that follows deletes the closures.
    pub(crate) fn of_checked(
        span: Span,
        matter: impl Into<crate::matter::Matter>,
        old: impl FnOnce() -> crate::message::Message,
    ) -> ElabError {
        let new = ElabError::of(span, matter);
        if crate::message::AUDITED {
            // (one line for each place that was held to its old expression: how often this has looked is a figure of its own)
            if let Some(matter) = new.message.matter() {
                crate::message::note_an_audit(format_args!("{} OLD-BESIDE-NEW", matter.code()));
            }
            let old = old();
            // (Where one string ends and the next begins is no part of what is said: `m!` makes a part of each piece, and a wording one of all that follow one another. But for a
            // message with a plain reading, which is compared as it is.)
            assert!(
                new.message.with_strings_joined() == old.with_strings_joined(),
                "a converted place says other than it did:\n new {:?}\n old {:?}",
                new.message,
                old
            );
        }
        new
    }

    /// The arena that was in hand when it was raised, by its number, where that is known.
    pub(crate) fn made_in(&self) -> Option<u32> {
        self.arena.checked_sub(1)
    }

    /// This error, which has come out of work in the arena of the number `tree`: marked so, unless it says an inner arena already.
    pub(crate) fn came_out_of(mut self, tree: u32) -> ElabError {
        if self.arena == 0 {
            self.arena = tree.wrapping_add(1);
        }
        self
    }

    /// An error that tells of a bug of antt's own, which antt found without a panic. It is of the kind `Internal`, so that a gate can go
    /// by the kind; its words begin "internal error: " and end by saying whose bug it is. `what`: a clause with no capital and no full
    /// stop. Whoever words such an error goes through here (`tests::message::what_blames_antt_is_worded_in_known_places`).
    pub fn internal(span: Span, what: impl std::fmt::Display) -> ElabError {
        ElabError::new(ElabErrorKind::Internal, span, blaming_antt(what))
    }

    /// The kernel's refusal `e` as an error at `span`.
    pub fn of_kernel(e: &antt_text::refusal::Refusal, span: Span) -> ElabError {
        let limit = e.limit.map(Limit::of);
        let finding = crate::matter::kernel_rejected::Finding::RefusedByTheKernel {
            refused: refused_by_the_kernel((e.kind, limit), e.message.as_str().into()),
            whose: crate::matter::reason::Reason(Vec::new()),
        };
        ElabError::of(span, finding).limited_by(limit)
    }

    /// This error, raised by `limit`.
    pub fn limited_by(mut self, limit: Option<Limit>) -> ElabError {
        self.limit = limit;
        self
    }

    /// Whether this error finds nothing wrong in the text: a limit was met, the run's own or one that a task counts for
    /// itself, and antt could not tell. Blame and verdicts go by [`Self::limit`] and not by the kind. So an error of a limit's kind that names no limit
    /// would be read as the author's fault. No text makes one: each maker in antt says which limit it met. Rust code that a host links in can
    /// ([`Self::new`] takes any kind), so this panics at one.
    pub fn at_a_limit(&self) -> bool {
        let of_a_limits_kind = matches!(
            self.kind,
            ElabErrorKind::ResourceLimit
                | ElabErrorKind::KernelRejected(antt_terms::ErrorKind::ResourceLimit)
        );
        assert!(
            self.limit.is_some() || !of_a_limits_kind,
            "a refusal of the kind `ResourceLimit` does not say which limit was met (`ElabError::limited_by`): {}",
            self.words()
        );
        self.limit.is_some()
    }

    /// Whether this error leaves it open whether the text is at fault: a limit was met ([`Self::at_a_limit`]), or the text rests on a declaration that
    /// was not admitted.
    pub(crate) fn could_not_tell(&self) -> bool {
        self.at_a_limit() || self.kind == ElabErrorKind::DependsOnUnadmitted
    }

    /// Whether this error finds fault with the text: it does not leave that open ([`Self::could_not_tell`]), and it tells of no failure of antt's own.
    pub(crate) fn blames_the_text(&self) -> bool {
        !(self.could_not_tell() || self.blames_antt())
    }

    /// Whether this is the refusal of a tactic that found no proof or met a bound of its own.
    pub(crate) fn a_tactic_found_no_proof(&self) -> bool {
        use crate::matter::Class::{BoundMet, NothingFound};
        let by = (self.message.matter()).and_then(|matter| matter.by_a_tactic());
        self.blames_the_text() && by.is_some_and(|by| matches!(by.class(), NothingFound | BoundMet))
    }

    /// Whether this error is of a kind that no text produces, only a bug: the elaborator's `Internal` and the kernel's own. The bug
    /// is antt's, or that of Rust code which a host links into it (a native extension whose module is misnamed; a plug-in that
    /// refuses with this kind). (`ClauseNotConfirmed` is not counted: it is a refusal of the
    /// text.)
    pub fn blames_antt(&self) -> bool {
        matches!(
            self.kind,
            ElabErrorKind::Internal
                | ElabErrorKind::KernelRejected(antt_terms::ErrorKind::Internal)
        )
    }

    /// Whether this refusal finds fault with the text and ends the declaration. Not so: one of the check
    /// that reads each clause from its text, and one that
    /// says nothing of the text: a limit that was met, or a failure of antt's own.
    pub(crate) fn is_a_last_word_on_the_text(&self) -> bool {
        !(matches!(
            self.kind,
            ElabErrorKind::ClauseNotConfirmed | ElabErrorKind::ResourceLimit
        ) || self.cut_short.is_some()
            || self.at_a_limit()
            || self.blames_antt())
    }

    /// Whether what else is wrong may be told beside this refusal: it finds
    /// fault with the text for good ([`Self::is_a_last_word_on_the_text`]), and no check can wait on it (spec §4.5).
    pub(crate) fn can_be_gone_past(&self) -> bool {
        self.is_a_last_word_on_the_text()
            && self.open == u32::MAX
            // (this one finds no fault here: the declaration is skipped for another's sake)
            && self.kind != ElabErrorKind::DependsOnUnadmitted
    }

    /// Whether a tactic has found nothing, or met a bound of its own, and that is all.
    pub(crate) fn is_a_tactics_plain_no(&self) -> bool {
        use crate::matter::Class::{BoundMet, NothingFound};
        let by = self
            .message
            .matter()
            .and_then(|matter| matter.by_a_tactic());
        by.is_some_and(|by| matches!(by.class(), NothingFound | BoundMet))
            && self.can_be_gone_past()
            && self.also.as_ref().is_none_or(|others| others.0.is_empty())
    }

    /// This refusal, with `others` of the same declaration to be listed after it. What the others hold is listed after each, so that none in the list
    /// holds a list itself: nothing else puts a refusal into [`Self::also`], and `tools/recursion-audit/allowed.txt` goes by that.
    pub(crate) fn and_also(mut self, others: impl IntoIterator<Item = ElabError>) -> ElabError {
        let mut others = (others.into_iter().flat_map(ElabError::with_the_others)).peekable();
        if others.peek().is_some() {
            self.also.get_or_insert_default().0.extend(others);
        }
        self
    }

    /// The places of this refusal and of the others that it holds.
    pub(crate) fn places(&self) -> impl Iterator<Item = Span> {
        self.and_the_others().map(|e| e.span)
    }

    pub(crate) fn and_the_others(&self) -> impl Iterator<Item = &ElabError> {
        std::iter::once(self).chain(self.also.iter().flat_map(|others| &others.0))
    }

    /// The place of this refusal, or of another that it holds, whose words or sides hold that very `print`.
    pub(crate) fn place_that_holds(
        &self,
        print: &std::sync::Arc<antt_text::show::Term>,
    ) -> Option<Span> {
        use crate::message::Part;
        let holds = |e: &&ElabError| {
            let sides = (e.sides.iter()).flat_map(|it| [&it.expected, &it.actual]);
            (e.message.found().iter().chain(sides.flatten())).any(|part| {
                matches!(part, Part::Term(it) | Part::Clipped(it, _) if std::sync::Arc::ptr_eq(it, print))
            })
        };
        Some(self.and_the_others().find(holds)?.span)
    }

    /// The call that `shown`, a term of this refusal's words, sides or matter, unfolds to ([`crate::session::CheckOptions::heads`]). None is sought for what a tactic or a comparison that
    /// waited shows, for a term that names a `let`, or for more than 16 terms of a declaration.
    pub fn head_of(&self, shown: &antt_text::show::Term) -> Option<&Call> {
        use antt_text::show::Node::{self, Cut, Meta, TooLong, Uncopied};
        const LEFT_OUT: u32 = antt_terms::quote::LEFT_OUT.0;
        // (two long terms can be cut to equal copies)
        let is_cut = |node: &Node| matches!(node, Cut | TooLong(_) | Uncopied | Meta(LEFT_OUT));
        let is_it = |it: &antt_text::show::Term| {
            std::ptr::eq(it, shown)
                || (it.plain() == shown.plain() && !it.plain().nodes().any(is_cut))
        };
        self.related.iter().find_map(|it| match it {
            Related::HeadOf(it) if is_it(&it.shown) => it.call.as_ref(),
            _ => None,
        })
    }

    /// Does `change` to those of this refusal and the others that it holds which stand at `at`.
    pub(crate) fn each_at(&mut self, at: Span, change: &mut dyn FnMut(&mut ElabError)) {
        if self.span == at {
            change(self);
        }
        (self.the_others().filter(|e| e.span == at)).for_each(change);
    }

    /// The others that this refusal holds.
    pub(crate) fn the_others(&mut self) -> impl Iterator<Item = &mut ElabError> {
        self.also.iter_mut().flat_map(|others| &mut others.0)
    }

    /// This refusal and then the others that it holds, each by itself.
    pub(crate) fn with_the_others(mut self) -> Vec<ElabError> {
        let others = self.also.take().map_or_else(Vec::new, |others| others.0);
        std::iter::once(self).chain(others).collect()
    }

    /// This error, advising `advice`: an imperative clause with no capital and no full stop, such
    /// as "use a typed `let`". It comes after any advice the error already has.
    pub fn advise(mut self, advice: impl Into<crate::message::Parts>) -> ElabError {
        self.message.advise(advice);
        self
    }

    /// Puts `hint` after what was found and before the hints that stand there already: a hint that may not bear on this error, and that advises to unfold nothing
    /// ([`crate::message::Part::MayDo`]). (Before them: `session::unfolding_help` asks whether this error's words begin with a trial run's, and that run's refusal lacks the
    /// hint on what it unfolded.)
    pub(crate) fn hint(&mut self, hint: String) {
        let (hint, _) = Legend::may_do(hint).into_parts();
        self.message.hint_before_the_others(hint);
    }

    /// [`ElabError::advise`] with advice that may not bear on the refusal ([`crate::message::Message::advise_perhaps`]).
    pub fn advise_perhaps(mut self, advice: impl Into<crate::message::Parts>) -> ElabError {
        self.message.advise_perhaps(advice);
        self
    }

    /// What to write instead, in antt's syntax, kept apart from what was found so that a front end with
    /// a syntax of its own can leave it out or give its own. It may end with an aside on a line of its
    /// own (`Message::add_aside`), which is lost with the advice; [`crate::message::Message::without_the_advice`] keeps it.
    pub fn advice(&self) -> Option<String> {
        (self.message.advice()).map(crate::message::antt_syntax::parts)
    }

    /// What was found and then the advice, in antt's syntax and WHOLE. It can be very long: a message
    /// may quote whole types. `antt check`, its JSON report and the editor's service show it cut, through
    /// [`crate::report::abridged`].
    pub fn words(&self) -> std::borrow::Cow<'_, str> {
        self.audit();
        crate::message::antt_syntax::message(&self.message).into()
    }

    /// Where messages are audited ([`crate::message::AUDITED`]), wherever an error's words or lines are asked for OF THE ERROR (`words`, `words_placing`, `lines` and its two fellows;
    /// not where a caller spells `error.message` by itself): what the MATTER says beside the words is held to what the ERROR says.
    /// A field of the matter that is called `expected` or `actual` is the side of that name ([`ElabError::sides`]), if the error has sides: so two types that were swapped in
    /// the data, while the sentence reads right, are caught.
    fn audit(&self) {
        if !crate::message::AUDITED {
            return;
        }
        let (Some(matter), Some(sides)) = (self.message.matter(), &self.sides) else {
            return;
        };
        matter.fields(&mut |name, datum| {
            let side = match name {
                "expected" => &sides.expected,
                "actual" => &sides.actual,
                _ => return,
            };
            if let (crate::matter::Data::Term(term), Some(side)) = (datum.data(), side) {
                assert_eq!(
                    term.part(),
                    *side,
                    "the matter's `{name}` is not the error's, {}",
                    matter.code()
                );
            }
        });
    }

    /// [`ElabError::words`] in lines, what to do first, for a front end whose readers may see only the beginning of each line
    /// ([`crate::report::laid_out`], which says what `around` is). The caller writes the first line between its own words, and the others as they are.
    pub fn lines(&self, around: usize) -> Vec<String> {
        self.audit();
        crate::report::laid_out(&self.message, around)
    }

    /// [`ElabError::lines`] with each part of the message spelled as `spelled` spells it, and as antt does where that gives `None`. For a front end that writes a place, an
    /// advised import ([`crate::message::Part::Import`]), the refusal of an import ([`crate::message::Part::ImportRefused`]), a thing of antt's syntax that a sentence names
    /// ([`crate::message::Part::Notion`]) or a term otherwise ([`crate::message::antt_syntax::message_spelling`]).
    pub fn lines_spelling(
        &self,
        around: usize,
        spelled: &dyn Fn(&crate::message::Part) -> Option<String>,
    ) -> Vec<String> {
        self.audit();
        crate::report::laid_out_spelling(&self.message, around, spelled)
    }

    /// [`ElabError::lines_spelling`] of what was found alone, without the advice ([`crate::message::Message::without_the_advice`], which says what stays). For a front end
    /// that tells of several refusals which advise the same, and says the advice once ([`crate::message::Message::advice`]).
    pub fn lines_of_what_was_found(
        &self,
        around: usize,
        spelled: &dyn Fn(&crate::message::Part) -> Option<String>,
    ) -> Vec<String> {
        crate::report::laid_out_spelling(&self.message.without_the_advice(), around, spelled)
    }

    /// The host's own name for this refusal, if it is a host's and the host gave it one ([`crate::plugin::Refusal::with`], [`crate::message::Message::hosts`]).
    pub fn hosts(&self) -> Option<crate::span::Handle> {
        self.message.hosts()
    }

    /// [`ElabError::words`] of [`crate::message::Message::plain`]: for holding two refusals against each other by what they are about, and for a
    /// note that quotes a refusal and stays with a declaration that may be saved.
    pub(crate) fn plain_words(&self) -> String {
        crate::message::antt_syntax::message(&self.message.plain())
    }

    /// [`ElabError::words`] with each place that the message names written as `written` writes it, in place of antt's `3:9`. For a
    /// host that made the text from a file of its user's, where line 3 is another line
    /// ([`crate::message::antt_syntax::message_placing`]).
    pub fn words_placing(&self, written: &dyn Fn(&crate::message::Place) -> String) -> String {
        self.audit();
        crate::message::antt_syntax::message_placing(&self.message, written)
    }

    /// This error, marked [`ElabError::cut_short`].
    pub(crate) fn cut_short(mut self, by: CutShort) -> ElabError {
        self.cut_short = Some(by);
        self
    }

    /// This error, with `expected`, the type its text is matched or checked against, and `actual`,
    /// the type that text itself has, each as its message shows it (replacing any it had). Given
    /// both, it also puts [`crate::report::where_they_differ`]'s clause, if any, before the message.
    pub fn with_sides(
        mut self,
        expected: Option<crate::message::Part>,
        actual: Option<crate::message::Part>,
    ) -> ElabError {
        let mut alike_as_quoted = false;
        if let (Some(expected), Some(actual)) = (&expected, &actual) {
            alike_as_quoted = self.message.adding(
                || {
                    use crate::matter::{ShownTerm, Side, SideIs};
                    Some(crate::matter::Added::WhereTheSidesDiffer {
                        compared: crate::matter::Compared::Types,
                        one: Side {
                            is: SideIs::Expected,
                            term: ShownTerm::try_of(expected)?,
                        },
                        other: Side {
                            is: SideIs::Found,
                            term: ShownTerm::try_of(actual)?,
                        },
                    })
                },
                |message| {
                    use crate::matter::SideIs;
                    let sides = [(&SideIs::Expected, expected), (&SideIs::Found, actual)];
                    begin_with_where_the_sides_differ(
                        message,
                        &crate::matter::Compared::Types,
                        sides,
                    )
                },
            );
        }
        let mut told = self.with_sides_as_data(expected, actual);
        if let Some(sides) = &mut told.sides {
            sides.alike_as_quoted = alike_as_quoted;
        }
        told
    }

    /// [`Self::with_sides`] of two types that the message's cap has cut. `further`: the two printed further ([`super::shows::Elab::two_types_further_on`]): the clause in
    /// front is made of those, and the message quotes the two as it did.
    pub(crate) fn with_sides_that_part_further_on(
        mut self,
        expected: crate::message::Part,
        actual: crate::message::Part,
        further: &[crate::message::Part; 2],
    ) -> ElabError {
        let alike_as_quoted = self.message.adding(
            || {
                use crate::matter::ShownTerm;
                Some(crate::matter::Added::WhereTheSidesDifferFurtherOn {
                    expected: ShownTerm::try_of(&expected)?,
                    actual: ShownTerm::try_of(&actual)?,
                    expected_further: ShownTerm::try_of(&further[0])?,
                    actual_further: ShownTerm::try_of(&further[1])?,
                })
            },
            |message| {
                let further = [&further[0], &further[1]];
                begin_with_where_the_sides_differ_further_on(message, [&expected, &actual], further)
            },
        );
        let mut told = self.with_sides_as_data(Some(expected), Some(actual));
        if let Some(sides) = &mut told.sides {
            sides.alike_as_quoted = alike_as_quoted;
        }
        told
    }

    /// This error, with the clause on where its two sides first differ as printed before what it found, noted as data ([`crate::matter::Added::WhereTheSidesDiffer`]): for two sides that are
    /// no mismatch's two types, which [`Self::with_sides`] takes. Each side: which it is, and the part by which the sentence shows it. (A side that is no term, as a level is, is not noted: the
    /// message is then marked.)
    pub(crate) fn beginning_with_where_they_differ(
        mut self,
        compared: crate::matter::Compared,
        [one, other]: [(crate::matter::SideIs, &crate::message::Part); 2],
    ) -> ElabError {
        self.message.adding(
            || {
                use crate::matter::{ShownTerm, Side};
                Some(crate::matter::Added::WhereTheSidesDiffer {
                    compared: compared.clone(),
                    one: Side {
                        is: one.0.clone(),
                        term: ShownTerm::try_of(one.1)?,
                    },
                    other: Side {
                        is: other.0.clone(),
                        term: ShownTerm::try_of(other.1)?,
                    },
                })
            },
            |message| {
                let sides = [(&one.0, one.1), (&other.0, other.1)];
                begin_with_where_the_sides_differ(message, &compared, sides)
            },
        );
        self
    }

    /// [`Self::with_sides`] that leaves the message as it is.
    pub(crate) fn with_sides_as_data(
        mut self,
        expected: Option<crate::message::Part>,
        actual: Option<crate::message::Part>,
    ) -> ElabError {
        self.sides = (expected.is_some() || actual.is_some()).then(|| {
            Box::new(Sides {
                expected,
                actual,
                as_solved: false,
                unfolded_first: None,
                alike_as_quoted: false,
            })
        });
        self
    }

    /// This error with [`Sides::as_solved`] set so. It does nothing to an error that has no sides.
    pub(crate) fn with_sides_as_solved(mut self, as_solved: bool) -> ElabError {
        if let Some(sides) = &mut self.sides {
            sides.as_solved = as_solved;
        }
        self
    }

    /// This error with [`Sides::unfolded_first`] set to `calls`. It does nothing to an error that has no sides.
    pub(crate) fn with_the_calls_unfolded_first(
        mut self,
        calls: Option<[crate::message::Part; 2]>,
    ) -> ElabError {
        if let Some(sides) = &mut self.sides {
            sides.unfolded_first = calls;
        }
        self
    }

    /// [`Sides::unfolded_first`], in antt's syntax.
    pub fn unfolded_first(&self) -> Option<[String; 2]> {
        let calls = self.sides.as_ref()?.unfolded_first.as_ref()?;
        Some(calls.each_ref().map(|call| call.print().into_text()))
    }

    /// [`Sides::as_solved`]; false of an error that has no sides.
    pub fn sides_are_as_solved(&self) -> bool {
        self.sides.as_ref().is_some_and(|s| s.as_solved)
    }

    /// The type the error's text is matched or checked against, in antt's syntax.
    pub fn expected(&self) -> Option<String> {
        let side = self.sides.as_ref()?.expected.as_ref()?;
        Some(side.print().into_text())
    }

    /// The type the error's text itself has, gives or was annotated with, in antt's syntax.
    pub fn actual(&self) -> Option<String> {
        let side = self.sides.as_ref()?.actual.as_ref()?;
        Some(side.print().into_text())
    }

    /// This error, with the places its message's legend names.
    pub fn with_related(mut self, related: Vec<Related>) -> ElabError {
        self.related = related;
        self
    }

    /// Lists each of `names` under `related` as not in scope ([`Related::NotInScope`]), once, and says nothing in words.
    pub(crate) fn lists_as_not_in_scope(&mut self, names: impl IntoIterator<Item = String>) {
        for name in names {
            let name = crate::names::shown(&name).into_owned();
            let it = Related::NotInScope { name };
            if !self.related.contains(&it) {
                self.related.push(it);
            }
        }
    }

    /// This error, recording that its message names `m` as not yet determined.
    pub fn about(mut self, m: antt_terms::syntax::MetaId) -> ElabError {
        (self.open, self.open_is_a_level) = (m.0, false);
        self
    }

    /// [`Self::about`], of a level metavariable.
    pub(crate) fn about_a_level(mut self, p: antt_terms::level::LevelParam) -> ElabError {
        (self.open, self.open_is_a_level) = (p.0, true);
        self
    }

    /// The metavariable that the message names as not yet determined (`Elab::undetermined_as_data`); `None` otherwise.
    pub fn undetermined(&self) -> Option<antt_terms::syntax::MetaId> {
        (self.open != u32::MAX && !self.open_is_a_level)
            .then_some(antt_terms::syntax::MetaId(self.open))
    }

    /// Whether this error refuses a `where`-bound function whose body leaves something open.
    pub(crate) fn is_of_a_blank_in_a_where_block(&self) -> bool {
        use crate::matter::{Matter, cannot_infer::Finding};
        matches!(self.message.matter(), Some(Matter::CannotInfer(it))
            if matches!(**it, Finding::NotDeterminedByTheWhereBlock { .. }))
    }

    /// [`Self::undetermined`], of a level metavariable.
    #[cfg(test)]
    pub(crate) fn undetermined_level(&self) -> Option<antt_terms::level::LevelParam> {
        (self.open_is_a_level).then_some(antt_terms::level::LevelParam(self.open))
    }

    /// The refusal of a mention at `span` of the name `name`, which was not admitted, raised in the arena `arena` ([`Self::arena`], as kept): what the elaborator raises where it meets such a
    /// name as a head. It is made of these three alone, so a checked file can keep it and a later run can say it again. (All three are functions of the module's
    /// text: an arena's number counts the arenas of its module, [`crate::ast::Ast::tree`].)
    pub(crate) fn of_a_name_that_was_not_admitted(span: Span, name: &str, arena: u32) -> ElabError {
        let item = super::named_bare_with_no_whole_name(name);
        let finding = crate::matter::depends_on_unadmitted::Finding::NotAdmitted { item };
        let mut refusal = ElabError::depends_on(span, name, ElabError::of(span, finding).message);
        refusal.arena = arena;
        refusal
    }

    /// The `DependsOnUnadmitted` error about the unadmitted declaration `name`. The words make it through [`super::shows::Elab::rests_on`].
    pub fn depends_on(
        span: Span,
        name: &str,
        message: impl Into<crate::message::Message>,
    ) -> ElabError {
        ElabError {
            kind: ElabErrorKind::DependsOnUnadmitted,
            span,
            message: message.into(),
            related: Vec::new(),
            sides: None,
            name: Some(name.into()),
            open: u32::MAX,
            open_is_a_level: false,
            cut_short: None,
            limit: None,
            also: None,
            arena: 0,
        }
    }

    /// `line:col: Kind: words` ([`Self::words`]), positions 1-based. With no line and column where the error stands at what a host built.
    pub fn render(&self, src: &str) -> String {
        if let crate::span::Placed::Ticket(_) = self.span.placed() {
            return format!("{}: {}", self.kind.name(), self.words());
        }
        let (l, c) = LineMap::new(src).line_col(src, self.span.start);
        format!("{l}:{c}: {}: {}", self.kind.name(), self.words())
    }
}

impl From<crate::error::SyntaxError> for ElabError {
    fn from(e: crate::error::SyntaxError) -> ElabError {
        let kind = match e.kind {
            crate::error::SyntaxErrorKind::Parse => ElabErrorKind::Parse,
            crate::error::SyntaxErrorKind::Layout => ElabErrorKind::Layout,
            crate::error::SyntaxErrorKind::ResourceLimit => ElabErrorKind::ResourceLimit,
        };
        // (the parser's one limit is the stack)
        let stack = (kind == ElabErrorKind::ResourceLimit).then_some(Limit::Stack);
        ElabError::new(kind, e.span, e.message).limited_by(stack)
    }
}

/// The words of [`ElabError::internal`], for a refusal that is not yet an `ElabError`.
pub(crate) fn blaming_antt(what: impl std::fmt::Display) -> String {
    format!(
        "internal error: {what}. This is a bug in antt, not in this file. Please report it, with the file"
    )
}

impl From<crate::scope::ScopeError> for ElabError {
    fn from(e: crate::scope::ScopeError) -> ElabError {
        let kind = match e.kind {
            crate::scope::ScopeErrorKind::Internal => ElabErrorKind::Internal,
            crate::scope::ScopeErrorKind::Scope | crate::scope::ScopeErrorKind::NotChecked => {
                ElabErrorKind::Scope
            }
            crate::scope::ScopeErrorKind::ResourceLimit => ElabErrorKind::ResourceLimit,
        };
        // (mostly the stack; the builder's bounds on nesting stand in for it)
        let met = (kind == ElabErrorKind::ResourceLimit)
            .then(|| crate::matter::resource_limit::met_by(&e.message));
        // A path of the text leads through a module that the file cannot have, for a reason that says nothing against any text: a limit or a bug of antt's stopped the module. Then
        // this refusal says nothing against the text either. Of several limits, the one that a verdict goes by.
        let (kind, for_want_of) = match kind {
            ElabErrorKind::Scope if e.message.not_had().any(|why| why.is_a_bug_of_antts()) => {
                (ElabErrorKind::Internal, None)
            }
            ElabErrorKind::Scope => {
                let limits = e.message.not_had().filter_map(|why| why.limit());
                (kind, limits.min_by_key(|limit| limit.rank()))
            }
            kind => (kind, None),
        };
        ElabError::new(kind, e.span, e.message).limited_by(met.or(for_want_of))
    }
}

pub type EResult<T> = Result<T, ElabError>;

/// The refusal that `refusal` makes, made OUT OF LINE. A finding is built by value, at the size of the largest variant of its home, and so are the words' temporaries: inlined, they
/// would lie in the frame of the function that refuses.
#[cold]
#[inline(never)]
pub(crate) fn refused<T>(refusal: impl FnOnce() -> ElabError) -> EResult<T> {
    Err(refusal())
}

/// What the refusal `old` says: for the closure of [`ElabError::of_checked`] at a place that was `return self.err(…)`, so that the old expression stays as it was
/// (docs/elaborator/messages-as-data.md, section 6, step 3).
#[expect(
    dead_code,
    reason = "no place that refuses by `self.err(…)` is being converted just now: the next change that converts one calls this, and takes this line out"
)]
pub(crate) fn said(old: EResult<()>) -> crate::message::Message {
    old.expect_err("it makes a refusal").message
}

crate::wire!(struct ElabError {
    kind, span, message, related, sides, name, open, open_is_a_level, cut_short, limit, also, arena,
});
crate::wire!(
    enum CutShort {
        ByALimit,
        AtACeiling,
    }
);
crate::wire!(struct Others(errors));
crate::wire!(struct Sides { expected, actual, as_solved, unfolded_first, alike_as_quoted });
crate::wire!(enum Related {
    Introduced { name, describe, at },
    Decided { placeholder, by },
    Clause { at },
    Pattern { at },
    Abstract { definition },
    Guessed { definition },
    Unlike { sides, places },
    RefusedAt { sides, beneath, waits_for },
    NotInScope { name },
    Beneath { binders },
    PartOfTheGoal(part),
    PartLeft(part),
    HeadOf(head),
});
crate::wire!(struct HeadOf { shown, call });
crate::wire!(struct Call { head, then });
crate::wire!(enum Then {
    Argument { term, call },
    Field(label),
});
crate::wire!(struct PartLeft { binders, stated, computed, normal, within });
crate::wire!(struct PartOfTheGoal { of, place, at, stated, computed });
crate::wire!(
    enum Limit {
        Steps,
        Toil,
        Bytes,
        Rows,
        Stack,
        Ids,
        Arena,
        Memory,
    }
);
crate::wire!(struct LimitMet(figures));
crate::wire!(
    enum ElabErrorKind {
        Parse,
        Layout,
        ResourceLimit,
        NoModule,
        Scope,
        ImplicitRequired,
        ImplicitNotDetermined,
        CannotInfer,
        ExpectedFunctionType,
        ExpectedRecord,
        ExpectedType,
        ConstructorOfWrongType,
        TypeMismatch,
        BoundaryMismatch,
        LevelTooLarge,
        NumeralTooLarge,
        NotStrictlyPositive,
        NotASignature,
        NestedRecursion,
        KernelRejected(kind),
        DependsOnUnadmitted,
        NotYetSupported,
        Unsupported,
        NotExactSplit,
        OverlappingClauses,
        MissingCases,
        NotStructural,
        ConstructorArity,
        ExpectedDataType,
        UnreachableClause,
        IndexEquationNotSolved,
        ClauseNotConfirmed,
        ScrutineeInCase,
        RewriteNoOccurrence,
        RewriteMotiveIllTyped,
        RewriteUndetermined,
        RewriteNeedsPath,
        RewriteIntoPretype,
        TacticRefused,
        NoProofFound,
        Internal,
    }
);
