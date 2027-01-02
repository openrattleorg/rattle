// Modified by Anthropic, 2026-12-14

//! A `Vec`'s spare room, with no contract yet. A program that reaches this gets no verdict.

use core::mem::MaybeUninit;
use core::slice;
use crate::alloc::Allocator;
use crate::vec::Vec;

impl<T, A: Allocator> Vec<T, A> {
    pub fn spare_capacity_mut(&mut self) -> &mut [MaybeUninit<T>] {
        let start = self.header.buffer.as_ptr().wrapping_add(self.len());
        unsafe { slice::from_raw_parts_mut(start as *mut MaybeUninit<T>, self.capacity() - self.len()) }
    }
}
