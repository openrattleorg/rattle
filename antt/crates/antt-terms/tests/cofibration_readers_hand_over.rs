// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The readers of a cofibration formula read its first levels by recursion and hand what is deeper
//! to a loop (`interval.rs`, `SHALLOW`). Across that hand-over they make the calls a plain recursion
//! makes, in its order. The shapes here are chosen around it: every chain length from 29 to 36 on
//! either side, two arms that both pass it, a comb whose every tooth crosses it.

use antt_terms::interval::{Cof, CofF, I, ILvl};
use antt_terms::syntax::{Ix, Terms, Tm, TmId};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

/// A nesting of connectives (true: a conjunction), made once and turned into a value or a term.
#[derive(Clone, Debug)]
enum Shape {
    Atom,
    Node(bool, Box<Shape>, Box<Shape>),
}

fn node(and: bool, a: Shape, b: Shape) -> Shape {
    Shape::Node(and, Box::new(a), Box::new(b))
}

/// bottom under links links; side(k) says whether link k has the rest on its left.
fn sunk(links: usize, bottom: Shape, side: impl Fn(usize) -> bool) -> Shape {
    (0..links).fold(bottom, |rest, k| {
        let and = k % 3 != 0;
        if side(k) {
            node(and, rest, Shape::Atom)
        } else {
            node(and, Shape::Atom, rest)
        }
    })
}

fn full(depth: usize) -> Shape {
    if depth == 0 {
        Shape::Atom
    } else {
        node(depth.is_multiple_of(2), full(depth - 1), full(depth - 1))
    }
}

/// A spine of links links whose other operands are chains of teeth links each.
fn comb(links: usize, teeth: usize, side: impl Fn(usize) -> bool) -> Shape {
    (0..links).fold(Shape::Atom, |rest, k| {
        let tooth = sunk(teeth, Shape::Atom, |j| (j + k) % 2 == 0);
        if side(k) {
            node(k % 2 == 0, rest, tooth)
        } else {
            node(k % 2 == 0, tooth, rest)
        }
    })
}

fn shapes() -> Vec<(String, Shape)> {
    type Side = fn(usize) -> bool;
    let sides: [(&str, Side); 3] = [
        ("left", |_| true),
        ("right", |_| false),
        ("zigzag", |k| k % 2 == 0),
    ];
    let mut out = Vec::new();
    for (name, side) in sides {
        for links in (0usize..=3).chain(29..=36).chain([64, 70]) {
            out.push((
                format!("{name} chain of {links}"),
                sunk(links, Shape::Atom, side),
            ));
            out.push((
                format!("a full tree of depth 5 under a {name} chain of {links}"),
                sunk(links, full(5), side),
            ));
            for (d1, d2) in [(1usize, 40usize), (40, 1), (34, 40), (3, 3)] {
                let fork = node(
                    true,
                    sunk(d1, Shape::Atom, side),
                    sunk(d2, Shape::Atom, |k| !side(k)),
                );
                out.push((
                    format!("a fork {d1}/{d2} under a {name} chain of {links}"),
                    sunk(links, fork, side),
                ));
            }
        }
        out.push((format!("{name} comb"), comb(40, 40, side)));
    }
    out
}

fn mix(and: bool, a: u64, b: u64) -> u64 {
    a.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(7)
        ^ b.wrapping_mul(0xc2b2_ae3d_27d4_eb4f).rotate_left(29)
        ^ u64::from(and)
}

fn addr(f: &CofF) -> usize {
    std::ptr::from_ref(f).addr()
}

// CofF::fold: enter / atom / join, each node once, in a recursion's order

/// The atoms are i1 = 0, i2 = 0, ... from left to right.
fn formula(s: &Shape, next: &mut u32) -> CofF {
    match s {
        Shape::Atom => {
            *next += 1;
            CofF::Eq(I::var(*next), I::ZERO)
        }
        Shape::Node(and, a, b) => {
            let a = Rc::new(formula(a, next));
            let b = Rc::new(formula(b, next));
            if *and {
                CofF::And(a, b)
            } else {
                CofF::Or(a, b)
            }
        }
    }
}

fn atom_id(f: &CofF) -> u64 {
    match f {
        CofF::Eq(i, _) => u64::from(i.as_var().expect("a variable")),
        other => panic!("not one of these atoms: {other:?}"),
    }
}

