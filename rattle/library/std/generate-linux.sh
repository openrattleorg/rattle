#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Writes src/os/linux.rt and its proofs from the table of signatures. It needs antt on the PATH.
set -euo pipefail
cd "$(dirname "$0")"

signatures=$(realpath ../../logic/linux/signatures) project=$(mktemp -d)
trap 'rm -r "$project"' EXIT
mkdir "$project/src"
sed "s|: \"\.|: \"$signatures/.|; s|RattleLinuxSignatures|Calls|; s|\"mounts\": {|& \"RattleLinuxSignatures\": \"$signatures\",|" \
  "$signatures/antt-project.json" > "$project/antt-project.json"
cat > "$project/src/Lib.antt" << END
from Prim.Native.String use String
from RattleLinuxSignatures.Shapes use Test, shapes
from RattleLinuxSignatures.Signatures use starts, test_of
from RattleSpecs.SystemCalls use CallSignature
from std.List use List, [], map, ◌∷◌
abbrev calls : List (String × CallSignature)
calls = map (λ (it : String × (Test → CallSignature)). (it.0, it.1 (test_of it.0))) shapes
abbrev with_starts : List String
with_starts = map (λ (it : String × _). it.0) starts
END

# One line for each call: its name, its kind, whether it takes any arguments or only some, and its parameters.
calls=$(antt nf --whole "$project/src/Lib.antt" calls | sed 's/("/\n&/g' |
  sed -E '/^$/d; s/(\w+\.)+(\w)/\2/g; s/\[\]\)? \(λ \w+\. true\).*/]any/; s/\[\]\)? \(λ.*/]some/; s/(stops_program|takes_buffers|takes_header|takes_attribute).*/\1 ]any/
    s/\("(\w+)", (\w+) (.*)\](\w+)/\1 \2 \4\n\3/' | while read -r head && read -r rest; do
  echo "$head $(sed -E 's/[()]//g; s/ ∷ ?/,/g; s/ /:/g; s/,/ /g' <<< "$rest")"
done)
with_starts=$(antt nf --whole "$project/src/Lib.antt" with_starts)
has_start() { [[ $with_starts = *\"$call\"* ]]; }

joined() { local all=$(printf "%s$1" "${@:2}"); echo "${all%"$1"}"; }
list() { if (($#)); then echo "[ $(joined ', ' "$@") ]"; else echo '[]'; fi; }
nested() { if (($#)); then echo "($1, $(nested "${@:2}"))"; else echo tt; fi; }
each() { local one; for one in "${@:2}"; do printf "$1\n" "$one"; done; }

# Like list, but an item between question marks is a list itself.
flattened() {
  local all=$(list "$@" | sed -E 's/\?([^?]*)\?/] ++ \1 ++ [/g; s/, \]/ ]/g; s/\[, /[ /g; s/\[ \] \+\+ | \+\+ \[ \]//g')
  if [[ $* = *\?* ]]; then echo "($all)"; else echo "$all"; fi
}

# ---- Each kind of parameter adds to the wrapper's text, and to its proof's steps.

require() { requires+="
    requires $1 { $2 }"; }

add_number() {
  local name=number_$((index + 1))
  inputs+=("$name: $1") operands+=("$name: $1") passed+=("$name") numbers+=("$name")
  models+=("n$index")
  steps+="
    let n$index = nth_number a.models $index
    typed ← typing $index refl
    is ← learn [ \"$index\" ] (scalar_out _ _ _)
    rewriting $index refl ($1_is typed is)"
}

the_lent() { echo "nth_lent (a.ghost.0 $lifetimes) a.models a.values $index"; }

add_slice() {
  local type=$1 start="$name.$3()" slice=$(the_lent)
  case $mode in
  maybe) type="Option<$1>" start="match $name { Some(it) => it.$3(), None => 0 as $2 }" ;;
  some) slice="inside ($slice)" ;;
  empty) slice="or_empty ($slice)" ;;
  esac

  inputs+=("$name: $type") operands+=("$name: $2") passed+=("${name}_start")
  body+="
    let ${name}_start = $start;"
  steps+="
    let s$index = $slice
    let lasts$index = outlives_nth a.ghost.0 $slice_count B.witnesses.during $lifetimes refl lasts"
  lifetimes=$((lifetimes + 1))
}

enter_arm() {
  reads+="
    rewriting $index refl case$index.0
    assigning refl
    switching refl
    assigning refl"
}

name_parts() {
  local parts="let parts$index = slice_is $2 $bytes s$index
      (declared_variants (K.has_types core_types.slice-$1-head.id _ refl) (to_args [ int_type u8 ]) refl) typed is$index"
  if [ "$mode" = some ]; then
    enter_arm
    reads+="
    typed ← typing_latest refl
    $parts
    rewriting_latest refl parts$index.0"
  else
    steps+="
    typed ← typing $index refl
    $parts
    rewriting $index refl parts$index.0"
  fi
}

# read_field CALLEE TYPE
read_field() {
  [ $bytes = sent_bytes ] || reads+=$(printf '\n    assigning refl%.0s' 1 2 3)
  reads+="
    _ ← invoking τ t ($1 G B (has $1_use refl) partly) (as_slice $2 $bytes s$index) [] \"field\" refl
      ⊑_static (passed_on B t _ suits) (calls_down B 1) itself
    is ← obtain \"field\" itself
    rewriting_latest refl is"
}

add_sent() {
  name=$1_$((index + 1)) bytes=sent_bytes
  size="length $name.now" sent+=("$name.now") shared+=($index) roles+=("(sends, s$index)")
  add_slice '&[u8]' '*const u8' as_ptr
  steps+="
    is$index ← learn [ \"$index\" ] (measured s$index)"
  name_parts RefSlice shared_bytes
  read_field the_ptr shared_bytes
}

# add_filled fills|updates
add_filled() {
  name=buffer_$((index + 1)) bytes=old_bytes
  size="length $name.old" buffers+=("($name.old, $name.new)") mutable+=($index) roles+=("($1, s$index)")
  [ $1 = fills ] || sent+=("$name.old")
  add_slice '&mut [u8]' '*mut u8' as_mut_ptr
  steps+="
    update [ \"$index\", \"alive\" ] [ \"$index\" ] (measuring τ s$index lasts$index)
    is$index ← obtain \"$index\" itself
    have [ \"$index\" ] [ \"$index\", \"alive\" ] itself"
  name_parts MutSlice mutable_bytes
  read_field the_mut_ptr mutable_bytes
}

measure() {
  body+="
    let ${name}_size = $name.len();"
  read_field the_len shared_bytes
  arguments+=("$1 (span $bytes s$index).start (span $bytes s$index).size")
}

add_size() {
  measure $1
  operands+=("${name}_size: usize") passed+=("${name}_size") numbers+=("$size")
  models+=("length ($bytes s$index)")
  if [ "$mode" != empty ]; then
    not_empty+=("inl asked.$name") && require $name "0 < $size"
    [ $1 = sending ] || room+=("asked.$name")
    return
  fi

  local parts="(span $bytes s$index).start (span $bytes s$index).size"
  body+="
    let ${name}_start: ${operands[-2]#*: } = crate::io::start_for(${name}_start, ${name}_size);"
  reads+="
    past_copies refl
    _ ← asking (ptr (start_for $parts)) (to_start_for G B τ t suits (has start_use refl) (z.1).1 $parts) refl
    past_copies refl"
  arguments[-1]="$1 (start_for $parts) (span $bytes s$index).size" not_empty+=("may_start $parts")
  [ $1 = sending ] || room+=(tt)
}

# Only these take an empty slice. Given one, getxattr would answer with a size that it didn't fill.
if_empty() { case $call in read | write | pread64 | pwrite64 | sendto | recvfrom*) echo empty ;; esac; }

# add_items ROLE ARGUMENT SIZE BYTES [NULLABLE]: a slice of a fixed size, or of a number of items.
add_items() {
  local nullable=${5:-} count=$4 model=$4 items=0 positive=omega slice
  if [ $3 = previous_u32 ]; then add_number u32 && items=n$index && index=$((index + 1)); fi
  if [ $1 = sends ]; then add_sent bytes; else add_filled $1; fi
  slice=$index
  if [ -n "$nullable" ]; then numbers+=(1) models+=(1); fi
  if [[ $3 = next_* ]]; then index=$((index + 1)) && add_number ${3#next_} && items=n$index; fi

  if [ $3 != fixed_size ]; then
    count="number_$((${items#n} + 1)) * $4" model="$items * $4" positive="omega only asked.${name}_not_empty"
    require ${name}_not_empty "0 < ${count% \* *}"
  fi
  require $name "$size ≡ ${count% \* 1}"
  steps+="
    let size$slice : (span $bytes s$slice).size ≡ $model = omega only asked.$name"
  [ $1 = sends ] || room+=("has_room size$slice ($positive)")
  sizes+=(size$slice) not_empty+=("($positive${nullable:+, parts$slice.1})")

  local argument=${2/START/(span $bytes s$slice).start}
  arguments+=("${argument/ITEMS/$items}")
}

# add_none ARGUMENT SIZE. Its number of items, if it has one, is 0.
add_none() {
  local count= slice
  if [ $2 = previous_u32 ]; then add_number u32 && count=$index models[-1]=0 index=$((index + 1)); fi
  enter_arm
  slice=$index models+=(0) arguments+=("$1") lifetimes=$((lifetimes + 1))
  if [[ $2 = next_* ]]; then index=$((index + 1)) && add_number ${2#next_} && count=$index models[-1]=0; fi

  [ -z "$count" ] || zeros+=" $count " steps+="
    let zero$count = asked.${names[slice]}_not_empty
    rewriting $count refl (is_zero zero$count)"
}

# Rewrites what a slice adds to the clauses, so that it is about an `Option`.
add_option() {
  local earlier=$requires slice=$index flag=${#numbers[@]} sent_before=${#sent[@]} filled_before=${#buffers[@]} count=
  case $1 in
  *:next_*) count=number_$((index + 2)) ;;
  *:previous_*) count=number_$((index + 1)) slice=$((index + 1)) flag=$((flag + 1)) ;;
  esac
  options+=("$slice $([[ $1 = sends* ]] && echo shared || echo mutable) $(index=$slice the_lent)")
  requires=
  mode=maybe add_parameter $1

  local name=${inputs[slice]%%:*}
  requires=$earlier$(sed -E "s/$name\./it./; s/\{ (.*) \}/{ elim $name [ Some it ↦ \1 | None ↦ ⊤ ] }/
    /_not_empty/ { s/Some it/Some _/; s/⊤/$count ≡ 0/ }" <<< "$requires")
  numbers[flag]="specs.linux.flag $name"
  ((sent_before == ${#sent[@]})) || sent[-1]="?specs.linux.if_any $name (λ it. ${sent[-1]//$name/it})?"
  ((filled_before == ${#buffers[@]})) || buffers[-1]="?specs.linux.if_any $name (λ it. ${buffers[-1]//$name/it})?"
}

# add_queued ROLE ARGUMENT TYPE..: a queue's message, and then the numbers after it. The first is its text's size.
add_queued() {
  local slice=$index given= ty text_size=$((index + 1))
  if [ $1 = sends ]; then add_sent message && numbers+=(1) models+=(1); else add_filled fills; fi
  for ty in "${@:3}"; do index=$((index + 1)) && add_number $ty && given+=" n$index"; done

  require ${name}_not_empty "0 < number_$((text_size + 1))"
  require $name "$size ≡ 8 + number_$((text_size + 1))"
  operands+=("${name}_text: *mut u8") passed+=("${name}_text")
  body+="
    let ${name}_text = crate::intrinsics::with_addr(${name}_start, crate::intrinsics::addr(${name}_start) + 8);"

  if [ $1 = sends ]; then
    numbers+=(1) models+=(1) shared=(_type _text) sent_as="(specs.linux.as_parts $name.now)"
    reads+="
    cut ← obtain \"$slice\" (cut_shared s$slice n$text_size asked.$name)
    have [ \"$slice\" ] [ \"_type\", \"_text\", \"_\" ] itself"
  else
    mutable=(_type _text) filled_as="(specs.linux.in_parts $name.old $name.new)" whole=s$slice
    room=("has_room cut.1.type_length omega" "has_room cut.1.text_length asked.${name}_not_empty")
    reads+="
    update [ \"$slice\", \"alive\" ] [ \"$slice\" ] (cut_mutable τ s$slice n$text_size lasts$slice asked.$name)
    cut ← obtain \"$slice\" itself
    have [ \"$slice\" ] [ \"$slice\", \"alike\", \"alive\" ] itself
    have [ \"$slice\" ] [ \"_type\", \"_text\", \"_\" ] itself
    assigning refl
    assigning refl"
  fi
  reads+="
    let lasts_type = lasts$slice
    let lasts_text = lasts$slice
    assigning refl
    computing refl (usize_result _ cut.1.in_space)
    assigning refl"
  roles=("($1, its_type cut.0)" "($1, its_text cut.0)") sizes+=(cut.1.spans)
  arguments+=("$2 (span $bytes s$slice).start$given") not_empty+=("(asked.${name}_not_empty, parts$slice.1)")
}

# A parameter that may be null starts with maybe_ for the text, and with some_ or none_ for a case of the proof.
add_parameter() {
  local name bytes size kind first second third
  IFS=: read -r kind first second third <<< "$1"
  case $kind in
  maybe_*) add_option ${1#maybe_} && return ;;
  some_*) mode=some add_parameter ${1#some_} && reads+=$'\n    past_copies refl' && return ;;
  none_sends_items) add_none "sending_none ($first $second)" $first ;;
  none_fills_items) add_none "filling_none ($first $second)" $first ;;
  none_updates_struct) add_none "updating_none $first" fixed_size ;;
  takes_*) add_number ${kind#takes_} && arguments+=("with_${kind#takes_} n$index") ;;
  sends_bytes) local mode=$(if_empty) && add_sent bytes && add_size sending ;;
  fills_bytes) local mode=$(if_empty) && add_filled fills && add_size filling ;;
  sends_string)
    add_sent string && measure sending_string
    last_operands+=("${name}_size: usize") last_passed+=("${name}_size")
    forms+=("(a_string _ asked.$name).0") not_empty+=("(a_string _ asked.$name).1")
    require $name "specs.linux.is_string $name.now ≡ true"
    ;;
  fills_struct) add_items fills "filling_struct START $first" fixed_size $first ;;
  sends_items) add_items sends "sending_items ($first $second) START ITEMS" $first $second nullable ;;
  fills_items) add_items fills "filling_items ($first $second) $third START ITEMS" $first $second ${third/true/} ;;
  updates_struct) add_items updates "updating_struct START $first" fixed_size $first nullable ;;
  updates_room) add_items updates 'updating_room START' fixed_size 128 && unset 'not_empty[-1]' ;;
  sends_queued) add_queued sends sending_queued usize u32 ;;
  fills_queued) add_queued fills filling_queued usize usize u32 ;;
  updates_entries)
    add_items updates 'updating_entries START ITEMS' next_u32 8
    forms+=("asked.${name}_form") && require ${name}_form "specs.linux.AreUnanswered $name.old"
    ;;
  updates_size)
    add_items updates "updating_size START $first" fixed_size 4 && unset 'not_empty[-1]'
    forms+=("asked.${name}_form") && require ${name}_form "$name.old ≡ [ $((first % 256)), $((first / 256)), 0, 0 ]"
    ;;
  esac
  index=$((index + 1))
}

# ---- The text

unsafety() { case $call in close | close_range | dup2 | dup3) printf 'unsafe ' ;; esac; }

# Only Signals::new blocks signals, since it knows that no thread has started.
if_private() { [ $call != rt_sigprocmask_block ] || printf "$1"; }

# collect FUNCTION PARAMETER..: calls the function with what the parameters add.
collect() {
  local inputs=() operands=() passed=() last_operands=() last_passed=() numbers=() sent=() buffers=() options=()
  local models=() arguments=() shared=() mutable=() roles=() room=() forms=() not_empty=() sizes=()
  local requires= body= steps= reads= zeros= mode= lifetimes=0 index=0 parameter sent_as= filled_as= whole=
  for parameter in "${@:2}"; do add_parameter $parameter; done
  if has_start; then
    require may_start "specs.linux.may_start \"$call\" $(list "${sent[@]}") ≡ true"
    arguments=("starting_as (start_of \"$call\")" "${arguments[@]}") forms=(asked.may_start "${forms[@]}")
  fi
  $1
}

ending() { case $1 in 0) echo itself ;; 1) echo alone ;; *) echo "mono itself ($(ending $(($1 - 1))))" ;; esac }

# along ENDS TERM: a path from a term of the contract to what it is in this case.
along() {
  local index value binders= term=${2//Some/some}
  for index in "${!names[@]}"; do
    case ${types[index]} in
    Option*) value="case$index.1 $1 i" ;;
    '&mut'*) value="lent_as_seen $1 s$index.model" ;;
    '&'*) value="as_seen $1 s$index.model" ;;
    *) if [[ $zeros = *" $index "* ]]; then value="zero$index i"; else value="nth_number a.models $index"; fi ;;
    esac
    [[ $2 != *${names[index]}* ]] || binders+="let ${names[index]} = $value in "
  done
  term=${term//None/none}
  echo "(λ i. $binders${term//⊤/Unit {0\}})"
}

prove_case() {
  local filled="(each_after $(list $(each s%s "${mutable[@]}")))" rule=on_numbers lent=refl name clause carried= text rejoin=
  [ -z "$whole" ] || filled="(parts_after $whole)" rejoin='
    have [ "alike", "ends" ] [ "ends" ] (rejoined cut.0 r.0)'
  if ((slice_count)); then
    ((${#sizes[@]} == 0)) || lent="(cc only ($(joined ', ' "${sizes[@]}")))"
    rule=lending lent="$(list "${roles[@]}") $lent"
    lent+=" $(nested "${room[@]}") ($(nested $(each lasts%s "${shared[@]}")), $(nested $(each lasts%s "${mutable[@]}")))"
  fi

  local passes=$passes plain=plain io=io post="plainly G _ $filled answer r" may='may_append x.1 (a.ghost.1).1 _ z.1.0.1'
  local limit=as_named
  case $call in
  read) limit=as_on; [ -z "$suffix" ] || rule=lending_within may='λ call is fits. may_append_within x.1 (a.ghost.1).1 _ _ z.1.0.1 call is fits.0' ;;
  write) limit=as_on ;;
  esac
  if ((${#splits[@]})); then
    local made="specs.linux.Made $request $changed (result_of answer)"
    local gave="(it : specs.linux.Appends $request (a.ghost.1).1 (log_after io.0)) × specs.linux.Gave it.call $changed (result_of answer)"
    plain="transport⁻¹ $(along π "$made") plain" io="transport⁻¹ $(along π "$gave") io"
    post="plainly_as G _ $filled answer r _ λ π plain. $plain"
    may="may_append_as x.1 (a.ghost.1).1 z.1.0.1 $(along z.0 "$request")"
  fi
  while read -r name clause; do
    if [[ $clause = elim* ]]; then
      carried+="
    let asked-$name = transport $(zeros= along z.0 "$clause") asked.$name"
    elif [[ $clause = *linux.flag* ]]; then
      passes="(transport $(along z.0 "$clause") $passes)"
    fi
  done < <(sed -nE 's/ *requires (\w+) \{ (.*) \}/\1 \2/p' <<< "$clauses")

  local why='(free_right λ call. granted.calls call refl)'
  if [ -n "$suffix" ]; then
    why='(own_right x.1 (a.ghost.1).1)' may="($may)"
    post="appending G _ $filled answer r _ x.1 (a.ghost.1).1 λ π plain io. record { plain = $plain; io = $io }"
  else
    may='λ _ _. tt'
  fi

  text="$steps$reads
    have $(list $(each '"%s"' "${shared[@]}")) [ \"sent\" ] ($(ending ${#shared[@]}))
    have $(list $(each '"%s"' "${mutable[@]}")) [ \"filled\" ] ($(ending ${#mutable[@]}))
    let can = fact (makes_system_call \"$call\" (named \"$call\")) refl
    answer ← performing [ \"sent\", \"filled\", \"permit\", \"alive\", \"thread\" ] \"after\" refl (by_intrinsic refl) (
      ${sent_as:+with_sent τ $why _ _ _ cut.1.bytes (}$rule can τ $why $(list "${arguments[@]}") ⦃allowed = (z.1).2 (system_call \"$call\" _) $limit⦄
        $(list "${models[@]}") refl $(nested "${not_empty[@]}") $passes
        can.stops (may_rest B t suits (z.1).1) $lent $(nested "${forms[@]}")${sent_as:+)} $may)
    r ← obtain \"after\" itself
    have [ \"after\" ] [ \"permit\", \"ends\", \"alive\", \"thread\" ] itself$rejoin
    receiving refl refl (int_typed _ answer r.1)
    past_copies refl
    returning refl
    leaving [ \"permit\", \"ends\" ] refl ($post)"
  for name in $(grep -oP 'let asked-\K\w+' <<< "$carried"); do text=${text//asked.$name/asked-$name}; done
  echo "$carried$text"
}

# prove_cases PARAMETERS OPTION..
prove_cases() {
  if (($# == 1)); then collect prove_case $1 && return; fi
  local index kind lent
  read -r index kind lent <<< "$2"
  echo "
    cases \"$index\" (${kind}_cases (has options_use refl) ($lent)) do
      case$index ← obtain \"$index\" itself$(prove_cases "${1/maybe_/some_}" "${@:3}" | sed 's/^./  &/')
    case$index ← learn [ \"$index\" ] itself$(prove_cases "${1/maybe_/none_}" "${@:3}")"
}

# prove SUFFIX: the proof of the plain contract, or of the one named io.
prove() {
  local suffix=$1 f=os-linux-$call asked=z.1.0 seen='asked_possible _'
  local pre='have [ "pre" ] [ "arguments", "requires" ] itself
    have [] [ "permit" ] itself'
  if [ -n "$1" ]; then
    asked=z.1.0.0.plain seen='io_asked_possible _ _'
    pre='have [ "pre" ] [ "arguments", "requires", "permit" ] itself'
  fi
  [ -n "$requires" ] || seen='observed_possible _'

  local text="
pub $f$1-by_hand : goals.$f$1
$f$1-by_hand G B x uses _ granted =
  let fact = fact_among G B.callees goals.$f-uses uses in
  let K = known_by G B.callees goals.$f-uses uses in
  let instance builtins = G.runtime.builtins in
  let instance calls = host_calls (fact (of_the_host 6 SupportsSystemCalls) refl) in$( ((slice_count)) && echo "
  let has = use_among G B.callees goals.$f-uses uses in
  let instance slices = slices_used G B.callees goals.$f-uses uses refl in")
  implementing src.$f [] (goal_contract $(if_private private_)contracts.$f$1-contract none B x) K refl refl λ (a, _) τ t lasts suits. do
    let instance calm = entered B t suits
    $pre
    have [ \"arguments\" ] $(list $(each '"%s"' "${!inputs[@]}" _)) itself
    z ← learn [ \"requires\" ] ($seen)
${requires:+    let asked = $asked
}    let partly = is_false B.wanted.is_total (z.1).1$(prove_cases "$rest" "${splits[@]}")"
  sed 's/^./  &/' <<< "$text"
}

wrap() {
  local request="(specs.linux.request \"$call\" $(list "${numbers[@]}") ${sent_as:-$(flattened "${sent[@]}")})"
  local changed=${filled_as:-$(flattened "${buffers[@]}")} passes=refl
  if [ $takes = some ]; then
    require may_pass "specs.linux.may_pass \"$call\" $(list "${numbers[@]}") ≡ true"
    passes=asked.may_pass
  fi

  # io's read and write are written over these two, which therefore say more.
  local limit="λ _$(for _ in "${inputs[@]}"; do printf ' _'; done). call_named \"$call\"" step="Appends $request"
  case $call in
  read) step="AppendsWithin $request (length buffer_2.old)" limit='λ _ number_1 _. call_on "read" number_1' ;;
  write) limit='λ _ number_1 _. call_on "write" number_1' ;;
  esac

  local doc=
  case $call in
  getgid) doc='    /// Returns the calling process'\''s real group ID.
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  getegid) doc='    /// Returns the calling process'\''s effective group ID.
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  getresuid) doc='    /// Writes the calling process'\''s real, effective, and saved user IDs into `buffer_1`, `buffer_2`, and `buffer_3` (4 bytes each).
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  getresgid) doc='    /// Writes the calling process'\''s real, effective, and saved group IDs into `buffer_1`, `buffer_2`, and `buffer_3` (4 bytes each).
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  capget) doc='    /// Reads and updates the Linux capability header in `buffer_1` (8 bytes) and capability data in `buffer_2` (24 bytes); prepare the header before the call.
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  lsm_list_modules) doc='    /// Lists active Linux Security Modules into `buffer_1` (128 bytes) and writes the needed size into `buffer_2` (4 bytes, initially `[128, 0, 0, 0]`); `number_3` is flags.
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  lsm_get_self_attr) doc='    /// Gets the calling thread'\''s LSM attribute `number_1` into `buffer_2` (128 bytes) and writes the size into `buffer_3` (4 bytes, initially `[128, 0, 0, 0]`); `number_4` is flags and `number_5` must be 128.
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  statmount) doc='    /// Reads mount information for the request in `bytes_1` (128 bytes) into `buffer_2` (`number_3` bytes); `number_4` is flags and `number_5` must be 128.
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  listmount) doc='    /// Lists mount IDs for the request in `bytes_1` (128 bytes) into `buffer_2` (`number_3` 8-byte entries); `number_4` is flags and `number_5` must be 128.
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  getgroups) doc='    /// Fills `buffer_2` with up to `number_1` supplementary group IDs, 4 bytes each.
    /// Not supported on Windows; returns `-38` (`ENOSYS`).' ;;
  getpid) doc='    /// Returns the process ID of the calling process.' ;;
  gettid) doc='    /// Returns the thread ID of the calling thread.' ;;
  getppid) doc='    /// Returns the process ID of the parent of the calling process.' ;;
  getpgrp) doc='    /// Returns the process group ID of the calling process.' ;;
  getpgid) doc='    /// Returns the process group ID of process `number_1`, or of the calling process when `number_1` is 0.' ;;
  getsid) doc='    /// Returns the session ID of process `number_1`, or of the calling process when `number_1` is 0.' ;;
  getpriority) doc='    /// Returns the scheduling priority of the process, process group, or real user selected by `number_1` and `number_2`.
    /// On success the kernel returns `20 - nice` (1 to 40), not the nice value itself; `number_2` of 0 means the caller for the selected kind.' ;;
  ioprio_get) doc='    /// Returns the I/O scheduling class and priority of the target selected by `number_1` and `number_2`.
    /// `number_2` of 0 means the calling thread, process, process group, or user for the selected kind.' ;;
  sched_getparam) doc='    /// Reads the scheduling parameters of thread `number_1` into `buffer_2`.
    /// `number_1` of 0 means the calling thread, and `buffer_2` must point to a `sched_param`.' ;;
  sched_getscheduler) doc='    /// Returns the scheduling policy of thread `number_1`, or of the calling thread when `number_1` is 0.' ;;
  esac

  declarations+="

