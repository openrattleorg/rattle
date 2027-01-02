// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! 'agda2antt residue': run 'antt report' over every generated module and write the
//! repairer's worklist — residue/<Module>.tsv (one row per declaration antt did not admit)
//! and residue/SUMMARY.md (counts per module) — into the directory given (the work directory:
//! the residue is not committed).
//!
//! 'agda2antt prune': rewrite every generated module keeping only the declaration blocks antt
//! admitted (each block opens with the emitter's marker line), trimming the lists of names from a module M
//! to the names that survive in M and leaving out a module with nothing left in it,
//! so that every committed module is admitted in full, declares something or passes it on, and the tree still
//! loads; what was dropped is exactly the residue.

use crate::antt_library::Import;
use crate::names::{HOLE, last};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

type R<T> = Result<T, Box<dyn std::error::Error>>;

fn modules_under(src: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> R<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.flatten().collect();
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            modules_under(src, &p, out)?;
        } else if p.extension().is_some_and(|x| x == "antt") {
            // (a file that holds 'mod' lines alone declares nothing: it is the tree's, tree.rs)
            if crate::tree::only_mod_lines(&std::fs::read_to_string(&p)?) {
                continue;
            }
            let rel = p.strip_prefix(src)?.with_extension("");
            let name = rel
                .iter()
                .map(|s| s.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(".");
            out.push((name, p));
        }
    }
    Ok(())
}

/// The detail of the table's row for a declaration in which the translator left a '?', None for any
/// other: the translator's reasons 'why', and after them antt's first error if antt rejected the
/// declaration. (To antt one with a hole for a type has holes. It can be "rejected" all the same, for what
/// the hole takes away: a pattern at an argument whose type is the hole, say. By itself such a message would have the reader mend what
/// the translator left out.)
fn hole_row(status: &str, why: Option<&Vec<String>>, first_error: &str) -> Option<String> {
    let reasons = why.map(|w| w.join("; "));
    match status {
        "has-holes" => Some(reasons.unwrap_or_default()),
        "rejected" => reasons.map(|r| format!("{r} (antt: {first_error})")),
        _ => None,
    }
}

