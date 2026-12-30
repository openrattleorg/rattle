#!/usr/bin/env python3
"""Run ARM64 engine regressions through the installed Rattle driver, without a network."""
from pathlib import Path
import argparse
import ctypes
import os
import signal
import socket
import subprocess as sp
import tempfile

TESTS = Path(__file__).resolve().parent / 'tests'

# Programs that Bazel runs on x86-64, so that both backends agree.
SHARED = TESTS.parents[2] / 'tests'
DEPTH = SHARED / 'config/type_depth.rt'
# How a program ends when it panics, and when a type in it is too deep or its stack is full.
PANIC = -signal.SIGILL
OVERFLOW = -signal.SIGTRAP

# Programs with the real library, and their exit codes. The comment at the top of each says what it checks.
PROGRAMS = {
    'remainder/src/main.rt': 55,
    'sockets/src/main.rt': 42,
    'network/src/main.rt': 42,
    'thread_stack/src/main.rt': 42,
    'casts/src/main.rt': 55,
    'casts/src/rust.rt': 55,
    # Panics.
    SHARED / 'dialect/panics/add.rt': PANIC,
    # Polls a future that has finished.
    SHARED / 'dialect/polls/src/main.rt': PANIC,
    # Recurses deeply in a thread, on a stack of the usual size and on one that it asks for.
    SHARED / 'config/in_thread.rt': 0,
    SHARED / 'config/own_sizes.rt': 0,
    # Prints to a pipe with no reader, which is an error and not the end of the program.
    SHARED / 'library/formatting/failed_print.rt': PANIC,
    # Reads and writes lists of buffers, also empty ones.
    SHARED / 'buffer_lists/src/main.rt': 0,
    # What `cfg` says about the target.
    'target_cfg/src/main.rt': 111,
}

# An unproved build's `as` keeps the low bits, as in Rust, through these items of `core` (#943). The minimal
# fixture cores predate that, so each gets them here.
CASTS = '''
#[intrinsic = "truncating_cast"]
#[lang = "truncating_cast"]
pub fn truncating_cast<From, To>(value: From) -> To;
#[intrinsic = "rounding_cast"]
#[lang = "rounding_cast"]
pub fn rounding_cast<From, To>(value: From) -> To;
#[intrinsic = "saturating_cast"]
#[lang = "saturating_cast"]
pub fn saturating_cast<From, To>(value: From) -> To;
#[lang = "float_cast"]
pub trait FloatCast<To> {
    fn cast(self) -> To;
}
impl FloatCast<f32> for f32 {
    fn cast(self) -> f32 { self }
}
impl FloatCast<f64> for f32 {
    fn cast(self) -> f64 { rounding_cast(self) }
}
impl FloatCast<f32> for f64 {
    fn cast(self) -> f32 { rounding_cast(self) }
}
impl FloatCast<f64> for f64 {
    fn cast(self) -> f64 { self }
}
'''


def private_io_test(source):
    # Use a private file. The bundled test writes to a fixed name under /tmp.
    data = source.read_text().replace('struct Big {', '#[derive(Drop)]\nstruct Big {')
    marker = 'let path: [u8; 27] = ['
    start = data.index(marker) + len(marker)
    end = data.index('];', start)
    name = b'rattle_codegen_scratch.tmp\0'
    assert len(name) == 27
    return data[:start] + ', '.join(map(str, name)) + data[end:]


