// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The translator knows some constants by name: the base stands for those of base/NAMES.tsv, and the code looks for a few more. But a
//! project may declare something else under such a name. So base/KNOWN.tsv has a print of each constant that is meant, a hash of its type
//! and body. Before anything else reads the dump, a constant with another print gets a mark in its name. From then on it is one of the
//! project's own, and is translated like the rest.
use crate::env::*;
use crate::util::*;

/// Lean writes this sign behind names that can't be typed, and names.rs drops it.
pub const MARK: char = '✝';
pub type Print = [u8; 32];

/// The prints of a dump's constants, each made once.
struct Prints<'a> { env: &'a Env, known: &'a Map<String, Option<Print>>, done: Map<Name, Print> }
impl Prints<'_> {
    /// Whether c is the constant that is known by its name. A row without a print takes any.
    fn is_known(&mut self, c: Name) -> bool {
        match self.known.get(&self.env.names[c as usize]) { Some(Some(p)) => *p == self.of(c), Some(None) => true, None => false }
    }
    /// What the print of another constant has for c: the name of a known one, else c's print.
    fn part(&mut self, c: Name) -> Print { if self.is_known(c) { hash("known", &[self.env.names[c as usize].as_bytes()]) } else { self.of(c) } }
    /// The type or body e of d. The constants in own count by position.
    fn term(&mut self, e: Raw, d: &Decl, own: &[Name]) -> Print {
        let env = self.env;
        env.print(e, &d.levels, &mut |k| match own.iter().position(|&x| x == k) { Some(i) => hash("own", &[&number(i)]), None => self.part(k) })
    }
    /// The print of c. It has the type, and the body of what can unfold. The names of binders and levels don't count, nor does a proof.
    fn of(&mut self, c: Name) -> Print {
        if let Some(&p) = self.done.get(&c) { return p }
        // No constant that Lean's kernel took uses itself. If the dump has one that does, the walk still ends.
        self.done.insert(c, hash("open", &[]));
        let env = self.env;
        let name = env.names[c as usize].as_bytes();
        let p = match &env.decls[c as usize] {
            None => hash("missing", &[name]),
            Some(d) => {
                let n = number(d.levels.len());
                match &d.kind {
                    Kind::Thm(_) => hash("theorem", &[&n, &self.term(d.ty, d, &[])]),
                    Kind::Def(v, _) => hash("def", &[&n, &self.term(d.ty, d, &[]), &self.term(*v, d, &[])]),
                    Kind::Opaque(v) => hash("opaque", &[&n, name, &self.term(d.ty, d, &[]), &self.term(*v, d, &[])]),
                    Kind::Axiom => hash("axiom", &[&n, name, &self.term(d.ty, d, &[])]),
                    Kind::Quot => hash("quot", &[&n, name, &self.term(d.ty, d, &[])]),
                    Kind::Ctor { ind, .. } => hash("constructor", &[name, &self.of(*ind)]),
                    Kind::Rec(r) => hash("recursor", &[&n, name, &self.of(r.all[0]), &self.term(d.ty, d, &[])]),
                    Kind::Ind(i) if i.all[0] != c => hash("type", &[name, &self.of(i.all[0])]),
                    Kind::Ind(i) => {
                        let get = |m: Name| env.decls[m as usize].as_ref().unwrap();
                        let ctors = |m: Name| if let Kind::Ind(i) = &get(m).kind { i.ctors.clone() } else { vec![] };
                        let own: Vec<Name> = i.all.iter().flat_map(|&t| [vec![t], ctors(t)].concat()).collect();
                        let mut parts = vec![n.to_vec(), number(i.params).to_vec(), number(i.indices).to_vec()];
                        for &m in &own { parts.extend([env.names[m as usize].as_bytes().to_vec(), self.term(get(m).ty, get(m), &own).to_vec()]) }
                        hash("block", &parts.iter().map(|x| &x[..]).collect::<Vec<_>>())
                    }
                }
            }
        };
        self.done.insert(c, p);
        p
    }
}

