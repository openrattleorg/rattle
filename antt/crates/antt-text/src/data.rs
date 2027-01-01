// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! From a parsed `data` block to the kernel's [`DataSig`].
//!
//! ```text
//! data X {ᾱ} (p₁ : A₁) … (pₙ : Aₙ) : (δ₁ : Δ₁) → … → (δₖ : Δₖ) → Type ℓ where
//!   c : (x : A) → ((ȳ : B̄) → X p₁ … pₙ ē') → … → X p₁ … pₙ ē
//! ```
//! Each sort's declared type is resolved in the scope of the parameters and split into its index
//! telescope `Δ` (possibly empty; in the shared form `data X | Y (ps) : T` every sort has the same,
//! in the per-sort form `data X (ps) : T₁ | Y : T₂` each its own) and the one universe. Each
//! constructor type is resolved ONCE as an ordinary term, with the sorts' names (`data X | Y`
//! declares a mutual family) bound as placeholder variables outermost (so shadowing, grouped
//! binders and every other scoping rule are exactly the term language's), and then classified on
//! the de Bruijn term: an argument whose type, after its own Π binders, is the placeholder
//! applied to the parameters unchanged and then `|Δ|` index terms is *recursive* (those binders
//! are its infinitary domains); an argument in which the placeholder does not occur is
//! *external*; any other occurrence of the placeholder — to the left of an arrow, under another
//! type former, inside an index term, at a varying parameter position — is refused
//! (`NotStrictlyPositive`, or `Parse` for a varying parameter, which must be declared an index).
//! External types, infinitary domains and index terms are then re-indexed into the context the
//! kernel expects (`docs/kernel/signatures.md` R1: parameters and earlier *external* fields
//! only, plus the infinitary binders for an instance's indices); one that mentions a recursive
//! field cannot be, and is refused too.

use crate::ast::{DataClause, Span};
use crate::lexer::line_col;
use crate::scope::{KnownCon, NameEnv, ProvisionalCons, Scope};
use crate::{FrontError, FrontErrorKind};
use antt_terms::data::{ConSig, DataSig, FieldSig, SortSig};
use antt_terms::level::Level;
use antt_terms::record::RecordSig;
use antt_terms::syntax::{ConRef, Ix, SortRef, Terms, Tm, TmId};

