# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# The cases of variants.sh for `Cell`.

# refuses_impl CRATE TITLE FILE. A type in that file fails its goal about threads.
# `fails` won't do, since it doesn't rebuild the library.
refuses_impl() {
    if build_crate $1 2> "$work/errors"; then
        echo "$1 proves, and shouldn't: $2"
        return 1
    fi

    [[ $(grep -A1 'reads it alike' "$work/errors") == *"$3"* ]] || { cat "$work/errors"; return 1; }
    echo "$1 fails:  $2"
    restore
}

check_cells() {
    local source=cells/src/main.rt moved='let (cell, ()) = thread::join(work, || ());'

    edit $source "$moved" 'let cell = work(); thread::join(|| (), || add(&cell, 0));'
    proves cells 'using a cell from the closure that stays on its thread'

    edit $source "$moved" 'let cell = work(); thread::join(|| add(&cell, 0), || ());'
    fails cells 'using a cell from another thread' Sync

    edit $source 'fn main()' 'pub struct Shared(Cell<u8>); unsafe impl Sync for Shared {} fn main()'
    fails cells 'a false impl of Sync around a cell' 'another thread have a field' Shared

    edit cells/src/token.rt 'Token<T>(Cell<T>)' 'Token<T>(T)'
    fails cells 'a cell that its field makes Sync' Token-threads

    local token=cells/src/token.rt declared='pub struct Token<T>(Cell<T>);'

    edit $token "$declared" 'pub trait Has { type Of; } pub struct Token<T: Has>(T, std::marker::PhantomData<T::Of>);'
    edit $token 'impl<T>' 'impl<T: Has>'
    fails cells 'a cell that an associated type makes Sync' Token-threads

    edit $token "$declared" 'pub trait Any {} impl<T> Any for T {} pub struct Raw<T>(*const T); unsafe impl<T: Any> Send for Raw<T> {} pub struct Token<T>(Raw<T>);'
    fails cells 'a cell that is Send by a trait that every type has' Token-threads

    edit $token "$declared" 'pub struct Token<T>(Cell<T>); unsafe impl<T> Send for Token<Option<T>> {} unsafe impl<T> Send for Token<(T,)> where (T,): Send {}'
    fails cells 'a cell with two impls of Send, the first of them false' Token-threads

    edit $source 'fn main()' 'pub trait Job: Send {} pub struct Inner<T>(T); unsafe impl<T: Job> Send for Inner<T> {} pub struct Middle<T>(Inner<T>); pub struct Outer(Middle<std::rc::Rc<u8>>); unsafe impl Send for Outer {} fn main()'
    fails cells 'a Send whose field asks for a subtrait of Send' 'another thread have a field'

    edit $source 'fn main()' 'pub struct Shared(std::cell::UnsafeCell<std::rc::Rc<u8>>); unsafe impl Sync for Shared {} fn main()'
    fails cells 'a Sync around an UnsafeCell of an Rc' 'another thread have a field'

    edit $source 'fn main()' 'pub struct Inner<T>(*mut T, T); unsafe impl Send for Inner<u8> {} pub struct Outer<T>(Inner<T>); unsafe impl<T> Send for Outer<T> {} fn main()'
    fails cells 'a Send that its field has at only one instance' 'another thread have a field'

    edit $source 'fn main()' 'pub struct Shared(Cell<u8>); pub trait Job: Sync {} impl Job for Shared {} unsafe impl Sync for Shared where Shared: Job {} fn main()'
    fails cells 'a Sync that assumes itself through a subtrait' 'another thread have a field'

    edit $source 'fn main()' 'pub trait Has { type Of: Sync; } pub struct Shared<T>(Cell<T>); unsafe impl<T: Has<Of = Shared<T>>> Sync for Shared<T> {} fn main()'
    fails cells 'a Sync that assumes itself through an associated type' 'another thread have a field'

    edit $source 'fn main()' "pub trait Has { type Of: std::any::Any; } pub trait Makes<X> { type Made<U>: Has<Of = X> where for<'a> &'a Self: Sync; } pub struct Held<T>(T); unsafe impl<T: Makes<u8>> Sync for Held<T> {} fn main()"
    fails cells "a Sync that assumes a generic associated type's own bound" 'another thread have a field'

    edit $source 'fn main()' 'pub fn empty<T>() where Vec<std::rc::Rc<T>>: Send {} fn main()'
    fails cells 'a bound that no rule gives' 'no proof can meet'

    edit $source 'fn main()' 'pub trait Has { type Of: Sync; } pub trait Hides: Has<Of = Cell<u8>> {} pub fn empty<T: Hides>() {} fn main()'
    fails cells 'such a bound behind a supertrait' 'no proof can meet'

    local lent=cells/src/lent.rt

    edit $lent 'pub trait Shares' "pub struct Wrapper(Lent<'static, bool>); unsafe impl Sync for Wrapper {} pub trait Shares"
    fails cells 'a Sync around a generic associated type that is a Cell' 'another thread have a field'

    edit $lent 'pub trait Shares' "pub struct Other<'a, L: Lend>(L::Item<'a>); unsafe impl<'a, L: Lend> Sync for Other<'a, L> where L::Item<'a>: Send {} pub trait Shares"
    fails cells 'a Sync that asks only Send of such a type' 'another thread have a field'

    edit $source 'fn main()' "unsafe extern \"Rattle\" { pub type Linked; } pub struct Holder<'a>(&'a Linked); unsafe impl Send for Holder<'_> {} fn main()"
    fails cells 'a Send around a shared linked type' 'another thread have a field'

    edit $source 'fn main()' 'pub trait Plain {} pub fn empty() where Box<dyn Plain>: Sync {} fn main()'
    fails cells 'such a bound on a dyn' 'no proof can meet'

    edit cells/src/counted.rt 'let (there, here) = thread::join(|| shared(),' 'let sent = Rc::new(true); let (there, here) = thread::join(move || *sent,'
    fails cells 'moving an Rc to another thread' Send

    edit cells/src/counted.rt 'fn knotted()' 'pub struct Sent(Rc<u8>); unsafe impl Send for Sent {} fn knotted()'
    fails cells 'a false impl of Send around an Rc' 'another thread have a field' Sent

    edit $source 'fn main()' 'pub trait Tr { type Item; } pub struct Wrapper<T: Tr>(T::Item); unsafe impl<T: Tr + Send> Send for Wrapper<T> {} fn main()'
    fails cells 'a Send around an associated type' 'another thread have a field'

    edit $source 'fn main()' 'pub struct Wrapper(core::cell::Cell<u8>); unsafe impl Sync for Wrapper {} fn main()'
    fails cells 'a Sync around a Cell' 'another thread have a field'

    edit $source 'fn main()' "pub struct Wrapper<'a, T>(Option<(u8, &'a T)>); unsafe impl<T: Send> Send for Wrapper<'_, T> {} fn main()"
    fails cells 'a Send around a reference, with no Sync' 'another thread have a field'

    edit $source 'fn main()' 'pub struct Inner<A, B>(*mut A, B); pub struct Wrapper<T, U>(Inner<U, T>, Inner<T, U>); unsafe impl<T, U: Send> Send for Wrapper<T, U> {} fn main()'
    fails cells 'a Send that leaves out a parameter beside a pointer' 'another thread have a field'

    # These rebuild a crate of the library, so they come last, and core's after std's.
    edit std/src/rc.rt 'unsafe impl<T, A: Allocator> Owns for Rc<T, A>' 'unsafe impl<T: Send + Sync, A: Allocator + Send> Send for Rc<T, A> {} unsafe impl<T, A: Allocator> Owns for Rc<T, A>'
    refuses_impl std 'an Rc that is Send' src/rc.rt

    edit core/src/cell/plain_cell.rt 'unsafe impl<T: Send> Send' 'unsafe impl<T: Send> Sync for Cell<T> {} unsafe impl<T: Send> Send'
    refuses_impl core 'a Cell that is Sync' src/cell/plain_cell.rt
}