#[test]
fn fold_makes_a_recursions_calls_at_the_hand_over() {
    fn calls(f: &CofF, log: &mut Vec<(u8, u64)>) -> u64 {
        log.push((0, addr(f) as u64));
        match f {
            CofF::And(a, b) | CofF::Or(a, b) => {
                let x = calls(a, log);
                let y = calls(b, log);
                let h = mix(matches!(f, CofF::And(..)), x, y);
                log.push((2, h));
                h
            }
            atom => {
                let id = atom_id(atom);
                log.push((1, id));
                id
            }
        }
    }
    for (name, shape) in shapes() {
        let f = formula(&shape, &mut 0);
        let log: RefCell<Vec<(u8, u64)>> = RefCell::new(Vec::new());
        let whole = f.fold(
            |x| log.borrow_mut().push((0, addr(x) as u64)),
            |x| {
                let id = atom_id(x);
                log.borrow_mut().push((1, id));
                id
            },
            |and, a, b| {
                let h = mix(and, a, b);
                log.borrow_mut().push((2, h));
                h
            },
        );
        let mut expected = Vec::new();
        let want = calls(&f, &mut expected);
        assert_eq!(whole, want, "{name}: the result");
        let made = log.into_inner();
        let first = made.iter().zip(&expected).position(|(x, y)| x != y);
        assert!(
            made == expected,
            "{name}: {} calls made, {} expected, first difference at {first:?}",
            made.len(),
            expected.len()
        );
    }
}

// Terms::fold_cof: the same, and an Err at any atom ends it there

/// The atoms are the variables of index 1, 2, ... from left to right.
fn term(ts: &Terms, s: &Shape, next: &mut u32) -> TmId {
    match s {
        Shape::Atom => {
            *next += 1;
            ts.add(Tm::Var(Ix(*next)))
        }
        Shape::Node(and, a, b) => {
            let a = term(ts, a, next);
            let b = term(ts, b, next);
            ts.add(if *and {
                Tm::CofAnd(a, b)
            } else {
                Tm::CofOr(a, b)
            })
        }
    }
}

#[test]
fn fold_cof_stops_at_any_atom_as_a_recursion_does() {
    fn atom(ts: &Terms, t: TmId, bad: u32, log: &mut Vec<(u8, u64)>) -> Result<u64, u32> {
        let Tm::Var(Ix(k)) = ts.get(t) else {
            panic!("not one of these atoms: {:?}", ts.get(t))
        };
        log.push((1, u64::from(k)));
        if k == bad { Err(k) } else { Ok(u64::from(k)) }
    }
    fn by_recursion(ts: &Terms, t: TmId, bad: u32, log: &mut Vec<(u8, u64)>) -> Result<u64, u32> {
        match ts.get(t) {
            Tm::CofAnd(a, b) | Tm::CofOr(a, b) => {
                let x = by_recursion(ts, a, bad, log)?;
                let y = by_recursion(ts, b, bad, log)?;
                let h = mix(matches!(ts.get(t), Tm::CofAnd(..)), x, y);
                log.push((2, h));
                Ok(h)
            }
            _ => atom(ts, t, bad, log),
        }
    }
    let ts = Terms::new();
    for (name, shape) in shapes() {
        let mut atoms = 0;
        let t = term(&ts, &shape, &mut atoms);
        // bad = 0: no atom is an error
        for bad in (0..=atoms).step_by(if atoms > 200 { 37 } else { 1 }) {
            let log: RefCell<Vec<(u8, u64)>> = RefCell::new(Vec::new());
            let folded = ts.fold_cof(
                t,
                |t| atom(&ts, t, bad, &mut log.borrow_mut()),
                |and, a, b| {
                    let h = mix(and, a, b);
                    log.borrow_mut().push((2, h));
                    h
                },
            );
            let mut expected = Vec::new();
            assert_eq!(
                folded,
                by_recursion(&ts, t, bad, &mut expected),
                "{name}, atom {bad} of {atoms} bad: the result"
            );
            assert!(
                log.into_inner() == expected,
                "{name}, atom {bad} of {atoms} bad: the calls differ"
            );
        }
    }
}

// Cof::entails: looks at exactly the atoms a recursion with && and || looks at

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// The atoms are ⊤ and ⊥. Fifteen in sixteen are the value that does NOT settle the connective they
/// stand under, so that the walk goes deep and is settled at a random place.
fn valued(s: &Shape, under_and: bool, seed: &mut u64) -> CofF {
    match s {
        Shape::Atom => {
            let holds = if next(seed).is_multiple_of(16) {
                !under_and
            } else {
                under_and
            };
            if holds { CofF::Top } else { CofF::Bot }
        }
        Shape::Node(and, a, b) => {
            let a = Rc::new(valued(a, *and, seed));
            let b = Rc::new(valued(b, *and, seed));
            if *and {
                CofF::And(a, b)
            } else {
                CofF::Or(a, b)
            }
        }
    }
}