/// The kernel signature of a parsed data declaration (module documentation). Precondition: the
/// clause's names already satisfy the kernel's name rule (`DataSig::first_unavailable_of`: sorts
/// and constructors distinct, none taken) — the caller refuses it first, on the raw names, so
/// that no refused name is in scope while the constructor types are read here.
pub fn build_sig(
    src: &str,
    env: NameEnv<'_>,
    dc: &DataClause,
    refs: Option<&crate::scope::RefSink>,
) -> Result<DataSig, FrontError> {
    let ts = env.globals.terms();
    let sort_names: Vec<String> = dc.names.iter().map(|(n, _)| n.clone()).collect();
    let ns = sort_names.len();
    let decl_name = sort_names.join(" | ");
    let err = |kind: FrontErrorKind, span: Span, msg: String| FrontError {
        kind,
        message: msg,
        pos: Some(line_col(src, span.start)),
        span: Some((span.start, span.end)),
        definition: Some(sort_names[0].clone()),
        limit: None,
    };
    // (the declaration's names — sorts and constructors distinct, none taken — were checked by
    // the caller on the raw clause, `Session::prepare_all`, in the kernel's words)
    debug_assert!(
        dc.names
            .iter()
            .enumerate()
            .all(|(i, (n, _))| dc.names[..i].iter().all(|(m, _)| m != n)),
        "build_sig: a repeated sort name reached the signature builder"
    );
    // parameters, each in the scope of the previous ones
    let mut pnames: Vec<String> = Vec::new();
    let mut params = Vec::new();
    for (x, a) in &dc.params {
        let mut sc =
            Scope::with_locals(src, env, dc.level_params.clone(), pnames.clone()).with_refs(refs);
        params.push((x.clone(), sc.term(a)?));
        pnames.push(x.clone());
    }
    let np = pnames.len();
    // each sort's declared type, in the scope of the parameters: (δ : Δ) → … → Type ℓ — its own
    // index telescope, one universe for the whole declaration
    if dc.sort_tys.len() != ns && dc.sort_tys.len() != 1 {
        return Err(err(
            FrontErrorKind::Parse,
            dc.span,
            format!(
                "`{decl_name}`: the data clause's `sort_tys` holds {} declared types for {ns} sorts; it must hold one type shared by every sort, or one per sort",
                dc.sort_tys.len()
            ),
        ));
    }
    let mut teles: Vec<Vec<(String, TmId)>> = Vec::with_capacity(ns);
    let mut level: Option<Level> = None;
    // (a binder of a shared type is kept once for each sort, twice over: its place in the list and its name)
    let mut kept = 0u64;
    for k in 0..ns {
        let sty = dc.sort_ty(k);
        let mut sc =
            Scope::with_locals(src, env, dc.level_params.clone(), pnames.clone()).with_refs(refs);
        let t = sc.term(sty)?;
        let (indices, l) = split_sort_type(ts, t).ok_or_else(|| {
            err(
                FrontErrorKind::Parse,
                sty.span(),
                format!(
                    "the declared type of `{}` must be `Type ℓ`, or an index telescope ending in it — `(n : ℕ) → Type ℓ`",
                    sort_names[k]
                ),
            )
        })?;
        match &level {
            Some(l0) if *l0 != l => {
                return Err(err(
                    FrontErrorKind::Parse,
                    sty.span(),
                    format!(
                        "the sorts of one declaration live in ONE universe: `{}` is declared in a different one than `{}` (antt's docs/kernel/signatures.md R6)",
                        sort_names[k], sort_names[0]
                    ),
                ));
            }
            _ => level = Some(l),
        }
        let place = std::mem::size_of::<(String, TmId)>();
        kept += (indices.iter())
            .map(|(x, _)| 2 * (place + x.len()) as u64)
            .sum::<u64>();
        if kept > MOST_INDEX_BINDER_BYTES {
            let limit = MOST_INDEX_BINDER_BYTES >> 20;
            return Err(err(
                FrontErrorKind::ResourceLimit,
                sty.span(),
                format!(
                    "`{decl_name}`: the index binders of its sorts, kept for each sort with their names, come to more than {limit} MiB (a limit of antt, not a judgment about the input)"
                ),
            ));
        }
        teles.push(indices);
    }
    let level = level.expect("at least one sort");
    let nis: Vec<usize> = teles.iter().map(Vec::len).collect();
    let inames: Vec<Vec<String>> = teles
        .iter()
        .map(|ix| ix.iter().map(|(x, _)| x.clone()).collect())
        .collect();

    let mut cons = Vec::with_capacity(dc.cons.len());
    // earlier constructors of THIS declaration, for boundary terms: the reference each will
    // have (the kernel says which declaration it prepares next) and its written arity
    let next = env.globals.next_data_id();
    let mut provisional = ProvisionalCons::default();
    for (cidx, (cname, cspan, cty)) in dc.cons.iter().enumerate() {
        // resolve with  [X₁ … Xₖ, p₁, …, pₙ]  in scope: the sorts are levels 0..k, then the parameters
        let mut sc = Scope::new(src, env, dc.level_params.clone())
            .with_refs(refs)
            .with_sort_markers(&sort_names, &pnames)
            .with_provisional_cons(&provisional);
        let whole = sc.term(cty)?;
        let spans = sc.into_spans();
        let span_of = |t: TmId| spans.get(&t).copied().unwrap_or(*cspan);
        let npos = |t: TmId, m: String| {
            err(
                FrontErrorKind::NotStrictlyPositive,
                span_of(t),
                format!("constructor `{cname}`: {m}"),
            )
        };
        let perr = |t: TmId, m: String| {
            err(
                FrontErrorKind::Parse,
                span_of(t),
                format!("constructor `{cname}`: {m}"),
            )
        };

        // walk the Π chain; `depth` = ns + np + (binders so far) is the context of `cur`
        let mut fields = Vec::new();
        let mut kinds: Vec<Binder> = Vec::new(); // per binder so far
        let mut remap = Remap::new(ns, np); // per binder so far, for `reindex`
        let mut dims: Vec<String> = Vec::new();
        let mut boundary: Vec<(TmId, TmId)> = Vec::new();
        let mut cur = whole;
        let target: (u32, Vec<TmId>);
        loop {
            let depth = ns + np + kinds.len();
            match ts.get(cur) {
                Tm::Pi(x, a, b) => {
                    let xname = ts.name_str(x).to_string();
                    // how to speak of this argument in messages: by name, or by position
                    let xdesc = if xname == "_" {
                        format!("argument {}", kinds.len() + 1)
                    } else {
                        format!("`{xname}`")
                    };
                    // (i : 𝕀) — a dimension parameter; they come after every field
                    if matches!(ts.get(a), Tm::IType) {
                        dims.push(xname);
                        kinds.push(Binder::Dim);
                        remap.push(false);
                        cur = b;
                        continue;
                    }
                    if !dims.is_empty() {
                        return Err(perr(
                            a,
                            format!(
                                "{xdesc} comes after a dimension parameter — a constructor's dimensions `(i : 𝕀)` come after all its fields"
                            ),
                        ));
                    }
                    // peel a's own binders
                    let mut doms: Vec<(String, TmId)> = Vec::new();
                    let mut head = a;
                    while let Tm::Pi(y, d, rest) = ts.get(head) {
                        doms.push((ts.name_str(y).to_string(), d));
                        head = rest;
                    }
                    let hdepth = depth + doms.len();
                    if let Some(s) = marker_app(ts, head, hdepth, ns) {
                        // recursive: (ȳ : D̄) → Xₛ p̄ ē'
                        let idx = split_target(
                            ts,
                            head,
                            hdepth,
                            ns,
                            np,
                            nis[s as usize],
                            &inames[s as usize],
                        )
                        .map_err(|m| perr(head, m))?;
                        let mut rindices = Vec::with_capacity(idx.len());
                        for e in idx {
                            if mentions_marker(ts, e, hdepth, ns) {
                                return Err(npos(
                                    e,
                                    format!(
                                        "a sort of `{decl_name}` occurs in an index of the recursive {xdesc} — a sort cannot be indexed over itself"
                                    ),
                                ));
                            }
                            rindices.push(
                                reindex(ts, e, hdepth, &remap, doms.len())
                                    .map_err(|bad| npos(e, mentions_rec(&xdesc, bad, &fields)))?,
                            );
                        }
                        let mut rdoms = Vec::with_capacity(doms.len());
                        for (j, (y, d)) in doms.iter().enumerate() {
                            if mentions_marker(ts, *d, depth + j, ns) {
                                return Err(npos(
                                    *d,
                                    format!(
                                        "a sort of `{decl_name}` occurs in a domain of the recursive {xdesc} — a sort may only be the target of an argument, never to the left of an arrow"
                                    ),
                                ));
                            }
                            let d2 = reindex(ts, *d, depth + j, &remap, j)
                                .map_err(|bad| npos(*d, mentions_rec(&xdesc, bad, &fields)))?;
                            rdoms.push((y.clone(), d2));
                        }
                        fields.push(FieldSig::Rec {
                            name: xname,
                            doms: rdoms,
                            sort: s,
                            indices: rindices,
                        });
                        kinds.push(Binder::Rec);
                        remap.push(false);
                    } else if mentions_marker(ts, a, depth, ns) {
                        return Err(npos(
                            a,
                            format!(
                                "a sort of `{decl_name}` occurs in the type of {xdesc} other than as its target — this is the shape strict positivity forbids"
                            ),
                        ));
                    } else {
                        let a2 = reindex(ts, a, depth, &remap, 0)
                            .map_err(|bad| npos(a, mentions_rec(&xdesc, bad, &fields)))?;
                        fields.push(FieldSig::Ext {
                            name: xname,
                            ty: a2,
                        });
                        kinds.push(Binder::Ext);
                        remap.push(true);
                    }
                    cur = b;
                }
                _ => {
                    // the target: Xₛ p̄ ē, followed for a path constructor by its boundary
                    // `[φ ↦ m | …]` — an application of the sort instance to a system, as parsed;
                    // boundary terms keep their indices (the kernel scopes them in parameters,
                    // all fields and the dimensions — everything bound here but the sort
                    // markers, which are outermost and may not occur)
                    if let Tm::App(f, s) = ts.get(cur)
                        && let Tm::Sys(run) = ts.get(s)
                    {
                        let run = ts.arg_vec(run);
                        for pair in run.chunks(2) {
                            let (phi, m) = (pair[0], pair[1]);
                            if mentions_marker(ts, phi, depth, ns) {
                                return Err(npos(
                                    phi,
                                    format!(
                                        "a sort of `{decl_name}` occurs in a boundary's cofibration"
                                    ),
                                ));
                            }
                            // a sort may occur in a boundary term only as the type of a
                            // composition (the kernel checks where): there it is the sort's
                            // constant at the declaration's own levels, as the kernel scopes faces
                            let own: Vec<_> = (0..dc.level_params.len() as u32)
                                .map(|k| {
                                    ts.level(Level::param(antt_terms::level::LevelParam(k), 0))
                                })
                                .collect();
                            let own = ts.level_args(&own);
                            let sort = |s| {
                                ts.add(Tm::DataTy(
                                    SortRef {
                                        data: next,
                                        sort: s,
                                    },
                                    own,
                                ))
                            };
                            let m = if mentions_marker(ts, m, depth, ns) {
                                demark(ts, m, depth, ns, &sort)
                            } else {
                                m
                            };
                            boundary.push((phi, m));
                        }
                        cur = f;
                    }
                    let Some(s) = marker_app(ts, cur, depth, ns) else {
                        let mut what = String::new();
                        if np != 0 {
                            what += &format!(" applied to `{}`", pnames.join(" "));
                        }
                        if nis.iter().any(|&n| n != 0) {
                            what += &format!(
                                " {} its index term(s)",
                                if np == 0 { "applied to" } else { "and" },
                            );
                        }
                        return Err(perr(
                            cur,
                            format!("the type must end in `{decl_name}`{what}"),
                        ));
                    };
                    let idx =
                        split_target(ts, cur, depth, ns, np, nis[s as usize], &inames[s as usize])
                            .map_err(|m| perr(cur, m))?;
                    let mut tindices = Vec::with_capacity(idx.len());
                    for e in idx {
                        if mentions_marker(ts, e, depth, ns) {
                            return Err(npos(
                                e,
                                format!(
                                    "a sort of `{decl_name}` occurs in an index of the target — a sort cannot be indexed over itself"
                                ),
                            ));
                        }
                        tindices.push(reindex(ts, e, depth, &remap, 0).map_err(|bad| {
                            npos(e, mentions_rec("the target's indices", bad, &fields))
                        })?);
                    }
                    target = (s, tindices);
                    break;
                }
            }
        }
        provisional.insert(
            cname,
            KnownCon {
                name: cname.as_str().into(),
                cref: ConRef {
                    data: next,
                    con: cidx as u32,
                },
                arity: dims.is_empty().then_some(fields.len()),
                sort: SortRef {
                    data: next,
                    sort: target.0,
                },
                sort_name: sort_names[target.0 as usize].as_str().into(),
                decl_name: sort_names[0].as_str().into(),
            },
        );
        cons.push(ConSig {
            name: cname.clone(),
            fields,
            sort: target.0,
            target_indices: target.1,
            dims,
            boundary,
        });
    }
    Ok(DataSig {
        level_names: dc.level_params.clone(),
        level,
        params,
        sorts: sort_names
            .iter()
            .zip(teles)
            .map(|(n, indices)| SortSig {
                name: n.clone(),
                indices,
            })
            .collect(),
        cons,
    })
}

