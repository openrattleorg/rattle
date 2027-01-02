// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The call's list: facts, records and sums are at hand; functions are read as rules and lemmas when they are first wanted.

use super::Call;
use super::hand::{Id, Is, stands, unknown};
use super::proof::Node as Pn;
use super::rules::{Given, Lemma};
use super::solve::From;
use super::told;
use crate::fields::Missed;
use crate::list::{Entry, Function, Head, Is as Names, Read};
use crate::no::{Class, No, Part, Res};
use crate::rules::quoted;
use antt_tree::Place;
use antt_tree::call::For;
use antt_tree::finding::Kind;
use antt_tree::syntax::TmId;
use antt_values::{Node, Tm, Val};
use std::rc::Rc;

const AT_FAULT: u8 = antt_tree::call::No::AT_FAULT;

pub struct Listed {
    pub at: Place,
    pub text: Option<TmId>,
    by_a_set: bool,
    is: Form,
    function: Option<Function>,
    item: Option<Id>,
    lemma: Option<Rc<Lemma>>,
}

enum Form {
    Definition(Head),
    Constructor(Head),
    Term(Read),
    /// search's; or a term that is passed over, since its type is open
    Function,
}

impl Call<'_, '_, '_> {
    pub fn take_the_list(&mut self, all: Vec<Entry>) -> Res {
        for it in all {
            let (at, by_a_set) = (it.at, it.by.is_some());
            let named = |head| match self.tc.definition(&head) {
                Some(_) => Form::Definition(head),
                None => Form::Constructor(head),
            };
            let forms = match it.is {
                Names::Name(heads) => heads.into_iter().map(named).collect(),
                Names::Where(_, Some(read)) | Names::Where(read, None) | Names::Term(read) => {
                    vec![Form::Term(read)]
                }
            };
            for is in forms {
                let (function, item, lemma) = Default::default();
                self.list.push(Listed {
                    at,
                    text: Some(it.text),
                    by_a_set,
                    is,
                    function,
                    item,
                    lemma,
                });
                self.lay_by(self.list.len() - 1)?;
            }
        }
        Ok(())
    }

    /// A term with no level to find is at hand. A name whose type shows that it has variables is left for later.
    fn lay_by(&mut self, k: usize) -> Res {
        let cx = self.cx;
        if let Form::Definition(head) = &self.list[k].is {
            let d = self.tc.definition(head).expect("a definition").0;
            let (ty, given) = (self.tc.m.type_text(d), head.args.len());
            let m = &*self.tc.m;
            let cod = |&t: &Tm| {
                if let Node::Pi(_, it) = m.node(t) {
                    Some(it)
                } else {
                    None
                }
            };
            let rest = std::iter::successors(Some(ty), cod).nth(given + 1);
            if rest.is_some_and(|t| m.terms.mentions(t, 0, 1)) {
                return Ok(());
            }
        }
        let Some(f) = self.function(k) else {
            // (a name that was not admitted has no type, and the core says so)
            let (kind, at) = (Kind::DependsOnUnadmitted, self.list[k].at);
            return match self.list[k].is {
                Form::Constructor(_) => Ok(()),
                _ => Err(No::new(kind, Class::EntryUnusable, "", at)),
            };
        };
        if let Form::Term(read) = &self.list[k].is {
            let text = read.text;
            let (term, ty) = self.tc.at_level_0(cx, (f.term, f.ty), &f.levels);
            if self.tc.m.terms.var(term).is_none() {
                self.tc.dropped_unless_kept(text, term, ty);
            }
        }
        // (what the entry's own text leaves open in its type is no hypothesis to pass over)
        let (open, mut all) = (unknown(self.tc, cx, f.ty), Vec::new());
        if self.tc.determined(cx, f.ty).is_err() {
            (self.tc.m).every_open(f.ty, &mut Default::default(), &mut all);
        }
        let own = |&it: &_| {
            !matches!(
                stands(self.tc, it),
                Some(For::Argument | For::Instance | For::Hole) | None
            )
        };
        if let Some(waits) = all.into_iter().find(own) {
            let what = (f.ty, "this entry's type", self.list[k].at);
            return Err(told::not_determined(self.tc, what, waits));
        }
        if let (Some(text), true) = (self.list[k].text, open.is_some()) {
            self.tc.tells_of_an_open_entry(self.list[k].at, text, f.ty);
            (self.list[k].is, self.list[k].function) = (Form::Function, None);
        } else if f.levels.is_empty() {
            let value = self.tc.m.later_in(cx.env, f.term);
            let (proof, ty) = (self.pf(Pn::Tm(f.term, cx.depth)), f.ty);
            let it = self.item(cx, Given { proof, value, ty }, From::AtHand, None);
            self.is_no_function_at_hand(it);
            self.hand.listed.push(it);
            self.list[k].item = Some(it);
        }
        Ok(())
    }

    pub fn function(&mut self, k: usize) -> Option<Function> {
        let it = &self.list[k];
        if it.function.is_none() {
            self.list[k].function = match &it.is {
                Form::Definition(head) => self.tc.named_function(head),
                Form::Constructor(head) => self
                    .tc
                    .constructor(head)
                    .and_then(|_| self.tc.con_function(head)),
                Form::Term(read) => Some(self.tc.function(read)),
                Form::Function => None,
            };
        }
        self.list[k].function.clone()
    }

    pub fn take_values(&mut self, all: &[(Val, Val)]) {
        for &(value, ty) in all {
            if self.is_open(self.cx, [ty, value]) {
                continue;
            }
            let proof = self.pf(Pn::Val(value));
            let it = self.item(self.cx, Given { proof, value, ty }, From::AtHand, None);
            self.hand.listed.push(it);
        }
    }

    pub fn take_functions(&mut self, all: Vec<Function>) {
        let listed = |it| Listed {
            at: self.tc.at,
            text: None,
            by_a_set: true,
            is: Form::Function,
            function: Some(it),
            item: None,
            lemma: None,
        };
        self.list.extend(all.into_iter().map(listed));
        self.asks_the_rules_again();
    }

    /// None in search's first question.
    pub fn listed_lemmas(&mut self) -> Rc<[Rc<Lemma>]> {
        if !self.later.by_lemmas {
            return Rc::default();
        } else if let Some(known) = &self.listed {
            return known.clone();
        }
        for k in 0..self.list.len() {
            let may = (self.list[k].item).is_none_or(|it| self.hand.items[it].is == Is::Function);
            let f = may.then(|| self.function(k)).flatten();
            self.list[k].lemma = f.and_then(|f| self.lemma(self.cx, f, false));
        }
        let all = self.list.iter().filter_map(|it| it.lemma.clone());
        self.listed.insert(all.collect()).clone()
    }

    pub fn entry_of(&self, lemma: u32) -> Option<Part> {
        let is = |it: &&Listed| it.lemma.as_ref().is_some_and(|it| it.number == lemma);
        self.list.iter().find(is)?.text.map(quoted)
    }

    pub fn missed_in(&mut self, k: usize) -> Missed {
        let walked = self.list[k]
            .item
            .map(|it| self.walked(self.cx, &[it], true));
        walked.map_or(Missed::default(), |it| it.missed.clone())
    }

    fn is_unread(&mut self, k: usize) -> bool {
        if self.list[k].item.is_some_and(|it| self.is_a_fact(it)) {
            return false;
        }
        self.listed_lemmas();
        let it = &self.list[k];
        it.lemma.is_none() && it.function.is_some() && it.item.is_none_or(|it| !self.serves(it))
    }

    /// An entry that is not read stops no proof. If there is none, a term that is not read is the refusal, and a name follows the reason.
    pub fn with_what_is_unread(&mut self, done: Res<Tm>) -> Res<Tm> {
        let no = match done {
            Ok(proof) => {
                for k in 0..self.list.len() {
                    if !self.list[k].by_a_set && self.is_unread(k) {
                        let at = self.list[k].at;
                        self.tc
                            .note(at, "omega-does-not-read-this-entry", Vec::new());
                    }
                }
                return Ok(proof);
            }
            Err(no) if no.looked() || no.code == told::NOT_READ => no,
            Err(no) => return Err(no),
        };
        let unread = Vec::from_iter((0..self.list.len()).filter(|&k| self.is_unread(k)));
        let a_term = |k: &&usize| matches!(self.list[**k].is, Form::Term(_));
        match (unread.iter().find(a_term), unread.first()) {
            (Some(&k), _) => Err(self.term_not_read(k)),
            (_, Some(&k)) => {
                let besides = vec![("refusal", Part::No(self.entry_not_read(k)))];
                let mut no = no.with("@more", Part::Form("besides", besides));
                (no.at, no.says_little) = (self.list[k].at, Some(AT_FAULT));
                // (a row goes past a call that cannot use its list)
                if self.tc.stands.tried || self.tc.stands.in_a_try {
                    no.class = Class::EntryUnusable;
                }
                if let Form::Definition(head) = &self.list[k].is {
                    let d = self.tc.definition(head).map(|it| it.0);
                    no = no.with(
                        "@more",
                        crate::rw::to_compute_with(self.list[k].text.zip(d)),
                    );
                }
                Err(no)
            }
            _ => Err(no),
        }
    }

    /// One that leaves a level which nothing shows is not determined.
    fn term_not_read(&mut self, k: usize) -> Box<No> {
        if let Form::Term(read @ Read { levels: 1.., .. }) = &self.list[k].is {
            let term = self.tc.opened(read).term;
            if let Some(open) = self.tc.m.first_in_term(term) {
                let shown = Part::Tm(self.cx, term);
                return No::not_determined(self.list[k].at, shown, "this entry").about(open);
            }
        }
        self.entry_not_read(k)
    }
}
