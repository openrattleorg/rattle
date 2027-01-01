#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# trace_test.sh TRACER PROGRAM LIST..
set -euo pipefail

tracer=$1 program=$2 copy=$TEST_TMPDIR/copy trace=$TEST_TMPDIR/trace

# expect PATTERN..: each has to match a line of the standard input.
expect() {
  local text pattern
  text=$(cat)
  for pattern; do
    grep -qE -- "$pattern" <<< "$text" || { printf '%s\n' "$text" "No line matches $pattern" >&2; exit 1; }
  done
}

# Writing over a copy keeps it executable, even where chmod does nothing.
cp /usr/bin/true "$copy"
"$tracer" instrument "$program" "$copy" "$trace" "${@:3}"
"$program" > "$TEST_TMPDIR/expected"
"$copy" | cmp - "$TEST_TMPDIR/expected"

"$tracer" report "$trace" 100 | expect \
  ' 2 threads' ' 1  main$' ' 3  round$' ' 3  spread$' ' 3  half$' ' 3  triple$' ' 20000  next$' \
  ' 2007  descend$' ' 2007 +2007  descents$' ' 5000 +5000  deepest$' \
  ' 3 +3  laps$' ' 3 +12  fourth$' ' 20000 +200010000  results$' \
  ' [0-9]{2,}\.[0-9]+ +[0-9]+  [a-z]: second leg$' \
  '^ +[0-9.]+ +[0-9]{3,}\.[0-9]+  second leg$' '^ +[0-9.]+ +[0-9]{3,}\.[0-9]+  lasting$'
"$tracer" json "$trace" 0 | expect '"tid":1,"name":"round \[a \\u0022label\\u0022\]"' '"tid":0,"name":"second leg"' \
  '"tid":2,"name":"help \[baton\]".*"cat":"first leg"'

# The other builds may inline the allocator.
[[ $program != *baseline* ]] || "$tracer" report "$trace" 100 | expect ' 1 +1024 +1024 +[0-9]+  allocating$'

# A crash loses nothing.
"$copy" abort > "$TEST_TMPDIR/output" && exit 1
"$tracer" report "$trace" 100 | expect ' 1  dying$'