/// The most bytes that one declaration's copies of its index binders may take.
const MOST_INDEX_BINDER_BYTES: u64 = 64 << 20;

/// `(δ₁ : Δ₁) → … → (δₖ : Δₖ) → Type ℓ` split into the telescope (each `Δᵢ` scoped under the earlier
/// binders, as resolved) and `ℓ`; `None` if the chain does not end in a universe.
fn split_sort_type(ts: &Terms, mut t: TmId) -> Option<(Vec<(String, TmId)>, Level)> {
    let mut tele = Vec::new();
    loop {
        match ts.get(t) {
            Tm::Pi(x, a, b) => {
                tele.push((ts.name_str(x).to_string(), a));
                t = b;
            }
            Tm::Type(l) => return Some((tele, ts.get_level(l))),
            _ => return None,
        }
    }
}

/// `x`: how the message names the place (`the type of \`f\``-style callers pass the argument's
/// description; the target passes its own phrase).
fn mentions_rec(x: &str, bad: usize, fields: &[FieldSig]) -> String {
    let Some(f) = fields.get(bad) else {
        let place = if x.starts_with("the ") {
            x.to_string()
        } else {
            format!("the type of {x}")
        };
        return format!(
            "{place} mentions a dimension parameter; dimensions are in scope in the boundary only (antt's docs/kernel/signatures.md R1)"
        );
    };
    let r = match f {
        FieldSig::Rec { name, .. } | FieldSig::Ext { name, .. } => name.clone(),
    };
    let r = if r == "_" {
        format!("argument {}", bad + 1)
    } else {
        format!("`{r}`")
    };
    let place = if x.starts_with("the ") {
        x.to_string()
    } else {
        format!("the type of {x}")
    };
    format!(
        "{place} mentions the recursive {r}; only parameters and earlier non-recursive arguments may be used there (antt's docs/kernel/signatures.md, R1 and the counterexample at the end)"
    )
}

