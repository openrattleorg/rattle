#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Checks that `--search-depth` decides only whether a crate compiles, and never its MIR.
# It runs no code that the compiler emits.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
core=$(realpath -s "$(dirname "$0")/../../library/core/src/lib.rt")
mkdir -p "$1"
cd "$1"
"$rattle" interface --library-crates core --crate-name core --output core.rti \
    --codegen-output core.rtc "$core"

# nested COUNT BEFORE INNER AFTER
nested() { printf "%0.s$2" $(seq "$1"); printf %s "$3"; printf "%0.s$4" $(seq "$1"); }

# chain TEXT, which names Level and the one Below
chain() {
    for level in $(seq 200); do
        sed "s/Level/Level$level/g; s/Below/Level$((level - 1))/g" <<< "$1"
    done
}

# mir DEPTH
mir() {
    "$rattle" mir --search-depth "$1" --crate-name app --output "$1.rtm" --interface core.rti \
        --codegen-interface core.rtc app.rt
}

# These take the rest of the crate on their input.
write() {
    cat > app.rt << END
use core::ops::Deref;
#[derive(Clone, Copy, Drop)]
struct To<T>(*const T);
fn twice<T>(_it: To<T>) -> To<(T, T)> { loop {} }
$(cat)
END
}

# refused_at DEPTH MESSAGE
refused_at() {
    ! mir "$1" 2> errors &&
        want="error: $2" awk '{ s = $0; sub(/^error\[[a-z0-9-]+\]: /, "error: ", s); if (s == ENVIRON["want"]) ok = 1; else if (s ~ /^error/) bad = 1 } END { exit !(ok && !bad) }' errors ||
        { echo "at depth $1, this should be the only error: $2"; cut -c -200 errors app.rt; exit 1; }
}

# needs_more MESSAGE
needs_more() {
    write
    refused_at 128 "$1"
    mir 1000
    mir 2000
    cmp 1000.rtm 2000.rtm
}

needs_no_more() {
    write
    mir 128
    mir 1000
    cmp 128.rtm 1000.rtm
}

complex='a type or a bound here is circular, or too large or deep for `--search-depth`'
deep=$(nested 200 'To<' u8 '>')
large=$(nested 14 'twice(' byte ')')

# A search that only takes a type apart has no limit. These decide whether a value is copied.
needs_no_more <<< "fn pass(it: $deep) -> $deep { it }"
needs_no_more <<< "fn both(it: $deep) -> ($deep, $deep) { (it, it.clone()) }"

needs_no_more << END
trait Outer {}
trait Inner {}
impl<T: Inner> Outer for T {}
impl<T: Outer> Inner for To<T> {}
impl Inner for u8 {}
fn needs<T: Outer>() {}
fn call() { needs::<$deep>() }
END
needs_no_more <<< "fn bind(byte: To<u8>) { match $(nested 20 'twice(' byte ')') { it => { it; it; } } }"

# Whether a closure takes a value or borrows it.
needs_no_more <<< "fn pass(it: $deep) -> $deep { (|| it)() }"

# Whether a drop does nothing.
needs_no_more << END
#[derive(Drop)] struct Level0(u8);
$(chain '#[derive(Drop)] struct Level(Below);')
fn forget(it: Level200) {}
END
needs_no_more <<< "fn forget(byte: To<u8>) { $large; }"

# Whether a borrow is promoted.
needs_no_more << END
#[derive(Drop)] struct Holds<T>(Option<T>);
fn lend(_it: &$(nested 200 'Holds<' u8 '>')) {}
fn borrow() { lend(&Holds(None)) }
END

# Which witness an impl stores.
needs_no_more << END
trait Has { type Part: Drop; }
#[derive(Clone, Drop)] struct Plain;
impl Copy for Plain where $deep: Copy {}
impl Has for u8 { type Part = (Plain,); }
END

# Whether a header has an associated type or its value.
needs_no_more << END
trait Has { type Part; }
impl Has for u8 { type Part = u8; }
impl<T: Has> Has for To<T> { type Part = T::Part; }
fn take(_it: <$(nested 200 'To<' u8 '>') as Has>::Part) {}
END

needs_no_more << END
trait Has { type Part; }
trait Sub: Has {}
impl Has for fn(&u8) { type Part = u8; }
impl Sub for fn(&u8) {}
impl<T: Sub> Has for To<T> { type Part = T::Part; }
impl<T: Sub> Sub for To<T> {}
fn take(_it: &<$(nested 200 'To<' 'fn(&u8)' '>') as Has>::Part) {}
END

needs_no_more << END
trait Has { type Of<U>; }
impl Has for u8 { type Of<U> = U; }
impl<T: Has> Has for To<T> { type Of<U> = T::Of<U>; }
fn give() -> <$deep as Has>::Of<u8> { let it: <$deep as Has>::Of<u8> = 1; it }
END

# Whether the expected type reaches a call's parameters.
needs_no_more << END
type Twice<T> = (T, T);
type Large = $(nested 12 'Twice<' u8 '>');
fn make<T, U>(it: U) -> (To<(T, T, T)>, U) { loop {} }
fn take<T>(it: (To<(T, T, T)>, &mut u8)) { loop {} }
fn call(byte: &mut u8) { take::<Large>(make::<Large, _>(byte)) }
END

# Which method is called.
needs_no_more << END
impl<T> To<T> { fn look(&self) {} }
fn call(byte: To<u8>) { $large.look() }
END

