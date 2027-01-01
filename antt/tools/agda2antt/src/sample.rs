// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! 'agda2antt sample': asks Agda for the values of closed terms, for a check that a converted
//! library computes what Agda computes (tools/agda2antt/README.md, "The name table and the
//! value sampler"). Agda's
//! side of that check must not depend on the converter: the terms are Agda text, the values come
//! from Agda's own normalizer (reflection's 'normalise', through the driver's Agda module), and
//! they are written as trees of constructors with their fully qualified names.

use crate::agda::{Agda, AgdaLib};
use crate::sexp;
use crate::syntax::{self, Literal, Term, Visibility};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

type R<T> = Result<T, Box<dyn std::error::Error>>;

/// One term to evaluate, as a TERMS.json entry gives it.
pub struct Ask {
    pub id: String,
    /// modules the term's qualified names live in ('import M' each, nothing opened)
    pub imports: Vec<String>,
    /// the term as Agda text, names fully qualified
    pub agda: String,
}

/// What became of one term.
pub enum Outcome {
    /// its normal form, as a tree ('tree')
    Value(String),
    /// Agda refused the term, or its normal form is not a tree of constructors; also what each
    /// term not yet evaluated gets when the module that imports all the terms' modules does
    /// not load
    Error(String),
    /// Agda gave no answer within the time allowed, or ended while it evaluated the term or
    /// before the term was sent (asking for the term again may give its value)
    NotEvaluated(String),
}

/// The normal form 't' as prefix application with parentheses: constructors by their fully
/// qualified names with their VISIBLE arguments (hidden and instance arguments are not written:
/// two values that differ only there read alike), a natural number literal as a decimal
/// numeral. An error where the value holds anything else, saying what: a name that is not a
/// constructor (a definition that did not reduce, or a type), a λ, another literal, a
/// metavariable, a variable. A constructor applied to fewer arguments than it takes is written
/// as it stands.
pub fn tree(t: &Term, types: &HashMap<String, String>) -> Result<String, String> {
    fn go(t: &Term, nested: bool, types: &HashMap<String, String>) -> Result<String, String> {
        match t {
            Term::Lit(Literal::Nat(n)) => Ok(n.to_string()),
            Term::Con(c, args) => {
                let mut out = scope_name(&c.text, types.get(&*c.text).map(String::as_str));
                let mut applied = false;
                for a in args {
                    if a.info.visibility == Visibility::Visible {
                        out.push(' ');
                        out.push_str(&go(&a.value, true, types)?);
                        applied = true;
                    }
                }
                Ok(if applied && nested {
                    format!("({out})")
                } else {
                    out
                })
            }
            Term::Def(f, _) => Err(format!(
                "its normal form holds {}, which is not a constructor: a definition that did not reduce (a postulate, a primitive that is stuck) or a type",
                f.text
            )),
            other => Err(format!(
                "its normal form is not a tree of constructors: it holds {}",
                match other {
                    Term::Lam(..) | Term::PatLam(..) => "a λ (the term is a function)",
                    Term::Lit(_) => "a literal that is not a natural number",
                    Term::Meta(..) =>
                        "a metavariable that Agda had not solved when it evaluated the term",
                    Term::Pi(..) | Term::Sort(_) => "a type",
                    Term::Var(..) => "a variable (the term is not closed)",
                    _ => "something that is neither a constructor nor a numeral",
                }
            )),
        }
    }
    go(t, false, types)
}

/// A constructor's name as Agda's source spells it from outside its module: Agda's internal
/// name of a data type's constructor has the type's name before the constructor's ('M.D.c' for
/// 'M.c'), which goes where the type 'ty' ('M.D') is known and the name does begin with it (a
/// record's constructor, 'Agda.Builtin.Sigma._,_', does not, and stays as it is).
pub fn scope_name(constructor: &str, ty: Option<&str>) -> String {
    if let Some(ty) = ty
        && let Some(own) = constructor
            .strip_prefix(ty)
            .and_then(|r| r.strip_prefix('.'))
        && let Some((module, _)) = ty.rsplit_once('.')
    {
        return format!("{module}.{own}");
    }
    constructor.to_string()
}

/// The plain data types the first-order sample knows, by their Agda names, with the pool of
/// values each argument of that type ranges over.
const PLAIN: [(&str, &[i64]); 3] = [
    ("Agda.Builtin.Nat.Nat", &[0, 1, 2, 5]),
    ("Cubical.Data.Int.Base.ℤ", &[0, 1, 3, -1, -3]),
    ("Agda.Builtin.Bool.Bool", &[0, 1]),
];

/// At most this many argument tuples of one function are asked (the first ones, in the order
/// of the pools): a function of four integers would otherwise ask 625.
const TUPLES_PER_FUNCTION: usize = 125;