/// Sort marker `s` (level `s`) as seen from `depth` is index `depth - 1 - s`; the markers are the
/// indices in `depth-ns .. depth`.
fn marker_of(i: u32, depth: usize, ns: usize) -> Option<u32> {
    let i = i as usize;
    (i < depth && i + ns >= depth).then(|| (depth - 1 - i) as u32)
}

/// If `t` (in a context of `depth`) is a sort marker applied to some arguments, which sort.
fn marker_app(ts: &Terms, t: TmId, depth: usize, ns: usize) -> Option<u32> {
    let mut h = t;
    while let Tm::App(f, _) = ts.get(h) {
        h = f;
    }
    match ts.get(h) {
        Tm::Var(Ix(i)) => marker_of(i, depth, ns),
        _ => None,
    }
}

/// `X a₁ … aₖ` must be `X p₁ … pₙ e₁ … eₘ`: the parameter variables, in order, unchanged, then
/// exactly `ni` index terms, which are returned (scoped at `depth`, not yet re-indexed).
fn split_target(
    ts: &Terms,
    t: TmId,
    depth: usize,
    ns: usize,
    np: usize,
    ni: usize,
    inames: &[String],
) -> Result<Vec<TmId>, String> {
    let mut args = Vec::new();
    let mut h = t;
    while let Tm::App(f, u) = ts.get(h) {
        args.push(u);
        h = f;
    }
    args.reverse();
    if args.len() != np + ni {
        let shape = match (np, ni) {
            (0, 0) => "nothing".to_string(),
            (_, 0) => format!("exactly its {np} parameter(s)"),
            (0, _) => format!("exactly its {ni} index term(s) (`{}`)", inames.join(" ")),
            _ => format!(
                "exactly its {np} parameter(s) and then {ni} index term(s) (`{}`)",
                inames.join(" ")
            ),
        };
        return Err(format!(
            "the sort must be applied to {shape}, but is given {} argument(s)",
            args.len()
        ));
    }
    for (k, a) in args[..np].iter().enumerate() {
        // parameter k is level ns + k → index depth - 1 - ns - k
        let want = (depth - 1 - ns - k) as u32;
        if !matches!(ts.get(*a), Tm::Var(Ix(i)) if i == want) {
            return Err(format!(
                "the sort must be applied to its parameters unchanged — argument {} varies, so it is an index: declare it after the colon (`data X (p : A) : (i : I) → Type ℓ`), not as a parameter (antt's docs/kernel/signatures.md R3: indices only, no non-uniform parameters)",
                k + 1
            ));
        }
    }
    Ok(args.split_off(np))
}