/// 'root' is the tree holding antt-project.json; 'antt' the checker binary; 'hole_notes' the
/// emitter's own reasons per (module, declaration), from emit-summary.txt when available.
pub fn run(root: &Path, antt: &Path, summary_txt: Option<&Path>, residue: &Path) -> R<bool> {
    let src = root.join("src");
    let mut modules = Vec::new();
    modules_under(&src, &src, &mut modules)?;
    let residue = residue.to_path_buf();
    std::fs::create_dir_all(&residue)?;
    // the emitter's hole reasons: lines "  hole in Module.local: reason" (the antt module and
    // local name, the same key antt's report gives) under "Module: …" headers
    let mut reasons: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    if let Some(p) = summary_txt
        && let Ok(text) = std::fs::read_to_string(p)
    {
        for line in text.lines() {
            if let Some(rest) = line.trim_start().strip_prefix("hole in ")
                && let Some((q, why)) = rest.split_once(": ")
            {
                reasons
                    .entry(q.to_string())
                    .or_default()
                    .push(why.to_string());
            }
        }
    }
    let mut md = String::from(
        "# Residue of the generated cubical library\n\nWritten by 'agda2antt residue' from antt's own report on each module. admitted = checked by the kernel; rejected = antt refused the declaration itself; holes = the translator left a '?'; blocked = rejected only because something it uses was not admitted. Each module's rows are in residue/<Module>.tsv.\n\n| module | declarations | admitted | rejected | holes | blocked |\n|---|---|---|---|---|---|\n",
    );
    let (mut t_decl, mut t_adm, mut t_rej, mut t_hole, mut t_blk) = (0, 0, 0, 0, 0);
    let mut all_clean = true;
    for (module, path) in &modules {
        let out = Command::new(antt).arg("report").arg(path).output()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let v: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                let _ = writeln!(md, "| {module} | (no report: {e}) | | | | |");
                all_clean = false;
                continue;
            }
        };
        let module_text = std::fs::read_to_string(path).unwrap_or_default();
        let signature_of = |name: &str| -> String {
            module_text
                .lines()
                .find(|l| {
                    let l = crate::emit::without_marks(l);
                    l.starts_with(&format!("{name} :")) || l.starts_with(&format!("{name} {{"))
                })
                .unwrap_or("")
                .to_string()
        };
        let mut tsv = String::from("declaration\tstatus\tdetail\tgenerated signature\n");
        let (mut n, mut adm, mut rej, mut hole, mut blk) = (0, 0, 0, 0, 0);
        for d in v["declarations"].as_array().into_iter().flatten() {
            n += 1;
            let name = d["name"].as_str().unwrap_or("?");
            let status = d["status"].as_str().unwrap_or("?");
            let blocked: Vec<&str> = d["depends_on_unadmitted"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str())
                .collect();
            let first_error = d["errors"]
                .as_array()
                .and_then(|a| a.first())
                .map(|e| {
                    format!(
                        "{}: {}",
                        e["kind"].as_str().unwrap_or(""),
                        e["message"].as_str().unwrap_or("")
                    )
                })
                .unwrap_or_default();
            let one_line = |s: &str| s.replace(['\n', '\t'], " ");
            let why = reasons.get(&format!("{module}.{name}"));
            match status {
                "admitted" => adm += 1,
                _ if let Some(detail) = hole_row(status, why, &first_error) => {
                    hole += 1;
                    let _ = writeln!(
                        tsv,
                        "{name}\thole\t{}\t{}",
                        one_line(&detail),
                        signature_of(name)
                    );
                }
                "skipped" => {
                    blk += 1;
                    let _ = writeln!(
                        tsv,
                        "{name}\tblocked-by:{}\t\t{}",
                        blocked.join(","),
                        signature_of(name)
                    );
                }
                _ => {
                    rej += 1;
                    let _ = writeln!(
                        tsv,
                        "{name}\t{status}\t{}\t{}",
                        one_line(&first_error),
                        signature_of(name)
                    );
                }
            }
        }
        if adm != n {
            all_clean = false;
            std::fs::write(residue.join(format!("{module}.tsv")), tsv)?;
        } else {
            let _ = std::fs::remove_file(residue.join(format!("{module}.tsv")));
        }
        let _ = writeln!(md, "| {module} | {n} | {adm} | {rej} | {hole} | {blk} |");
        t_decl += n;
        t_adm += adm;
        t_rej += rej;
        t_hole += hole;
        t_blk += blk;
    }
    let _ = writeln!(
        md,
        "| **total** | {t_decl} | {t_adm} | {t_rej} | {t_hole} | {t_blk} |"
    );
    std::fs::write(residue.join("SUMMARY.md"), md)?;
    eprintln!(
        "agda2antt: residue: {t_decl} declarations, {t_adm} admitted, {t_rej} rejected, {t_hole} holes, {t_blk} blocked -> {}",
        residue.display()
    );
    Ok(all_clean)
}

/// The admitted declaration names of a module, from 'antt report' (None if the report is not
/// readable — the module did not load).
fn admitted_names(
    antt: &Path,
    path: &Path,
) -> R<Option<(std::collections::HashSet<String>, usize)>> {
    let out = Command::new(antt).arg("report").arg(path).output()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let v: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };
    if !v["stopped"].is_null() {
        return Ok(None);
    }
    let mut names = std::collections::HashSet::new();
    let mut total = 0;
    for d in v["declarations"].as_array().into_iter().flatten() {
        total += 1;
        if d["status"].as_str() == Some("admitted")
            && let Some(n) = d["name"].as_str()
        {
            names.insert(n.to_string());
        }
    }
    Ok(Some((names, total)))
}