/// A value of a plain data type as a term, its constructors spelled by 'name' (which maps an
/// Agda constructor's qualified name to the spelling wanted: itself for Agda, the antt name for
/// antt; the argument is the constructor's INTERNAL name, with its type's name in it, as the
/// dumps have it). Numerals are written as successor chains.
fn plain_value(ty: &str, v: i64, name: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let nat = |n: i64| -> Option<String> {
        let (zero, suc) = (
            name("Agda.Builtin.Nat.Nat.zero")?,
            name("Agda.Builtin.Nat.Nat.suc")?,
        );
        let mut t = zero;
        for k in 0..n {
            t = if k == 0 {
                format!("{suc} {t}")
            } else {
                format!("{suc} ({t})")
            };
        }
        Some(t)
    };
    let wrap = |head: String, arg: String| {
        if arg.contains(' ') {
            format!("{head} ({arg})")
        } else {
            format!("{head} {arg}")
        }
    };
    match ty {
        "Agda.Builtin.Nat.Nat" => nat(v),
        "Agda.Builtin.Bool.Bool" => name(if v == 0 {
            "Agda.Builtin.Bool.Bool.false"
        } else {
            "Agda.Builtin.Bool.Bool.true"
        }),
        "Cubical.Data.Int.Base.ℤ" => Some(if v >= 0 {
            wrap(name("Cubical.Data.Int.Base.ℤ.pos")?, nat(v)?)
        } else {
            wrap(name("Cubical.Data.Int.Base.ℤ.negsuc")?, nat(-v - 1)?)
        }),
        _ => None,
    }
}

/// What emit-names.tsv says of an Agda name.
pub struct Emitted {
    pub module: String,
    pub identifier: String,
    pub tags: Vec<String>,
}

/// emit-names.tsv, by Agda name.
pub fn name_table(text: &str) -> HashMap<String, Emitted> {
    let rows = text.lines().map(|l| l.split('\t').collect::<Vec<_>>());
    (rows.filter(|cols| cols.len() == 7))
        .map(|cols| {
            let tags = cols[5].split(',').filter(|tag| *tag != "-");
            let emitted = Emitted {
                module: cols[1].to_string(),
                identifier: cols[2].to_string(),
                tags: tags.map(str::to_string).collect(),
            };
            (cols[0].to_string(), emitted)
        })
        .collect()
}