def check(compiler, folder, suite, args, expected, stdout):
    lib = TESTS / ('features' if suite == 'registers' else suite)
    main = lib / 'app/src/main.rt'
    if suite == 'features':
        code = private_io_test(main)
        main = folder / 'main.rt'
        main.write_text(code)
    if suite == 'registers':
        main = TESTS / 'registers/main.rt'
    core = lib / 'core/src/lib.rt'
    # These minimal fixtures originally targeted the older stage-0 frontend.
    text = core.read_text().replace(
        'spawn_thread(entry: fn(*mut u8), arg: *mut u8, stack: usize)',
        'spawn_thread<T>(entry: unsafe fn(*mut T), arg: *mut T, stack: u64)')
    # Declaring the prelude makes the crate `core`, which alone may declare an intrinsic.
    prelude = 'pub mod prelude {}' if suite == 'smoke' else 'pub mod prelude { pub use crate::Drop; }'
    core = folder / 'core.rt'
    core.write_text(f'#[lang = "prelude"] {prelude}\n' + text + CASTS)
    binary = folder / suite
    sp.run([compiler, 'build', '--unproved', '--target', 'arm64-macos', *args,
            '--crate-name', 'app', '--output', binary, '--library-crates', 'core,std',
            f'core={core}', f'std={lib}/std/src/lib.rt,core',
            f'app={main},core,std'], cwd=folder, check=True, timeout=90)
    sp.run(['codesign', '--verify', binary], cwd=folder, check=True)
    run = sp.run([binary], cwd=folder, capture_output=True, timeout=30)
    if (run.returncode, run.stdout) != (expected, stdout):
        raise SystemExit(f'{suite} {args}: exit={run.returncode}, {run.stdout!r}, {run.stderr!r}')
    print(f'{suite} {args[0]} OK', flush=True)


def build(compiler, folder, source, *args):
    """Builds a program with the real library, and gives the compiler's run and the program's path."""
    lib = TESTS.parents[2] / 'library'
    crates = {'core': '', 'os': ',core', 'global': ',core', 'access': ',core,os',
              'alloc': ',core,global', 'heap': ',core,os,access,alloc',
              'std': ',core,os,access,heap,global,alloc'}
    binary = folder / 'app'
    binary.unlink(missing_ok=True)
    built = sp.run([compiler, 'build', '--unproved', *args,
                    '--crate-name', 'app', '--output', binary, '--library-crates', ','.join(crates),
                    *(f'{name}={lib}/{name}/src/lib.rt{uses}' for name, uses in crates.items()),
                    f'app={TESTS / source},core,os,std'], cwd=folder, capture_output=True, text=True, timeout=90)
    return built, binary


def name_of(source):
    return source.relative_to(SHARED) if isinstance(source, Path) else source


def check_program(compiler, folder, args, source, expected, *arguments):
    """A program whose exit code is `expected` with these arguments. Its input is its own source."""
    built, binary = build(compiler, folder, source, '--target', 'arm64-macos', *args)
    if built.returncode != 0:
        raise SystemExit(f'{source} {args} is not built: {built.stderr}')
    with open(TESTS / source, 'rb') as text:
        run = sp.run([binary, *arguments], cwd=folder, stdin=text, capture_output=True, timeout=30)
    if run.returncode != expected:
        raise SystemExit(f'{source} {args} {arguments}: exit={run.returncode}, not {expected}, {run.stderr!r}')
    print(f'{name_of(source)} {args[0]} OK', flush=True)


def check_extremes(compiler, folder, args):
    """The operators `min` and `max` of floats, which only a library crate can name."""
    core = TESTS.parents[2] / 'library/core/src/lib.rt'
    tests = TESTS / 'extremes'
    binary = folder / 'extremes'
    sp.run([compiler, 'build', '--unproved', '--target', 'arm64-macos', *args,
            '--crate-name', 'app', '--output', binary, '--library-crates', 'core,std',
            f'core={core}', f'std={tests}/std/src/lib.rt,core',
            f'app={tests}/app/src/main.rt,core,std'], cwd=folder, check=True, timeout=90)
    run = sp.run([binary], cwd=folder, capture_output=True, timeout=30)
    if run.returncode != 55:
        raise SystemExit(f'extremes {args}: check {run.returncode} failed, {run.stderr!r}')
    print(f'extremes {args[0]} OK', flush=True)