/// The names in the first column of a table of base.
fn column(base: &str, table: &str) -> Vec<String> {
    let path = format!("{base}/{table}");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines().skip(1).filter_map(|l| l.split('\t').next()).filter(|s| !s.is_empty()).map(String::from).collect()
}
/// Marks each constant that has a known name but isn't the known one, and those under its name. A name of NAMES.tsv that KNOWN.tsv lacks
/// counts as one that no constant has.
pub fn mark(env: &mut Env, base: &str) {
    let mut known: Map<String, Option<Print>> = column(base, "NAMES.tsv").into_iter().map(|s| (s, Some([0; 32]))).collect();
    for l in std::fs::read_to_string(format!("{base}/KNOWN.tsv")).unwrap_or_default().lines().skip(1) {
        let Some((s, p)) = l.split_once('\t') else { continue };
        known.insert(s.into(), Some(std::array::from_fn(|i| p.get(2 * i..2 * i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).unwrap_or(0))));
    }
    let (mut same, mut others): (Set<Name>, Set<String>) = Default::default();
    let mut prints = Prints { env, known: &known, done: Map::default() };
    for s in known.keys() { if let Some(c) = env.declared(s) { if prints.is_known(c) { same.insert(c); } else { others.insert(s.clone()); } } }
    if others.is_empty() { return }
    // Where a name's prefixes end.
    let ends = |s: &str| s.match_indices('.').map(|x| x.0).chain([s.len()]).collect::<Vec<_>>();
    let mut list: Vec<&String> = others.iter().filter(|s| !ends(s).iter().any(|&i| i < s.len() && others.contains(&s[..i]))).collect();
    list.sort();
    for s in list { eprintln!("  {s} isn't what the translator knows by this name, so it is translated as the project's own") }
    for c in 0..env.names.len() as Name {
        let s = &env.names[c as usize];
        if same.contains(&c) { continue }
        if let Some(i) = ends(s).into_iter().find(|&i| others.contains(&s[..i])) { let t = format!("{}{MARK}{}", &s[..i], &s[i..]); env.rename(c, t) }
    }
}
/// Prints KNOWN.tsv, made from a dump of Lean and Mathlib, for the names that it and NAMES.tsv have now.
pub fn table(dump: &str, base: &str) {
    let env = Env::read(dump);
    let names = column(base, "NAMES.tsv").into_iter().filter(|s| !s.starts_with("TrBase.") && !s.ends_with(".nat") && !s.ends_with(".nat_eq"));
    let known: Map<String, Option<Print>> = names.chain(column(base, "KNOWN.tsv")).map(|s| (s, None)).collect();
    let mut prints = Prints { env: &env, known: &known, done: Map::default() };
    let mut all: Vec<&String> = known.keys().collect();
    all.sort();
    println!("lean\tprint");
    for s in all {
        match env.declared(s) {
            Some(c) => println!("{s}\t{}", prints.of(c).iter().map(|x| format!("{x:02x}")).collect::<String>()),
            None => eprintln!("{s} isn't in the dump"),
        }
    }
}

pub fn number(n: usize) -> [u8; 8] { (n as u64).to_le_bytes() }
/// A hash of the kind and the parts, each with its length.
pub fn hash(kind: &str, parts: &[&[u8]]) -> Print {
    let mut text = vec![];
    for p in [&[kind.as_bytes()], parts].concat() { text.extend(number(p.len())); text.extend(p) }
    sha256(&text)
}
/// SHA-256, since for a weaker hash one could make another constant with the same print.
fn sha256(text: &[u8]) -> Print {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut padded = text.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 { padded.push(0) }
    padded.extend((text.len() as u64 * 8).to_be_bytes());
    for block in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (x, b) in w.iter_mut().zip(block.chunks_exact(4)) { *x = u32::from_be_bytes(b.try_into().unwrap()) }
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let (s, t) = (a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3, b.rotate_right(17) ^ b.rotate_right(19) ^ b >> 10);
            w[i] = w[i - 16].wrapping_add(s).wrapping_add(w[i - 7]).wrapping_add(t);
        }
        let mut v = h;
        for i in 0..64 {
            let [a, b, c, d, e, f, g, x] = v;
            let s = x.wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25)).wrapping_add(e & f ^ !e & g).wrapping_add(K[i]).wrapping_add(w[i]);
            let t = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22)).wrapping_add(a & b ^ a & c ^ b & c);
            v = [s.wrapping_add(t), a, b, c, d.wrapping_add(s), e, f, g];
        }
        for (x, y) in h.iter_mut().zip(v) { *x = x.wrapping_add(y) }
    }
    std::array::from_fn(|i| h[i / 4].to_be_bytes()[i % 4])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sha256_is_that_of_the_standard() {
        let hex = |t: &[u8]| sha256(t).iter().map(|x| format!("{x:02x}")).collect::<String>();
        assert_eq!(hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }
}
