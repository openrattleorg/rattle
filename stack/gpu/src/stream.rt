//! A queue of copies and launches that the device runs in order while the host goes on, and events that time them.

use crate::driver::Handle;
use crate::{result, Buffer, Element, Error, Gpu, Module, Pinned};
use gpu_core::{Arg, Launch};
use std::marker::PhantomData;

pub struct Stream<'g> {
    gpu: &'g Gpu,
    handle: Handle,
}

/// What may be put on a stream inside `Stream::scope`. All that it borrows stays borrowed until the stream is done, as
/// with `std::thread::scope`.
pub struct Scope<'scope, 'env: 'scope> {
    stream: &'scope Stream<'scope>,
    borrows: PhantomData<&'env mut &'env ()>,
}

/// Waits when it goes, so a panic in a scope still waits for the device.
struct Wait<'a, 'g>(&'a Stream<'g>);

impl Drop for Wait<'_, '_> {
    fn drop(&mut self) {
        // A stream that can't be waited for has failed, and runs nothing more. `scope` reports it too.
        let _ = self.0.synchronize();
    }
}

impl Stream<'_> {
    /// Waits for all that is on the stream.
    pub fn synchronize(&self) -> Result<(), Error> {
        self.gpu.enter()?;
        // SAFETY: the stream is live.
        result("cuStreamSynchronize", unsafe { (self.gpu.api.stream_synchronize)(self.handle) })
    }

    /// Runs `work`, which puts copies and launches on the stream, and returns once they are all done.
    pub fn scope<'env, R>(
        &'env self,
        work: impl for<'scope> FnOnce(&'scope Scope<'scope, 'env>) -> Result<R, Error>,
    ) -> Result<R, Error> {
        let scope = Scope { stream: self, borrows: PhantomData };
        let wait = Wait(self);
        let done = work(&scope);
        std::mem::forget(wait);
        self.synchronize()?;
        done
    }

    /// Marks this point of the stream: the event happens when the device gets there.
    pub fn record(&self, event: &Event<'_>) -> Result<(), Error> {
        if !std::ptr::eq(event.gpu.context, self.gpu.context) {
            return Err(Error::Driver { call: "cuEventRecord", code: 1 });
        }
        self.gpu.enter()?;
        // SAFETY: the event and the stream are live, and belong to the same GPU.
        result("cuEventRecord", unsafe { (self.gpu.api.event_record)(event.handle, self.handle) })
    }
}

impl<'scope, 'env> Scope<'scope, 'env> {
    /// Copies to the device, after what is already on the stream.
    pub fn write<T: Element>(&self, to: &'env Buffer<'_, T>, from: &'env Pinned<'_, T>) -> Result<(), Error> {
        if !std::ptr::eq(to.gpu.context, self.stream.gpu.context)
            || !std::ptr::eq(from.gpu.context, self.stream.gpu.context)
        {
            return Err(Error::Driver { call: "cuMemcpyHtoDAsync_v2", code: 1 });
        }
        let size = to.matching(from.len())?;
        self.stream.gpu.enter()?;
        if size == 0 {
            return Ok(());
        }
        // SAFETY: both have `size` bytes, stay borrowed until the scope has waited, and the host's pages are pinned.
        let code = unsafe {
            (self.stream.gpu.api.copy_to_device_later)(to.address, from.as_ptr().cast(), size, self.stream.handle)
        };
        result("cuMemcpyHtoDAsync_v2", code)
    }

    /// Copies to the host, after what is already on the stream.
    pub fn read<T: Element>(&self, from: &'env Buffer<'_, T>, to: &'env mut Pinned<'_, T>) -> Result<(), Error> {
        if !std::ptr::eq(from.gpu.context, self.stream.gpu.context)
            || !std::ptr::eq(to.gpu.context, self.stream.gpu.context)
        {
            return Err(Error::Driver { call: "cuMemcpyDtoHAsync_v2", code: 1 });
        }
        let size = from.matching(to.len())?;
        self.stream.gpu.enter()?;
        if size == 0 {
            return Ok(());
        }
        // SAFETY: as above, and `to` is borrowed mutably until the scope has waited.
        let code = unsafe {
            (self.stream.gpu.api.copy_to_host_later)(to.as_mut_ptr().cast(), from.address, size, self.stream.handle)
        };
        result("cuMemcpyDtoHAsync_v2", code)
    }

    /// Launches a kernel, after what is already on the stream.
    ///
    /// # Safety
    ///
    /// As `Module::launch`. The buffers whose addresses are among the arguments also have to live until the scope
    /// ends.
    pub unsafe fn launch(
        &self,
        module: &'env Module<'_>,
        kernel: &str,
        launch: &Launch,
        arguments: &[Arg],
    ) -> Result<(), Error> {
        if !std::ptr::eq(module.gpu.context, self.stream.gpu.context) {
            return Err(Error::Driver { call: "cuLaunchKernel", code: 1 });
        }
        // SAFETY: as the caller says.
        unsafe { module.start(kernel, launch, arguments, self.stream.handle) }
    }
}

impl Drop for Stream<'_> {
    fn drop(&mut self) {
        if self.gpu.enter().is_ok() {
            // SAFETY: the stream was created once, and no scope of it is left.
            unsafe { (self.gpu.api.stream_destroy)(self.handle) };
        }
    }
}

pub struct Event<'g> {
    gpu: &'g Gpu,
    handle: Handle,
}

impl Event<'_> {
    /// Waits until the event has happened.
    pub fn synchronize(&self) -> Result<(), Error> {
        self.gpu.enter()?;
        // SAFETY: the event is live.
        result("cuEventSynchronize", unsafe { (self.gpu.api.event_synchronize)(self.handle) })
    }

    /// The milliseconds from `earlier` to this one. Both have to have been recorded, and to have happened.
    pub fn since(&self, earlier: &Event<'_>) -> Result<f32, Error> {
        if !std::ptr::eq(earlier.gpu.context, self.gpu.context) {
            return Err(Error::Driver { call: "cuEventElapsedTime", code: 1 });
        }
        self.gpu.enter()?;
        let mut milliseconds = 0.0;
        // SAFETY: the events are live, and the driver refuses those that haven't happened.
        let code = unsafe { (self.gpu.api.event_elapsed)(&mut milliseconds, earlier.handle, self.handle) };
        result("cuEventElapsedTime", code)?;
        Ok(milliseconds)
    }
}

impl Drop for Event<'_> {
    fn drop(&mut self) {
        if self.gpu.enter().is_ok() {
            // SAFETY: the event was created once.
            unsafe { (self.gpu.api.event_destroy)(self.handle) };
        }
    }
}

impl Gpu {
    pub fn stream(&self) -> Result<Stream<'_>, Error> {
        self.enter()?;
        let mut handle = std::ptr::null_mut();
        // SAFETY: the pointer leads to a handle.
        result("cuStreamCreate", unsafe { (self.api.stream_create)(&mut handle, 0) })?;
        Ok(Stream { gpu: self, handle })
    }

    pub fn event(&self) -> Result<Event<'_>, Error> {
        self.enter()?;
        let mut handle = std::ptr::null_mut();
        // SAFETY: the pointer leads to a handle.
        result("cuEventCreate", unsafe { (self.api.event_create)(&mut handle, 0) })?;
        Ok(Event { gpu: self, handle })
    }
}
