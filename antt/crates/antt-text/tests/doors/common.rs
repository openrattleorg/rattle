// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the tests of the kernel's public API share: short ways to write terms and declarations, and
//! to say in a failure which sentence of a document is at stake.
// (each file that has this module uses a part of it)
#![allow(dead_code)]

pub use antt_text::{digest, hash, print, words};

use antt_terms::Globals;
use antt_terms::data::{ConSig, DataSig, SortSig};
use antt_terms::globals::PreparedItem;
use antt_terms::level::{Level, LevelParam};
use antt_terms::record::RecordSig;
use antt_terms::syntax::{ConRef, DataId, Ix, LevelArgs, SortRef, Terms, Tm, TmId};

pub fn var(ts: &Terms, i: u32) -> TmId {
    ts.add(Tm::Var(Ix(i)))
}

/// `Type l`.
pub fn universe(ts: &Terms, l: Level) -> TmId {
    ts.add(Tm::Type(ts.level(l)))
}

pub fn zero() -> Level {
    Level::constant(0)
}

/// The first level parameter of the declaration being written.
pub fn alpha() -> Level {
    Level::param(LevelParam(0), 0)
}

pub fn levels(ts: &Terms, ls: &[Level]) -> LevelArgs {
    let ids: Vec<_> = ls.iter().map(|l| ts.level(l.clone())).collect();
    ts.level_args(&ids)
}

pub fn apps(ts: &Terms, f: TmId, xs: &[TmId]) -> TmId {
    xs.iter().fold(f, |f, &x| ts.add(Tm::App(f, x)))
}

/// `X {ls} xs`, for the first sort `X` of `data`.
pub fn sort(ts: &Terms, data: DataId, ls: &[Level], xs: &[TmId]) -> TmId {
    let former = ts.add(Tm::DataTy(SortRef { data, sort: 0 }, levels(ts, ls)));
    apps(ts, former, xs)
}

/// `c xs`: the form of a point constructor.
pub fn point(ts: &Terms, data: DataId, con: u32, xs: &[TmId]) -> TmId {
    ts.add(Tm::Con(ConRef { data, con }, ts.args(xs)))
}

/// `i = end`, for the variable of index `i` and the endpoint `end`.
pub fn at_end(ts: &Terms, i: u32, end: Tm) -> TmId {
    ts.add(Tm::CofEq(var(ts, i), ts.add(end)))
}

/// A constructor of sort #0 with no field, index or dimension.
pub fn constant(name: &str) -> ConSig {
    ConSig {
        name: name.into(),
        fields: vec![],
        sort: 0,
        target_indices: vec![],
        dims: vec![],
        boundary: vec![],
    }
}

/// `data … : Type 0` with the sorts `sorts` and the constructors `cons`.
pub fn data(sorts: Vec<SortSig>, cons: Vec<ConSig>) -> DataSig {
    DataSig {
        level_names: vec![],
        level: zero(),
        params: vec![],
        sorts,
        cons,
    }
}

/// `data name : Type 0` with the constructors `cons`.
pub fn plain(name: &str, cons: Vec<ConSig>) -> DataSig {
    let sort = SortSig {
        name: name.into(),
        indices: vec![],
    };
    data(vec![sort], cons)
}

/// `record name : Type 0` with no field.
pub fn empty_record(name: &str) -> RecordSig {
    RecordSig {
        name: name.into(),
        level_names: vec![],
        level: zero(),
        params: vec![],
        fields: vec![],
    }
}

/// `data Two : Type 0 = a | b`.
pub fn two(g: &mut Globals) -> DataId {
    g.add_data(&plain("Two", vec![constant("a"), constant("b")]))
        .expect("Two")
}

/// `data S¹ : Type 0 = base | loop [i] [i = 0 ↦ base | i = 1 ↦ base]`.
pub fn circle(g: &mut Globals) -> DataId {
    let (ts, own) = (g.terms(), g.next_data_id());
    let base = point(ts, own, 0, &[]);
    let lp = ConSig {
        dims: vec!["i".into()],
        boundary: vec![(at_end(ts, 0, Tm::I0), base), (at_end(ts, 0, Tm::I1), base)],
        ..constant("loop")
    };
    g.add_data(&plain("S¹", vec![constant("base"), lp]))
        .expect("the circle")
}

/// `items` as one load on this thread: checked in order up to the first refusal, which comes back, and installed so far.
/// The load's end spends every other prepared id.
pub fn loaded<const N: usize>(
    g: &mut Globals,
    items: [PreparedItem; N],
) -> Result<(), antt_terms::Error> {
    let load = g.begin_checking(&items.each_ref());
    let mut worker = load.worker(g.limits().stack);
    let verdict = (items.into_iter()).try_for_each(|item| worker.check(item).verdict);
    drop(worker);
    g.finish_checking(load);
    verdict
}

/// A sentence that a test holds, as its failure message names it: where it stands, and its words.
#[derive(Clone, Copy)]
pub struct Said {
    pub at: &'static str,
    pub words: &'static str,
}

impl std::fmt::Display for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: \"{}\"", self.at, self.words)
    }
}

/// Runs `body` on a thread of its own and gives it five minutes, far longer than it needs. For work
/// whose answer is the same however it is done, so that only the time tells. `suspect` says what to
/// look at if no answer comes.
pub fn promptly(suspect: &str, body: impl FnOnce() + Send + 'static) {
    let (done, answer) = std::sync::mpsc::channel();
    let body = std::thread::spawn(move || {
        body();
        // (nobody is waiting any more if this comes after the five minutes)
        let _ = done.send(());
    });
    match answer.recv_timeout(std::time::Duration::from_secs(300)) {
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            panic!("no answer in five minutes: {suspect}")
        }
        // (it answered, or failed in words of its own)
        _ => body
            .join()
            .unwrap_or_else(|failure| std::panic::resume_unwind(failure)),
    }
}

/// What `refused` says, its terms printed over `over`, the `Showing` of whatever refused.
pub fn said(refused: &antt_terms::Error, over: antt_terms::published::Showing<'_>) -> String {
    let over = over.of(refused);
    let one = |part: &antt_terms::error::Part| match part {
        antt_terms::error::Part::Words(words) => words.clone(),
        antt_terms::error::Part::Limit(limit) => words::in_words(limit).to_string(),
        antt_terms::error::Part::Term(shown) => {
            print::Printer::new(over.terms(), over.items(), over.stack())
                .with_level_names(shown.level_names().to_vec())
                .with_output_cap(print::SHOWN_BYTES)
                .term(shown.names(), shown.term())
        }
    };
    refused.parts().iter().map(one).collect()
}

/// What a refusal says without its kind, with `<term>` where it shows a term: for a test that holds its words.
/// [`said`] prints the terms.
pub trait Words {
    fn words(&self) -> String;
}

impl Words for antt_terms::Error {
    fn words(&self) -> String {
        let one = |part: &antt_terms::error::Part| match part {
            antt_terms::error::Part::Words(words) => words.clone(),
            antt_terms::error::Part::Limit(limit) => words::in_words(limit).to_string(),
            antt_terms::error::Part::Term(_) => "<term>".to_string(),
        };
        self.parts().iter().map(one).collect()
    }
}
