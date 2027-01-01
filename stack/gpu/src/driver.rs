//! The calls of NVIDIA's driver, loaded when a program asks for a GPU, so that a program that has this crate starts on
//! a machine with no driver. **Each declaration here is taken from `cuda.h` and trusted**, as is the driver.

use crate::Error;
use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Handle = *mut c_void;
/// An address in the device's memory.
pub type Address = u64;

#[cfg(windows)]
mod platform {
    use std::ffi::{c_char, c_void};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    /// The driver's installer puts it there, and nowhere else is searched, so a file of this name beside the program
    /// isn't loaded.
    const SYSTEM32: u32 = 0x800;

    pub fn open() -> Option<*mut c_void> {
        let name: Vec<u16> = "nvcuda.dll\0".encode_utf16().collect();
        // SAFETY: the name ends in 0, and the other arguments are as the function's page asks.
        let library = unsafe { LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), SYSTEM32) };
        (!library.is_null()).then_some(library)
    }

    /// # Safety
    ///
    /// `library` is from `open`, and `name` ends in 0.
    pub unsafe fn symbol(library: *mut c_void, name: &str) -> *mut c_void {
        // SAFETY: as the caller says.
        unsafe { GetProcAddress(library, name.as_ptr().cast()) }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::ffi::{c_char, c_int, c_void};

    // Rattle links libdl into the host image. rustc takes the library name here.
    #[cfg_attr(not(target_env = ""), link(name = "dl"))]
    unsafe extern "C" {
        pub(super) fn dlclose(library: *mut c_void) -> c_int;
        fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    const RTLD_NOW: c_int = 2;

    pub fn open() -> Option<*mut c_void> {
        open_named(c"libcuda.so.1")
    }

    pub(super) fn open_named(name: &std::ffi::CStr) -> Option<*mut c_void> {
        // SAFETY: the name ends in 0.
        let library = unsafe { dlopen(name.as_ptr(), RTLD_NOW) };
        (!library.is_null()).then_some(library)
    }

    /// # Safety
    ///
    /// `library` is from `open` or `open_named`, and `name` ends in 0.
    pub unsafe fn symbol(library: *mut c_void, name: &str) -> *mut c_void {
        // SAFETY: as the caller says.
        unsafe { dlsym(library, name.as_ptr().cast()) }
    }
}

/// There is no CUDA driver for the other systems.
#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use std::ffi::c_void;

    pub fn open() -> Option<*mut c_void> {
        None
    }

    /// # Safety
    ///
    /// Nothing: `open` gives no library.
    pub unsafe fn symbol(_library: *mut c_void, _name: &str) -> *mut c_void {
        std::ptr::null_mut()
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Vendor {
    Blas,
    Dnn,
}

impl Vendor {
    pub(super) fn open(self, open: fn(&std::ffi::CStr) -> Option<Handle>) -> Result<Handle, Error> {
        match self {
            Self::Blas => open(c"libcublas.so.13").or_else(|| open(c"libcublas.so.12")).ok_or(Error::NoBlas),
            Self::Dnn => open(c"libcudnn.so.9").ok_or(Error::NoDnn),
        }
    }
}

/// One reference to an optional Linux GPU library.
pub(crate) struct Library {
    vendor: Vendor,
    /// From `open_named`, or null in a stub.
    library: Handle,
    find: unsafe fn(Handle, &str) -> Handle,
}

/// # Safety
///
/// `library` is from `open_named`.
unsafe fn find(library: Handle, name: &str) -> Handle {
    // SAFETY: as the caller says, and the name ends in 0.
    unsafe { platform::symbol(library, &format!("{name}\0")) }
}

impl Library {
    pub fn open(vendor: Vendor) -> Result<Self, Error> {
        #[cfg(target_os = "linux")]
        let library = vendor.open(platform::open_named)?;
        #[cfg(not(target_os = "linux"))]
        let library = vendor.open(|_| None)?;
        Ok(Self { vendor, library, find })
    }

    #[cfg(test)]
    /// Each non-null address must point to a function with that vendor export's ABI.
    pub unsafe fn stub(vendor: Vendor, find: unsafe fn(Handle, &str) -> Handle) -> Self {
        Self { vendor, library: std::ptr::null_mut(), find }
    }

    pub fn symbol(&self, name: &'static str) -> Result<Handle, Error> {
        // SAFETY: the library is live, or null for a stub, which doesn't use it.
        let address = unsafe { (self.find)(self.library, name) };
        if address.is_null() {
            return Err(match self.vendor {
                Vendor::Blas => Error::BlasSymbol(name),
                Vendor::Dnn => Error::DnnSymbol(name),
            });
        }
        Ok(address)
    }
}

#[cfg(target_os = "linux")]
impl Drop for Library {
    fn drop(&mut self) {
        if !self.library.is_null() {
            // SAFETY: this is the one reference returned by open_named.
            unsafe { platform::dlclose(self.library) };
        }
    }
}

macro_rules! api {
    ($($field:ident = $symbol:literal ($($argument:ty),*);)*) => {
        pub struct Api {
            $(pub $field: unsafe extern "system" fn($($argument),*) -> c_int,)*
        }

        impl Api {
            // Keep the test driver's signatures in step with the real ones.
            #[cfg(test)]
            pub fn stub() -> Api {
                $(unsafe extern "system" fn $field($(_: $argument),*) -> c_int {
                    crate::tests::driver_status($symbol)
                })*
                Api { $($field,)* }
            }

            /// The driver's functions. The library stays loaded until the process ends, so they stay good.
            pub fn load() -> Result<Api, Error> {
                let library = platform::open().ok_or(Error::NoDriver)?;
                Ok(Api {
                    $($field: {
                        // SAFETY: the library is from `open`, and the name ends in 0.
                        let symbol = unsafe { platform::symbol(library, concat!($symbol, "\0")) };
                        if symbol.is_null() {
                            return Err(Error::OldDriver($symbol));
                        }
                        // SAFETY: `cuda.h` declares the function of this name with these types.
                        unsafe { std::mem::transmute::<*mut c_void, unsafe extern "system" fn($($argument),*) -> c_int>(symbol) }
                    },)*
                })
            }
        }
    };
}

api! {
    init = "cuInit"(c_uint);
    device_get = "cuDeviceGet"(*mut c_int, c_int);
    device_get_name = "cuDeviceGetName"(*mut c_char, c_int, c_int);
    context_retain = "cuDevicePrimaryCtxRetain"(*mut Handle, c_int);
    context_release = "cuDevicePrimaryCtxRelease_v2"(c_int);
    context_set_current = "cuCtxSetCurrent"(Handle);
    context_synchronize = "cuCtxSynchronize"();
    module_load = "cuModuleLoadDataEx"(*mut Handle, *const c_void, c_uint, *mut c_int, *mut *mut c_void);
    module_unload = "cuModuleUnload"(Handle);
    module_get_function = "cuModuleGetFunction"(*mut Handle, Handle, *const c_char);
    memory_allocate = "cuMemAlloc_v2"(*mut Address, usize);
    memory_free = "cuMemFree_v2"(Address);
    host_allocate = "cuMemHostAlloc"(*mut *mut c_void, usize, c_uint);
    host_free = "cuMemFreeHost"(*mut c_void);
    copy_to_device = "cuMemcpyHtoD_v2"(Address, *const c_void, usize);
    copy_to_host = "cuMemcpyDtoH_v2"(*mut c_void, Address, usize);
    copy_to_device_later = "cuMemcpyHtoDAsync_v2"(Address, *const c_void, usize, Handle);
    copy_to_host_later = "cuMemcpyDtoHAsync_v2"(*mut c_void, Address, usize, Handle);
    stream_create = "cuStreamCreate"(*mut Handle, c_uint);
    stream_synchronize = "cuStreamSynchronize"(Handle);
    stream_destroy = "cuStreamDestroy_v2"(Handle);
    event_create = "cuEventCreate"(*mut Handle, c_uint);
    event_record = "cuEventRecord"(Handle, Handle);
    event_synchronize = "cuEventSynchronize"(Handle);
    event_elapsed = "cuEventElapsedTime"(*mut f32, Handle, Handle);
    event_destroy = "cuEventDestroy_v2"(Handle);
    launch = "cuLaunchKernel"(
        Handle, c_uint, c_uint, c_uint, c_uint, c_uint, c_uint, c_uint, Handle, *mut *mut c_void, *mut *mut c_void
    );
}
