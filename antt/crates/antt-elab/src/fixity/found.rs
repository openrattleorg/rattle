// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the operator parser finds, as data (`crate::matter::scope`; docs/elaborator/messages-as-data.md): one function for each refusal.
//!
//! EACH IS COLD AND OUT OF LINE, AND TAKES PLAIN ARGUMENTS: numbers, places, references to what lies in memory anyway. The climb recurses as deep as the operators nest, and how deep a text may
//! nest hangs on its functions' frames: a finding is built by value, and so are its words' temporaries, and a closure that captures something lies in the frame of the function that makes it. Each
//! gives a `Result` of whatever type its caller returns, so that the caller's frame needs no slot for the error ([`FResult`]); but `of_a_refused_open`, which only notes something, gives an `Option`.

use super::*;
use crate::matter::scope::{self as home, Finding};
use crate::matter::{Matter, NamePart, NamedItem};
use crate::message::Message;
use crate::scope::{name_part, operator_as_kept, operator_named};

/// What a function of the climb gives. A REFUSAL IS SHARED. [`Resolver::expr`] keeps each read's result in its memo, so a refusal at the far end of a chain is kept once for each level that it comes
/// up through; and a finding can be large: it can list every operator in scope that has some part. Copied at each level it cost the chain's length times that list, in room and in time
/// (`tests::fixity::long_operator_chains_are_linear`, the shape `refused`). It also keeps a result small, in frames that are paid once for each level.
pub(super) type FResult<T> = Result<T, Rc<FixityError>>;

/// `e`, as a function of the climb gives it.
fn shared<T>(e: FixityError) -> FResult<T> {
    Err(Rc::new(e))
}

/// A fixity as data.
fn declared(Fixity { assoc, level }: Fixity) -> home::Fixity {
    home::Fixity {
        assoc: match assoc {
            Assoc::Non => home::Assoc::Non,
            Assoc::Left => home::Assoc::Left,
            Assoc::Right => home::Assoc::Right,
        },
        level,
    }
}

/// The least level that an operand's own operator may have, where an operator was found to lie below it: so it is above 0.
fn least(min: i64) -> u64 {
    min.max(0) as u64
}

impl FixityError {
    /// The error of `finding`, found at `span`.
    fn of(span: Span, finding: Finding) -> FixityError {
        FixityError {
            span,
            message: Message::of(finding),
            kind: ScopeErrorKind::Scope,
            barred: None,
        }
    }

    /// The operator `barred` reads the sequence, or is written as a section, and cannot be used. (Where the
    /// scope says why, that is said instead: `Scoper::refuse_barred`.)
    #[cold]
    #[inline(never)]
    pub(super) fn part_cannot_stand<O: Operators>(
        ops: &O,
        part: &str,
        span: Span,
        barred: OpId,
    ) -> FixityError {
        let operators = ops
            .with_part(part)
            .into_iter()
            .map(|id| operator_named(ops.name(id)))
            .collect();
        FixityError {
            barred: Some(barred),
            ..FixityError::of(
                span,
                Finding::PartCannotStandHere {
                    part: name_part(part),
                    operators,
                },
            )
        }
    }

    /// `used`, at `span`, begins as `hidden` does, which is barred, and their fixities clash: a debt unpaid.
    #[cold]
    #[inline(never)]
    pub(super) fn begins_like_a_hidden<O: Operators>(
        ops: &O,
        used: OpId,
        hidden: OpId,
        span: Span,
    ) -> FixityError {
        let with_its_fixity = |op: OpId| {
            Box::new(home::OperatorInScope {
                operator: operator_named(ops.name(op)),
                fixity: ops.fixity(op).map(declared),
            })
        };
        FixityError::of(
            span,
            Finding::FirstPartSharedWithAHiddenOperator {
                used: with_its_fixity(used),
                hidden: with_its_fixity(hidden),
            },
        )
    }

    /// The refusal of a sequence nested deeper than the reader can follow, at `span`.
    #[cold]
    #[inline(never)]
    pub(super) fn too_deep_at(span: Span, stack: StackBudget) -> FixityError {
        let stack_mib = (stack.bytes() >> 20) as u64;
        let finding = crate::matter::resource_limit::Finding::OperatorsNestTooDeep { stack_mib };
        FixityError {
            span,
            message: Message::of(finding),
            kind: ScopeErrorKind::ResourceLimit,
            barred: None,
        }
    }