def closes_on_exec(process, descriptor):
    """What macOS says about another process's pipe (6) or socket (3), or None. `lsof` doesn't show it for a pipe."""
    system, info = ctypes.CDLL('/usr/lib/libproc.dylib'), (ctypes.c_uint32 * 512)()
    for kind in (6, 3):
        if system.proc_pidfdinfo(process, descriptor, kind, info, ctypes.sizeof(info)) > 0:
            return bool(info[1] & 2)  # fi_status, PROC_FP_CLEXEC
    return None


def check_descriptors(compiler, folder, args):
    """Whether pipes, socket pairs and accepted sockets are closed on exec."""
    source = 'descriptors/src/main.rt'
    built, binary = build(compiler, folder, source, '--target', 'arm64-macos', *args)
    if built.returncode != 0:
        raise SystemExit(f'{source} {args} is not built: {built.stderr}')
    with sp.Popen([binary], cwd=folder, stdin=sp.PIPE, stdout=sp.PIPE) as run:
        closed, kept = ([closes_on_exec(run.pid, int(number)) for number in run.stdout.readline().split()]
                        for _ in range(2))
        run.stdin.close()
        try:
            status = run.wait(timeout=10)
        except sp.TimeoutExpired:
            run.kill()
            status = 'a read of an empty pipe or socket waits'
    if (status, closed, kept) != (0, [True] * 7, [False] * 4):
        raise SystemExit(f'{source} {args}: status {status}, closed {closed}, kept {kept}')
    print(f'{source} {args[0]} OK', flush=True)


def check_many_threads(compiler, folder, args):
    """The system frees a thread's stack when the thread ends. What is left of one is at least a page of 16 KiB."""
    source = 'many_threads/src/main.rt'
    built, binary = build(compiler, folder, source, '--target', 'arm64-macos', *args)
    if built.returncode != 0:
        raise SystemExit(f'{source} {args} is not built: {built.stderr}')
    _, status, used = os.wait4(sp.Popen([binary], cwd=folder).pid, 0)
    if status != 0 or used.ru_maxrss > 32 << 20:
        raise SystemExit(f'{source} {args}: status {status}, {used.ru_maxrss} bytes')
    print(f'{source} {args[0]} OK', flush=True)


def check_system_calls(compiler, folder, args):
    """What becomes of a system call: it is made, or `std` goes on without it, or the program is refused."""
    (folder / 'original').write_text('twelve bytes')
    link = folder / 'link'
    link.unlink(missing_ok=True)
    link.symlink_to('original')
    # It also has a function that makes a refused call, but that `main` can't reach.
    check_program(compiler, folder, args, 'system_calls/src/main.rt', 55)

    mac = {'epoll_create1': 'macOS has nothing like it', 'getrusage': "the compiler can't translate it for macOS yet"}
    linux = {'getrusage': "the compiler can't translate it for Linux on ARM64 yet"}
    for target, system, calls in (('arm64-macos', 'macOS', mac), ('aarch64-linux', 'Linux on ARM64', linux)):
        built, binary = build(compiler, folder, 'system_calls/src/refused.rt', '--target', target, *args)
        lines = [f"error: the program can reach system calls that it can't make on {system}:",
                 *(f'  `{call}`: {reason}' for call, reason in calls.items())]
        if built.returncode == 0 or sorted(built.stderr.splitlines()) != sorted(lines) or binary.exists():
            raise SystemExit(f'refused calls {target} {args}: exit={built.returncode}, {built.stderr!r}')
        print(f'refused calls {target} {args[0]} OK', flush=True)


def check_no_follow(compiler, folder, args):
    """Rattle passes x86-64 Linux's numbers on macOS too: O_NOFOLLOW (0x20000) opens a file and refuses a symlink."""
    source, file, link = (folder / name for name in ('no_follow.rt', 'no_follow.file', 'no_follow.link'))
    source.write_text('''#![dialect(Rust)]
use std::os::unix::fs::OpenOptionsExt;
fn main() -> std::process::ExitCode {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    let mut options = std::fs::OpenOptions::new();
    options.write(true).custom_flags(0x20000);
    let opened = |path: &String| options.open(path).is_ok();
    std::process::ExitCode::from(if opened(&paths[0]) { 1 } else { 0 } + if opened(&paths[1]) { 2 } else { 0 })
}
''')
    file.write_text('x')
    link.unlink(missing_ok=True)
    link.symlink_to(file)
    check_program(compiler, folder, args, str(source), 1, file, link)


