# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# The variants of this program, for ../variants.sh.

check_allowing() {
    local source=allowing/src/main.rt

    edit $source 'all_but (system_calls ∪ maps_pages)' 'no_effects'
    proves allowing 'a tighter limit'

    edit $source '    {});' '    { io::stdout(); });'
    fails allowing 'a closure that reaches a global stream' stdout-allowed

    edit $source 'total (λ _. no_effects)' 'total (λ _. system_calls)'
    fails allowing 'a closure that may make system calls' call-allowed

    edit $source '(λ _ text. any_effects)' '(λ _ text. all_but system_calls)'
    fails allowing 'printing through a global stream' stdout-allowed

    edit $source 'best_of_two(&Plain(7))' 'best_of_two(&Boxing(7))'
    fails allowing 'a bound that may do anything' best_of_two-allowed

    edit $source '(λ _ self. any_effects)' '(λ _ self. no_effects)'
    fails allowing 'an impl that allocates' new-allowed

    edit $source 'discard(Plain(1))' 'discard(Noisy)'
    fails allowing 'a drop that may do anything' discard-allowed

    edit $source 'small.old.is_full ≡ false' 'small.old.first ≡ 0'
    fails allowing 'a push that may be full' push-allowed

    edit $source 'if small.is_full {' 'if !small.is_full {'
    fails allowing 'a push that allocates when it has room' push-allowed

    local logs=allowing/logs frugal=allowing/frugal input=allowing/input

    edit $logs/src/main.rt 'io::write(2,' 'io::write(1,'
    fails $logs 'writing to another descriptor' IsCallOn

    edit $input/src/main.rt 'io::read(0,' 'io::read(3,'
    fails $input 'reading from another descriptor' IsCallOn

    edit $logs/src/main.rt 'io::write(2,' 'io::write(1,'
    edit $logs/src/main.rt 'call_on "write" 2' 'call_on "write" 1'
    proves $logs 'a claim with another limit'

    edit $logs/src/main.rt 'call_on "write" 2' 'all_but (call_named "wirte")'
    fails $logs 'a ban on a misspelled call' is_known

    edit $frugal/src/main.rt 'half(84)' 'half(*Box::new(84))'
    fails $frugal 'an allocation that may abort' new-allowed

    local listed=allowing/listed

    edit $listed/src/main.rt 'items.sort();' 'let _ = std::io::Write::flush(&mut std::io::stdout());'
    edit $listed/src/main.rt 'pub fn median' '#[unconfined] pub fn median'
    edit $listed/src/main.rt 'fn main' '#[unconfined] fn main'
    fails $listed 'a listed function that reaches a global stream' flush-effects

    edit $listed/src/main.rt 'item.wrapping_mul(2)' '*Box::new(item)'
    fails $listed 'a closure that allocates' new-effects

    edit $listed/src/main.rt '|item: u8| item.wrapping_mul(2)' 'super::same'
    edit $listed/src/main.rt 'fn main' 'fn same(item: u8) -> u8 { item } fn main'
    fails $listed 'a bound with no limit' tally -effects

    local jumping=allowing/jumping nth='fn nth(&mut self, index: usize) -> Option<u8> {'

    edit $jumping/src/main.rt $'#[total]\n        '"$nth" "$nth while index > 9 {}"
    fails $jumping 'skipping by an nth that may not end' by_skipping next-ends

    edit $jumping/src/main.rt "$nth" "$nth Box::new(index);"
    edit $jumping/specs/Allows.antt 'Allowance, no_more' 'Allowance, allocations, no_more'
    edit $jumping/specs/Allows.antt '("source", no_more)' '("reading::by_skipping", allocations),
  ("source", no_more),
  ("source::impl-Iterator-for-Ones::nth", allocations)'
    fails $jumping 'collecting by an nth that allocates' by_collecting collect -effects

    edit $listed/src/main.rt 'let mut items = [3, 1, 8];' 'let _later = async { 1u8 }; let mut items = [3, 1, 8];'
    fails $listed 'an async block, which has no limit' quiet-answer -effects

    local library=allowing/library

    edit $library/src/main.rt '(it, shared.clone())' '(super::same(it), shared.clone())'
    edit $library/src/main.rt 'mod reading' 'fn same(it: u8) -> u8 { it } mod reading'
    fails $library 'collecting through a function with no limit' same-effects

    edit $library/specs/Allows.antt '("counting", allocations)' '("counting", allocations),
  ("counting::look_up", no_more)'
    edit $library/specs/Allows.antt 'Allowance, allocations' 'Allowance, allocations, no_more'
    fails $library 'an Rc under a ban on allocating' counting-look_up clone-effects

    edit $library/src/main.rt 'std::fs::read(path).ok()' 'std::fs::remove_file(path).and(std::fs::read(path)).ok()'
    fails $library 'a reader that removes its file' remove_file-effects

    edit $library/specs/Allows.antt '"fstat", ' ''
    fails $library 'a call that is left out' read-effects

    edit $library/specs/Allows.antt '"write"' '"wirte"'
    fails $library 'a misspelled call' are_known

    local fallible=allowing/fallible

    edit $fallible/src/main.rt 'numbers.try_push(1).is_ok()' 'numbers.push(1); true'
    fails $fallible 'a push under a ban on running out' push-allowed

    local system=allowing/system

    edit $system/src/main.rt 'std::env::var("ALLOWING")' 'std::env::current_dir()'
    edit $system/src/main.rt 'pub fn is_asked' '#[unconfined] pub fn is_asked'
    fails $system 'a part of the environment that takes a system call' current_dir-effects

    edit $system/specs/Allows.antt '"read", ' ''
    fails $system 'a read that is left out' read_line-effects

    edit $system/specs/Allows.antt '"connect", ' ''
    fails $system 'a connection that is left out' connect-effects

    edit $system/specs/Allows.antt 'calls_named [ "nanosleep" ]' allocations
    fails $system 'a sleep that is left out' sleep-effects

    edit $fallible/src/main.rt 'map.try_put(number, number).is_err()' 'map.insert(number, number).is_some()'
    fails $fallible "a map's insert under that ban" insert-allowed

    local quiet=arena/tests/quiet

    edit $quiet/src/main.rt 'numbers.try_push(2)' 'numbers.try_push(3)'
    proves $quiet 'another number'

    edit $quiet/src/main.rt "Vec<u8, &'a Bump>" 'Vec<u8, Global>'
    edit $quiet/src/main.rt 'Vec::new_in(&*arena)' 'Vec::new()'
    fails $quiet 'pushing on the global heap' alloc-Global-Value

    edit $quiet/src/main.rt runs_out_of_heap no_effects
    fails $quiet 'a push that may not abort' runs_out_of_heap

    local marked=allowing/marked

    edit $marked/src/main.rt 'number >> 1' 'number >> 2'
    proves $marked 'another shift'

    edit $marked/src/main.rt 'number >> 1' '100 / number'
    fails $marked 'a division that may panic' '0 < args.number'

    edit $marked/src/main.rt 'all_but system_calls' any_effects
    edit $marked/src/main.rt 'number >> 1' 'panic!()'
    edit $marked/proofs/Lib.antt 'pub main {𝓁} :' 'pub half {𝓁} : needs.half-needs {𝓁}
half = record { panic!abort-allowed = λ _ _ _ _. (tt, tt) }

pub main {𝓁} :'
    fails $marked 'a panic that only its limit allows' panics_only_if
}
