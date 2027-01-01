// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A printed type, read again where it was printed, to find which of its implicit arguments have to be written (s7 §7.2).

use crate::solver::NoCalls;
use crate::wait::{Ends, On};
use crate::{Called, Cx, El, Res};
use antt_tree::finding::ImplicitRequired::InstanceIsNotFilled;
use antt_tree::finding::{BlankOrigin, Kind, Matter, Thing};
use antt_tree::looks::Looks;
use antt_tree::made::{Ask, Mode};
use antt_tree::syntax::{DeclKind, Var};
use antt_tree::{Place, Tree};
use antt_values::hash::Set;
use antt_values::{BlankId, Machine, Name, Node, Tm};

/// Where the text is read. The tree's first variables are the entries, in order, and the text is the type of its root.
pub struct There {
    /// the type and the value of each, over those before it
    pub entries: Vec<(Tm, Option<Tm>)>,
    /// each is assumed after so many entries
    pub faces: Vec<(Tm, u32)>,
    pub symbols: Vec<u32>,
    /// how many entries are the blocks' parameters
    pub params: u32,
    /// the entries that an `elim` around takes apart
    pub matched: Vec<u32>,
    /// what was printed
    pub printed: Tm,
}

pub enum Reread {
    /// whether it is the type that was printed
    Read(bool),
    /// `true`: the reading ended at a refusal
    Open(Vec<LeftOut>, bool),
    Untold,
}

/// An implicit argument that the text leaves out.
pub struct LeftOut {
    /// the application
    pub at: Place,
    pub name: String,
    /// the open blanks in what was found for it, and whether it is more than one of them
    pub open: Vec<u32>,
    pub within: bool,
    /// the definition at the head of an instance that was found in its place
    pub found: Option<u32>,
}

pub fn reread(m: &mut Machine, tree: &Tree, looks: &dyn Looks, there: &There) -> Reread {
    let mode = Mode {
        ask: Ask::Whole,
        allow_holes: false,
        signature_recovery: false,
        hovers: true,
        asked: Default::default(),
        advice: true,
        probe: None,
        steps: u64::MAX,
        bytes: 0,
        floor: 0,
    };
    let mut el = El::new(m, tree, looks, &NoCalls, &mode, Default::default());
    (el.wording, el.sketch) = (true, true);
    looks.passes(antt_tree::looks::Door::Reread);
    el.begin_group();
    el.set_block_parameters((0..there.params as usize).map(Var::new).collect());
    let Some(cx) = el.rebuilt(there) else {
        return Reread::Untold;
    };
    el.looked.not_filled = Some(Vec::new());
    let read = el.read_again_in(cx);
    let mut lacks = el.looked.not_filled.take().unwrap_or_default();
    if let Err(no) = &read
        && let Matter::ImplicitRequired(InstanceIsNotFilled { binder, .. }) = no.matter
    {
        lacks.push((no.at, binder));
    }
    let named = |(at, it)| match it {
        Thing::Instance(name) => Some((at, Name(name.0), None)),
        _ => None,
    };
    match read {
        _ if !lacks.is_empty() => {
            Reread::Open(el.wanted(lacks.into_iter().filter_map(named)), false)
        }
        Ok(Some(read)) => {
            let [a, b] = [read, there.printed].map(|t| el.eval(cx, t));
            let same = el.m.conv_ty(cx.depth() as usize, a, b);
            let others = (!same).then(|| el.found_otherwise(read, there.printed));
            match others.filter(|it| !it.is_empty()) {
                Some(others) => Reread::Open(others, false),
                None => Reread::Read(same),
            }
        }
        Ok(None) => Reread::Open(el.left_out(), false),
        Err(no) if no.is_declined() || no.kind() == Kind::DependsOnUnadmitted => Reread::Untold,
        Err(no) => {
            assert!(no.kind() != Kind::Internal, "{}", no.code());
            Reread::Open(el.left_out(), true)
        }
    }
}