    /// A part was tried as the first of operators for which no fixity is in scope, or more than one.
    #[cold]
    #[inline(never)]
    pub(crate) fn wants_a_fixity(&self) -> bool {
        matches!(self.message.matter(), Some(Matter::Scope(found)) if matches!(
            **found,
            Finding::NoFixityInScope { .. }
                | Finding::OperatorOfARefusedOpen { .. }
                | Finding::RecordOfAnOpenIsNotTold { .. }
                | Finding::FirstPartSharedButNotAFixity { .. }
                | Finding::FirstPartSharedButNotALevel { .. }
                | Finding::FirstPartSharedWithAHiddenOperator { .. }
        ))
    }
}

impl<O: Operators> Resolver<'_, O> {
    fn operator(&self, op: OpId) -> NamedItem {
        operator_named(self.name(op))
    }

    /// The place of the next item, or the end of the sequence.
    fn here(&self) -> Span {
        self.peek()
            .map(|i| i.span(self.ast))
            .unwrap_or_else(|| self.end_span())
    }

    /// When [`Self::first_part_only`]: that part.
    fn only_part_read(wanting: &[Cand]) -> Option<NamePart> {
        if !Self::first_part_only(wanting) {
            return None;
        }
        match wanting.first()?.pat.first() {
            Some(PatElem::Part(first)) => Some(name_part(first)),
            _ => None,
        }
    }

    /// The next item, at `span`, is a name part that stands where an operand is to begin. `awaited`: it ends the hole that is being parsed.
    #[cold]
    #[inline(never)]
    pub(super) fn no_operand_before<T>(&self, span: Span, awaited: bool) -> FResult<T> {
        let part = self.peek_part().unwrap_or("");
        let finding = Finding::OperandMissingBeforeAPart {
            part: name_part(part),
            awaited,
        };
        shared(FixityError::of(span, finding))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn no_operand_before_times<T>(&self, span: Span) -> FResult<T> {
        shared(FixityError::of(span, Finding::OperandMissingBeforeTimes))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn no_operand_at_the_end<T>(&self) -> FResult<T> {
        shared(FixityError::of(
            self.end_span(),
            Finding::OperandMissingAtTheEnd,
        ))
    }

    /// The probe's cold path: record that the stack gave out at the item about to be read (or
    /// the sequence's end) and return the error to unwind with.
    #[cold]
    #[inline(never)]
    pub(super) fn too_deep<T>(&mut self) -> FResult<T> {
        let span = self
            .peek()
            .map(|i| i.span(self.ast))
            .unwrap_or(self.seq_span);
        let e = FixityError::too_deep_at(span, self.stack);
        Err(self.gave_out.get_or_insert_with(|| Rc::new(e)).clone())
    }

    /// The next item, at `span`, cannot go on with the expression that was read.
    #[cold]
    #[inline(never)]
    pub(super) fn leftover<T>(&self, span: Span) -> FResult<T> {
        let finding = match self.peek() {
            Some(SeqItem::Part { text, .. }) => {
                let nud = self.t.starting_with(false, text).next().is_some();
                let operators = (self.t.with_part(text).into_iter())
                    .map(|id| self.operator(id))
                    .collect();
                let part = name_part(text);
                match nud {
                    true => Finding::ApplicationAsAnArgument { part, operators },
                    false => Finding::PartCannotStandHere { part, operators },
                }
            }
            Some(SeqItem::Section { op, .. }) => Finding::SectionAsAnArgument {
                operator: self.operator(*op),
            },
            Some(SeqItem::SigmaBinder(..)) => Finding::SigmaBinderAfterAnOperand,
            _ => Finding::CannotContinueTheExpression,
        };
        let mut refusal = FixityError::of(span, finding);
        if let ([.., SeqItem::Restrict(..)], Some(SeqItem::Operand(_))) =
            (&self.items[..self.pos], self.peek())
        {
            (refusal.message).advise_perhaps(home::A_SYSTEM_AS_AN_ARGUMENT);
        }
        shared(refusal)
    }

    /// `first` and `other` share the part at `span` as their first after a hole, and not a fixity.
    #[cold]
    #[inline(never)]
    pub(super) fn share_no_fixity<T>(&self, first: OpId, other: OpId, span: Span) -> FResult<T> {
        let in_scope = |op| {
            Box::new(home::OperatorInScope {
                operator: self.operator(op),
                fixity: self.fixity(op).map(declared),
            })
        };
        let finding = Finding::FirstPartSharedButNotAFixity {
            first: in_scope(first),
            other: in_scope(other),
        };
        shared(FixityError::of(span, finding))
    }

    /// If `op`, met at `span` with no fixity, is a name of an `open` line whose value was not typed: what the sequence is
    /// refused with ([`Resolver::met_refused`]).
    #[cold]
    #[inline(never)]
    pub(super) fn of_a_refused_open(&mut self, op: OpId, span: Span) -> Option<Rc<FixityError>> {
        let operator = || self.operator(op);
        let note = match self.t.info(op).declarable {
            Declarable::RefusedOpen => {
                let operator = operator();
                FixityError {
                    kind: ScopeErrorKind::NotChecked,
                    ..FixityError::of(span, Finding::OperatorOfARefusedOpen { operator })
                }
            }
            Declarable::OpenNotTold => {
                let operator = operator();
                FixityError::of(span, Finding::RecordOfAnOpenIsNotTold { operator })
            }
            _ => return None,
        };
        // (a refusal comes before a note)
        (self.met_refused)
            .take_if(|first| first.kind != note.kind && first.kind == ScopeErrorKind::NotChecked);
        Some(
            self.met_refused
                .get_or_insert_with(|| Rc::new(note))
                .clone(),
        )
    }

    /// [`Self::of_a_refused_open`] for each operator of which a part or a section stands in the sequence: the climb may have refused before it met one, or read its part as another operator's.
    #[cold]
    #[inline(never)]
    pub(super) fn notes_the_refused_opens(&mut self) {
        let mut asked = crate::hash::Set::<String>::new();
        for k in 0..self.items.len() {
            let (text, span) = match &self.items[k] {
                SeqItem::Part { text, span } => (text, *span),
                SeqItem::Section { op, span, .. } => match self.t.pattern(*op) {
                    [PatElem::Part(text), ..] | [_, PatElem::Part(text), ..] => (text, *span),
                    _ => continue,
                },
                _ => continue,
            };
            if !asked.insert(text.clone()) {
                continue;
            }
            for op in self.t.with_part(text) {
                let pattern = self.t.pattern(op);
                // (a barred one denotes nothing here)
                if !self.t.barred(op)
                    && [pattern.first(), pattern.last()].contains(&Some(&PatElem::Hole))
                    && self.fixity(op).is_none()
                {
                    self.of_a_refused_open(op, span);
                }
            }
        }
    }

    /// `op`, written as an operator at `span`, needs a fixity and has none.
    #[cold]
    #[inline(never)]
    pub(super) fn no_fixity<T>(&mut self, op: OpId, span: Span) -> FResult<T> {
        if let Some(note) = self.of_a_refused_open(op, span) {
            return Err(note);
        }
        let declarable = self.t.info(op).declarable;
        let finding = Finding::NoFixityInScope {
            operator: self.operator(op),
            could_be_declared: match declarable {
                Declarable::RefusedOpen | Declarable::OpenNotTold => unreachable!("taken above"),
                Declarable::Nowhere => home::FixityCouldBeDeclared::Nowhere,
                Declarable::ModuleBlock => home::FixityCouldBeDeclared::InItsModuleBlock,
                Declarable::RecordBody => home::FixityCouldBeDeclared::AmongTheFields,
                Declarable::Declaration => home::FixityCouldBeDeclared::WhereItIsDeclared,
                Declarable::Import => home::FixityCouldBeDeclared::InTheModuleThatDeclaresIt,
                Declarable::Opened => home::FixityCouldBeDeclared::InTheBlockOfTheOpenLine,
            },
        };
        let mut refusal = FixityError::of(span, finding);
        if let Some((part, other)) = self.may_go_on_instead() {
            let [part, other] = [part, self.name(other)].map(crate::names::shown);
            refusal.message.advise_perhaps(format!(
                "if `{part}` is meant as a part of `{other}`, put the operand before it in parentheses"
            ));
        }
        shared(refusal)
    }

    /// The next item, if it is a part behind an operand, and an operator that it could continue: one that begins there and has a fixity, or one that is open.
    fn may_go_on_instead(&self) -> Option<(&str, OpId)> {
        let with = |part: &str| (self.t.with_part(part), PatElem::Part(part.into()));
        let mut before = &self.items[..self.pos];
        // (a part that ends a place has an operand before it in its turn)
        while let [rest @ .., SeqItem::Part { text, .. }] = before {
            let (ops, it) = with(text);
            let mut patterns = ops.iter().map(|op| self.t.pattern(*op));
            let [.., PatElem::Hole, _] = patterns.find(|its| its.last() == Some(&it))? else {
                break;
            };
            before = rest;
        }
        if let [] | [.., SeqItem::Times(_) | SeqItem::SigmaBinder(..)] = before {
            return None;
        }
        let part = self.peek_part()?;
        let ((ops, it), open) = (with(part), self.stops.iter().flatten().any(|p| p == part));
        let other = ops.into_iter().find(|op| match self.t.pattern(*op) {
            [PatElem::Hole, first, ..] if *first == it => self.fixity(*op).is_some(),
            pattern => open && pattern[1..].contains(&it),
        });
        Some((part, other?))
    }

    /// The operator at `span`, of fixity `fixity`, cannot take what stands on its left, whose loosest operator has the level `on_the_left`.
    #[cold]
    #[inline(never)]
    pub(super) fn left_binds_looser<T>(
        &self,
        span: Span,
        on_the_left: u32,
        fixity: Fixity,
    ) -> FResult<T> {
        let finding = Finding::LeftBindsLooser {
            level_on_the_left: on_the_left,
            fixity: declared(fixity),
        };
        shared(FixityError::of(span, finding))
    }

    /// The operator at `span`, of fixity `later`, cannot stand beside one of fixity `earlier`.
    #[cold]
    #[inline(never)]
    pub(super) fn one_level_side_by_side<T>(
        &self,
        span: Span,
        earlier: Fixity,
        later: Fixity,
    ) -> FResult<T> {
        let finding = Finding::OneLevelSideBySide {
            earlier: declared(earlier),
            later: declared(later),
        };
        shared(FixityError::of(span, finding))
    }

    /// After an argument of the operators `longer`, none of `stop_parts`, with which they go on, stands next.
    #[cold]
    #[inline(never)]
    pub(super) fn part_expected<T>(&self, stop_parts: &[String], longer: &[Cand]) -> FResult<T> {
        let at_the_end = self.peek().is_none();
        let finding = Finding::PartExpectedToContinue {
            expected: stop_parts.iter().map(|s| name_part(s)).collect(),
            begun: longer.iter().map(|c| self.operator(c.op)).collect(),
            only_part_read: Self::only_part_read(longer),
            at_the_end,
        };
        shared(FixityError::of(self.here(), finding))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn no_operator_matches<T>(&self, span: Span) -> FResult<T> {
        shared(FixityError::of(span, Finding::NoOperatorMatches))
    }

    /// Each of `fitting` is complete, and fits what follows.
    #[cold]
    #[inline(never)]
    pub(super) fn ambiguous<T>(&self, span: Span, fitting: &[&Cand]) -> FResult<T> {
        let finding = Finding::AmbiguousOperator {
            candidates: fitting.iter().map(|c| self.operator(c.op)).collect(),
        };
        shared(FixityError::of(span, finding))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn section_fills_an_inner_place<T>(&self, span: Span, op: OpId) -> FResult<T> {
        let finding = Finding::SectionFillsAnInnerPlace {
            operator: operator_as_kept(self.name(op)),
        };
        shared(FixityError::of(span, finding))
    }

    /// The argument place of the operators `wanting` (each with `at` on that hole) is empty. `stray`: the next item is a part that begins no operand and wants one before it.
    #[cold]
    #[inline(never)]
    pub(super) fn empty_place<T>(&self, wanting: &[Cand], stray: bool) -> FResult<T> {
        let mut ended_by: Vec<NamePart> = Vec::new();
        for c in wanting {
            if let Some(PatElem::Part(s)) = c.pat.get(c.at + 1)
                && !ended_by.iter().any(|part| part.text() == s)
            {
                ended_by.push(name_part(s));
            }
        }
        let before = self.peek_part().filter(|_| stray);
        let finding = Finding::ArgumentPlaceOfAnOperatorIsEmpty {
            operators: wanting.iter().map(|c| self.operator(c.op)).collect(),
            ended_by,
            before: before.map(name_part),
            // its own next part standing there means the operator was meant, not a variable
            only_part_read: Self::only_part_read(wanting).filter(|_| !self.at_stop()),
        };
        shared(FixityError::of(self.here(), finding))
    }

    /// `(x : A) ×` at `span` begins an operand that takes no operator below the level `min`.
    #[cold]
    #[inline(never)]
    pub(super) fn sigma_type_as_a_tighter_operand<T>(&self, span: Span, min: i64) -> FResult<T> {
        let finding = Finding::SigmaTypeAsATighterOperand {
            least_level: least(min),
        };
        shared(FixityError::of(span, finding))
    }

    /// Something follows the body of a Σ type: the next item.
    #[cold]
    #[inline(never)]
    pub(super) fn something_after_the_body_of_a_sigma_type<T>(&self) -> FResult<T> {
        shared(FixityError::of(
            self.here(),
            Finding::SomethingAfterTheBodyOfASigmaType,
        ))
    }

    /// The prefix operators `first` and `other` share the part at `span` as their first, and have the levels `levels`.
    #[cold]
    #[inline(never)]
    pub(super) fn share_no_level<T>(
        &self,
        span: Span,
        (first, other): (OpId, OpId),
        (first_level, other_level): (u32, u32),
    ) -> FResult<T> {
        let finding = Finding::FirstPartSharedButNotALevel {
            first: Box::new(self.operator(first)),
            first_level,
            other: Box::new(self.operator(other)),
            other_level,
        };
        shared(FixityError::of(span, finding))
    }

    /// The prefix operator `op`, of level `level`, begins an operand at `span` that takes no operator below the level `min`.
    #[cold]
    #[inline(never)]
    pub(super) fn looser_prefix_as_an_operand<T>(
        &self,
        span: Span,
        op: OpId,
        level: u32,
        min: i64,
    ) -> FResult<T> {
        let finding = Finding::LooserPrefixAsAnOperand {
            operator: self.operator(op),
            level,
            least_level: least(min),
        };
        shared(FixityError::of(span, finding))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn section_needs_an_operand_on_its_left<T>(
        &self,
        span: Span,
        op: OpId,
    ) -> FResult<T> {
        let finding = Finding::SectionNeedsAnOperandOnItsLeft {
            operator: self.operator(op),
        };
        shared(FixityError::of(span, finding))
    }

    /// [`Self::looser_prefix_as_an_operand`] of a section of `op`.
    #[cold]
    #[inline(never)]
    pub(super) fn looser_section_as_an_operand<T>(
        &self,
        span: Span,
        op: OpId,
        level: u32,
        min: i64,
    ) -> FResult<T> {
        let finding = Finding::LooserSectionAsAnOperand {
            operator: self.operator(op),
            level,
            least_level: least(min),
        };
        shared(FixityError::of(span, finding))
    }

    /// The item at `span`, which follows a term and begins none, stands where an operand is to begin.
    #[cold]
    #[inline(never)]
    pub(super) fn follows_nothing<T>(&self, span: Span, what: FollowsATerm) -> FResult<T> {
        let finding = match what {
            FollowsATerm::Braces => Finding::BracesBeginAnOperand,
            FollowsATerm::Restriction => Finding::RestrictionBeginsAnOperand,
        };
        shared(FixityError::of(span, finding))
    }
}

/// An item of a sequence that follows a term.
#[derive(Clone, Copy)]
pub(super) enum FollowsATerm {
    Braces,
    Restriction,
}