# Which field is read.
needs_no_more << END
struct Level0(u8);
$(chain 'struct Level; impl Deref for Level { type Target = Below; fn deref(&self) -> &Below { loop {} } }')
fn read(it: &Level200) -> u8 { it.0 }
END

# A bound that needs itself doesn't hold.
circle='struct A<T>(T);
struct B<T>(T);
impl<T> Clone for A<T> { fn clone(&self) -> Self { loop {} } }
impl<T> Clone for B<T> { fn clone(&self) -> Self { loop {} } }
impl<T: Copy> Copy for A<T> where B<T>: Copy {}
impl<T: Copy> Copy for B<T> where A<T>: Copy {}'
needs_no_more <<< "$circle fn pass(it: A<u8>) -> A<u8> { it }"
write <<< "$circle fn both(it: A<u8>) -> (A<u8>, A<u8>) { (it, it) }"
refused_at 4294967295 'this value may have been moved'

# Chains of impls whose types don't grow.
needs_no_more << END
trait Level0 {}
impl Level0 for To<u8> {}
$(chain 'trait Level {} impl<T: Below> Level for T {}')
trait Has { type Part: Level200; }
impl Has for u8 { type Part = To<u8>; }
fn needs<T: Level200>() {}
fn call() { needs::<To<u8>>(); needs::<<u8 as Has>::Part>() }
END
needs_no_more << END
#[derive(Clone, Copy)] struct Level0;
$(chain '#[derive(Clone)] struct Level; impl Copy for Level where Below: Copy {}')
fn both(it: Level200) -> (Level200, Level200) { (it, it) }
END

# A type is only copied after 200 steps to larger ones.
far="trait Level0 {} impl<T> Level0 for T {}
$(chain 'trait Level {} impl<T> Level for T where To<T>: Below {}')
#[derive(Drop)] struct Far<T>(Option<T>);
impl<T> Clone for Far<T> { fn clone(&self) -> Self { loop {} } }
impl<T: Copy + Level200> Copy for Far<T> {}"
needs_more "$complex" <<< "$far fn pass(it: Far<u8>) -> Far<u8> { (|| it)() }"
needs_no_more <<< "$far trait Has { type Part: Drop; } impl Has for u8 { type Part = (Far<u8>,); }"

# Whether this borrow is promoted doesn't rest on that search.
needs_no_more <<< "$far fn lend(_it: &Far<u8>) {} fn borrow() { lend(&Far(None)) }"

# Visiting each node of these types would take too long.
write <<< "fn lend<T>(_it: &T) {} fn call(byte: To<u8>) { lend(&$(nested 40 'twice(' byte ')')) }"
refused_at 128 "$complex"
write <<< "fn pair(it: &u8) { $(nested 40 'match (it, it) { it => ' '{}' ' }') }"
refused_at 128 "$complex"
write << END
fn new<T>() -> To<T> { loop {} }
fn same<T>(_a: To<T>, _b: To<T>) { loop {} }
fn late(byte: To<&u8>) {
    let (a, b) = (new(), new());
    same(a, $(nested 14 'twice(' b ')'));
    same(b, $large);
}
END
refused_at 128 "$complex"

# Searches that grow. A generic body, such as clone's, asks whether its types are Copy.
write << END
struct Grows<T>(*const T);
impl<T> Clone for Grows<T> { fn clone(&self) -> Self { loop {} } }
impl<T> Copy for Grows<T> where Grows<Grows<T>>: Copy {}
impl<T> Deref for Grows<T> { type Target = Grows<Grows<T>>; fn deref(&self) -> &Grows<Grows<T>> { loop {} } }
fn pass(it: Grows<u8>) -> Grows<u8> { it }
fn read(it: &Grows<u8>) -> u8 { it.field }
END
refused_at 1000 "$complex"
grep -qx 'found 3 errors' errors

# A type that can't be dropped, whatever it holds.
needs_no_more << END
struct Level0(u8);
$(chain 'struct Level(Below);')
fn pass(it: Level200) -> Level200 { it }
END

# Bounds that are each settled by a later one.
needs_no_more << END
trait Next { type Output; }
impl Next for u8 { type Output = u8; }
fn next<T: Next>(_it: Option<T>) -> Option<T::Output> { loop {} }
fn infer() {
    let mut Level0 = None;
    $(chain 'let mut Level = None; Below = next(Level);')
    Level200 = Some(1u8);
}
END

# References, and pointers to their own arguments, are followed all the way.
references=$(nested 200 '&' u8 '')
needs_no_more <<< "fn compare(a: $references, b: $references) -> bool { a == b }"
needs_no_more <<< "fn count(it: $references) -> u32 { it.count_ones() }"
needs_no_more << END
impl<T> Deref for To<T> { type Target = T; fn deref(&self) -> &T { loop {} } }
fn lend(it: &$deep) -> &u8 { it }
END

# A circle is found however far the search may go.
for use in 'it.method()' 'it.field' 'it[0]' 'it()' '*{ let byte: &u8 = it; byte }' '{ let all: &[u8] = it; 0 }'; do
    write << END
struct First;
struct Second<T>(T);
impl Deref for First { type Target = To<Second<u8>>; fn deref(&self) -> &To<Second<u8>> { loop {} } }
impl<T> Deref for Second<T> { type Target = First; fn deref(&self) -> &First { loop {} } }
impl<T> Deref for To<T> { type Target = T; fn deref(&self) -> &T { loop {} } }
fn follow(it: &First) -> u8 { $use }
END
    refused_at 4294967295 'following `Deref` from this goes in a circle'
done