/// `t` (context `depth`) with every free occurrence of sort marker `s` replaced by `sort(s)` —
/// a closed term, so nothing shifts. The kernel's
/// explicit-stack rebuild (`Terms::rebuild_free_vars`): a constructor's type is as deep as the
/// source makes it (see [`occurs`]).
fn demark(ts: &Terms, t: TmId, depth: usize, ns: usize, sort: &dyn Fn(u32) -> TmId) -> TmId {
    let r: Result<TmId, std::convert::Infallible> =
        ts.rebuild_free_vars(t, &mut |_, node, i, _| {
            Ok(match marker_of(i, depth, ns) {
                Some(s) => sort(s),
                None => node,
            })
        });
    match r {
        Ok(t) => t,
        Err(never) => match never {},
    }
}

/// Whether any sort marker occurs free in `t` (context `depth`).
fn mentions_marker(ts: &Terms, t: TmId, depth: usize, ns: usize) -> bool {
    (0..ns).any(|s| occurs(ts, t, (depth - 1 - s) as u32))
}

/// A work list, not a recursion: a constructor's type is as deep as the source makes it — a flat
/// application spine is one `App` per argument — and no stack-probed pass has seen it yet.
fn occurs(ts: &Terms, t: TmId, i: u32) -> bool {
    let mut work = vec![(t, i)];
    while let Some((t, i)) = work.pop() {
        match ts.get(t) {
            Tm::Var(j) => {
                if j.0 == i {
                    return true;
                }
            }
            Tm::Def(..)
            | Tm::Type(_)
            | Tm::Meta(_)
            | Tm::DataTy(..)
            | Tm::Elim(..)
            | Tm::PathCon(..)
            | Tm::RecordTy(..) => {}
            Tm::Con(_, args) => work.extend((0..args.len()).map(|k| (ts.arg(args, k), i))),
            Tm::Let(_, a, d, u) => work.extend([(a, i), (d, i), (u, i + 1)]),
            Tm::The(a, u) | Tm::App(a, u) => work.extend([(a, i), (u, i)]),
            Tm::Pi(_, a, b) => work.extend([(a, i), (b, i + 1)]),
            Tm::Lam(_, b) => work.push((b, i + 1)),
            Tm::RecTy(fs) => {
                work.extend((0..fs.len()).map(|k| (ts.field(fs, k).1, i + k as u32)));
            }
            Tm::Rec(fs) => work.extend((0..fs.len()).map(|k| (ts.field(fs, k).1, i))),
            Tm::Proj(t, _) => work.push((t, i)),
            // the cubical forms: uniform shape
            _ => work.extend(
                ts.shape(t)
                    .expect("a cubical form")
                    .1
                    .iter()
                    .map(|ch| (ch.tm, i + u32::from(ch.binder.is_some()))),
            ),
        }
    }
    false
}