/// A generated module split at the emitter's marker lines: (header, [(name, block)]).
fn blocks(text: &str) -> (String, Vec<(String, String)>) {
    let marker = crate::emit::MARKER;
    let mut header = String::new();
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.split_inclusive('\n') {
        if let Some(name) = line.strip_prefix(marker) {
            out.push((name.trim().to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
        } else {
            header.push_str(line);
        }
    }
    (header, out)
}

/// The names a block exports: its declaration's name and, for a data declaration, its
/// constructors — read off the text the emitter writes (decl.rs data_decl / trunc.rs: the head
/// 'pub data D … where' on one line, then one constructor per line as two spaces, the name, ' : ').
/// A miss can only make pruning louder, never lose work silently: on a dropped block it leaves a
/// stale import name (the importer stops loading → error); on a kept block it lets a live spelling
/// be trimmed, which un-admits the importer in the next round (→ the late-drop error).
fn exported(name: &str, block: &str) -> Vec<String> {
    let mut out = vec![name.to_string()];
    let mut in_data = false;
    for line in block.lines() {
        if line.starts_with("pub data ") {
            in_data = true;
            continue;
        }
        if in_data {
            if let Some(rest) = line.strip_prefix("  ")
                && let Some((c, _)) = rest.split_once(" : ")
                && !c.contains(' ')
            {
                out.push(c.to_string());
                continue;
            }
            in_data = false;
        }
    }
    out
}

/// What a line of a header passes on, if it is marked 'pub'.
pub fn passed_on(line: &str) -> Option<Import<'_>> {
    let line = line.strip_prefix("unfoldable ").unwrap_or(line);
    Import::read(line.strip_prefix("pub ")?)
}

/// Keep only admitted declaration blocks in every generated module under root/src and trim the
/// header accordingly (a name is removed from a list of M's names iff it was exported by
/// a block DROPPED from M and by no block KEPT in M — constructors overload by spelling — so a
/// mis-parsed export can only leave a stale name, which antt reports loudly, never delete work);
/// a generated module left with no declaration at all is removed from the tree, with every
/// 'use' of it in the generated modules, and the 'mod' lines are written anew (tree.rs); repeat until a round changes nothing, then verify that
/// every module — hand-written ones included — loads, declares something or passes it on, and is admitted in
/// full. antt admits a declaration only when everything it uses is admitted, so every drop
/// belongs in round 0: a module that stops loading, or a declaration that stops being admitted,
/// in a later round means the rewriting lost something (or antt admitted a user of a record or
/// data type whose companion definitions it refused), and is an error (the tree is then
/// left half-pruned; regen.sh regenerates it from scratch). Returns the number of generated
/// blocks kept and dropped and of modules removed.
pub fn prune(root: &Path, antt: &Path) -> R<(usize, usize, usize)> {
    prune_with(root, |path| admitted_names(antt, path))
}

type Admitted = Option<(std::collections::HashSet<String>, usize)>;

/// 'prune' over any oracle for "which declarations of this module file are admitted, and how
/// many it declares" (None: the module does not load) — antt's report in production, a fake in
/// the tests below.
fn prune_with(root: &Path, report: impl Fn(&Path) -> R<Admitted>) -> R<(usize, usize, usize)> {
    use std::collections::{HashMap, HashSet};
    let src = root.join("src");
    crate::tree::refuse_links(&src)?;
    let library = crate::antt_library::AnttLibrary::at(&src)?;
    let mut dropped_total = 0;
    let mut removed_total = 0;
    // the emitter's header, first line: "-- <Module>: generated by tools/agda2antt from …"
    let is_generated = |module: &str, text: &str| {
        text.lines()
            .next()
            .is_some_and(|l| l.starts_with(&format!("-- {module}: generated by tools/agda2antt")))
    };
    for round in 0..4 {
        let mut modules = Vec::new();
        modules_under(&src, &src, &mut modules)?;
        // what antt admits now, per module (and how many declarations it saw)
        let mut admitted: HashMap<String, (HashSet<String>, usize)> = HashMap::new();
        let mut unloadable = Vec::new();
        for (module, path) in &modules {
            match report(path)? {
                Some(r) => {
                    admitted.insert(module.clone(), r);
                }
                None => unloadable.push(module.clone()),
            }
        }
        if !unloadable.is_empty() {
            return Err(format!(
                "prune (round {round}): modules that do not load — {} (run 'antt check' on them in this half-pruned tree; a hand-written module importing a name antt does not admit or a generated module pruning left out, or a trimmed import a module still needs, shows up here; regenerate from scratch with port/cubical/regen.sh once repaired)",
                unloadable.join(", ")
            )
            .into());
        }
        // drop blocks; collect each generated module's DROPPED exports
        let mut dropped_exports: HashMap<String, HashSet<String>> = HashMap::new();
        let mut changed = false;
        // per generated module: its file, header text, and the blocks kept
        type Kept = (PathBuf, String, Vec<(String, String)>);
        let mut texts: HashMap<String, Kept> = HashMap::new();
        let mut late_drops: Vec<String> = Vec::new();
        for (module, path) in &modules {
            let text = std::fs::read_to_string(path)?;
            if !is_generated(module, &text) {
                continue; // hand-written: kept whole (and verified at the end)
            }
            let (header, bs) = blocks(&text);
            if bs.is_empty()
                && let Some((_, total)) = admitted.get(module)
                && *total > 0
            {
                return Err(format!(
                    "prune: {module} is marked generated and declares {total} thing(s) but has no '-- @generated' block markers — emitted by an older agda2antt? regenerate with port/cubical/regen.sh"
                )
                .into());
            }
            let adm = admitted
                .get(module)
                .map(|(a, _)| a.clone())
                .unwrap_or_default();
            let mut keep = Vec::new();
            let mut gone = HashSet::new();
            for (name, block) in bs {
                if adm.contains(&name) {
                    keep.push((name, block));
                } else {
                    if round > 0 {
                        late_drops.push(format!("{module}.{name}"));
                    }
                    gone.extend(exported(&name, &block));
                    changed = true;
                    dropped_total += 1;
                }
            }
            // a name is trimmed from importers only if NO surviving block of this module still
            // exports that spelling (constructors overload by spelling: two truncated HITs in one
            // module both export 'hub' and 'spoke')
            for (name, block) in &keep {
                for e in exported(name, block) {
                    gone.remove(&e);
                }
            }
            dropped_exports.insert(module.clone(), gone);
            texts.insert(module.clone(), (path.clone(), header, keep));
        }
        // every drop happens in round 0: a declaration admitted there and not admitted after
        // pruning was admitted on the strength of something antt did not admit (antt enters a
        // record or data type whose companion definitions it refused, so its users check) or
        // lost a name to the import trimming — either way it would leave the tree without a row
        // in the residue, so stop and let someone look rather than commit the loss silently
        if !late_drops.is_empty() {
            return Err(format!(
                "prune (round {round}): declarations admitted before pruning are not admitted after it — {} (run 'antt check' on their modules in this half-pruned tree to see why; regenerate from scratch with port/cubical/regen.sh once understood)",
                late_drops.join(", ")
            )
            .into());
        }
        // a generated module none of whose declarations survives is left out of the tree
        // (its dropped declarations, if it had any, are rows in the residue): an empty module
        // says nothing, and the port gate rightly refuses one
        let mut removed: HashSet<String> = texts
            .iter()
            .filter(|(_, (_, _, keep))| keep.is_empty())
            .map(|(module, _)| module.clone())
            .collect();
        // What a module passes on from below: a line goes with what it names, and a module stays for a line that stays.
        // What went below is also gone under the path by which other files name it.
        let mut lost_lines: HashSet<String> = HashSet::new();
        for (module, (_, header, _)) in &texts {
            for line in header.lines() {
                let Some(passed) = passed_on(line) else {
                    continue;
                };
                let Some(from) = library.module_at(passed.path()) else {
                    continue;
                };
                let mut gone = dropped_exports.get(from).cloned().unwrap_or_default();
                let mut found_in = module.clone();
                match &passed {
                    Import::Names(_, names) => gone.retain(|g| names == &[g]),
                    Import::Module(..) => found_in = format!("{module}.{}", last(from)),
                    Import::All(_) => {}
                }
                let emptied = texts.get(from).is_none_or(|(_, _, keep)| keep.is_empty());
                if emptied || (matches!(passed, Import::Names(..)) && !gone.is_empty()) {
                    lost_lines.insert(line.to_string());
                    removed.extend((found_in != *module).then(|| found_in.clone()));
                } else {
                    removed.remove(module);
                }
                dropped_exports.entry(found_in).or_default().extend(gone);
            }
        }
        for (module, (path, ..)) in texts.iter().filter(|(m, _)| removed.contains(*m)) {
            std::fs::remove_file(path)?;
            // and the directories that held only it, up to src/
            let mut dir = path.parent();
            while let Some(d) = dir
                && d != src
                && std::fs::read_dir(d)?.next().is_none()
            {
                std::fs::remove_dir(d)?;
                dir = d.parent();
            }
            eprintln!("agda2antt: prune: {module} has no admitted declaration — module left out");
            changed = true;
            removed_total += 1;
        }
        // rewrite the other generated modules: a 'use' of a module left out goes (nothing
        // kept can refer to it), and a plain list of M's names loses those that M dropped
        let mut kept_total = 0;
        for (module, (path, header, keep)) in &texts {
            if removed.contains(module) {
                continue;
            }
            // what the surviving blocks still mention, as tokens: a 'use' line survives for
            // exactly that — a group keeps the names some kept block spells (bare,
            // qualified, or for a mixfix name its segments), and a module's alias stays while
            // some kept block refers to the module qualified. A name
            // this drops wrongly cannot go unnoticed: the block that needed it stops being
            // admitted in the next round, which is the late-drop error above.
            let mut tokens: HashSet<&str> = HashSet::new();
            for (_, block) in keep {
                for t in block.split(|c: char| c.is_whitespace() || "(){},;".contains(c)) {
                    if !t.is_empty() {
                        // (and what a projection is taken from, 'r' in 'r.f')
                        tokens.extend([t, t.split('.').next().unwrap_or(t)]);
                    }
                }
            }
            let qualified = |m: &str| {
                tokens.iter().any(|t| {
                    t.len() > m.len() + 1 && t.starts_with(m) && t.as_bytes()[m.len()] == b'.'
                })
            };
            let mentioned = |m: &str, n: &str| {
                let segments: Vec<&str> = n.split(HOLE).filter(|s| !s.is_empty()).collect();
                tokens.contains(n)
                    || tokens.contains(format!("{m}.{n}").as_str())
                    || (n.contains(HOLE)
                        && !segments.is_empty()
                        && segments.iter().all(|s| tokens.contains(s)))
            };
            let mut out = String::new();
            let mut seen_imports: HashSet<String> = HashSet::new();
            for line in header.split_inclusive('\n') {
                let l = line.trim_end();
                if lost_lines.contains(l) {
                    continue;
                }
                if let Some(import) = Import::read(l) {
                    let path = import.path();
                    // (None: an override's line that leads into another library or into 'Prim')
                    let own = library.module_at(path);
                    if own.is_some_and(|m| removed.contains(m)) {
                        continue;
                    }
                    if let Import::Names(_, list) = &import
                        && !path.contains(' ')
                        && !l.contains(" -- ")
                        && !l.contains(" as ")
                    {
                        let gone = own.and_then(|m| dropped_exports.get(m));
                        let brought_as = format!("use {path} as ");
                        let alias = header.lines().find_map(|l| l.strip_prefix(&brought_as));
                        let qualifier = alias.unwrap_or(path).trim_end();
                        let kept: Vec<&str> = (list.iter().copied())
                            .filter(|n| !gone.is_some_and(|g| g.contains(*n)))
                            .filter(|n| mentioned(qualifier, n))
                            .collect();
                        if kept.is_empty() {
                            continue;
                        }
                        // (an override's hoisted line and the generated one can trim to the
                        // same line: written once)
                        let line = Import::Names(path, kept).to_string();
                        if seen_imports.insert(line.clone()) {
                            let _ = writeln!(out, "{line}");
                        }
                        continue;
                    }
                    // (after 'use L.M as A' M's names are written 'A.x'; 'use L.M.A' does the same)
                    if let Import::Module(_, alias) = import
                        && (!qualified(alias.unwrap_or(last(path)))
                            || !seen_imports.insert(l.to_string()))
                    {
                        // a module's name that nothing kept goes through (or a repeated line)
                        continue;
                    }
                }
                out.push_str(line);
            }
            if out != *header {
                changed = true;
            }
            for (name, block) in keep {
                kept_total += 1;
                let _ = write!(out, "{}{name}\n{block}", crate::emit::MARKER);
            }
            std::fs::write(path, out)?;
        }
        crate::tree::lay(&src)?;
        if !changed {
            // the claim, checked: every module admitted in full
            let mut bad = Vec::new();
            for (module, (names, total)) in &admitted {
                let passes_on =
                    |(_, header, _): &Kept| header.lines().any(|l| passed_on(l).is_some());
                let empty = *total == 0 && !texts.get(module).is_some_and(passes_on);
                if names.len() != *total || empty {
                    bad.push(format!("{module} ({} of {total} admitted)", names.len()));
                }
            }
            if !bad.is_empty() {
                bad.sort();
                return Err(format!(
                    "prune: modules not admitted in full, or declaring nothing, after pruning — {}",
                    bad.join(", ")
                )
                .into());
            }
            return Ok((kept_total, dropped_total, removed_total));
        }
    }
    Err("prune: the tree did not stabilize in four rounds (port/cubical/regen.sh regenerates it from scratch)".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn a_declaration_rejected_for_the_translator_s_hole_is_a_hole_with_its_reason() {
        let why = vec![
            "a binder that is irrelevant".to_string(),
            "a level".to_string(),
        ];
        assert_eq!(
            hole_row("rejected", Some(&why), "CannotInfer: write the type").as_deref(),
            Some("a binder that is irrelevant; a level (antt: CannotInfer: write the type)")
        );
        assert_eq!(hole_row("rejected", None, "TypeMismatch: …"), None);
        assert_eq!(
            hole_row("has-holes", Some(&why), "").as_deref(),
            Some("a binder that is irrelevant; a level")
        );
        assert_eq!(hole_row("has-holes", None, "").as_deref(), Some(""));
        assert_eq!(hole_row("skipped", Some(&why), ""), None);
    }

    /// A throwaway tree root: a project file that names the library 'l', and 'files' under src/.
    fn tree(tag: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "agda2antt-prune-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let project = r#"{"name": "l"}"#;
        std::fs::write(root.join("antt-project.json"), project).unwrap();
        for (rel, text) in files {
            let p = root.join("src").join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        root
    }

    fn header(module: &str) -> String {
        format!(
            "-- {module}: generated by tools/agda2antt (test)

"
        )
    }

    /// A fake of antt's report, textual: a block is admitted unless its text has a '?' or uses
    /// the constructor 'c' without a 'use' line that still lists 'c'.
    fn fake(path: &Path) -> R<Admitted> {
        let text = std::fs::read_to_string(path)?;
        let imports_c = text
            .lines()
            .any(|l| Import::read(l).is_some() && l.contains(" c"));
        let (_, bs) = blocks(&text);
        let mut names = HashSet::new();
        for (name, block) in &bs {
            let uses_c = block.lines().any(|l| l.ends_with("= c"));
            if !block.contains('?') && (!uses_c || imports_c) {
                names.insert(name.clone());
            }
        }
        Ok(Some((names, bs.len())))
    }

    #[test]
    fn a_name_still_exported_by_a_kept_block_stays_in_importers() {
        let m = crate::emit::MARKER;
        let d = format!(
            "{}{m}D1\npub data D1 : Type 0 where\n  c : D1\n\n{m}D2\npub data D2 : Type 0 where\n  c : ? → D2\n\n",
            header("T.D")
        );
        let e = format!(
            "{}use l.T.D.{{D1, c}}\n\n{m}e1\npub e1 : D1\ne1 = c\n",
            header("T.E")
        );
        let root = tree("overload", &[("T/D.antt", &d), ("T/E.antt", &e)]);
        let (kept, dropped, removed) = prune_with(&root, fake).unwrap();
        assert_eq!((kept, dropped, removed), (2, 1, 0));
        let e_after = std::fs::read_to_string(root.join("src/T/E.antt")).unwrap();
        assert!(e_after.contains("from l.T.D use D1, c"), "{e_after}");
        assert!(e_after.contains("e1 = c"));
        let d_after = std::fs::read_to_string(root.join("src/T/D.antt")).unwrap();
        assert!(d_after.contains("data D1") && !d_after.contains("data D2"));
        let _ = std::fs::remove_dir_all(root);
    }

    /// A module that is brought in under its alias as well: its group loses what the exporter
    /// dropped, a qualified use is looked for under the ALIAS, and the alias's line stays.
    #[test]
    fn the_group_of_a_module_that_has_its_alias_is_trimmed_like_any_other() {
        let m = crate::emit::MARKER;
        let d = format!(
            "{}{m}keep
keep : Type 1
keep = Type 0

{m}lose
lose : ?

{m}far
far : Type 1
far = Type 0

",
            header("T.D")
        );
        let e = format!(
            "{}use l.T.D as T⋅D
use l.T.D.{{keep, lose}}

{m}e1
e1 : Type 1
e1 = keep

{m}e2
e2 : Type 1
e2 = T⋅D.far
",
            header("T.E")
        );
        let f = format!(
            "{}use l.T.D as T⋅D
use l.T.D.{{lose}}

{m}f1
f1 : Type 1
f1 = T⋅D.far
",
            header("T.F")
        );
        let root = tree(
            "alias",
            &[("T/D.antt", &d), ("T/E.antt", &e), ("T/F.antt", &f)],
        );
        prune_with(&root, fake).unwrap();
        let e_after = std::fs::read_to_string(root.join("src/T/E.antt")).unwrap();
        assert!(
            e_after.contains("use l.T.D as T⋅D\nfrom l.T.D use keep\n"),
            "{e_after}"
        );
        assert!(e_after.contains("e2 = T⋅D.far"), "{e_after}");
        // nothing of the group is left, and the module is still written qualified
        let f_after = std::fs::read_to_string(root.join("src/T/F.antt")).unwrap();
        assert!(
            f_after.contains("use l.T.D as T⋅D\n") && !f_after.contains("lose"),
            "{f_after}"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_module_with_nothing_left_goes_with_its_imports_and_directories() {
        let m = crate::emit::MARKER;
        let gone = format!("{}{m}g\ng : ?\n", header("T.Deep.Gone"));
        let near = format!(
            "{}{m}ab\nab : Type 1\nab = Type 0\n",
            header("T.Deep.GoneToo")
        );
        let user = format!(
            "{}use l.T.Deep.Gone.{{g}}\nuse l.T.Deep.GoneToo.{{ab}}\nuse l.T.Deep.Gone as G\n\n{m}u\nu : Type 1\nu = ab\n",
            header("T.U")
        );
        let root = tree(
            "empty",
            &[
                ("T/Deep/Gone.antt", &gone),
                ("T/Deep/GoneToo.antt", &near),
                ("T/U.antt", &user),
            ],
        );
        let (kept, dropped, removed) = prune_with(&root, fake).unwrap();
        assert_eq!((kept, dropped, removed), (2, 1, 1));
        assert!(!root.join("src/T/Deep/Gone.antt").exists());
        assert!(
            root.join("src/T/Deep/GoneToo.antt").exists(),
            "a longer module name is not a match"
        );
        let u = std::fs::read_to_string(root.join("src/T/U.antt")).unwrap();
        let gone = ["Gone.{", "Gone use", "as G"];
        assert!(!gone.iter().any(|it| u.contains(it)), "{u}");
        assert!(u.contains("from l.T.Deep.GoneToo use ab"), "{u}");
        // the tree of 'mod' lines follows: the module that went has no line
        let deep = std::fs::read_to_string(root.join("src/T/Deep.antt")).unwrap();
        assert_eq!(deep, "pub mod GoneToo\n");
        // a directory emptied by the removal goes; src/ itself and non-empty ones stay
        let only = tree(
            "empty2",
            &[("X/Y/Z.antt", &format!("{}{m}z\nz : ?\n", header("X.Y.Z")))],
        );
        assert_eq!(prune_with(&only, fake).unwrap(), (0, 1, 1));
        assert!(only.join("src").is_dir() && !only.join("src/X").exists());
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(only);
    }

    #[test]
    fn what_a_module_passes_on_goes_with_what_it_names() {
        passes_on("use l.F.Defs.*", "use l.F.Defs.R.{R}", "use l.F.{R, a, b}");
        passes_on(
            "from l.F.Defs use *",
            "from l.F.Defs.R use R",
            "from l.F use R, a, b",
        );
    }

    fn passes_on(all: &str, record: &str, list: &str) {
        let m = crate::emit::MARKER;
        let file = |module: &str, rest: String| format!("{}{rest}", header(module));
        let passes =
            format!("unfoldable pub {all}\npub use l.F.Defs.R\npub {record}\npub use l.F.Defs.S\n");
        let f = file("F", format!("{passes}mod Defs\n\n{m}f\nf : ?\n"));
        let defs = file("F.Defs", format!("{m}a\na : T\n\n{m}b\nb : ?\n"));
        let r = file("F.Defs.R", format!("{m}R\nR : ?\n\n{m}r\nr : T\n"));
        let s = file("F.Defs.S", format!("{m}s\ns : ?\n"));
        // (the variables are spelled like what goes)
        let lines = format!("{list}\nuse l.F.R\nuse l.F.S\n");
        let u = file("U", format!("{lines}\n{m}u\nu = λ b S R. a R.r S.0\n"));
        let root = tree(
            "passes",
            &[
                ("F.antt", &f),
                ("F/Defs.antt", &defs),
                ("F/Defs/R.antt", &r),
                ("F/Defs/S.antt", &s),
                ("U.antt", &u),
            ],
        );
        assert_eq!(prune_with(&root, fake).unwrap(), (3, 4, 1));
        let read = |at: &str| std::fs::read_to_string(root.join("src").join(at)).unwrap();
        let kept = format!("unfoldable pub {all}\npub use l.F.Defs.R\nmod Defs\n");
        assert!(read("F.antt").contains(&kept), "{}", read("F.antt"));
        let u = read("U.antt");
        assert!(u.contains("from l.F use a\nuse l.F.R\n\n"), "{u}");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn imports_are_recomputed_from_what_the_kept_blocks_mention() {
        let m = crate::emit::MARKER;
        let lib = format!(
            "{}{m}D\npub data D : Type 0 where\n  c : D\n\n{m}◌∙◌\n◌∙◌ : D → D → D\n◌∙◌ x y = x\n\n{m}extra\nextra : D → D\nextra x = x\n\n{m}q\nq : D → D\nq x = x\n",
            header("T.L")
        );
        // 'user' keeps u (mentions D, c bare, ◌∙◌ only infix through its segment, T⋅L.q
        // qualified) and loses h (a hole) together with the name only h mentioned (extra —
        // still exported by T.L, so only the mention check can drop it) and the alias
        // only h needed (T.M's)
        let other = format!("{}{m}w\nw : Type 1\nw = Type 0\n", header("T.M"));
        let user = format!(
            "{}use l.T.L as T⋅L\nuse l.T.L.{{D, c, ◌∙◌, extra}}\nuse l.T.L.{{ -◌, extra}}\nuse l.T.M as T⋅M\n\n{m}u\nu : D\nu = (c ∙ T⋅L.q (- c))\n\n{m}h\nh : D\nh = ? (extra T⋅M.w)\n",
            header("T.U")
        );
        let root = tree(
            "imports",
            &[
                ("T/L.antt", &lib),
                ("T/M.antt", &other),
                ("T/U.antt", &user),
            ],
        );
        let (kept, dropped, removed) = prune_with(&root, fake).unwrap();
        assert_eq!((kept, dropped, removed), (6, 1, 0));
        let u = std::fs::read_to_string(root.join("src/T/U.antt")).unwrap();
        assert!(u.contains("from l.T.L use D, c, ◌∙◌\n"), "{u}");
        assert!(u.contains("from l.T.L use -◌\n"), "{u}");
        assert!(
            u.contains("use l.T.L as T⋅L\n"),
            "a qualified use keeps the alias's line: {u}"
        );
        assert!(!u.contains("use l.T.M"), "{u}");
        assert!(!u.contains("extra"), "{u}");
        let _ = std::fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn a_tree_with_a_link_is_refused_before_anything_is_pruned() {
        let old = format!("{}{}g\ng : ?\n", header("T.Gone"), crate::emit::MARKER);
        let root = tree("linked", &[("T/Gone.antt", &old)]);
        let outside = root.join("outside.antt");
        std::fs::write(&outside, &old).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("src/T/Out.antt")).unwrap();
        let said = prune_with(&root, |_| Ok(Some((Default::default(), 1))))
            .unwrap_err()
            .to_string();
        assert!(said.contains("symbolic link"), "{said}");
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), old);
        assert!(root.join("src/T/Gone.antt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_generated_file_without_block_markers_is_an_error_not_a_deletion() {
        let old = format!("{}old : Type 1\nold = Type 0\n", header("U.Old"));
        let root = tree("unmarked", &[("U/Old.antt", &old)]);
        // the fake counts blocks, so hand it an oracle that sees the declaration antt would see
        let sees_one =
            |_: &Path| -> R<Admitted> { Ok(Some((HashSet::from(["old".to_string()]), 1))) };
        let err = prune_with(&root, sees_one).unwrap_err().to_string();
        assert!(err.contains("no '-- @generated' block markers"), "{err}");
        assert!(root.join("src/U/Old.antt").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_declaration_that_stops_being_admitted_after_round_0_is_an_error() {
        let m = crate::emit::MARKER;
        // 'late' is admitted only while the file still has two blocks: dropping 'h' un-admits it,
        // which antt never does — so prune must stop rather than drop it silently
        let text = format!(
            "{}{m}h\nh : ?\n\n{m}late\nlate : Type 1\nlate = Type 0\n",
            header("V.M")
        );
        let root = tree("late", &[("V/M.antt", &text)]);
        let fickle = |p: &Path| -> R<Admitted> {
            let t = std::fs::read_to_string(p)?;
            let (_, bs) = blocks(&t);
            let mut names = HashSet::new();
            if bs.len() == 2 {
                names.insert("late".to_string());
            }
            Ok(Some((names, bs.len())))
        };
        let err = prune_with(&root, fickle).unwrap_err().to_string();
        assert!(
            err.contains("admitted before pruning are not admitted after it")
                && err.contains("V.M.late"),
            "{err}"
        );
        let _ = std::fs::remove_dir_all(root);
    }
}