impl El<'_, '_> {
    fn rebuilt(&mut self, there: &There) -> Option<Cx> {
        let symbols = Vec::from_iter(there.symbols.iter().map(|&p| self.m.symbol_id(p)));
        let (empty, mut faces) = (self.empty_cx(), there.faces.iter().peekable());
        let mut cx = self.unfolding(empty, &symbols);
        for l in 0.. {
            while let Some(&(face, _)) = faces.next_if(|it| it.1 == l) {
                let face = self.eval(cx, face);
                let [clause] = self.branches(face)[..] else {
                    return None;
                };
                cx = self.assume(cx, clause, [0, 1, 0]);
            }
            let Some(&(ty, value)) = there.entries.get(l as usize) else {
                break;
            };
            let (called, ty) = (Called::Var(Var::new(l as usize)), self.eval(cx, ty));
            cx = match value.map(|it| self.later(cx, it)) {
                Some(value) => self.define(cx, called, ty, value),
                None => self.bind(cx, called, ty).0,
            };
        }
        Some((there.matched.iter()).fold(cx, |cx, &l| self.is_taken_apart(cx, l)))
    }

    /// None: something is left open.
    fn read_again_in(&mut self, cx: Cx) -> Res<Option<Tm>> {
        let DeclKind::Function { ty, .. } = self.tree[self.tree.root()].kind else {
            unreachable!("a signature")
        };
        let mark = self.mark();
        let read = self.ty(cx, ty, false)?.0.tm;
        // (it may be pasted where a text goes on)
        self.horizon(mark, Ends::TheText)?;
        self.levels_hold(mark)?;
        let whole = self.nothing_open() && self.nothing_waits();
        Ok(whole.then(|| self.m.zonk(cx.k, read)))
    }

    /// Instances that have to be written, each as if for a blank of its own.
    fn wanted(&self, all: impl Iterator<Item = (Place, Name, Option<u32>)>) -> Vec<LeftOut> {
        let each = |((at, name, found), k)| LeftOut {
            found,
            at,
            name: self.m.text_of(name),
            open: vec![k],
            within: false,
        };
        all.zip(0..).map(each).collect()
    }

    /// The instances that were looked up where the printed type has another term.
    fn found_otherwise(&mut self, read: Tm, printed: Tm) -> Vec<LeftOut> {
        let (mut found, terms) = (self.omitted_in_calls(false), self.m.terms);
        let (mut work, mut seen, mut all) = (vec![(read, printed, None)], Set::default(), vec![]);
        while let Some((a, b, inside)) = work.pop() {
            let inside = inside.or(found.iter().any(|it| it.2 == Ok(a)).then_some(a));
            let [xs, ys] = [a, b].map(|t| terms.children(t));
            if a == b || !seen.insert((a, b, inside)) {
                continue;
            } else if inside.is_some() && !(terms.alike_but_children(a, b) && xs.len() == ys.len())
            {
                all.extend(found.extract_if(.., |it| it.2.ok() == inside));
            } else if terms.tag(a) == terms.tag(b) {
                work.extend(xs.iter().zip(ys).map(|(&x, &y)| (x, y, inside)));
            }
        }
        let calls = |t| Some(self.m.outer_id(terms.def(terms.head_of(t))?.0.0).1);
        self.wanted(
            all.into_iter()
                .map(|it| (it.0, it.1, it.2.ok().and_then(calls))),
        )
    }

    fn left_out(&mut self) -> Vec<LeftOut> {
        let mut all = self.omitted_in_calls(true);
        for b in (0..self.m.blanks_made()[0]).map(BlankId) {
            let (BlankOrigin::Implicit { binder, .. } | BlankOrigin::Field { field: binder, .. }) =
                self.origin(b).what
            else {
                continue;
            };
            let Thing::Implicit(name) = binder else {
                continue;
            };
            if self.m.is_given_up(b) {
                continue;
            }
            let t = (!self.is_open(b)).then(|| self.m.own_term(b).tm);
            all.push((self.origin(b).at, Name(name.0), t.ok_or(b)));
        }
        let each = |(at, name, found): (_, _, Result<Tm, BlankId>)| {
            let (mut open, mut head) = (Vec::new(), found.ok());
            while let Some(Node::Lam(_, it) | Node::App(it, _)) = head.map(|t| self.m.node(t)) {
                head = Some(it);
            }
            match found {
                Ok(t) => self.all_open(t, &mut open),
                Err(b) => open.push(On::Blank(b)),
            }
            let blank = |it| {
                if let On::Blank(b) = it {
                    Some(b.0)
                } else {
                    None
                }
            };
            LeftOut {
                at,
                found: None,
                name: self.m.text_of(name),
                open: open.into_iter().filter_map(blank).collect(),
                within: head.is_some_and(|t| !matches!(self.m.node(t), Node::Blank(_))),
            }
        };
        all.into_iter().map(each).collect()
    }
}