${doc:+$doc
}    #[system_call = \"$call\"]
    pub unsafe fn $call($(joined ', ' "${operands[@]}" "${last_operands[@]}")) -> isize;"
  wrappers+="

#[partial]
#[unconfined]
pub$(if_private '(crate)') $(unsafety)fn $call($(joined ', ' "${inputs[@]}")) -> isize$requires
    ensures { specs.linux.Made $request $changed result }
    panics_only_if { ⊥ }
    spec { λ run. limited_to ($limit) this-clauses run }

    always io { specs.io.Own (specs.linux.$step io.old) io.log }
    ensures io {
        (it : specs.linux.Appends $request io.old io.new)
        × specs.linux.Gave it.call $changed result
    }
{$body
    unsafe { raw::$call($(joined ', ' "${passed[@]}" "${last_passed[@]}")) }
}"

  local names=("${inputs[@]%%:*}") types=("${inputs[@]#*: }") splits=("${options[@]}") clauses=$requires
  proofs+="$(prove '')
$(prove -io)
"
}

sized='(fixed_size|next_u32|next_usize|previous_u32):[0-9]+'
known="takes_u32|takes_usize|(sends|fills)_bytes|sends_string|(fills|updates)_struct:[0-9]+|updates_(entries|size:[0-9]+|room)"
known+="|(sends|fills)_queued|sends_items:$sized|fills_items:$sized:(true|false)"
wrappers= declarations= proofs= skipped=()
while read -r call kind takes rest; do
  if ! [[ "$call $kind $takes" =~ ^[a-z0-9_]+\ [a-z_]+\ (any|some)$ ]]; then
    echo "can't read the signature of $call" >&2
    exit 1
  fi

  if [[ $kind = returns_* && $rest =~ ^(($known)( |$))*$ ]]; then
    # The table's tests refuse a null buffer whose size is passed by pointer.
    rest=$(sed -E 's/sends_items|fills_items\S*false|updates_struct/maybe_&/g; s/maybe_(\S* updates_size)/\1/' <<< "$rest")
    # A tested buffer can't be null either, and an empty set of descriptors does for a null one.
    if has_start; then rest=${rest//maybe_/}; else rest=${rest//maybe_updates_struct:128/updates_struct:128}; fi
    slice_count=$(each %s $rest | grep -vc takes_ || true)
    collect wrap $rest
  elif [[ $kind = returns_* ]]; then
    skipped+=($call)
  fi
done <<< "$calls"

# replace FILE TEXT: keeps what is above the file's mention of this script.
replace() {
  local head=$(sed '/generate-linux.sh wrote/q' "$1")
  local body="$2"
  if [ "$(basename "$1")" = "linux.rt" ]; then
    body=$(python3 -c '
import sys, re
old = open(sys.argv[1]).read()
new = sys.stdin.read()
comments = {}
for m in re.finditer(r"((?:    ///[^\n]*\n)+)    #\[system_call = \"([^\"]+)\"\]", old):
    comments[m.group(2)] = m.group(1)
def repl(m):
    name = m.group(2)
    c = comments.get(name)
    return (m.group(1) or c or "") + f"    #[system_call = \"{name}\"]"
new = re.sub(r"((?:    ///[^\n]*\n)*)    #\[system_call = \"([^\"]+)\"\]", repl, new)
wrap_comments = {}
for m in re.finditer(r"((?:///[^\n]*\n)+)(?:#\[[^\n]*\n)*(?:pub(?:\(crate\))?(?: unsafe)? fn) (\w+)\(", old):
    wrap_comments[m.group(2)] = m.group(1)
def repl_wrap(m):
    name = m.group(2)
    c = wrap_comments.get(name)
    return (c + m.group(0)) if c else m.group(0)
new = re.sub(r"^((?:#\[[^\n]*\n)*(?:pub(?:\(crate\))?(?: unsafe)? fn) (\w+)\()", repl_wrap, new, flags=re.MULTILINE)
sys.stdout.write(new)
' "$1" <<< "$body")
  fi
  printf '%s\n' "$head$body" > "$1"
}

replace src/os/linux.rt "$wrappers

mod raw {${declarations#?}
}${skipped:+

$(fmt -w 110 -p // <<< "// These take a kind of parameter that has no wrapper here: $(joined ', ' "${skipped[@]}").")}"
replace proofs/System/Linux/Wrappers.antt "
mod _ ⦃R : Resources⦄ ⦃S : Setting⦄ where$proofs"
names=$(grep -oP '^ *pub \K[\w-]+-by_hand' proofs/System/Linux/Wrappers.antt)
sed -zi "s/\(Linux.Wrappers {𝓁} use\)[^\n]*\(\n [^\n]*\)*/\1 $(joined ', ' $names)/" proofs/Lib.antt
table=../../tests/programs/linux/unclaimed/proofs/Table.antt
replace $table "
is_current : map (λ (it : String × _). it.0) shapes ≡
$(fmt -w 100 <<< "    $(list $(each '"%s"' $(cut -d ' ' -f 1 <<< "$calls")))")
is_current = refl"
antt fmt proofs/Lib.antt

# The Windows twins are os/linux.rt and intrinsics.rt with bodies for the system calls.
# Write them again from the file just made.
python3 ../../tests/unproved/std_windows/seam/gen.py src