/// The first-order sample: for every function in the dumps whose type is a function from plain
/// data to plain data ('PLAIN'), all arguments visible, its applications to every tuple of the
/// pools, as TERMS.json entries that carry the Agda text ('names' knows each name's file), the antt text, and
/// under "paths" the function's tags. The last two come from the name table ('table', by Agda name). Left out: a function that
/// Agda's source cannot name from outside (one of an anonymous module or a where block, whose
/// name holds '._.'; a pattern-matching λ, whose name holds '..'; a with-function, 'with-N'; a
/// function a rewrite made, whose name's last part holds '-rewrite', which also leaves out a
/// user's own function so named), and one whose antt name is missing (said on stderr).
pub fn first_order_terms(
    lib: &crate::emit::Library,
    names: &crate::names::Names,
    table: &HashMap<String, Emitted>,
) -> Vec<serde_json::Value> {
    let plain = |t: &Term| -> Option<&'static str> {
        let Term::Def(q, args) = t else { return None };
        if !args.is_empty() {
            return None;
        }
        PLAIN.iter().map(|(n, _)| *n).find(|n| q.is(n))
    };
    // an Agda constructor's or type's qualified name, as antt spells it
    // (a name that reads like a known file's and is of another file is nobody's namesake here)
    let by_text: std::collections::HashMap<&str, &syntax::QName> = lib
        .order
        .iter()
        .filter(|q| q.is(&q.text))
        .map(|q| (&*q.text, q))
        .collect();
    let antt_name = |agda: &str| -> Option<String> {
        let n = table.get(&*by_text.get(agda)?.text)?;
        let module = crate::emit::alias_of(&n.module);
        Some(format!("{module}.{}", n.identifier))
    };
    // … and as Agda's source spells it from outside (a constructor without its type's name)
    let agda_name = |agda: &str| -> Option<String> {
        let ty = match &lib.entries.get(*by_text.get(agda)?)?.defn {
            syntax::Defn::DataCons { data, .. } => Some(&*data.text),
            _ => None,
        };
        Some(scope_name(agda, ty))
    };
    let mut out = Vec::new();
    let mut index = 0;
    for q in &lib.order {
        let e = &lib.entries[q];
        // (not nameable from Agda's source: a name of an anonymous module or a where block, a
        // pattern-matching λ, a with-function, a function that a rewrite made)
        let last = q.text.rsplit('.').next().unwrap_or_default();
        if !matches!(e.defn, syntax::Defn::Function(_))
            || q.text.contains("._.")
            || q.text.contains("..")
            || last.starts_with("with-")
            || last.contains("-rewrite")
        {
            continue;
        }
        let mut domain = Vec::new();
        let mut t: &Term = &e.ty;
        let codomain = loop {
            match t {
                Term::Pi(a, _, b) if a.info.visibility == Visibility::Visible => {
                    let Some(d) = plain(&a.value) else { break None };
                    domain.push(d);
                    t = b;
                }
                other => break plain(other),
            }
        };
        let (Some(codomain), false) = (codomain, domain.is_empty()) else {
            continue;
        };
        let (Some(fun_antt), Some(type_antt)) = (antt_name(&q.text), antt_name(codomain)) else {
            eprintln!(
                "agda2antt: sample: {} is left out: it or its result type has no antt name",
                q.text
            );
            continue;
        };
        let Some(module) = names.get(q).map(|n| n.module.clone()) else {
            continue;
        };
        // the modules the terms' names live in, for both sides
        let mut agda_imports: BTreeSet<String> = BTreeSet::from([module]);
        for d in domain.iter().chain([&codomain]) {
            if let Some((m, _)) = d.rsplit_once('.') {
                agda_imports.insert(m.to_string());
            }
        }
        agda_imports.insert("Agda.Builtin.Nat".to_string());
        let antt_imports: BTreeSet<&String> = (domain.iter().copied())
            .chain([codomain, &q.text, "Agda.Builtin.Nat.Nat"])
            .filter_map(|agda| Some(&table.get(agda)?.module))
            .collect();
        // every tuple of the pools, the last argument running fastest
        let pools: Vec<&[i64]> = domain
            .iter()
            .map(|d| PLAIN.iter().find(|(n, _)| n == d).unwrap().1)
            .collect();
        let total: usize = pools.iter().map(|p| p.len()).product();
        for k in 0..total.min(TUPLES_PER_FUNCTION) {
            let mut rest = k;
            let mut tuple = vec![0i64; pools.len()];
            for (slot, pool) in tuple.iter_mut().zip(&pools).rev() {
                *slot = pool[rest % pool.len()];
                rest /= pool.len();
            }
            let apply = |head: &str, name: &dyn Fn(&str) -> Option<String>| -> Option<String> {
                let mut text = head.to_string();
                for (d, v) in domain.iter().zip(&tuple) {
                    let a = plain_value(d, *v, name)?;
                    text.push_str(&if a.contains(' ') {
                        format!(" ({a})")
                    } else {
                        format!(" {a}")
                    });
                }
                Some(text)
            };
            let (Some(agda), Some(antt)) =
                (apply(&q.text, &agda_name), apply(&fun_antt, &antt_name))
            else {
                eprintln!(
                    "agda2antt: sample: the rest of {} is left out: a constructor of one of its argument types is not in the dumps",
                    q.text
                );
                break;
            };
            let at = tuple
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            out.push(serde_json::json!({
                "id": format!("s{index:03}_{k}"),
                "group": "functions",
                "fun": &*q.text,
                "agda_imports": agda_imports,
                "agda": agda,
                "antt_imports": antt_imports,
                "antt_type": type_antt,
                "antt": antt,
                "paths": table[&*q.text].tags,
                "note": format!("{} at ({at}{})", q.text, if tuple.len() == 1 { "," } else { "" }),
            }));
        }
        index += 1;
    }
    out
}

/// Reads a TERMS.json: a list of objects with "id", "agda_imports" and "agda" (other keys are
/// the reader's own business).
pub fn read_terms(path: &Path) -> R<(Vec<Ask>, Vec<u8>)> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let v: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: not JSON: {e}", path.display()))?;
    let list = v
        .as_array()
        .ok_or_else(|| format!("{}: a list of terms is expected", path.display()))?;
    let mut asks = Vec::new();
    let mut seen = BTreeSet::new();
    for (k, item) in list.iter().enumerate() {
        let text = |key: &str| -> R<String> {
            item[key]
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("{}: entry {k} has no \"{key}\"", path.display()).into())
        };
        let id = text("id")?;
        if !seen.insert(id.clone()) || id == "_meta" {
            return Err(
                format!("{}: the id {id} is used twice or is _meta", path.display()).into(),
            );
        }
        let imports = item["agda_imports"]
            .as_array()
            .map(|ms| {
                ms.iter()
                    .filter_map(|m| m.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        asks.push(Ask {
            id,
            imports,
            agda: text("agda")?,
        });
    }
    Ok((asks, bytes))
}

/// Owns the library copies until Agda has finished with them.
pub struct CopyDirectory(PathBuf);

impl CopyDirectory {
    fn new(work: &Path) -> R<Self> {
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut dir = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            dir.mode(0o700);
        }
        remove_left_behind(work);
        // The caller controls the work directory itself. Create directly inside it so
        // no existing child is traversed or reused.
        for n in 0..128 {
            let path = work.join(format!("libraries-copied-{}-{n}", std::process::id()));
            match dir.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("creating {}: {e}", path.display()).into()),
            }
        }
        Err(format!("no free library copy directory under {}", work.display()).into())
    }
}

