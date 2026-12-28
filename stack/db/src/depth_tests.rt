// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Tests for the parser's depth limit counting the depth of the built
//! expression tree, not just the nesting of parentheses and the length of
//! an operator chain at one level: a parenthesized subtree keeps its depth
//! when an operator chain is built around it, because the chain functions
//! reset `self.depth` to their entry value.

use crate::parse::{self, MAX_DEPTH};

/// E(0) = `1 AND 1`; E(n+1) = `(` + E(n) + `)` + (` OR 1` repeated 32 times).
/// The tree depth of E(n) is 2 + 32*n: each level adds 32 `OR` nodes on top
/// of the previous subtree. The parser's `self.depth` counter never sees
/// more than 64 at any one level, because each `or()` resets it.
fn deep_expr(n: usize) -> String {
    let mut e = "1 AND 1".to_string();
    for _ in 0..n {
        e = format!("({}){}", e, " OR 1".repeat(32));
    }
    e
}

#[test]
fn the_depth_limit_counts_the_depth_of_a_parenthesized_subtree() {
    // E(1) has tree depth 2 + 32 = 34, within MAX_DEPTH = 64.
    let e1 = deep_expr(1);
    assert!(parse::parse(&format!("SELECT {} FROM t", e1)).is_ok(), "E(1) was refused");
    // E(2) has tree depth 2 + 32 + 32 = 66, beyond MAX_DEPTH.
    let e2 = deep_expr(2);
    assert!(
        parse::parse(&format!("SELECT {} FROM t", e2)).unwrap_err().contains("nests deeper"),
        "E(2) was accepted"
    );
    // The same holds in every clause that takes an expression.
    for sql in [
        format!("SELECT x FROM t WHERE {} = 1", e2),
        format!("SELECT x FROM t GROUP BY {}", e2),
        format!("SELECT x FROM t GROUP BY x HAVING {} > 1", e2),
        format!("SELECT x FROM t ORDER BY {}", e2),
        format!("SELECT x FROM t LIMIT {}", e2),
        format!("INSERT INTO t VALUES ({})", e2),
        format!("UPDATE t SET x = {}", e2),
        format!("DELETE FROM t WHERE {}", e2),
    ] {
        assert!(parse::parse(&sql).unwrap_err().contains("nests deeper"), "{sql}");
    }
}

#[test]
fn a_deep_subtree_inside_an_operator_chain_is_counted() {
    // A parenthesized chain of MAX_DEPTH - 4 operators has tree depth
    // MAX_DEPTH - 3; adding 4 more operators around it exceeds MAX_DEPTH.
    let inner = format!("(1{})", "+1".repeat(MAX_DEPTH - 4));
    let too_deep = format!("SELECT {} +1 +1 +1 +1 FROM t", inner);
    assert!(parse::parse(&too_deep).unwrap_err().contains("nests deeper"), "{too_deep}");
    // One fewer operator still parses: the tree depth is exactly MAX_DEPTH.
    let ok = format!("SELECT {} +1 +1 +1 FROM t", inner);
    assert!(parse::parse(&ok).is_ok(), "{ok}");
}

#[test]
fn the_depth_limit_still_counts_plain_operator_chains() {
    // A chain of MAX_DEPTH + 1 operators is refused as before.
    let deep = format!("1{}", "+1".repeat(MAX_DEPTH + 1));
    assert!(parse::parse(&format!("SELECT {deep} FROM t")).unwrap_err().contains("nests deeper"));
    // A chain of MAX_DEPTH - 1 operators parses and runs.
    let ok = format!("1{}", "+1".repeat(MAX_DEPTH - 1));
    assert!(parse::parse(&format!("SELECT {ok} FROM t")).is_ok());
}