def check_generator(compiler, folder, args):
    """A program that needs code which the generator can't make is refused, and not built with something else there."""
    # This one has such code too, but `main` can't reach it.
    check_program(compiler, folder, args, 'generator/src/main.rt', 55)
    # A type that is too deep isn't refused: the program aborts if it gets there. tests/config/BUILD.bazel
    # runs the same cases on x86-64, so that the backends agree on the depth.
    for what in ('type', 'argument', 'witness'):
        check_program(compiler, folder, args, DEPTH, 0, what)
        check_program(compiler, folder, args, DEPTH, OVERFLOW, what, 'past')
    needs = "error: the program needs {}, which the compiler can't make for ARM64 yet"
    refused = {'upcast.rt': needs.format('the type that a `dyn` value hides'),
               'generic_method.rt': needs.format('the generic methods of a `dyn` value'),
               'many_copies.rt': 'error: the program uses one generic function with more than 65536 sets of types, '
                                 'and the compiler makes a copy for each on ARM64; a function that calls itself with '
                                 'types made from its own type parameters can cause this'}
    for source, error in refused.items():
        for target in ('arm64-macos', 'aarch64-linux'):
            built, binary = build(compiler, folder, f'generator/src/{source}', '--target', target, *args)
            if built.returncode == 0 or built.stderr.strip() != error or binary.exists():
                raise SystemExit(f'{source} {target} {args}: exit={built.returncode}, {built.stderr!r}')
            print(f'{source} {target} {args[0]} refused OK', flush=True)


def check_debug_info(compiler, folder):
    """The ARM64 backend writes no line tables, so `-g` has to fail and not be ignored."""
    source = folder / 'debug_info.rt'
    source.write_text('fn main() {}\n')
    for target in ('arm64-macos', 'aarch64-linux'):
        for args in ([], ['--baseline'], ['-O3'], ['--incremental']):
            binary = folder / 'debug_info'
            run = sp.run([compiler, 'build', '--unproved', '-g', '--target', target, *args, '--crate-name', 'app',
                          '--output', binary, f'app={source}'], cwd=folder, capture_output=True, text=True,
                         stdin=sp.DEVNULL, timeout=30)
            if run.returncode == 0 or 'the ARM64 backend writes no line tables' not in run.stderr or binary.exists():
                raise SystemExit(f'-g {target} {args}: exit={run.returncode}, {run.stderr!r}')
        print(f'-g {target} refused OK', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    compiler = parser.parse_args().compiler.resolve()
    with tempfile.TemporaryDirectory() as temp:
        check_debug_info(compiler, Path(temp))
        for args in (['--baseline'], ['-O3', '--whole-program', '--no-fallback']):
            check(compiler, Path(temp), 'smoke', args, 55, b'Hello from native Rattle ARM64 on macOS!\n')
            check(compiler, Path(temp), 'features', args, 0, b'ALL 7 SUITES PASSED OK!\n')
            check(compiler, Path(temp), 'registers', args, 0, b'')
            for source, expected in PROGRAMS.items():
                check_program(compiler, Path(temp), args, source, expected)
            check_extremes(compiler, Path(temp), args)
            check_program(compiler, Path(temp), args, 'multicast/src/main.rt', 42,
                          str(socket.if_nametoindex('lo0')))
            check_descriptors(compiler, Path(temp), args)
            check_many_threads(compiler, Path(temp), args)
            check_system_calls(compiler, Path(temp), args)
            check_no_follow(compiler, Path(temp), args)
            check_generator(compiler, Path(temp), args)


if __name__ == '__main__':
    main()