/// Removes the copies of runs that were stopped before they could remove their own (Ctrl-C,
/// kill), told by a process number that no process has any more. Where there is no /proc to ask,
/// they stay.
fn remove_left_behind(work: &Path) {
    if !Path::new("/proc/self").exists() {
        return;
    }
    let Ok(entries) = fs::read_dir(work) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let numbers = (name.to_str())
            .and_then(|n| n.strip_prefix("libraries-copied-"))
            .and_then(|n| n.split_once('-'));
        if let Some((process, n)) = numbers
            && process.parse::<u32>().is_ok()
            && n.parse::<u32>().is_ok()
            && !Path::new("/proc").join(process).exists()
            && entry.file_type().is_ok_and(|kind| kind.is_dir())
        {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

impl Drop for CopyDirectory {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_dir_all(&self.0) {
            eprintln!("agda2antt: cannot remove {}: {e}", self.0.display());
        }
    }
}

/// Copies each library's directory (the one that holds its .agda-lib file) under 'work', and
/// returns the libraries read from the copies: Agda writes interface files beside the sources it
/// checks, and the sampler must not write into a directory it was only given to read. (Agda
/// trusts a copied interface file by the hash of the source stored in it, not by times.)
pub fn copied_libraries(libraries: &[AgdaLib], work: &Path) -> R<(CopyDirectory, Vec<AgdaLib>)> {
    fn source_dir(lib: &AgdaLib) -> &Path {
        lib.file
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    }

    fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let (src, dst) = (entry.path(), to.join(entry.file_name()));
            if entry.file_type()?.is_dir() {
                copy_dir(&src, &dst)?;
            } else {
                fs::copy(&src, &dst)?;
            }
        }
        Ok(())
    }
    let work_path = work.canonicalize()?;
    for lib in libraries {
        let dir = source_dir(lib);
        // (the copy would copy itself)
        if work_path.starts_with(dir.canonicalize()?) {
            return Err(format!(
                "--work {} lies inside the library's directory {}: give a work directory outside it",
                work.display(),
                dir.display()
            )
            .into());
        }
    }
    let copies = CopyDirectory::new(work)?;
    let mut out = Vec::new();
    for (k, lib) in libraries.iter().enumerate() {
        let dir = source_dir(lib);
        // (the library's name is whatever its file says: only its plain characters go into a path)
        let plain: String = lib
            .name
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || "-_".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let to = copies.0.join(format!("{k}-{plain}"));
        copy_dir(dir, &to)
            .map_err(|e| format!("copying {} to {}: {e}", dir.display(), to.display()))?;
        let file = to.join(lib.file.file_name().unwrap_or_default());
        out.push(AgdaLib::read(&file)?);
    }
    Ok((copies, out))
}

/// The first 16 hexadecimal digits of a SHA-256.
pub fn short_hash(parts: impl IntoIterator<Item = Vec<u8>>) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update(&p);
    }
    h.finish()
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The hash of a library's sources, with how many files
/// went into it: every file under the directory of the .agda-lib file whose name ends in .agda
/// or .agda-lib, directories in the order of their paths as strings and names sorted within
/// each, each file's path relative to the library's directory and then its bytes.
pub fn library_sources_hash(lib: &AgdaLib) -> R<(usize, String)> {
    fn walk(dir: &Path, dirs: &mut Vec<PathBuf>) -> std::io::Result<()> {
        dirs.push(dir.to_path_buf());
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                walk(&entry.path(), dirs)?;
            }
        }
        Ok(())
    }
    let root = lib.file.parent().unwrap_or(Path::new("."));
    let mut dirs = Vec::new();
    walk(root, &mut dirs)?;
    dirs.sort_by_key(|d| d.to_string_lossy().into_owned());
    let mut h = Sha256::new();
    let mut count = 0;
    for dir in dirs {
        let mut names: Vec<String> = fs::read_dir(&dir)?
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".agda") || n.ends_with(".agda-lib"))
            .collect();
        names.sort();
        for name in names {
            let file = dir.join(&name);
            let relative = file.strip_prefix(root).unwrap_or(&file);
            h.update(relative.to_string_lossy().as_bytes());
            h.update(&fs::read(&file)?);
            count += 1;
        }
    }
    let digest = h.finish();
    Ok((
        count,
        digest.iter().take(8).map(|b| format!("{b:02x}")).collect(),
    ))
}

