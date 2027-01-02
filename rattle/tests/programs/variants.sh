#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Checks that each broken variant fails for its own reason, and that a harmless edit beside it still proves.
# Bazel can't run inside a test, so this runs the compiler's steps on a copy, as bazel/ would.
set -euo pipefail

work=$1
shift
logic=(--untracked --logic-hashes "$LOGIC_HASHES")
while (($#)); do
    logic+=(--logic "$1=$2")
    shift 2
done

here=$work/programs
out=$work/out
mkdir -p "$out"
cp -rL "$(dirname "$0")" "$here"
cp -rL "$(dirname "$0")"/../../library/{access,alloc,arena,bump,core,global,heap,os,std} "$here"
cp -rL "$(dirname "$0")"/../library/promised "$here"
chmod -R u+w "$here"

# A variant that changes a claim has to fail at its proof, and not at the test of what is claimed.
for test in $(find "$here" -path '*/proofs/Guarantee.antt'); do
    rm "$test"
    sed -i '/^mod Guarantee$/d' "$(dirname "$test")/Lib.antt"
done
edited=()
theorem_options=()
verdict_options=()

# Each crate's one dependency besides the library's crates.
declare -A depends_on=(
    [quadratic]=quadratic/roots [quadratic/solve]=quadratic/roots
    [vec/app]=vec/vec [writers]=vec/vec
    [allocator/app]=allocator/allocator [allocator/dyn_app]=allocator/allocator [boxes]=arena [arena/tests/local]=arena [arena/tests/quiet]=arena
    [destructors/layers/app]=destructors/layers/mid [destructors/layers/mid]=destructors/layers/low
    [destructors/uses/buffer]=destructors/uses/pool [arena/tests/given]=arena
    [families/app]=families/store [lending/reader]=lending/lend
    [queue/app]=queue/tree [queue/tree]=queue/tasks
    [separate/c]=separate/b [separate/b]=separate/a
    [impl_trait/game]=impl_trait/cards
    [keyed/app]=keyed/pairs [keyed/counting]=keyed/channel
    [assuming]=assuming/numbers
    [shapes/app]=shapes/shape
    [later/app]=later/delays [set/app]=set/tree
)
declare -A unproved
for name in core alloc std; do
    unproved[$name]=$(tr -d ' \n' < "$here/$name/BUILD.bazel" |
        sed -n 's/.*,unproved=\[\([^]]*\)\].*/\1/p' | sed 's/"\([^"]*\)",\?/--unproved-module \1 /g')
done

# No crate passes on these crates' contracts.
standard=core,os,access,heap,global,alloc,std

# The library's crates that its build file names.
library() {
    [[ $1 == core ]] || echo core $(grep -oP '"//library/\K\w+' "$here/$1/BUILD.bazel" | sort -u)
}

# The names of the crates below this one, in link order.
below() {
    local next
    for next in $(library $1) ${depends_on[$1]:-}; do
        below $next
        echo ${next##*/}
    done | awk '!seen[$0]++'
}

# outputs STEP OPTION NAME...
outputs() {
    for name in "${@:3}"; do echo $2 "$out/$name.$1"; done
}

# antt_files FOLDER OPTION
antt_files() {
    [[ ! -d $here/$1 ]] || find "$here/$1" -name '*.antt' -printf "$2 %P=%p\n" | sort
}

# step STEP FOLDER ARGUMENT...
step() {
    "$RATTLE" $1 --library-crates $standard \
        --crate-name ${2##*/} --threads 8 --output "$out/${2##*/}.$1" ${unproved[$2]:-} "${@:3}"
}

proving_step() {
    step "$@" "${logic[@]}" --checked-logic "$out/core.logic"
}

build_crate() {
    local dependency=${depends_on[$1]:-} root=$(ls "$here/$1"/src/{lib,main}.rt 2> /dev/null)
    [[ -z $dependency ]] || build_crate $dependency || return

    local name=${1##*/} direct="$(library $1) ${dependency##*/}"
    local layouts=$(outputs codegen-interface --codegen-interface $direct)
    local source="$(outputs interface --interface $direct) $layouts $root"

    step interface $1 $source &&
        step codegen-interface $1 $source || return

    local read=$({ below $1 | grep -xE "${standard//,/|}"; printf '%s\n' $direct; } | awk '!seen[$0]++')
    local contracts=$(outputs contracts --contracts $read) proofs=$(antt_files $1/proofs --antt)
    local impls=$(sed -n 's#^--antt Impls#--antt ../proofs/Impls#p' <<< "$proofs")
    if [[ $root == */main.rt ]]; then
        proving_step theorem $1 "${theorem_options[@]}" $source $contracts $(antt_files $1/specs --spec) $proofs
    else
        proving_step contracts $1 $source $contracts $(antt_files $1/specs --antt) $impls &&
            proving_step theorem $1 $source $contracts --contracts "$out/$name.contracts" $proofs &&
            proving_step typing $1 $(outputs contracts --contracts $(below $1)) "$out/$name.theorem"
    fi
}

build() {
    local name=${1##*/}

    build_crate $1 &&
        proving_step verdict $1 "${verdict_options[@]}" $(outputs typing "" $(below $1)) "$out/$name.theorem"
}

restore() {
    for file in "${edited[@]}"; do
        cp "$work/original/$file" "$here/$file"
    done
    edited=()
}

# edit FILE OLD NEW
edit() {
    local text=$(< "$here/$1")
    [[ $text == *"$2"* ]] || { echo "$1 doesn't have: $2"; return 1; }

    edited+=("$1")
    printf '%s\n' "${text//"$2"/"$3"}" > "$here/$1"
}

# proves PROGRAM TITLE
proves() {
    build $1 2> "$work/errors" || { cat "$work/errors"; return 1; }
    echo "$1 proves: $2"
    restore
}

# fails PROGRAM TITLE REASON... Each reason is text that the first error must have.
fails() {
    if build $1 2> "$work/errors"; then
        echo "$1 proves, and shouldn't: $2"
        return 1
    fi

    local first=$(awk '/^error/ { count++ } count == 1' "$work/errors")
    for reason in "${@:3}"; do
        [[ $first == *"$reason"* ]] || { cat "$work/errors"; echo "expected: $reason"; return 1; }
    done
    echo "$1 fails:  $2"
    restore
}

check_quadratic() {
    local source=quadratic/roots/src/lib.rt proof=quadratic/roots/proofs/Root.antt

    # A fact is named after its condition, so these rename it in the proof too.
    edit $source 'if discriminant < 0.0' 'let least = 0.0; if discriminant < least'
    edit $proof discriminant-lt0 discriminant-least
    proves quadratic 'naming the least discriminant'

    edit $source 'if discriminant < 0.0' 'let least = -1.0; if discriminant < least'
    edit $proof discriminant-lt0 discriminant-least
    fails quadratic 'the square root of a number that may be negative' not_negative

    edit $source '(value.to_bits() >> 52)' 'let _other = value.to_bits(); (value.to_bits() >> 52)'
    proves quadratic "reading a NaN's bits twice"

    edit $source '& 2047' '& 4095'
    fails quadratic "assuming that a NaN's sign is clear" nan_exponent '`4095` (expected)' '`2047` (found)'

    edit quadratic/solve/src/main.rt '(a != 0.0)' '!(a == 0.0)'
    proves quadratic/solve 'another test that a is not 0'

    edit quadratic/solve/src/main.rt ' & (a != 0.0)' ''
    edit quadratic/solve/specs/Lib.antt ' && not (eq a zero)' ''
    fails quadratic/solve 'letting a be 0' 'asks for `IsNonzero a`'

    edit quadratic/solve/src/bytes.rt 'OUTPUT: u32 = 1' 'OUTPUT: u32 = 0x1'
    proves quadratic/solve 'another spelling of its output file'

    edit quadratic/solve/src/bytes.rt 'OUTPUT: u32 = 1' 'OUTPUT: u32 = 2'
    fails quadratic/solve 'writing to another file' is_writing

    edit quadratic/roots/specs/Lib.antt 'four = fin false 1 (pos 2)' 'four = let two = pos 2 in fin false 1 two'
    proves quadratic/solve 'another spelling of 4 in the specs'

    edit quadratic/roots/specs/Lib.antt 'four = fin false 1 (pos 2)' 'four = fin false 1 (pos 1)'
    fails quadratic/solve 'claiming b² - 2ac' not_negative

    # A known limit: with the same contract, a solve that only runs out of memory is proved.
    local solve=$here/quadratic/solve
    edited+=(quadratic/solve/{src/main.rt,proofs/{Bytes,Events,Lib}.antt})
    rm "$solve"/proofs/{Bytes,Events}.antt
    sed -i -n '/^#\[never_panics\]$/,/^{$/p' "$solve/src/main.rt"
    cat >> "$solve/src/main.rt" << 'END'
    let mut all = std::vec::from_elem(0u8, !0);
    all.push(0);
    let _count = all.len();
    0
}
END
    cat > "$solve/proofs/Lib.antt" << 'END'
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where
from Prim.Native.Nat use ◌+◌, ◌-◌
use Rattle.solve.crate.needs as needs
from RattleLanguage.Target use address_space
from native.List use length, length-append
from std.List use [], ◌∷◌
from std.Path use ap, ◌∙◌, ◌≡◌

pub main {𝓁} : needs.main-needs {𝓁}
main = record {
  returns = λ known.
      let all = known.from_elem-all in
      let count = known.len-_count in
      let full : length all.result ≡ address_space known.target - 1 - 0 = all.ensures.len in
      let more : count.result ≡ length all.result + 1 =
        count.ensures.value ∙ ap length known.push.ensures.value ∙ length-append all.result [ 0 ] in
      let fits = count.range in
      absurd (omega only (full, more, fits));
}
END
    proves quadratic/solve 'running out of memory before it reads anything'

    edit quadratic/src/main.rt 'result ≡ 3' 'result ≡ 1 + 2'
    proves quadratic 'another spelling of its status'

    edit quadratic/src/main.rt 'result ≡ 3' 'result ≡ 4'
    fails quadratic 'claiming another status' main-ensures-as-written TypeMismatch

    edit $source '#[total]' '#[never_panics]'
    fails quadratic "claiming to end, when its callees' contracts don't" 'missing field' root-ends
}

# push is proved by hand, so a new statement needs a new step in the proof.
check_vec() {
    local source=vec/vec/src/lib.rt proof=vec/vec/proofs/Methods.antt
    local next=$'\n              '
    local load="loading _ _ \"buffer\" refl itself$next" store="storing \"buffer\" refl (points_room _ _ _)$next"

    edit $source 'self.buffer = buffer;' 'self.buffer = buffer; self.buffer = self.buffer;'
    edit $proof "$store" "$store$load$store"
    proves vec/app 'storing the new buffer twice'

    edit $source 'self.buffer = buffer;' 'self.buffer = self.buffer;'
    edit $proof "past_copies refl$next$store" "$load$store"
    fails vec/app 'keeping the old buffer after growing' Methods.antt

    edit $source 'impl<T: Send> Send' 'impl<T> Send'
    fails vec/vec 'sending it with no bound' Sending.antt 'nothing proves' Vec-threads-rule

    edit $source 'impl<T: Send> Send for Vec<T>' 'impl<T> Send for Vec<Option<T>>'
    fails vec/vec 'or with a parameter inside its argument' Sending.antt 'nothing proves' Vec-threads-rule

    edit vec/vec/proofs/Agrees.antt 'Vec-agrees-by_hand' 'unused'
    edit vec/vec/proofs/Lib.antt 'use Vec-agrees-by_hand' 'use unused'
    fails vec/vec 'no proof that a type may recur through it' "proofs/ doesn't answer" Vec-agrees-by_hand

    edit vec/vec/proofs/Agrees.antt 'from RattleStatements.Proofs.Reader use lists_agree' 'from Rattle.vec.contracts use Vec-agrees-Hidden'
    edit vec/vec/proofs/Agrees.antt ': goals' ': ⦃assumed : Vec-agrees-Hidden {𝓁}⦄ → goals'
    edit vec/vec/proofs/Agrees.antt '_ _ _ _ _ _ each_agrees = lists_agree {𝓁} each_agrees' '⦃assumed⦄ = assumed.it'
    fails vec/vec 'proving that from itself' 'nothing here can pass' Vec-agrees-Hidden
}

# in_debt RESULT adds a partial function that only a thread in debt can call, and that claims to return 3.
in_debt() {
    cat >> "$here/endless/src/main.rt" << END
fn in_debt() -> u8
    spec {
        λ run. partial_triple (λ _ _. any_effects) (λ account _. account.owes ≢ []) run
          λ account _ result account_after. (result ≡ 3) × (account ≡ account_after)
    }
{ $1 }
END
    edited+=(endless/src/main.rt)
    edit endless/proofs/Lib.antt 'pub main {𝓁} :' 'pub in_debt {𝓁} : needs.in_debt-needs {𝓁}
in_debt = record { returns = λ _. (refl, refl) }
pub main {𝓁} :'
}

check_endless() {
    edit endless/src/main.rt 'fn main' '#[total] fn main'
    fails endless 'a total main, which promises that every thread returns' start_worker-ends

    edit endless/src/main.rt 'fn main' '#[total] fn detach() { thread::spawn_detached(|| total_if { ⊥ } { serve() }); } fn main'
    fails endless 'a total spawn_detached of work that may not end' spawn_detached-ends

    in_debt 3
    proves endless 'a partial triple for a thread in debt'

    in_debt 7
    fails endless 'a false partial triple for a thread in debt' in_debt
}

# reorder CALL ACCESS ORDERING NUMBER changes one access's ordering, in the source and in its proof.
reorder() {
    edit dekker/src/main.rt "$1Ordering::SeqCst" "$1Ordering::$3"
    edit dekker/proofs/Visiting.antt "(in_seq_cst $2)" "(record (in_seq_cst $2) { order = $4; is_order = omega })"
}

check_dekker() {
    local store=('store(1, ' '(stores 1) (κ 0) mine_at') load=('load(' 'loads (κ 1) other_at')

    reorder "${store[@]}" SeqCst 4
    reorder "${load[@]}" SeqCst 4
    proves dekker 'the same edits to the proof, with SeqCst'

    reorder "${store[@]}" Release 1
    fails dekker 'a release store' only_seq_cst 'false ≡ true'

    reorder "${load[@]}" Acquire 2
    fails dekker 'an acquire load' only_seq_cst 'false ≡ true'

    local impl='unsafe impl Sync for Flag {}' unanswered="proofs/ doesn't answer"
    local differs="doesn't show that every thread reads it alike"

    edit dekker/proofs/Sync.antt 'Flag-threads-by_hand' 'unused'
    edit dekker/proofs/Lib.antt 'Flag-threads-by_hand' 'unused'
    fails dekker 'an impl of Sync with no proof' "$differs" Flag-threads-by_hand

    edit dekker/specs/Lib.antt 'Model use Model' 'Model use Model, number
pub from RattleOwnership.Formula use fhere'
    edit dekker/src/main.rt "$impl" "$impl
        struct Local {}
        unsafe impl Owns for Local {
            ghost Value = { Unit };
            ghost decode = { λ _ _. tt };
            ghost definition = {
                let it = specs.ticket_definition in
                record it { owned = λ _ v. specs.fhere λ home. it.owned (specs.number home) v }
            };
        }
        unsafe impl Send for Local {}"
    fails dekker 'one that nothing uses, for a type that names its thread' "$differs" Local-threads-by_hand

    edit dekker/src/main.rt "$impl" "$impl
        #[derive(Clone, Copy)] struct Twin {}
        unsafe impl Owns for Twin {
            ghost Value = { Unit };
            ghost decode = { λ _ _. tt };
            ghost definition = { specs.ticket_definition };
        }"
    fails dekker 'a ticket that can be copied' "$unanswered" Twin-impl-Copy-by_hand
}

check_queue() {
    local source=queue/tree/src/lib.rt proof=queue/tree/proofs/Lib.antt

    edit $source 'visit(queue, right' 'core::mem::forget(below.clone()); visit(queue, right'
    proves queue/app 'forgetting a spare label'

    # The proof loses that call's goals, and keeps what is known of the right subtree.
    edit $source 'visit(queue, right, below, step);' 'core::mem::forget(below);'
    edit queue/tree/proofs/Invariants.antt '; visit-in-Node-ghosts = outer' ''
    edit $proof '  visit-in-Node-' '  -- '
    edit $proof 'it.deref_mut-right.ensures.unnamed-2' 'it.end-right in'
    edit $proof '∙ it.visit-in-Node' '--'
    edit $proof '∙ ap (specs.scan f it.step-below.result)' '--'
    fails queue/app "forgetting the right subtree's task" 'the other has `it.in-Node.field-2`'
}

# resize SIZE changes the buffer, and not the contracts' bound.
resize() {
    edit cat/src/main.rt '[0; 4096]' "[0; $1]"
    edit cat/proofs/Events.antt 'size ≡ 4096' "size ≡ $1"
    edit cat/proofs/Invariants.antt 'buffer ≡ 4096' "buffer ≡ $1"
    edit cat/proofs/Lib.antt 'replicate 4096' "replicate $1"
}

# copies STATUS TARGET COMMANDS: runs `cp` on the files that those commands make.
copies() (
    cd "$(mktemp -d -p "$work")"
    eval "$3"

    local status=0
    "$out/cp.verdict" || status=$?
    [[ $status == "$1" && $(< out) == "$2" ]] || { echo "cp is wrong after: $3"; exit 1; }
)

check_cp() {
    edit cp/src/main.rt '4096' '2048'
    proves cp 'a smaller buffer'

    copies 0 new 'echo new > in; echo longer > out'
    copies 1 kept 'echo kept > in; ln in out'
    copies 1 kept 'mkdir in; echo kept > out'

    edit cp/src/main.rt '!is_same && ' '(is_same || !is_same) && '
    fails cp 'copying a file onto itself' can_copy

    edit cp/src/main.rt 'to.close()?;' 'to.close()?; to.write(&[1])?;'
    fails cp 'a use after close' 'may have been moved'

    edit cp/src/main.rt 'to.close()?;' 'to.close()?; to.close()?;'
    fails cp 'two closes' 'may have been moved'

    edit cp/src/main.rt 'fn copy_all(' 'fn patch(to: &File) -> io::Result<()> { std::os::unix::fs::FileExt::write_all_at(to, &[1], 0) } fn copy_all('
    fails cp 'a write that the claim would miss' 'may do any IO'

    edit cp/src/main.rt 'copy_all(&mut from, &mut to)' 'copy_all(&mut to, &mut from)'
    fails cp 'swapping the files' 'right after `JustOpened`'

    edit cp/src/main.rt 'open("out")' 'open("in")'
    fails cp 'writing to the source' IsOpenBy

    edit cp/src/main.rt 'split_at(written)' 'split_at(bytes.len())'
    fails cp 'ignoring a short write' '`known.in_ok-written.field-0` (found)'

    edit cp/src/main.rt 'open("in")' 'open("i\0n")'
    edit cp/specs/Claim.antt '[ 105, 110, 0 ]' '[ 105, 0, 110, 0 ]'
    fails cp 'a path with a zero byte' '`false ≡ true`'

    edit cp/src/main.rt 'to.close()?;' 'to.close()?; std::mem::forget(from);'
    fails cp 'leaving the source open' 'has no field `drop-from`'

    edit cp/src/main.rt 'ensures io { specs.Finished' 'ensures io { 0 < this-call.lock_limit → specs.Finished'
    fails cp 'a lock limit after the call' 'lock_limit'
}

check_replace() {
    edit replace/src/main.rt 'return Ok(1)' 'return Ok(2)'
    proves replace 'another status for a short write'

    edit replace/src/main.rt 'let _closed = file.close()?;' ''
    edit replace/src/main.rt '"out")?;' '"out")?; let _closed = file.close()?;'
    fails replace 'renaming before the close' 'has no field `close-_closed`'

    edit replace/src/main.rt 'rename("new", "out")' 'rename("out", "new")'
    fails replace 'renaming the other way' 'IsRename'

    edit replace/src/main.rt 'remove("new")' 'remove("out")'
    fails replace 'removing the target' 'IsRemoval'

    local closed='returns-in_err-_closed = λ _. record { plain = tt; io = tt };'
    local renamed=${closed/_closed/rename}
    edit replace/durable/src/main.rt $'    File::rename("new", "out")\n' $'    File::rename("new", "out")?;\n    Ok(())\n'
    edit replace/durable/proofs/Lib.antt "$closed" "$closed $renamed"
    proves replace/durable 'passing on the error of the rename'

    edit replace/durable/src/main.rt 'Logged::sync_all(&mut file)?;' 'File::rename("new", "out")?; Logged::sync_all(&mut file)?;'
    edit replace/durable/src/main.rt $'    File::rename("new", "out")\n' $'    Ok(())\n'
    edit replace/durable/proofs/Lib.antt "$closed" "$closed $renamed"
    fails replace/durable 'renaming before the sync' 'has no field `sync_all`'

    edit replace/durable/src/main.rt 'Logged::sync_all(&mut file)?;' 'drop(Logged::sync_all(&mut file));'
    edit replace/durable/proofs/Lib.antt "${closed/_closed/sync_all}" ''
    fails replace/durable 'ignoring a failed sync' 'has no field `in_ok-sync_all`'
}

check_cat() {
    resize 2048
    proves cat 'a smaller buffer'

    resize 0
    fails cat 'stopping at an empty read' 'read-count-requires'

    resize 8192
    fails cat 'holding back more than 4,096 bytes' '`length (bytes_read it.call)` = 4097'

    edit cat/src/main.rt 'bytes = bytes.split_at' 'let _all = bytes.len(); bytes = bytes.split_at'
    proves cat "reading the slice's length again"

    edit cat/src/main.rt 'split_at(written)' 'split_at(bytes.len())'
    fails cat 'ignoring a short write' 'do not join `drop count'

    edit cat/src/main.rt 'Err(_) => 1' 'Err(_) => abort()'
    fails cat 'aborting after an error' 'abort-allowed'

    edit cat/vectored/src/main.rt 'split_at(written)' 'split_at(bytes.len())'
    fails cat/vectored 'ignoring a short write' 'known.len-2.result'

    edit cat/vectored/src/main.rt 'IoSlice::new(piece)' 'IoSlice::new(rest)'
    fails cat/vectored 'listing the wrong buffer' 'split_at-ensures-front'

    edit cat/vectored/src/main.rt '0; 8192' '0; 8193'
    fails cat/vectored 'holding back more than 8,192 bytes' 'buffer` = 8193'
}

check_cancel() {
    edit cancel/src/main.rt 'let second =' '*next = *next; let second ='
    proves cancel 'writing the old value between the awaits'

    edit cancel/src/main.rt 'let second =' '*next = copy; let second ='
    fails cancel 'writing the new value between the awaits' await-second-canceled known.args.next.old

    edit cancel/src/main.rt '/// Is pending once' "async fn idle() {}
        #[never_panics] fn late(context: &mut Context<'_>) {
            let mut future = idle();
            if let Poll::Ready(_) = future.poll(context) { let _again = future.poll(context); }
        } /// Is pending once"
    fails cancel 'polling a future after it was ready' poll-_again-allowed
}

check_later() {
    local source=later/delays/src/lib.rt

    edit $source 'set(&mut first, second).await;' 'let moved = second; set(&mut first, moved).await;'
    proves later/app 'keeping one more T in the frame'

    edit $source 'canceled { (target.new ≡ target.old)' 'canceled { (target.new ≡ value)'
    fails later/delays 'claiming that a canceled set wrote its value' known.args.value
}

check_separate() {
    local larger='specs.larger (T-Score.value x.now) (T-Score.value y.now)'

    edit separate/a/src/lib.rt "result ≡ $larger" "$larger ≡ result"
    proves separate/c "turning best's equation around"

    edit separate/a/src/lib.rt "result ≡ $larger" 'T-Score.value x.now ≤ result'
    fails separate/c "weakening best's contract" separate/b/proofs 'the goal fails' score-ensures-as-written

    edit separate/c/src/main.rt 'use core::marker::Model;' 'use core::marker::Model; fn keep(data: u8) requires { «data» ≡ 1 } {}'
    proves separate/c "a word that antt reserves, between marks"

    edit separate/c/src/main.rt 'use core::marker::Model;' 'use core::marker::Model; fn keep(data: u8) requires { data ≡ 1 } {}'
    fails separate/c "a word that antt reserves" 'write `«data»`'
}

# change_key SIGNATURE_AND_BODY adds a function, whose proof is that the invariant held before.
change_key() {
    edit set/tree/src/lib.rt 'use core::mem;' "use core::mem; pub fn change(tree: &mut Tree, key: u8) $1"
    edit set/tree/proofs/Lib.antt 'mod Sets' 'from Rattle.tree.crate.needs use change-needs
mod Sets
pub change {𝓁} : change-needs {𝓁}
change = record { invariant_of-tree = λ known. known.invariant_of-tree }'
}

check_set() {
    local source=set/tree/src/lib.rt

    change_key '{ tree.key = tree.key; }'
    proves set/app 'writing the key that it has'

    change_key '{ tree.key = key; }'
    fails set/app 'writing another key' 'Tree-invariant-Tree' known.args.key

    change_key '-> &mut u8 { &mut tree.key }'
    fails set/app 'returning a &mut to the key' 'Tree-invariant-Tree' known.borrow-key.new

    edit $source 'use core::mem;' 'use core::mem; fn twice(key: u8) -> Tree { Tree { key, left: Some(Box::new(Tree::new(key))), right: None } }'
    fails set/app 'building a tree that is out of order' 'goal invariant_of-result'

    build set/app
    cp "$out/tree.contracts" "$work/tree.contracts"
    edit $source '    key: u8,' '    key: u8, is_red: bool,'
    edit $source 'Tree { key, left' 'Tree { key, is_red: true, left'
    edit $source 'λ key left' 'λ key _ left'
    edit $source '(k : ℕ) → (specs.keys left).has k ≡ true → k < key' '(j : ℕ) → (specs.keys left).has j ≡ true → j < key'
    proves set/app 'a new private field, and another spelling of the invariant'
    cmp "$out/tree.contracts" "$work/tree.contracts"
}

check_lending() {
    local reader=lending/reader/src/main.rt lend=lending/lend/src/lib.rt

    edit $lend 'V::view(&byte)' 'V::view(&{ byte })'
    proves lending/reader 'viewing a copy'

    edit $lend 'V::view(&byte)' 'V::view(&(byte / 2))'
    fails lending/reader 'viewing another byte' weigh_as

    edit $reader 'Held { byte }' 'Held { byte: &0 }'
    fails lending/reader "an impl that breaks a clause about its type's bound" impl-View-for-Halves-view
}

# add_half TYPE VALUE adds a method that requires a ghost member, which has that value for that type.
add_half() {
    local app=shapes/app/src/main.rt half='fn half(&self) -> Self'

    edit shapes/shape/src/lib.rt 'fn children' "ghost is_whole: { Bool } = { true }; $half requires { is_whole ≡ true }; fn children"
    edit $app 'fn children' "$half { self.clone() } fn children"
    edit $app "for $1 {" "for $1 { ghost is_whole = { $2 };"
}

add_locked() {
    local head='pub fn locked(mutex: &std::lang::rust::native::sync::Mutex<u8, std::lang::rust::native::sync::Leveled>, shape: &dyn Shape)'

    edit shapes/shape/src/lib.rt 'pub fn child_sides' "$head { let twin = shape.clone(); let guard = mutex.lock(); $1 } pub fn child_sides"
}

check_shapes() {
    local shape=shapes/shape/src/lib.rt

    edit $shape 'let twin = shape.clone();' 'let twin = shape.clone().clone();'
    proves shapes/app 'a clone of a clone'

    edit $shape 'ensures { result ≤ 8 };' 'ensures { result ≤ 9 };'
    fails shapes/app "claiming more of a clone than its trait ensures" twin_sides

    edit $shape 'return twin.sides();' 'return twin.sides().wrapping_add(1);'
    fails shapes/app 'a wrong result from inside two scopes' last_piece

    edit shapes/app/src/main.rt '        4' '        9'
    fails shapes/app "a hidden type that breaks its trait's clause" impl-Shape-for-Square-sides

    add_half Triangle true
    proves shapes/app 'a requirement that the dyn meets'

    add_half Triangle false
    fails shapes/app 'a hidden type that requires more than its dyn' '`main`' half

    add_half Line false
    fails shapes/app 'an open associated type that requires more than its dyn' '`main`' half

    edit $shape 'result < 9' 'result < 2'
    fails shapes/app 'claiming more of an open associated type than its bound ensures' made_sides

    add_locked 'guard.unlock(); twin.sides();'
    proves shapes/app 'a lock while a dyn is open'

    add_locked 'twin.sides(); guard.unlock();'
    fails shapes/app "a hidden type's method under a lock" sides-owes_nothing
}

check_families() {
    local app=families/app/src/main.rt store=families/store/src/lib.rt

    edit $app 'drop(earlier);' 'let _gone = earlier;'
    proves families/app 'dropping an argument later'

    edit $app '(earlier: T, later: T)' '(later: T, earlier: T)'
    fails families/app "a generic method that breaks its trait's clause" impl-Store-for-Inline-newer

    edit $store 'S::newer(through::<S>(old), new)' 'S::newer(new, through::<S>(old))'
    fails families/app 'claiming more than a generic method ensures' replace

    edit $store 'pub fn put_twice' '#[total] pub fn put_once<S: Store>() -> S::Of<u8> { S::put(0) } pub fn put_twice'
    fails families/app 'assuming that a generic method ends' put-ends

    edit $store 'pub fn put_twice' '#[total] pub fn put_twice'
    fails families/app "assuming that a family's bound's methods end" 'in a function that has to end'
}

check_steps() {
    local source=steps/src/main.rt

    edit $source 'twice(halve, 12)' 'twice(halve, 13)'
    proves steps 'another number with the same quarter'

    edit $source $'#[total]\nfn halve' $'#[never_panics]\nfn halve'
    fails steps "pointing to a function that needn't end" false true

    edit $source 'total_if { step-fn-is_total ≡ true }' 'total_if { ⊤ }'
    fails steps 'claiming to end for any pointer' PointerEnds

    edit $source 'Box::into_inner(Box::new(value / 2))' 'once(halve, value)'
    fails steps 'recurring through a pointer' 'same cycle'

    edit $source $'    #[uses(Global)]\n' ''
    fails steps 'a destructor that allocates through a pointer, after the heap' \
        'add `alloc::alloc::Global` to the `uses` of `steps::LAST`'

    edit $source $'#[total]\n    fn drop(&mut self) {' 'fn drop(&mut self) total_if { AreAlive [] this-call } panics_only_if { ⊥ } {'
    fails steps 'a total pointer from a destructor that claims to need no heap' false true
}

check_any() {
    local at='/// This calls it by its first.'
    local cast='fn cast(it: &dyn core::any::Any) -> bool { it.downcast_ref::<W>().is_some() }'

    edit triples/src/main.rt "$at" "struct W(u8); $cast"
    proves triples 'a downcast to a struct with no parameters'

    edit triples/src/main.rt "$at" "struct W(&'static u8); $cast"
    proves triples 'a downcast to a struct that holds a static reference'

    edit triples/src/main.rt "$at" "struct G<T>(T); type W = G<u8>; $cast"
    fails triples 'a downcast to a generic struct' "doesn't determine in the logic" 'cast-by_hand'

    # This bound is false in the logic, so with a statement a hand proof could close the contract.
    edit triples/src/main.rt "$at" \
        'fn one<T>(_it: &Option<T>) -> u8 where Option<T>: core::any::Any ensures { result ≡ 1 } { 0 }'
    fails triples 'an Any bound on a built type' 'only on a type parameter'
}

check_triples() {
    local twins='struct Twins<T> { a: T, b: T, ghost same: { a ≡ b } }'
    edit triples/src/main.rt '/// This calls it by its first.' "$twins fn first(it: &Twins<u8>) -> u8 { it.a }"
    fails triples "an invariant about a type parameter's values" Twins-is_parametric

    edit triples/src/main.rt '(λ _ _ y. 0 < y)' '(λ _ _ y. 1 < y)'
    proves triples 'a total triple that asks for more'

    edit triples/src/main.rt '(λ _ _ y. 0 < y)' '(λ _ _ y. 0 ≤ y)'
    fails triples 'a total triple that allows a zero divisor' '`known.args.y` = 0'

    edit triples/src/main.rt 'panics_only_if Unit' 'panics_only_if (Lift ⊥)'
    fails triples 'a partial triple that forbids a panic' divide-allows '⊥` (expected)'
}

# These come from the tree, since the compiler can write to the copy.
scripts=$(dirname "$0")
source "$scripts/allowing/variants.sh"
source "$scripts/assuming/variants.sh"
source "$scripts/cells/variants.sh"
source "$scripts/counter/guard_variants.sh"
source "$scripts/importing/variants.sh"
source "$scripts/inputs/variants.sh"
source "$scripts/keyed/variants.sh"
source "$scripts/library_variants.sh"
source "$scripts/linux/variants.sh"
source "$scripts/promise_variants.sh"
source "$scripts/text_variants.sh"
source "$scripts/thread_local_variants.sh"
source "$scripts/triples/marks/variants.sh"

# Every program links core, and a kernel's target has no thread locals. Only a program that may survive a panic
# reads a file NAME.unwind.rt.
if grep -rn --exclude='*.unwind.rt' '#\[thread_local' "$here/core/src"; then
    echo "core can't have a thread local"
    exit 1
fi

check_chosen() {
    local static='static HEAP: PerThread = PerThread;'
    build_crate bump

    edit chosen/src/main.rt "$static" 'static HEAP: std::alloc::Heap = std::alloc::Heap;'
    proves chosen 'naming the default allocator'

    edit chosen/src/main.rt "$static" 'static HEAP: Global = Global;'
    fails chosen 'an allocator that calls Global' 'calls `Global`'

    edit chosen/src/main.rt '#[uses(Global)]' ''
    fails chosen "a destructor that doesn't declare Global" 'add `alloc::alloc::Global` to the `uses`'
}

check_noting() {
    local source=noting/src/main.rt heap='λ _. specs.the_heap'
    build_crate bump

    edit $source 'LATEST.replace(size);' 'LATEST.replace(size); LATEST.replace(size);'
    proves noting 'noting a request twice'

    edit $source 'LATEST.replace(size);' 'drop(Box::new(size));'
    fails noting 'an allocator that allocates' 'calls `Global`'

    edit $source 'LATEST.replace(size);' 'LATEST.replace(size); std::alloc::max_count::<u8>();'
    fails noting 'one that calls std' "can't be linked" noting::note max_count

    local hook='#[unsafe(defines(hooks::hook))] fn hook() { std::alloc::max_count::<u8>(); } fn keep() {'
    depends_on[noting]=noting/hooks
    edit $source 'fn keep() {' "$hook hooks::run();"
    proves noting 'another definition that calls std'

    edit $source 'fn keep() {' "$hook"
    edit $source 'LATEST.replace(size);' 'LATEST.replace(size); hooks::run();'
    fails noting 'an allocator that reaches std through it' "can't be linked" noting::note hooks::run max_count

    edit $source 'static LATEST' '#[uses(hooks::token::Token)] static LATEST'
    fails noting 'one whose thread local uses another linked type' 'needs an `extern "Rattle"` type'
    depends_on[noting]=

    edit $source 'new(0));' 'new(0), std::cell::UnsafeCell::new(0));'
    edit $source 'AtomicUsize);' 'AtomicUsize, std::cell::UnsafeCell<u8>); unsafe impl Sync for Noting {}'
    fails noting 'one with a bare cell' "this static's first value"

    edit $source 'static LATEST' '#[uses(Global)] static LATEST'
    fails noting 'one whose thread local uses Global' 'a thread local that uses it'

    edit $source '_align: usize) {' '_align: usize) total_if { ⊥ } {'
    fails noting 'one that may not end' extern-deallocate always_returns

    edit noting/specs/Allows.antt '("keep"' $'("impl-Allocator-for-Noting", allocations),\n  ("keep"'
    edit noting/proofs/Methods.antt 'use implementing_listed' 'use allowed_less, implementing_listed'
    edit noting/proofs/Methods.antt 'ThisTarget⦄ where' $'ThisTarget⦄ where\nfrom RattleDescriptions.Mode {𝓁} use fallible_allocations'
    edit noting/proofs/Methods.antt 'allocating = allocates' 'allocating = allowed_less B.wanted allocates fallible_allocations refl'
    fails noting 'one that may abort' always_returns

    edit $source 'inner().allocate_zeroed' 'inner().allocate'
    edit noting/proofs/Methods.antt PerThread-allocate_zeroed PerThread-allocate
    fails noting 'passing any bytes off as zeros' Methods.antt lent_zeros

    edit $source "$heap" 'λ handle. handle'
    fails noting 'a heap for each handle' Methods.antt
    grep -q 'goal one_heap' "$work/errors"

    edit $source "$heap" 'λ _. specs.heap_model (record (specs.heap_from specs.the_heap) { life = [ 0 ] })'
    edit noting/specs/Lib.antt 'pub mod Allows' 'pub mod Allows
pub from Rattle.core.specs.Unsafe.Allocator.Trait use heap_from, heap_model'
    fails noting 'lending for less than the run' Methods.antt
}

check_allocator() {
    local source=allocator/allocator/src/lib.rt proofs=allocator/allocator/proofs
    local free='unsafe { allocator.deallocate(start, size) };'

    edit $source "$free" "let _same = size; $free"
    proves allocator/app 'a statement before freeing'

    # The second call's proof hands over all that the first left.
    local rest=$(grep 'has_room-deallocate\*-rest' "$here/$proofs/Invariants.antt")
    local exchange=$(sed -n '/pub has_room-deallocate\*/,/^  }/p' "$here/$proofs/Generic.antt")
    edit $source "$free" "$free $free"
    edit $proofs/Invariants.antt "$rest" "$rest"$'\n'"${rest//deallocate/deallocate-2}"
    edit $proofs/Invariants.antt 'has_room _ = record {' 'has_room _ = record { deallocate-2*-ensures = λ _. Unit {0};'
    edit $proofs/Generic.antt "$exchange" "$exchange"$'\n'"$(sed 's/deallocate/&-2/g; /learn/,/block_of/d' <<< "$exchange")"
    fails allocator/app 'freeing a block twice' 'has_room-deallocate-2*-call' 'frequires*'

    edit $source 'A::allocate(*self, size)' 'let wanted = size; A::allocate(*self, wanted)'
    proves allocator/app 'an impl that names the size'

    local forwarding=$'(&self, start: NonNull<u8>, size: usize) {\n        unsafe { A::'
    edit $source "$forwarding" "<'other>$forwarding"
    fails allocator/app "an impl that numbers its lifetimes differently" is_given

    edit $source 'Some(alloc::allocate(size))' 'Some(alloc::allocate(1))'
    edit $proofs/Global.antt 'let size = nth_number call.models 1' 'let size : ℕ = 1'
    edit $proofs/Global.antt 'asked.1.0' omega
    fails allocator/app 'an impl that gives one byte' Global.antt

    edit $proofs/Invariants.antt 'may_free = λ _. from_the_heap;' 'may_free = λ _ _ _ _. ftrue;'
    fails allocator/dyn_app 'a dyn that frees with no right to' fits_in_heap Callable
}

check_writers() {
    local source=writers/src/write.rt proof=writers/proofs/Lib.antt

    edit $source 'let count = writer' 'let _left = bytes.len(); let count = writer'
    proves writers "reading the slice's length again"

    edit $source 'self.push(bytes[0]);' 'let _first = bytes[0]; self.push(0);'
    fails writers 'a buffer that keeps another byte' 'known.element-bytes.value ∷ []'

    edit writers/src/stdout.rt 'write(1,' 'write(2,'
    fails writers 'a file that writes to another' 'from_bits u32 2'

    edit writers/src/main.rt "$(sed -n '/let mut buffer/,/^    };/p' "$here/writers/src/main.rt")" 'let status = 1;'
    edit $proof "$(sed -n '/^run = /,$p' "$here/$proof")" 'run = record { returns = λ _. inr (refl, refl) }'
    fails writers 'returning 1 though no write failed' 'args.out.failed'

    edit writers/src/stdout.rt 'λ bytes. specs.IsStartOf bytes specs.greetings' 'λ _. ⊤'
    edit $proof "$(grep greet_twice-2-requires "$here/$proof")" \
        '  greet_twice-2-requires-clause-once = λ _. tt; greet_twice-2-requires-clause-twice = λ _. tt;'
    fails writers 'a file that takes any bytes' still_greets

    edit writers/proofs/Invariants.antt 'λ it. generics.W-Write.written' 'λ it. generics.W-Write.finally'
    fails writers "a dyn whose contract isn't its hidden type's" required.allowed unhidden_mut
}

check_operations() {
    edit operations/src/main.rt 'u8 = 0' 'u8 = 1'
    proves operations 'another first value'

    edit operations/src/main.rt 'with_addr(start, address)' 'with_addr(start, 8)'
    fails operations 'storing at another address' 'storing "byte"' ' 8); provenance'
}

# `through` is proved by hand, so each edit to its source makes the same edit to that proof.
check_boxes() {
    local source=boxes/src/main.rt proof=boxes/proofs/Through.antt
    local use=$(grep 'as \*mut T' "$here/$source") free='own.deallocate(block, size, align);'
    local using=$(sed -n '/-- Use/,/-- Free/p' "$here/$proof" | sed '$d')
    local freeing=$(sed -n '/-- Free/,/-- Return/p' "$here/$proof" | sed '$d')

    edit $source "$free" "$use $free"
    edit $proof "$freeing" "$using"$'\n'"$freeing"
    proves boxes 'using a block again before freeing it'

    edit $source "$free" "$free $use"
    edit $proof "$freeing" "$freeing"$'\n'"$using"
    fails boxes 'using a block after freeing it' open_within

    edit $source "$free" "let same = block; ${free/block/same}"
    proves boxes 'freeing through a copy of the pointer'

    edit $source "$free" "let same = block; ${free/block/same} $free"
    edit $proof "$freeing" "$freeing"$'\n'"$freeing"
    fails boxes 'freeing through both' may_free

    edit $source "$free" "let size = size; let align = align; $free"
    proves boxes 'naming the size and alignment again'

    edit $source "$free" "let size = align; $free"
    edit $proof "$freeing" "${freeing// size/ align}"
    fails boxes 'freeing with another size' Through.antt

    edit $source "$free" "let align = size; $free"
    edit $proof "$freeing" "${freeing// align/ size}"
    fails boxes 'freeing with another alignment' Through.antt

    edit $source "$use" "${use//block/old}"
    edit $proof "$using" "${using//block/old}"
    fails boxes 'using the old block after growing it' open_within 'has `old`'

    edit $source "$free" "${free/block/old}"
    edit $proof "$freeing" "${freeing//block/old}"
    fails boxes 'freeing the old block after growing it' '`block` (left) and `old` (right)'

    edit $source '(old, size, size, align)' '(old, size, 0, align)'
    edit $proof 'size = size; bytes' 'size = 0; bytes'
    edit $proof 'number size, number size' 'number size, number 0'
    edit $proof 'a_usize size, a_usize size' 'a_usize size, a_usize 0'
    edit $proof '(a_usize size) sizes' '(a_usize size) (and_scalar G _ (a_usize 0) (and_scalar G _ (a_usize align) itself))'
    edit $proof 'p size align), lent_with heap p size' 'p 0 align), lent_with heap p 0'
    edit $proof $'prefix,\n                        may_free x.A-Allocator.Extra heap p size' 'prefix, may_free x.A-Allocator.Extra heap p 0'
    edit $proof 'prefix_is_lent heap block size' 'prefix_is_lent heap block 0'
    edit $proof "$(sed -n '/let is_place/,/^ *}$/p' "$here/$proof")" ''
    edit $proof 'raw_room is_place' 'raw_room _'
    fails boxes 'using more of a block than it was shrunk to' open_within

    edit $source own. _other.
    edit $proof own. _other.
    edit $proof '[ "own"' '[ "_other"'
    proves boxes 'using only the other allocator'

    edit $source "$free" "${free/own/_other}"
    edit $proof "$freeing" "${freeing//own/_other}"
    fails boxes 'freeing to the other allocator' Through.antt

    edit $source 'drop(labeled);' 'drop(labeled); arena.reset();'
    proves boxes 'resetting an arena after dropping its box'

    edit $source 'drop(labeled);' 'arena.reset(); drop(labeled);'
    fails boxes 'resetting an arena that holds a box' 'already borrowed'

    edit $source 'drop(labeled);' 'drop(labeled); drop(arena);'
    proves boxes 'dropping an arena after its box'

    edit $source 'drop(labeled);' 'drop(arena); drop(labeled);'
    fails boxes 'a box that outlives its arena' 'moved while it is borrowed'

    edit arena/tests/given/src/main.rt '(start, 4096)' '(start, 4097)'
    edit arena/tests/given/proofs/Lib.antt 'a_usize 4096' 'a_usize 4097'
    fails arena/tests/given 'an arena over more than its block' bytes_at 4096 4097

    edit arena/src/lib.rt 'parent.allocate(size, 1)' 'parent.allocate(size, 3)'
    edit arena/proofs/Arena.antt 'a, number size, number 1' 'a, number size, number 3'
    edit arena/proofs/Arena.antt 'self, a_usize size, a_usize 1' 'self, a_usize size, a_usize 3'
    edit arena/proofs/Arena.antt $'(a_usize 1) itself)))\n' $'(a_usize 3) itself)))\n'
    fails boxes "an alignment that isn't a power of two" 'IsAlignment 3'

    edit arena/src/lib.rt $'\n                Ok(new)' $'\n                Ok(block)'
    edit arena/proofs/Growing.antt '"span", "new", "right" ] [ "block"' '"span", "old", "old right" ] [ "block"'
    edit arena/proofs/Growing.antt 'ptr new' 'ptr old'
    fails boxes 'a reallocate that gives the old block back' Growing.antt IsSpan

    local copying=$(sed -n '/copying_part old/,/applied _/{p; /applied _/q}' "$here/arena/proofs/Growing.antt")
    edit arena/src/lib.rt 'unsafe { copy_nonoverlapping(new, block, kept) };' ''
    edit arena/proofs/Growing.antt "${copying#*have}" ' [ "old" ] [ "old" ] (starting_raw old size prefix)'
    edit arena/proofs/Growing.antt ', starting_fits' ', starting_fits, starting_raw'
    fails boxes 'a reallocate that loses the bytes' lent_in

    edit arena/src/lib.rt 'let latest' 'let align = align; let latest'
    proves boxes 'an impl that names the alignment again'

    edit arena/src/lib.rt 'let latest' 'let align = 1; let latest'
    edit arena/proofs/Bump.antt 'latest % align' 'latest % 1'
    edit arena/proofs/Bump.antt 'latest align' 'latest 1'
    edit arena/proofs/Bump.antt 'align 1 (is_positive asked.1.0) align_fits' '1 1 omega omega'
    edit arena/proofs/Bump.antt 'align_fits asked.1.0' 'omega (record { exponent = 0; is = refl })'
    fails boxes 'an impl that ignores the alignment' 'aligned = ' 'the other has `1` (found)'
}

check_tied() {
    local source=tied/src/main.rt
    local both='std::thread::join(|| round_trip(40), || round_trip(2))'

    edit $source "$both" '{ let it = Cell::new(2); std::thread::join(|| round_trip(40), || it.replace(0)) }'
    proves tied 'using a cell from the closure that stays on its thread'

    edit $source "$both" '{ let it = Cell::new(40); std::thread::join(|| it.replace(0), || round_trip(2)) }'
    fails tied 'using a cell from another thread' Send

    edit $source "$both" '{ let it = Cell::new(40); std::thread::join(move || it.replace(0), || round_trip(2)) }'
    proves tied 'moving a cell to another thread'

    edit $source 'trait Latest {' "struct Lent<'a>(&'a Cell<u32>); unsafe impl Send for Lent<'_> {} trait Latest {"
    fails tied 'sending a reference to a cell by a false impl' 'another thread have a field'

    edit $source '<T: Latest>(latest: &T' '(latest: &dyn Latest'
    proves tied 'hiding a cell in a dyn'

    edit $source '<T: Latest>(latest: &T' '(latest: &(dyn Latest + Sync)'
    fails tied 'hiding a cell in a dyn that is `Sync`' Sync

    local client=arena/tests/local boxed='Box::new_in(number, &*arena)'

    edit $client/src/main.rt "$boxed" "thread::join(|| $boxed, || ()).0"
    fails $client 'allocating from another thread' Send

    edit arena/src/local.rt 'unsafe impl Owns for Bump' 'unsafe impl Sync for Bump {} unsafe impl Owns for Bump'
    fails $client 'claiming that the arena is `Sync`' "doesn't show that every thread reads it alike"

    edit arena/src/local.rt 'Free { start, top: block, life' 'Free { start, top, life'
    fails $client 'handing a block out twice' proofs/Local/Bump.antt
}

check_macros() {
    local source=macros/src/main.rt

    edit $source 'let value = $half;' 'let other = $half;'
    edit $source 'value + value' 'other + other'
    proves macros "renaming a macro's variable"

    edit $source 'prove! { twice ≡ 2 * value + 2 }' 'prove! { twice ≡ 2 * value }'
    fails macros "a claim that holds only of the macro's variable" 'the goal does not follow'

    edit $source 'u8::MAX / 25' 'u8::MAX / 24'
    proves macros 'another way to compute the same constant'

    edit $source 'u8::MAX / 25' 'u8::MAX / 23'
    fails macros 'a constant with another value' 'the goal does not follow'
}

check_asm_identity() {
    local source=asm_identity/src/main.rt body=$'{\n    x\n}'

    edit $source "$body" '{ let _old = COUNT.swap(1, core::sync::atomic::Ordering::AcqRel); x } static COUNT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);'
    fails asm_identity 'a reference that changes a static' 'may only compute'

    edit $source 'same(0)' 'static COUNT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0); let _old = COUNT.swap(1, core::sync::atomic::Ordering::AcqRel); same(0)'
    proves asm_identity 'changing a static elsewhere'

    edit $source "$body" '{ assert!(x == x); x }'
    proves asm_identity 'a reference with an assertion'

    edit $source $'#[total]\nasm fn same' $'mod m {\n#[total]\npub asm fn uses'
    edit $source "$body" '{ x } }'
    edit $source 'same(0)' 'm::uses(0)'
    edit asm_identity/proofs/Lib.antt same m-uses-item-1
    proves asm_identity 'a function named `uses`'

    cp -r "$here/asm_identity" "$here/fn"
    sed -i 's/Rattle\.asm_identity/Rattle.fn/' "$here/fn/proofs/Lib.antt"
    proves fn 'a crate named by a keyword'

    edit $source "$body" '{ std::thread::current().unpark(); x }'
    fails asm_identity 'a reference that unparks its thread' 'may only compute'

    widen() {
        edit asm_identity/specs/Lib.antt 'reg, ret' $'reg, ret, vreg\nfrom RattleAssembly.WideNotation use vpdpbusd'
        edit asm_identity/specs/Lib.antt 'ret ]' 'ret, vpdpbusd 0 1 (vreg 2) ]'
    }
    local wide=x86-64-v4+vbmi2+vnni+vpopcntdq

    widen
    fails asm_identity 'AVX-512 in code for x86-64-v3' "doesn't assemble"

    widen
    edit $source x86-64-v3 $wide
    proves asm_identity 'AVX-512 in a build that keeps the reference'
    grep -q 'needs AVX-512' "$work/errors"

    widen
    edit $source x86-64-v3 $wide
    edit $source "$body" '{ std::thread::current().unpark(); x }'
    fails asm_identity 'a kept reference that unparks its thread' 'may only compute'

    widen
    edit $source x86-64-v3 $wide
    edit $source "$body" '{ std::thread::current().unpark(); x }'
    edit separate/a/src/lib.rt 'pub trait Score' 'fn zPJHBBAT8wrgANq() {} pub trait Score'
    depends_on[asm_identity]=separate/a
    fails asm_identity "the same, beside a function with its machine code's id" 'have the same hash'
    depends_on[asm_identity]=

    widen
    edit $source x86-64-v3 $wide
    edit asm_identity/specs/Lib.antt 'Claims = Unit' 'Claims = Unit × Unit'
    edit asm_identity/proofs/Lib.antt 'pub same-asm-by_hand' $'pub same-claims-by_hand {𝓁} : assembly.same-claims {𝓁}\nsame-claims-by_hand = (tt, tt)\n\npub same-asm-by_hand'
    fails asm_identity 'a kept reference with claims' 'has to be `Unit`'

    verdict_options=(--processor $wide)
    widen
    edit $source x86-64-v3 $wide
    fails asm_identity 'a kept reference under a verdict for AVX-512' 'would run its body'
    verdict_options=()

    theorem_options=(--processor $wide)
    widen
    edit $source x86-64-v3 $wide
    fails asm_identity 'AVX-512 under a verdict for x86-64-v3' 'this verdict needs'

    verdict_options=(--processor $wide)
    widen
    edit $source x86-64-v3 $wide
    proves asm_identity 'AVX-512 under a verdict for its processor'
    grep -q 'this verdict is for' "$work/errors"

    proves asm_identity 'naming a processor that no code needs'
    [[ ! -s $work/errors ]]
}

check_hello() {
    local source=hello/src/main.rt reason="which its crate's theorem leaves out"

    edit $source 'let text' 'io::stderr(); let text'
    proves hello 'using more of a proved module'

    edit $source 'let text' 'std::fs::write("copy", std::fs::read("hello")?)?; let text'
    proves hello 'copying a file, with no claim'

    edit $source 'let text' 'std::fs::rename("a", "b")?; std::fs::metadata("b")?; std::fs::remove_file("b")?; let text'
    proves hello 'the calls by path, with no claim'

    edit $source 'let text' 'let _words: Vec<String> = std::env::args().skip(1).collect(); let _unset = std::env::var("HOME") == Err(std::env::VarError::NotPresent); let text'
    proves hello 'reading its arguments and a variable, with no claim'

    edit $source 'let text' 'drop(None::<std::sync::atomic::AtomicPtr<u8>>); let text'
    proves hello "reaching an AtomicPtr's drop through a bound"

    edit $source 'let text' 'let it: &dyn std::error::Error = &std::fmt::Error; it.is::<std::fmt::Error>(); let text'
    fails hello 'calling a method of an unproved impl' '`std::error::unproved::' "$reason"

    edit $source 'let text' 'std::sync::Condvar::new().notify_all(); let text'
    proves hello 'using a Condvar'

    edit $source 'let text' 'std::sync::atomic::AtomicPtr::new(std::ptr::null_mut::<u8>()).into_inner(); let text'
    proves hello 'using an AtomicPtr'

    edit $source 'let text' 'let boxed: Box<dyn std::any::Any> = Box::new(1u8); std::mem::forget(boxed.downcast::<u8>()); let text'
    fails hello 'calling an unproved function' '`alloc::object::unproved::' "$reason"

    edit $source 'let text' 'std::lang::rust::native::thread::scope(|scope| drop(scope.defer(|| {}))); let text'
    proves hello 'deferring a closure'
}

# Each marked pointer would take the contract of an unmarked one.
check_pointers() {
    edit hello/src/main.rt 'fn main' "mod m { #![dialect(Rattle)] fn f(p: fn(&u8), q: fn(&'static u8)) where fn(&u8): Unconditional {} } fn main"
    fails hello 'marking a pointer at only some lifetimes' 'against its source'

    edit hello/src/main.rt 'fn main' "mod m { #![dialect(Rattle)] struct S<T>(T); impl S<fn(u8)> { fn f(p: fn(u8)) where fn(u8): Unconditional {} } } fn main"
    fails hello 'marking a pointer in a method, and not in its impl' 'against its source'
}

# Only the lender's invariant may rest on that of a field that reaches the caller.
check_lent_fields() {
    local types='#[derive(Drop)] struct Digit { value: u8, ghost is_small: { value < 10 } } #[derive(Drop)] struct Held { digit: Digit, ghost fits: { digit.value <'

    edit hello/src/main.rt 'fn main' "mod m { #![dialect(Rattle)] $types 5 } } fn f(it: &mut Held) -> &mut Digit { &mut it.digit } } fn main"
    fails hello "asking more than the field's invariant gives" 'goal invariant_of-it'

    edit hello/src/main.rt 'fn main' "mod m { #![dialect(Rattle)] $types 20 } } fn f(it: &mut Held) -> &mut Digit ensures { it.new.digit.value < 10 } { &mut it.digit } } fn main"
    fails hello "claiming the field's invariant in a clause" 'no longer known' 'goal returns'
}

check_impl_trait() {
    local source=impl_trait/cards/src/lib.rt

    edit $source 'Card { rank }' '(0u64, rank)'
    proves impl_trait/game 'returning another type'

    edit $source 'ensures { result-Score.value result ≡ rank }' ''
    fails impl_trait/game 'relying on the hidden type' impl_trait/game

    edit $source 'result-Suit.size ≡ 13' 'result-Suit.size ≡ 14'
    fails impl_trait/game 'a false claim about a hidden impl' impl_trait/cards
}

check_contract_mutations() {
    edit lending/lend/src/lib.rt 'weigh_any(V::view(&byte))' '0'
    fails lending/lend 'weigh_as keeps its contract' weigh_as

    edit lending/lend/src/lib.rt 'it.weigh()' '0'
    fails lending/lend 'weigh_any keeps its contract' weigh_any

    local sides=$'    let sides = {\n        let twin = shape.clone();\n        twin.sides()\n    };\n    sides'
    edit shapes/shape/src/lib.rt "$sides" '    9'
    fails shapes/shape 'twin_sides keeps its bound' twin_sides

    edit shapes/shape/src/lib.rt 'maker.make(true).sides()' '9'
    fails shapes/shape 'made_sides keeps its bound' made_sides

    edit impl_trait/cards/src/lib.rt 'Card { rank }' 'Card { rank: 0 }'
    fails impl_trait/cards 'worth keeps the rank' worth

    edit impl_trait/cards/src/lib.rt 'left.score()' '0'
    fails impl_trait/cards 'left_score keeps the value' left_score
}

cp -r $here "$work/original"
step logic core "${logic[@]}"
# These aren't sliced here, so this is also the test that the whole library links.
for crate in $(below std) std; do build_crate $crate; done

for fact in mapping_uses thread_uses; do
    if grep -aq $fact "$out/core.theorem" || ! grep -aq $fact "$out"/{heap,os,std}.theorem; then
        echo "the library has to assume $fact, and core can't"
        exit 1
    fi
done
if grep -rh '#\[system_call' "$here/core/src" | grep -v '"report"'; then
    echo "core may ask its host only to report a panic"
    exit 1
fi

# Each program gets its own copy, so that several are checked at once and one failure hides no other's.
check_in_copy() {
    mkdir "$work/$1"
    cp -r "$work"/{original,out,programs} "$work/$1"
    work=$work/$1
    here=$work/programs
    out=$work/out
    trap 'rm -rf "$out"' EXIT # Each copy takes gigabytes.

    "check_$1"
    touch "$work/passed"
}

programs=${VARIANTS:-"quadratic vec counter promised guard endless dekker queue cat echo variable cp linux replace cancel later separate families shapes lending steps triples marks allowing local destructors set allocator chosen noting writers operations boxes macros hello pointers lent_fields any impl_trait keyed cells text tied asm_identity assuming importing contract_mutations"}
for program in $programs; do
    while (($(jobs -r | wc -l) >= 4)); do wait -n || true; done
    check_in_copy $program > "$work/$program.log" 2>&1 &
done
wait

status=0
for program in $programs; do
    cat "$work/$program.log"
    [[ -e $work/$program/passed ]] || { echo "FAILED: $program"; status=1; }
done
exit $status