/// How each binder of a constructor type was classified.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Binder {
    Ext,
    Rec,
    Dim,
}

/// The new level of each level of the resolution context [X̄, p̄, binders so far] — `None` for a
/// dropped one (a marker, a recursive binder, a dimension) — kept by the constructor loop as the
/// binders go by, so that placing a field type costs its size, not the context's (rebuilding the
/// map per field was quadratic: a 100,000-field constructor spent seconds in it).
struct Remap {
    ns: usize,
    np: usize,
    map: Vec<Option<usize>>,
    /// the next kernel level (= the `Some`s so far)
    next: usize,
}

impl Remap {
    fn new(ns: usize, np: usize) -> Remap {
        let mut map: Vec<Option<usize>> = Vec::with_capacity(ns + np);
        map.extend(std::iter::repeat_n(None, ns)); // the markers (known not to occur)
        map.extend((0..np).map(Some));
        Remap {
            ns,
            np,
            map,
            next: np,
        }
    }

    /// One more binder of the resolution context: kept (an external field) or dropped.
    fn push(&mut self, kept: bool) {
        if kept {
            self.map.push(Some(self.next));
            self.next += 1;
        } else {
            self.map.push(None);
        }
    }
}

/// Move `t` from the resolution context  [X̄, p̄, binders so far, ȳ<j]  (depth `depth` =
/// `remap`'s length + `ndoms`) to the kernel's context  [p̄, earlier EXTERNAL binders, ȳ<j]: the
/// markers, the recursive binders and the dimensions are dropped (`remap`), the `ndoms` domain
/// binders ȳ kept. Returns the binder position of a recursive field or dimension `t` mentions, if
/// any (the markers are known not to occur).
fn reindex(ts: &Terms, t: TmId, depth: usize, remap: &Remap, ndoms: usize) -> Result<TmId, usize> {
    let (ns, np) = (remap.ns, remap.np);
    let base = remap.map.len();
    assert_eq!(
        depth,
        base + ndoms,
        "reindex: the depth is not the remapped context's length plus the number of domain binders"
    );
    let dst = remap.next + ndoms;
    // the kernel's explicit-stack rebuild: a variable at source level `lvl` becomes its new
    // level's index, or is a recursive binder and the whole term is refused
    ts.rebuild_free_vars(t, &mut |ts, _, i, under| {
        let lvl = depth - 1 - i as usize;
        let l2 = if lvl < base {
            remap.map[lvl]
        } else {
            Some(remap.next + (lvl - base))
        };
        match l2 {
            Some(l2) => Ok(ts.add(Tm::Var(Ix((dst - 1 - l2) as u32 + under)))),
            None => Err(lvl),
        }
    })
    .map_err(|lvl| lvl - ns - np)
}

