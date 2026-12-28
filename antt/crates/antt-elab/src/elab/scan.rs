// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Small readers of the scoped text alone.

use crate::ast::{Ast, Head, Tm, TmRef};
use crate::scope::Clause;

/// Whether a hole (`?`, `{! … !}`) stands in the signature `ty`, in the body of one of `clauses`, or anywhere in their
/// `where` blocks. (The headers of the blocks around the declaration: [`a_header_holds_a_hole`].)
pub(crate) fn holds_a_hole(ast: &Ast, ty: TmRef, clauses: &[Clause]) -> bool {
    holds(ast, ty, clauses, |t| {
        matches!(t, Tm::Head(Head::Hole { .. }))
    })
}

/// Whether a hole stands in the header of one of `modules`, the `module _ (Γ) where` blocks around a declaration, whose telescopes are
/// scoped into the declaration's own `ast` ([`crate::scope::Scoped::modules`]).
pub(crate) fn a_header_holds_a_hole(
    ast: &Ast,
    modules: &[(crate::scope::ModuleId, Vec<crate::ast::Binder>, u32)],
) -> bool {
    (modules.iter().flat_map(|(_, telescope, _)| telescope))
        .any(|b| term_holds(ast, b.ty, &|t| matches!(t, Tm::Head(Head::Hole { .. }))))
}

/// Whether a term that is `wanted` stands in `t`, itself included. (By a loop: a term is as deep as the text makes it.)
fn term_holds(ast: &Ast, t: TmRef, wanted: &dyn Fn(&Tm) -> bool) -> bool {
    let (mut work, mut kids) = (vec![t], Vec::new());
    while let Some(r) = work.pop() {
        if wanted(ast.get(r)) {
            return true;
        }
        ast.children(r, &mut kids);
        work.append(&mut kids);
    }
    false
}

/// Whether a term that is `wanted` stands in the signature `ty`, in the body of one of `clauses`, or anywhere in their `where` blocks.
/// A `where` item that is neither a function nor an `open` line counts as holding one.
pub(super) fn holds(
    ast: &Ast,
    ty: TmRef,
    clauses: &[Clause],
    wanted: impl Fn(&Tm) -> bool,
) -> bool {
    let in_term = |ast: &Ast, t: TmRef| term_holds(ast, t, &wanted);
    let mut todo = vec![(ast, ty, clauses)];
    while let Some((ast, ty, clauses)) = todo.pop() {
        if in_term(ast, ty) || clauses.iter().any(|c| in_term(ast, c.body)) {
            return true;
        }
        for g in clauses.iter().flat_map(|c| &c.where_) {
            match &g.kind {
                crate::scope::ScopedKind::Function { ty, clauses, .. } => {
                    todo.push((&g.ast, *ty, clauses))
                }
                // (a name and projections)
                crate::scope::ScopedKind::Open { .. } => {}
                _ => return true,
            }
        }
    }
    false
}

#[cfg(test)]
mod depth {
    use super::*;

    use crate::elab::shows::matches_sem::scan::holds_an_elim;
    use crate::scope::ClauseLhs;
    use crate::span::Span;
    use crate::tests::clauses_depth::{DEEP, on_a_small_stack};

    const AT: Span = Span { start: 0, end: 0 };

    /// Holes and eliminators are looked for through nested `where` blocks, on a stack that does not
    /// grow with their number.
    #[test]
    fn holes_and_eliminators_are_sought_in_deep_where_blocks_on_a_small_stack() {
        fn nested(innermost: Tm) -> Vec<Clause> {
            let clause = |where_| Clause {
                span: AT,
                lhs: ClauseLhs::Alias,
                body: TmRef(0),
                where_,
            };
            let mut clauses = vec![clause(Vec::new())];
            let mut body = innermost;
            for _ in 0..DEEP / 10 {
                let mut ast = Ast::default();
                let ty = ast.push(AT, std::mem::replace(&mut body, Tm::I));
                clauses = vec![clause(vec![crate::scope::Scoped {
                    ast,
                    kind: crate::scope::ScopedKind::Function {
                        name: crate::token::TokIx(0),
                        ty,
                        clauses,
                    },
                    private: false,
                    sealing: crate::scope::Sealing::default(),
                    levels: Vec::new(),
                    modules: Vec::new(),
                    fixities: Vec::new(),
                    opened: Vec::new(),
                }])];
            }
            clauses
        }
        on_a_small_stack(|| {
            let mut ast = Ast::default();
            let ty = ast.push(AT, Tm::I);
            let hole = Tm::Head(Head::Hole {
                name: None,
                contents: None,
            });
            let clauses = nested(hole);
            assert!(holds_a_hole(&ast, ty, &clauses));
            assert!(!holds_an_elim(&ast, ty, &clauses));

            let clauses = nested(Tm::Elim {
                scrut: None,
                motives: Vec::new(),
                cases: Vec::new(),
            });
            assert!(holds_an_elim(&ast, ty, &clauses));
            assert!(!holds_a_hole(&ast, ty, &clauses));

            assert!(!holds_a_hole(&ast, ty, &nested(Tm::I)));
            let own_name = Tm::Head(Head::Sibling(crate::token::TokIx(0)));
            assert!(!holds_a_hole(&ast, ty, &nested(own_name)));
        });
    }
}
