// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Translates a dump of compiled Lean declarations into AnTT source. README.md has the design.
mod base; mod big; mod cases; mod closed; mod decast; mod decl; mod env; mod ind; mod items; mod kernel; mod level; mod lines; mod names; mod out; mod own; mod paths; mod print; mod prune; mod run; mod sig; mod spell; mod split; mod stated; mod term; mod tr; mod twin; mod util; mod wrap;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    std::panic::set_hook(Box::new(|p| if p.payload().downcast_ref::<util::Fail>().is_none() { eprintln!("{p}") }));
    if args.len() == 4 && args[1] == "known" { return own::table(&args[2], &args[3]) }
    if args.len() < 5 || args[1] != "run" { eprintln!("usage: tr run DUMP OUT BASE [LEAN_NAME...]   (with names, only what they need is written)\n       tr known DUMP BASE   (prints BASE/KNOWN.tsv anew)"); std::process::exit(2) }
    let _ = env::ENV.set(env::Env::load(&args[2], &args[4]));
    util::parallel(1, 1, || (), |_, _| run::main(&args[3..]));
}