/// Evaluates 'asks' with 'agda' (see Agda::sample) and writes VALUES.json: an object keyed by id,
/// each {"status": "ok" | "error" | "not evaluated", "value", "term", "error"}, and "_meta".
pub fn write_values(
    agda: &Agda,
    asks: &[Ask],
    list_bytes: &[u8],
    cap: Duration,
    out: &Path,
) -> R<(usize, usize, usize)> {
    // (what can fail for reasons of its own is done before Agda is asked anything, so that no
    // evaluated value is lost to it)
    let version = agda.version()?;
    let library = agda.libraries.first();
    let (sources, sources_hash) = match library {
        Some(lib) => library_sources_hash(lib)?,
        None => (0, String::new()),
    };
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir)?;
    }
    let outcomes = agda.sample(asks, cap)?;
    let mut values = serde_json::Map::new();
    values.insert(
        "_meta".into(),
        serde_json::json!({
            "agda": version,
            "library": library.map(|l| l.name.clone()).unwrap_or_default(),
            "library_sources": sources,
            "library_sources_sha256": sources_hash,
            "mode": "reflection normalise",
            "list_sha256": short_hash([list_bytes.to_vec()]),
            "seconds_allowed_per_term": cap.as_secs(),
        }),
    );
    let (mut ok, mut errors, mut skipped) = (0, 0, 0);
    for (ask, outcome) in asks.iter().zip(outcomes) {
        let record = match outcome {
            Outcome::Value(v) => {
                ok += 1;
                serde_json::json!({"status": "ok", "value": v, "term": ask.agda})
            }
            Outcome::Error(e) => {
                errors += 1;
                serde_json::json!({"status": "error", "error": e, "term": ask.agda})
            }
            Outcome::NotEvaluated(e) => {
                skipped += 1;
                serde_json::json!({"status": "not evaluated", "error": e, "term": ask.agda})
            }
        };
        values.insert(ask.id.clone(), record);
    }
    let mut values = serde_json::Value::Object(values);
    values.sort_all_objects();
    fs::write(out, serde_json::to_string_pretty(&values)? + "\n")?;
    Ok((ok, errors, skipped))
}

/// The record '(value K T)' that the driver's Agda module prints for term K, as (K, tree or why
/// not).
pub fn read_value_record(
    line: &str,
    types: &HashMap<String, String>,
) -> Option<(usize, Result<String, String>)> {
    let s = sexp::parse(line.trim()).ok()?;
    let sexp::Sexp::List(items) = &s else {
        return None;
    };
    let [sexp::Sexp::Atom(tag), sexp::Sexp::Atom(k), t] = items.as_slice() else {
        return None;
    };
    if tag != "value" {
        return None;
    }
    let k = k.parse().ok()?;
    let value = match syntax::term(t) {
        Ok(t) => tree(&t, types),
        Err(e) => Err(format!("the value record could not be read: {e:?}")),
    };
    Some((k, value))
}

/// The record '(ctor C D)' that precedes a value: the constructor C's internal name and its
/// type D's.
pub fn read_ctor_record(line: &str) -> Option<(String, String)> {
    let s = sexp::parse(line.trim()).ok()?;
    let sexp::Sexp::List(items) = &s else {
        return None;
    };
    match items.as_slice() {
        [
            sexp::Sexp::Atom(tag),
            sexp::Sexp::Name(c, _, _),
            sexp::Sexp::Name(d, _, _),
        ] if tag == "ctor" => Some((c.clone(), d.clone())),
        _ => None,
    }
}

/// SHA-256 (FIPS 180-4), for the two hashes of VALUES.json's "_meta": the crate depends on
/// nothing that has one.
struct Sha256 {
    state: [u32; 8],
    block: Vec<u8>,
    length: u64,
}

