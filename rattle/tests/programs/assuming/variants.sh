# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# The cases of variants.sh for foreign functions.

check_assuming() {
    local source=assuming/src/main.rt image=(--image "$here/assuming/assuming_image")
    local verdict_options=("${image[@]}" --axiom assuming::swap_bytes --axiom 'assuming::text::*' --axiom numbers)

    # A verdict with axioms refuses core's pointers to C functions, so it needs a slice of core.
    proving_step theorem core --sliced "$here/core/src/lib.rt" \
        --contracts "$out/core.contracts" $(antt_files core/proofs --antt)
    cp "$out/core.theorem" "$out/core.typing"

    edit $source 'second(7, 84)' 'second(8, 85)'
    proves assuming 'another dividend'
    grep -q 'axiom numbers::last' "$out/assuming.verdict.axioms"
    grep -qF "// Its type is \`fn(&'0 mut u32, &'1 mut u32) -> ()\`." "$out/assuming.verdict.axioms"
    grep -A2 -F '// Drops a `std::string::String`.' "$out/assuming.verdict.axioms" | grep -qF 'fn drop(&mut self);'
    grep -qF '// `assuming::text::Text` is a handle to a `std::string::String`' "$out/assuming.verdict.axioms"

    edit $source $'#[total]\n        fn drop' 'fn drop'
    fails assuming 'a foreign drop that promises nothing' ends

    edit assuming/specs/Impls.antt 'adds one.' $'adds one.\nfrom Rattle.assuming.types use text-Text\nfrom std.Logic use Lift\n\nabbrev pub text-impl-Drop-for-Text-dropped {𝓁} : text-Text → Type 𝓁\ntext-impl-Drop-for-Text-dropped _ = Lift {0, 𝓁} ⊥'
    fails assuming 'a spec that adds to a foreign drop' "no written impl leaves out"

    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let _any = quotient(x, 0);'
    fails assuming 'dividing by zero' '0 < y'

    edit $source 'fn main' 'unsafe extern "C" { #[total] safe fn atexit(f: Option<extern "C" fn()>) -> i32; } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let _any = atexit(None);'
    fails assuming 'an import that takes a function' 'a pointer to a C function'

    # This name hashes to a crossing's id. The verdict reads none from a static, and this image was made without it.
    local bytes='[176, 73, 203, 171, 174, 192, 127, 144, 10, 107, 102, 103, 58, 58, 115, 101, 118, 101, 110, 3, 1, 5, 104, 116, 111, 110, 115, 14, 0, 0, 0, 0, 0, 2, 2, 0, 0, 0, 6, 1, 6, 1, 0, 0, 0, 1, 0, 170, 46, 109, 215, 95, 247, 240, 250]'
    edit $source 'fn main' "static TABLE_GFHMQBSADGUTGOD: [[u8; 55]; 1] = [$bytes]; fn main"
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let _table = &TABLE_GFHMQBSADGUTGOD;'
    proves assuming 'a static that looks like an export'

    edit $source 'fn main' "static TABLE_GFHMQBSADGUTGOD: [u8; 55] = $bytes; fn main"
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let _table = &TABLE_GFHMQBSADGUTGOD;'
    proves assuming "such a static, with a real one's type"

    edit $source 'fn main' 'fn same_JCLJEAp71UN6wF(x: u16) -> u16 { x } fn main'
    fails assuming "a function with an adapter's id" 'have the same hash'

    edit $source 'fn main' 'unsafe extern "C" { #[total] safe fn htonl(x: u32) -> u32; } fn main'
    edit $source 'second(7, 84)' 'second(htonl(7), 84)'
    fails assuming 'an import that the build does not list' '`assuming::htonl`' 'no `--axiom`'

    edit $source 'swap_bytes(1)' 'swap_bytes::getpid()'
    edit $source 'fn main' 'mod swap_bytes { unsafe extern "C" { #[total] pub safe fn getpid() -> u16 ensures { result ≡ 256 }; } } fn main'
    fails assuming 'a module that is named like a listed function' '`assuming::swap_bytes::getpid`' 'no `--axiom`'

    verdict_options=("${image[@]}" --axiom assuming --axiom numbers)
    edit $source 'fn main' 'unsafe extern "C" { #[total] safe fn bzero(to: &mut fn() -> u8, n: usize); } fn seven() -> u8 { 7 } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let mut f: fn() -> u8 = seven; bzero(&mut f, 0);'
    fails assuming 'an import that takes a function pointer' 'a proof would pick'

    edit $source 'fn main' '#[repr(C)] struct Odd { it: u32, ghost is_odd: { it % 2 ≡ 1 } } unsafe extern "C" { #[total] safe fn getpid() -> Odd; } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let Odd { it: _it } = getpid();'
    fails assuming 'an import whose result has an invariant' 'has an invariant'

    edit $source 'fn main' 'unsafe extern "C" { #[total] safe fn time(to: &core::cell::UnsafeCell<u64>) -> u64; } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let _now = time(&core::cell::UnsafeCell::new(0));'
    fails assuming 'an import that takes a shared `UnsafeCell`' 'never writes a shared one'

    edit $source 'fn main' '#[derive(Drop)] struct Pair(u8, u32); unsafe extern "C" { #[total] safe fn bzero(to: &mut Pair, n: usize); } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); bzero(&mut Pair(1, 2), 1);'
    fails assuming 'an import that borrows a struct with no `repr`' "whose layout C doesn't know"

    edit $source 'fn main' 'unsafe extern "C" { #[total] safe fn bzero(to: &mut (u8,), n: usize); } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); bzero(&mut (1,), 1);'
    fails assuming 'an import that borrows a tuple' "whose layout C doesn't know"

    edit $source 'fn main' 'unsafe extern "C" { #[total] safe fn bzero(to: &mut Option<bool>, n: usize); } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); bzero(&mut Some(true), 1);'
    fails assuming 'an import that borrows an option' "whose layout C doesn't know"

    # The image has only the program's own symbols, and no variant is run.
    edit $source 'fn main' '#[repr(u32)] enum Nine { It = 9 } type Id = Nine; #[repr(C)] struct Pid { it: Id } unsafe extern "C" { #[total] #[link_name = "htons"] safe fn getpid() -> Pid; } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let Pid { it: Nine::It } = getpid();'
    proves assuming 'an import whose result has one value'
    grep -qF '// It relies on `#[repr(C)] struct assuming::Pid { it: assuming::Nine }`.' "$out/assuming.verdict.axioms"
    grep -qF '// It relies on `#[repr(u32)] enum assuming::Nine { It = 9 }`.' "$out/assuming.verdict.axioms"

    edit $source 'x % 256 * 256' '«x» % 256 * 256'
    fails assuming 'an escaped name in an axiom' 'an escaped name'

    edit $source 'fn main' 'const K: u16 = 1; fn main'
    edit $source 'ensures { result ≡ x % 256' 'requires { elim (Some x) [ Some K ↦ ⊤ | None ↦ ⊥ ] } ensures { result ≡ x % 256'
    fails assuming "a pattern that binds a constant's name" "isn't the constant"

    edit $source 'fn main' 'const ONE: u16 = 1; fn main'
    edit $source 'ensures { result ≡ x % 256' 'requires { elim (Some x) [ Some ONE ↦ ⊤ | None ↦ ⊥ ] } ensures { result ≡ x % 256'
    fails assuming 'a pattern that binds a name in capitals' 'would match anything in a pattern'

    printf 'mod specs (Holds : Type 0) where\nabbrev pub It : Type 0\nIt = Holds\n' > "$here/assuming/specs/Lib.antt"
    edit $source 'fn main' 'ghost { from Rattle.assuming.specs ⊥ use It }; fn main'
    edit $source 'ensures { result ≡ x % 256' 'ensures { It } ensures { result ≡ x % 256'
    fails assuming "an axiom that hides its meaning in an import's terms" 'an import around it gives terms'
    rm "$here/assuming/specs/Lib.antt"

    edit $source 'ensures { result ≡ x % 256 * 256 + x / 256 }' 'ensures { result ≡ x % 256 * 256 + x / 256 {- at most MAX -} }'
    proves assuming "a constant's name in a comment"

    edit $source 'ensures { result ≡ x % 256' 'requires { (E : ℕ) → E ≡ E } ensures { result ≡ x % 256'
    proves assuming "a binder with a constant's name"

    edit $source 'fn main' 'ghost { from Rattle.assuming.types use ONE }; pub const ONE: u16 = 1; fn main'
    edit $source 'ensures { result ≡ x % 256' 'requires { x ≡ ONE } ensures { result ≡ x % 256'
    proves assuming "an import of a constant under its name"

    edit $source 'ensures { result ≡ x % 256' 'requires { (_x : ℕ) → ⊤ } ensures { result ≡ x % 256'
    fails assuming 'a name that looks like a parameter' 'only looks like'

    edit $source 'ensures { result ≡ x % 256' 'requires { (lеngth : ℕ) → ⊤ } ensures { result ≡ x % 256'
    fails assuming 'a name in two alphabets' 'mixes alphabets'

    edit $source 'fn main' 'enum File {} unsafe extern "C" { #[total] #[link_name = "htons"] safe fn tmpfile() -> Option<core::ptr::NonNull<File>>; } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let _file = tmpfile();'
    proves assuming 'an import that gives a pointer to an empty enum'

    edit $source 'fn main' '#[repr(C)] struct File(core::marker::PhantomData<(*mut u8, u8)>); unsafe extern "C" { #[total] #[link_name = "htons"] safe fn tmpfile() -> Option<&'"'"'static File>; } fn main'
    edit $source 'exchange(&mut x, &mut y);' 'exchange(&mut x, &mut y); let _file = tmpfile();'
    proves assuming 'an import whose result has a marker with no layout'

    edit $source 'ensures { result ≡ x % 256' 'requires { elim (Some (x + 1)) [ Some x ↦ ⊤ | None ↦ ⊥ ] } ensures { result ≡ x % 256'
    fails assuming "a pattern that binds a parameter's name" 'matches any value'

    local counted='#[repr(C)] #[derive(Drop)] struct Counted { id: u32, count: core::cell::Cell<u32> } unsafe extern "C" { #[total] #[link_name = "htons"] safe fn merge(a: &Counted, b: &Counted)'
    local merging='exchange(&mut x, &mut y); let it = Counted { id: 1, count: core::cell::Cell::new(2) }; merge(&it, &it);'
    edit $source 'fn main' "$counted requires { a.now ≡ b.now }; } fn main"
    edit $source 'exchange(&mut x, &mut y);' "$merging"
    fails assuming 'an axiom that compares cells' 'nothing inside a cell'

    # To antt, `-- {-` and `-- -}` are line comments, so the line between them is live.
    edit $source 'fn main' "$counted requires {"$'\n-- {- the counts agree\na.now ≡ b.now\n-- -}\n'"}; } fn main"
    edit $source 'exchange(&mut x, &mut y);' "$merging"
    fails assuming 'an axiom that compares cells between line comments' 'nothing inside a cell'

    edit $source 'fn main' "$counted requires { a.now.id ≡ (b.now).id {- not a.now ≡ b.now -} }; } fn main"
    edit $source 'exchange(&mut x, &mut y);' "$merging"
    proves assuming 'an axiom that compares the fields beside them'
    grep -B1 -F 'safe fn merge' "$out/assuming.verdict.axioms" | grep -qF 'can assume more than it reads'

    edit $source 'fn main' "$counted requires { Some a.now ≡ Some b.now }; } fn main"
    edit $source 'exchange(&mut x, &mut y);' "$merging"
    fails assuming 'an axiom that compares cells under Some' 'nothing inside a cell'

    # The outer struct swaps its arguments.
    local nested='#[repr(C)] #[derive(Drop)] struct Two<A, B> { a: A, b: [B; 1] } #[repr(C)] #[derive(Drop)] struct Outer<A, B> { two: Two<B, A> } type It = Outer<core::cell::Cell<u32>, Two<u32, core::cell::Cell<u32>>>; unsafe extern "C" { #[total] #[link_name = "htons"] safe fn merge(p: &It, q: &It)'
    local nesting='exchange(&mut x, &mut y); let it = Outer { two: Two { a: Two { a: 1, b: [core::cell::Cell::new(2)] }, b: [core::cell::Cell::new(3)] } }; merge(&it, &it);'
    edit $source 'fn main' "$nested requires { p.now.two.b ≡ q.now.two.b }; } fn main"
    edit $source 'exchange(&mut x, &mut y);' "$nesting"
    fails assuming 'an axiom that compares cells in a generic field' 'nothing inside a cell'

    edit $source 'fn main' "$nested requires { Some p.now.two.a.a ≡ Some q.now.two.a.a }; } fn main"
    edit $source 'exchange(&mut x, &mut y);' "$nesting"
    proves assuming 'an axiom that compares the generic fields beside them'

    verdict_options=("${image[@]}" --axiom assuming --axiom numbers::exchange --axiom numbers::quotient)
    fails assuming "a dependency's private import" '`numbers::last`' 'no `--axiom`'

    # A terminal would erase the lines above it.
    printf 'unsafe extern "C" { pub safe fn htons(x: u16 /* \e[1A\e[2K */) -> u16; }\n' > "$here/assuming/src/erasing.rs"
    edited+=($source)
    echo 'mod erasing; fn main() -> u8 { erasing::htons(1); 0 }' > "$here/$source"
    verdict_options=("${image[@]}" --axiom assuming::erasing::htons --axiom numbers::exchange --axiom numbers::quotient --axiom numbers::last)
    proves assuming 'control characters in a declaration'
    grep -qF '/*  [1A [2K */' "$out/assuming.verdict.axioms"

    verdict_options=()
    fails assuming 'an ordinary verdict' foreign
}