/// From a parsed `record Name … where` block to the kernel's [`RecordSig`]: parameters each in
/// the scope of the previous ones, fields each in the scope of the parameters and the earlier
/// fields. The record's own name is not in scope anywhere in it (records are not recursive), so
/// a field mentioning it is an unbound name.
pub fn build_record_sig(
    src: &str,
    env: NameEnv<'_>,
    dc: &DataClause,
    refs: Option<&crate::scope::RefSink>,
) -> Result<RecordSig, FrontError> {
    let (name, _) = dc.names[0].clone();
    let mut locals: Vec<String> = Vec::new();
    let mut params = Vec::new();
    for (x, a) in &dc.params {
        let mut sc =
            Scope::with_locals(src, env, dc.level_params.clone(), locals.clone()).with_refs(refs);
        params.push((x.clone(), sc.term(a)?));
        locals.push(x.clone());
    }
    let level = {
        let ts = env.globals.terms();
        let mut sc =
            Scope::with_locals(src, env, dc.level_params.clone(), locals.clone()).with_refs(refs);
        let t = sc.term(&dc.sort_tys[0])?;
        match ts.get(t) {
            Tm::Type(l) => ts.get_level(l),
            _ => {
                return Err(FrontError {
                    kind: FrontErrorKind::Parse,
                    message: format!(
                        "the declared type of record `{name}` must be `Type ℓ` — records have parameters, not indices"
                    ),
                    pos: Some(line_col(src, dc.sort_tys[0].span().start)),
                    span: Some((dc.sort_tys[0].span().start, dc.sort_tys[0].span().end)),
                    definition: Some(name.clone()),
                    limit: None,
                });
            }
        }
    };
    let (mut fields, mut earlier) = (Vec::new(), Vec::new());
    for (f, _fspan, ty) in &dc.cons {
        let mut sc = Scope::with_locals(src, env, dc.level_params.clone(), locals.clone())
            .with_fields(&earlier)
            .with_refs(refs);
        let t = sc.term(ty).map_err(|mut e| {
            if e.kind == FrontErrorKind::UnboundName && e.message.contains(&format!("`{name}`")) {
                e.message.push_str(
                    " — a record cannot mention itself: records are not recursive (use `data`)",
                );
            }
            e
        })?;
        fields.push((f.clone(), t));
        earlier.push(f.clone());
    }
    Ok(RecordSig {
        name,
        level_names: dc.level_params.clone(),
        level,
        params,
        fields,
    })
}