impl Sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    fn new() -> Sha256 {
        Sha256 {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            block: Vec::with_capacity(64),
            length: 0,
        }
    }

    fn compress(&mut self, chunk: &[u8]) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for (k, word) in Self::K.iter().zip(w) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(*k)
                .wrapping_add(word);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (s, v) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *s = s.wrapping_add(v);
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.length += data.len() as u64;
        while !data.is_empty() {
            let take = (64 - self.block.len()).min(data.len());
            self.block.extend_from_slice(&data[..take]);
            data = &data[take..];
            if self.block.len() == 64 {
                let chunk = std::mem::take(&mut self.block);
                self.compress(&chunk);
            }
        }
    }

    fn finish(mut self) -> [u8; 32] {
        let bits = self.length.wrapping_mul(8);
        let mut tail = std::mem::take(&mut self.block);
        tail.push(0x80);
        while tail.len() % 64 != 56 {
            tail.push(0);
        }
        tail.extend_from_slice(&bits.to_be_bytes());
        for chunk in tail.as_chunks::<64>().0 {
            self.compress(chunk);
        }
        let mut out = [0u8; 32];
        for (i, s) in self.state.iter().enumerate() {
            out[4 * i..4 * i + 4].copy_from_slice(&s.to_be_bytes());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_copies_use_fresh_directories() {
        let scratch = CopyDirectory::new(&std::env::temp_dir()).unwrap();
        let source = scratch.0.join("source");
        let work = scratch.0.join("work");
        fs::create_dir_all(source.join("nested")).unwrap();
        let file = source.join("test.agda-lib");
        fs::write(&file, "name: test\ninclude: nested\n").unwrap();
        fs::write(source.join("nested/M.agda"), "module M where\n").unwrap();
        let old = work.join("libraries-copied/0-test");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("keep"), "previous run").unwrap();
        let occupied = work.join(format!("libraries-copied-{}-0", std::process::id()));
        fs::write(&occupied, "occupied").unwrap();

        let lib = AgdaLib::read(&file).unwrap();
        let (first, a) = copied_libraries(std::slice::from_ref(&lib), &work).unwrap();
        let (second, b) = copied_libraries(&[lib], &work).unwrap();
        assert_ne!(a[0].file, b[0].file);
        assert_eq!(
            fs::read_to_string(a[0].include[0].join("M.agda")).unwrap(),
            "module M where\n"
        );
        assert_eq!(
            fs::read_to_string(old.join("keep")).unwrap(),
            "previous run"
        );
        assert_eq!(fs::read_to_string(occupied).unwrap(), "occupied");
        drop(first);
        assert!(!a[0].file.exists());
        assert!(b[0].file.is_file());
        drop(second);
        assert!(!b[0].file.exists());
    }

    /// A link that stands where an earlier version put its copy, in a folder that cannot be emptied.
    #[cfg(unix)]
    #[test]
    fn a_link_under_the_work_directory_is_not_written_through() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let top = std::env::temp_dir().join(format!("agda2antt-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&top);
        let (source, work) = (top.join("source"), top.join("work"));
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("test.agda-lib"), "name: test\ninclude: .\n").unwrap();
        fs::write(source.join("M.agda"), "module M where\n").unwrap();
        let outside = top.join("outside");
        fs::write(&outside, "mine\n").unwrap();
        let old = work.join("libraries-copied/0-test");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("test.agda-lib"), "").unwrap();
        symlink(&outside, old.join("M.agda")).unwrap();
        fs::set_permissions(&old, fs::Permissions::from_mode(0o555)).unwrap();
        let lib = AgdaLib::read(&source.join("test.agda-lib")).unwrap();
        let copied = copied_libraries(&[lib], &work);
        fs::set_permissions(&old, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(copied.is_ok());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "mine\n");
        drop(copied);
        let _ = fs::remove_dir_all(&top);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_copies_of_a_stopped_run_are_removed() {
        let work = std::env::temp_dir().join(format!("agda2antt-left-{}", std::process::id()));
        let _ = fs::remove_dir_all(&work);
        let gone = work.join("libraries-copied-4294967295-0");
        let running = work.join(format!("libraries-copied-{}-7", std::process::id()));
        let other = work.join("libraries-copied-by-hand");
        for dir in [&gone, &running, &other] {
            fs::create_dir_all(dir).unwrap();
        }
        remove_left_behind(&work);
        assert!(!gone.exists() && running.is_dir() && other.is_dir());
        let _ = fs::remove_dir_all(&work);
    }

    #[test]
    fn sha256_of_the_standard_vectors() {
        let hex = |parts: Vec<Vec<u8>>| -> String {
            let mut h = Sha256::new();
            for p in parts {
                h.update(&p);
            }
            h.finish().iter().map(|b| format!("{b:02x}")).collect()
        };
        assert_eq!(
            hex(vec![]),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(vec![b"abc".to_vec()]),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // 56 bytes: the padding spills into a second block
        assert_eq!(
            hex(vec![
                b"abcdbcdecdefdefgefghfghighijhijkijkl".to_vec(),
                b"jklmklmnlmnomnopnopq".to_vec()
            ]),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(short_hash([b"abc".to_vec()]), "ba7816bf8f01cfea");
        // 112 bytes fed as 50 + 62: the second piece crosses the 64-byte boundary inside update
        let long = b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu";
        assert_eq!(
            hex(vec![long[..50].to_vec(), long[50..].to_vec()]),
            "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1"
        );
    }

    #[test]
    fn the_first_order_sample_applies_plain_functions_to_the_pools() {
        let nat = r#"(def ["Agda.Builtin.Nat.Nat" 1 13537827747504913145])"#;
        let bool_ = r#"(def ["Agda.Builtin.Bool.Bool" 1 4305008439024043551])"#;
        let int = r#"(def ["Cubical.Data.Int.Base.ℤ" 1 7])"#;
        let fixity = "(fixity non unrelated)";
        let dump = format!(
            r#"(entry ["Agda.Builtin.Nat.Nat" 1 13537827747504913145] (type (sort (slit 0))) (data 0 ["Agda.Builtin.Nat.Nat.zero" 2 13537827747504913145] ["Agda.Builtin.Nat.Nat.suc" 3 13537827747504913145]) {fixity})
(entry ["Agda.Builtin.Nat.Nat.zero" 2 13537827747504913145] (type {nat}) (data-cons ["Agda.Builtin.Nat.Nat" 1 13537827747504913145] w) {fixity})
(entry ["Agda.Builtin.Nat.Nat.suc" 3 13537827747504913145] (type (pi vrw "n" {nat} {nat})) (data-cons ["Agda.Builtin.Nat.Nat" 1 13537827747504913145] w) {fixity})
(entry ["Agda.Builtin.Bool.Bool" 1 4305008439024043551] (type (sort (slit 0))) (data 0 ["Agda.Builtin.Bool.Bool.false" 2 4305008439024043551] ["Agda.Builtin.Bool.Bool.true" 3 4305008439024043551]) {fixity})
(entry ["Agda.Builtin.Bool.Bool.false" 2 4305008439024043551] (type {bool_}) (data-cons ["Agda.Builtin.Bool.Bool" 1 4305008439024043551] w) {fixity})
(entry ["Agda.Builtin.Bool.Bool.true" 3 4305008439024043551] (type {bool_}) (data-cons ["Agda.Builtin.Bool.Bool" 1 4305008439024043551] w) {fixity})
(entry ["M.pick" 1 9] (type (pi vrw "b" {bool_} (pi vrw "n" {nat} {nat}))) (axiom) {fixity})
(entry ["M.f" 2 9] (type (pi vrw "b" {bool_} (pi vrw "n" {nat} {nat}))) (function) {fixity})
(entry ["M.hidden" 3 9] (type (pi hrw "n" {nat} {nat})) (function) {fixity})
(entry ["M._.local" 4 9] (type (pi vrw "n" {nat} {nat})) (function) {fixity})
(entry ["M.poly" 5 9] (type (pi vrw "A" (sort (slit 0)) {nat})) (function) {fixity})
(entry ["M.N.g" 6 9] (type (pi vrw "z" {int} {bool_})) (function) {fixity})
(entry ["M.with-12" 7 9] (type (pi vrw "n" {nat} {nat})) (function) {fixity})
(entry ["Cubical.Data.Int.Base.ℤ" 1 7] (type (sort (slit 0))) (data 0 ["Cubical.Data.Int.Base.ℤ.pos" 2 7] ["Cubical.Data.Int.Base.ℤ.negsuc" 3 7]) {fixity})
(entry ["Cubical.Data.Int.Base.ℤ.pos" 2 7] (type (pi vrw "n" {nat} {int})) (data-cons ["Cubical.Data.Int.Base.ℤ" 1 7] w) {fixity})
(entry ["Cubical.Data.Int.Base.ℤ.negsuc" 3 7] (type (pi vrw "n" {nat} {int})) (data-cons ["Cubical.Data.Int.Base.ℤ" 1 7] w) {fixity})
"#
        );
        let lib = crate::emit::Library::parse(&dump).unwrap();
        let root = std::env::temp_dir().join(format!("agda2antt-sample-{}", std::process::id()));
        for module in [
            "M",
            "Agda/Builtin/Nat",
            "Agda/Builtin/Bool",
            "Cubical/Data/Int/Base",
        ] {
            let file = root.join(format!("{module}.agda"));
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        let mut names = crate::names::Names::new(vec![root.clone()]);
        let entries: Vec<_> = lib.order.iter().map(|q| lib.entries[q].clone()).collect();
        names.assign(&entries);
        let _ = std::fs::remove_dir_all(&root);
        let row = |(q, n): (&syntax::QName, &crate::names::Named)| match &*q.text {
            "M.f" => "M.f\tM\tf\tfunction\twhole\tsplit\t-\n".to_string(),
            // (the table has the last word on where a name stands and how it is spelled)
            "M.N.g" => "M.N.g\tM.N\tg'\tfunction\twhole\t-\t-\n".to_string(),
            agda => format!("{agda}\t{}\t{}\tdata\twhole\t-\t-\n", n.module, n.local),
        };
        let table = name_table(&names.all().map(row).collect::<String>());
        let terms = first_order_terms(&lib, &names, &table);
        // only M.f and M.N.g: a postulate has no clauses to compute with; a hidden argument, a
        // function of an anonymous module, a function of a type and a with-function are left out
        let of = |fun: &str| -> Vec<&serde_json::Value> {
            terms.iter().filter(|t| t["fun"] == fun).collect()
        };
        assert_eq!(
            terms.len(),
            of("M.f").len() + of("M.N.g").len(),
            "{terms:?}"
        );
        assert_eq!(of("M.f").len(), 2 * 4);
        // a function of a nested module: Agda's text and antt's differ, and the integers are
        // written by ℤ's two constructors, a negative one by negsuc of one less
        let g = of("M.N.g");
        assert_eq!(g.len(), 5);
        assert_eq!(
            g[0]["agda"],
            "M.N.g (Cubical.Data.Int.Base.pos Agda.Builtin.Nat.zero)"
        );
        assert_eq!(
            g[0]["antt"],
            "M⋅N.g' (Cubical⋅Data⋅Int⋅Base.pos Agda⋅Builtin⋅Nat.zero)"
        );
        assert_eq!(
            g[4]["agda"],
            "M.N.g (Cubical.Data.Int.Base.negsuc (Agda.Builtin.Nat.suc (Agda.Builtin.Nat.suc Agda.Builtin.Nat.zero)))"
        );
        assert_eq!(g[4]["note"], "M.N.g at (-3,)");
        assert_eq!(g[0]["antt_type"], "Agda⋅Builtin⋅Bool.Bool");
        let terms: Vec<serde_json::Value> = of("M.f").into_iter().cloned().collect();
        // the last argument runs fastest; Agda's text names a constructor without its type
        assert_eq!(
            terms[1]["agda"],
            "M.f Agda.Builtin.Bool.false (Agda.Builtin.Nat.suc Agda.Builtin.Nat.zero)"
        );
        assert_eq!(
            terms[1]["antt"],
            "M⋅.f Agda⋅Builtin⋅Bool.false (Agda⋅Builtin⋅Nat.suc Agda⋅Builtin⋅Nat.zero)"
        );
        assert_eq!(terms[1]["antt_type"], "Agda⋅Builtin⋅Nat.Nat");
        assert_eq!(terms[1]["note"], "M.f at (0, 1)");
        assert_eq!(terms[1]["paths"], serde_json::json!(["split"]));
        assert_eq!(terms[7]["id"], "s000_7");
        assert_eq!(
            terms[7]["agda"],
            "M.f Agda.Builtin.Bool.true (Agda.Builtin.Nat.suc (Agda.Builtin.Nat.suc (Agda.Builtin.Nat.suc (Agda.Builtin.Nat.suc (Agda.Builtin.Nat.suc Agda.Builtin.Nat.zero)))))"
        );
    }

    #[test]
    fn a_value_record_becomes_a_tree_of_full_names_and_numerals() {
        let arg = |t: &str| format!("(arg vrw {t})");
        let hidden = |t: &str| format!("(arg hrw {t})");
        let neg = format!(
            "(value 7 (con [\"Cubical.Data.Int.Base.ℤ.negsuc\" 3 9] {}))",
            arg("(lit (nat 2))")
        );
        let types: HashMap<String, String> = [
            ("Cubical.Data.Int.Base.ℤ.negsuc", "Cubical.Data.Int.Base.ℤ"),
            ("Agda.Builtin.Nat.Nat.suc", "Agda.Builtin.Nat.Nat"),
            ("Agda.Builtin.Nat.Nat.zero", "Agda.Builtin.Nat.Nat"),
        ]
        .iter()
        .map(|(c, d)| (c.to_string(), d.to_string()))
        .collect();
        assert_eq!(
            read_ctor_record(
                "(ctor [\"Cubical.Data.Int.Base.ℤ.negsuc\" 3 9] [\"Cubical.Data.Int.Base.ℤ\" 1 9])"
            ),
            Some((
                "Cubical.Data.Int.Base.ℤ.negsuc".to_string(),
                "Cubical.Data.Int.Base.ℤ".to_string()
            ))
        );
        // a constructor is written as Agda's source names it: without its type's name
        assert_eq!(
            read_value_record(&neg, &types),
            Some((7, Ok("Cubical.Data.Int.Base.negsuc 2".to_string())))
        );
        // a nested application is parenthesized, a hidden argument is not written
        let inl = format!(
            "(value 0 (con [\"Cubical.Data.Sum.Base.inl\" 4 9] {} {}))",
            hidden("(def [\"Agda.Builtin.Nat.Nat\" 1 13537827747504913145])"),
            arg(&format!(
                "(con [\"Agda.Builtin.Nat.Nat.suc\" 2 13537827747504913145] {})",
                arg("(con [\"Agda.Builtin.Nat.Nat.zero\" 1 13537827747504913145])")
            ))
        );
        assert_eq!(
            read_value_record(&inl, &types),
            Some((
                0,
                Ok(
                    "Cubical.Data.Sum.Base.inl (Agda.Builtin.Nat.suc Agda.Builtin.Nat.zero)"
                        .to_string()
                )
            ))
        );
        // a function is no observation, and neither is a definition that did not reduce
        let lam = "(value 1 (lam v \"x\" (var 0)))";
        assert!(matches!(read_value_record(lam, &types), Some((1, Err(_)))));
        let stuck = format!(
            "(value 2 (con [\"Agda.Builtin.Nat.Nat.suc\" 2 13537827747504913145] {}))",
            arg("(def [\"M.postulated\" 5 9])")
        );
        assert_eq!(
            read_value_record(&stuck, &types),
            Some((
                2,
                Err("its normal form holds M.postulated, which is not a constructor: a definition that did not reduce (a postulate, a primitive that is stuck) or a type".to_string())
            ))
        );
        assert_eq!(read_value_record("(entry)", &types), None);
    }
}