# The calls of a run have the bytes that it wrote, and its end.
"$tracer" record "$program" "$copy" "$TEST_TMPDIR/calls"
"$copy" | cmp - "$TEST_TMPDIR/expected"
"$tracer" calls "$TEST_TMPDIR/calls" > "$TEST_TMPDIR/lines"
expect ' exit_group\(0\) += \?$' ' \+\+\+ exited with 0 \+\+\+$' < "$TEST_TMPDIR/lines"
printf '%b' "$(sed -nE 's/^.* write\(1, "([^"]*)".*$/\1/p' "$TEST_TMPDIR/lines" | tr -d '\n')" |
  cmp - "$TEST_TMPDIR/expected"
"$tracer" calls "$trace" && exit 1

# A signal ends a call that waits.
"$tracer" record "$(type -P sleep)" "$copy" "$TEST_TMPDIR/calls"
status=0
timeout -k 9 1 "$copy" 60 || status=$?
[[ $status == 124 ]]
# An error that comes after the path was read leaves it in the record.
"$tracer" record "$(type -P cat)" "$copy" "$TEST_TMPDIR/calls"
"$copy" "$TEST_TMPDIR/missing" 2> "$TEST_TMPDIR/output" && exit 1
"$tracer" calls "$TEST_TMPDIR/calls" | expect ' openat\(.*\\x6d\\x69\\x73\\x73\\x69\\x6e\\x67.* = -2$'
# A program keeps the stack that it gives its handlers, also when it starts another one. A bad
# address of such a stack is an error, and a read at an offset shows the offset.
if python=$(type -P python3); then
  "$tracer" record "$python" "$copy" "$TEST_TMPDIR/calls"
  (ulimit -c 0; "$copy" -X faulthandler -c "import faulthandler, os
os.pread(os.open('$program', 0), 4, 77)
faulthandler._stack_overflow()") 2> "$TEST_TMPDIR/output" && exit 1
  expect '^Fatal Python error: Segmentation fault' < "$TEST_TMPDIR/output"
  # (the status of a program inside of a condition would be lost)
  said=$(timeout -k 9 60 "$copy" -X faulthandler -c "import ctypes, os
print(os.waitpid(os.posix_spawn('/bin/true', ['true'], {}), 0)[1])
libc = ctypes.CDLL(None, use_errno=True)
for new, old in [(8, None), (None, 8)]:
    print(libc.sigaltstack(*map(ctypes.c_void_p, (new, old))), ctypes.get_errno())")
  [[ $said == $'0\n-1 14\n-1 14' ]]
  # A new stack for the handlers counts at once, and the old one may go. A child process that
  # shares the memory starts with the flags of its maker: the code sets or clears the carry flag,
  # calls clone with CLONE_VM and SIGCHLD, and the child exits with the flag.
  said=$(timeout -k 9 60 "$copy" -c "import ctypes, mmap, os
libc = ctypes.CDLL(None, use_errno=True)
class Stack(ctypes.Structure):
    _fields_ = [('at', ctypes.c_void_p), ('flags', ctypes.c_int), ('bytes', ctypes.c_size_t)]
def change(at, flags, size):
    old = Stack()
    libc.sigaltstack(ctypes.byref(Stack(at, flags, size)), None)
    libc.sigaltstack(None, ctypes.byref(old))
    print(old.flags, old.bytes)
libc.mmap.restype = ctypes.c_void_p
def pages(size, prot):
    none = ctypes.c_void_p(None)
    return libc.mmap(none, ctypes.c_size_t(size), prot, 0x22, -1, ctypes.c_long(0))
def give_back(at, size):
    print(libc.munmap(ctypes.c_void_p(at), ctypes.c_size_t(size)))
small, large = pages(65536, 3), pages(131072, 3)
change(small, 0, 65536)
change(large, 0, 131072)
give_back(small, 65536)
change(None, 2, 0)
give_back(large, 131072)
for carry in ['f9', 'f8']:
    code = bytes.fromhex(carry + 'b838000000bf110100000f050f92c185c0750a0fb6f9b83c0000000f05c3')
    at = pages(4096, 7)
    ctypes.memmove(at, code, len(code))
    child = ctypes.CFUNCTYPE(ctypes.c_long, ctypes.c_long, ctypes.c_void_p)(at)(0, pages(65536, 3) + 65536)
    print(os.waitpid(child, 0)[1])")
  [[ $said == $'0 65536\n0 131072\n0\n2 0\n0\n256\n0' ]]
  # The new stack may be memory that the program runs on already: Linux takes it, and refuses the
  # next change. The code makes the same call twice, and gives 256 times the first result, plus the
  # second one.
  said=$(timeout -k 9 60 "$copy" -c "import ctypes
code = bytes.fromhex('4883ec18' '488d842400e0ffff' '48890424' 'c744240800000000' '48c744241000000100' '4889e7' '31f6'
                     'b8830000000f05' '4989c0' 'b8830000000f05' '49c1e008' '4c01c0' '4883c418' 'c3')
libc = ctypes.CDLL(None)
libc.mmap.restype = ctypes.c_void_p
at = libc.mmap(None, ctypes.c_size_t(4096), 7, 0x22, -1, ctypes.c_long(0))
ctypes.memmove(at, code, len(code))
print(ctypes.CFUNCTYPE(ctypes.c_long)(at)())")
  [[ $said == -1 ]]
  # Linux takes the low 32 bits of a number, so the last call here is a close.
  "$copy" -c "import ctypes, os
os.pread(os.open('$program', 0), 4, 77)
ctypes.CDLL(None).syscall(ctypes.c_long(2**32 + 3), ctypes.c_long(777777))"
  "$tracer" calls "$TEST_TMPDIR/calls" | expect ' pread64\(.*, 4, 77\) = 4$' ' close\(777777\) = -9$'
fi
"$tracer" record "$trace" "$copy" "$TEST_TMPDIR/calls" && exit 1

"$tracer" report "$program" && exit 1
"$tracer" instrument "$trace" "$copy" "$trace" && exit 1
exit 0
