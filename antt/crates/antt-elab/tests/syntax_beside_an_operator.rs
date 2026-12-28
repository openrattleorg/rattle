// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! E279: a plug-in's bracket and an operator that has the bracket's opener for a name part, brought by one header. A use of the opener has two meanings, so it is refused,
//! whichever line comes first.

use std::sync::Arc;

use antt_elab::build::Node;
use antt_elab::hash::Map;
use antt_elab::plugin::{Bracket, Plugin, PluginModule, Plugins, Refusal, Scope, WithPlugins};
use antt_elab::session::{CheckOptions, Child, MemoryModules, check_with};
use antt_terms::StackBudget;

/// `Toy.Syn` exports the syntax `⟦◌⟧`, a use of which is the term in it.
struct Toy;

impl Plugin for Toy {
    fn root(&self) -> &str {
        "Toy"
    }

    fn describe(&self) -> String {
        "a bracket for a test".into()
    }

    fn children(&self, name: &str) -> Option<Vec<Child>> {
        Some(Child::among(["Toy.Syn"], name))
    }

    fn module(&self, name: &str) -> Result<PluginModule, String> {
        match name {
            "Toy.Syn" => Ok(PluginModule {
                built: None,
                syntax: vec!["⟦◌⟧".to_string()],
                identity: String::new(),
                keeps_its_imports: false,
            }),
            _ => Err(format!("no module {name}")),
        }
    }

    fn build(&self, at: &Bracket<'_>, cx: &mut Scope<'_, '_, '_>) -> Result<Node, Refusal> {
        cx.term(at.body)
    }

    fn format(
        &self,
        at: &Bracket<'_>,
        _: &mut antt_elab::fmt::FmtScope<'_>,
    ) -> Result<String, Refusal> {
        Ok(at.text().to_string())
    }
}

const LOW: &str = "pub data N : Type 0 where\n  z : N\n  s : N → N\n\npub data Is : N → N → Type 0 where\n  r : {n : N} → Is n n\n";
/// Its operator `⟦◌⟧` is the successor, so the two readings of `⟦ z ⟧` differ.
const OPERATOR: &str = "from L use N, s\n\nabbrev pub ⟦◌⟧ : N → N\n⟦ n ⟧ = s n\n";
const HEAD: &str = "mod O\nfrom L use N, Is, z, s, r\n";
const BRACKET_LINE: &str = "from Toy.Syn use syntax ⟦◌⟧\n";
const OPERATOR_LINE: &str = "from O use ⟦◌⟧\n";
/// The same operator, brought by a glob, which only a module below the file can have.
const GLOB_LINE: &str = "from O use *\n";
/// Another operator, which has the opener for a part that is not its first.
const INFIX: &str = "from L use N\n\nabbrev pub ◌⟦◌⟧ : N → N → N\nm ⟦ n ⟧ = m\n";
const INFIX_LINE: &str = "from I use ◌⟦◌⟧\n";

/// Whether a file with these header lines proves that `⟦ z ⟧` is `what`; else all that is said of it.
fn proves(lines: &str, what: &str) -> Result<(), String> {
    let texts = [("L", LOW), ("M.O", OPERATOR), ("I", INFIX), ("Toy.Syn", "")];
    let texts = texts.map(|(name, text)| (name.to_string(), text.to_string()));
    let plugins = Plugins::new(vec![Arc::new(Toy)]).expect("one plug-in");
    let mut resolve = WithPlugins::new(Box::new(MemoryModules(Map::from_iter(texts))), plugins)
        .expect("each root is a library");
    let text = format!("{HEAD}{lines}\nt : Is ⟦ z ⟧ {what}\nt = r\n");
    let c = check_with(
        &text,
        "M",
        &mut resolve,
        CheckOptions::on(StackBudget::UNLIMITED),
    );
    if c.accepted() {
        return Ok(());
    }
    let errors = c.decls.iter().flat_map(|d| &d.errors);
    let errors = errors.map(|e| e.words().into_owned());
    let stopped = c.stopped.iter().map(|e| e.message.to_string());
    Err(stopped.chain(errors).collect::<Vec<_>>().join("\n"))
}

#[test]
fn each_alone_is_read() {
    assert_eq!(proves(BRACKET_LINE, "z"), Ok(()));
    assert_eq!(proves(OPERATOR_LINE, "(s z)"), Ok(()));
    assert_eq!(proves(GLOB_LINE, "(s z)"), Ok(()));
}

#[test]
fn both_are_refused_in_either_order() {
    for operator in [OPERATOR_LINE, GLOB_LINE, INFIX_LINE] {
        for lines in [[BRACKET_LINE, operator], [operator, BRACKET_LINE]] {
            for what in ["z", "(s z)"] {
                let lines = lines.concat();
                let why = proves(&lines, what).expect_err(&lines);
                assert!(
                    why.contains(
                        "begins a use of imported syntax, and is a name part of an operator"
                    ),
                    "{lines}{why}"
                );
            }
        }
    }
}