/// What a recursion answers, and the atoms it looks at.
fn looks(f: &CofF, seen: &mut Vec<usize>) -> bool {
    match f {
        CofF::Top => {
            seen.push(addr(f));
            true
        }
        CofF::Bot => {
            seen.push(addr(f));
            false
        }
        CofF::And(a, b) => looks(a, seen) && looks(b, seen),
        CofF::Or(a, b) => looks(a, seen) || looks(b, seen),
        other => panic!("not one of these atoms: {other:?}"),
    }
}

/// f with every atom that is not in keep replaced by an equation on a variable that is not in scope:
/// Cof::rep panics on it, so looking at it is noticed.
fn wired(f: &CofF, keep: &HashSet<usize>) -> CofF {
    match f {
        CofF::And(a, b) => CofF::And(Rc::new(wired(a, keep)), Rc::new(wired(b, keep))),
        CofF::Or(a, b) => CofF::Or(Rc::new(wired(a, keep)), Rc::new(wired(b, keep))),
        atom if keep.contains(&addr(atom)) => atom.clone(),
        _ => CofF::Eq(I::var(1_000_000), I::ZERO),
    }
}

#[test]
fn entails_looks_at_the_atoms_a_recursion_looks_at() {
    let theta = Cof::top(ILvl(0));
    let quietly =
        |f: &CofF| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| theta.entails(f))).ok();
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    for (name, shape) in shapes() {
        for round in 0..10 {
            let f = valued(&shape, true, &mut seed);
            let mut seen = Vec::new();
            let want = looks(&f, &mut seen);
            let mut keep: HashSet<usize> = seen.iter().copied().collect();
            assert_eq!(
                quietly(&wired(&f, &keep)),
                Some(want),
                "{name}, round {round}: an atom a recursion leaves alone was looked at"
            );
            keep.remove(seen.last().expect("some atom is looked at"));
            assert_eq!(
                quietly(&wired(&f, &keep)),
                None,
                "{name}, round {round}: the atom that decides it was not looked at"
            );
        }
    }
}

/// A chain of connectives whose two sides are the node before is a tree of 2⁶⁰ leaves and a term of 61 nodes: the readers of its
/// syntax read each node once.
#[test]
fn a_shared_chain_is_read_once_a_node() {
    let g = antt_terms::Globals::on(antt_terms::StackBudget::UNLIMITED);
    let ts: &Terms = g.terms();
    let symbol = ts.add(Tm::CofSym(antt_terms::syntax::DefId(7)));
    let chain = |leaf: TmId| (0..60).fold(leaf, |t, _| ts.add(Tm::CofAnd(t, t)));
    assert_eq!(
        ts.symbols_alone(chain(symbol)),
        Some(vec![antt_terms::syntax::DefId(7)])
    );
    assert!(ts.symbols_alone(chain(ts.add(Tm::CofBot))).is_none());
    assert!(ts.ext_cof_closed(chain(ts.add(Tm::CofTop)), 0));
    assert!(!ts.ext_cof_closed(chain(symbol), 0));
}

/// A level is checked once for each walk, however often it is an argument: a check reads each of its summands, so
/// checking it at each place would take the product of the two counts (here 4·10¹⁰ reads).
#[test]
fn a_long_level_at_many_places_is_checked_once() {
    use antt_terms::level::{Level, LevelParam};
    use antt_terms::record::RecordSig;
    use antt_terms::trust::TrustedAdmission;
    const N: u32 = 200_000;
    let grant = TrustedAdmission::granted_by_the_user;
    let mut g = antt_terms::Globals::on(antt_terms::StackBudget::UNLIMITED);
    let names = Vec::from_iter((0..N).map(|k| format!("u{k}")));
    let lrefs = Vec::from_iter(names.iter().map(String::as_str));
    let [ty0, ty1] = [0, 1].map(|n| g.terms().add(Tm::Type(g.terms().level(Level::constant(n)))));
    let f = g.prepare_definition("f", &lrefs, ty1, ty0);
    let id = f.id();
    let ts = g.terms();
    let summands = Vec::from_iter((0..N).map(|k| (LevelParam(k), 0)));
    let long = ts.level(Level::from_summands(0, &summands).expect("small"));
    let args = ts.level_args(&vec![long; N as usize]);
    let field = ts.add(Tm::Def(id, args));
    let sig = RecordSig {
        name: "R".to_string(),
        level_names: names.clone(),
        level: Level::constant(1),
        params: Vec::new(),
        fields: vec![("x".to_string(), field)],
    };
    let record = antt_terms::globals::PreparedItem::Record(g.prepare_record(&sig));
    let items = [antt_terms::globals::PreparedItem::Def(f), record];
    let load = g.begin_checking(&[&items[0], &items[1]]);
    let mut worker = load.worker(antt_terms::StackBudget::UNLIMITED);
    for item in items {
        worker.admit_trusted(grant(), item).expect("on trust");
    }
}
