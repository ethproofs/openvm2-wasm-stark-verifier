// Stub implementation of libloading for WASM compatibility
// Dynamic library loading is not available on WASM, so we provide stub types
// that will compile but panic if actually used at runtime.

pub mod changelog {}
pub mod os {}

mod error;
pub use self::error::Error;

use std::ffi::{OsStr, OsString};
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::fmt;
use std::marker::PhantomData;

/// Converts a library name to a filename generally appropriate for use on the system.
pub fn library_filename<S: AsRef<OsStr>>(name: S) -> OsString {
    let name = name.as_ref();
    let mut string = OsString::with_capacity(name.len() + DLL_PREFIX.len() + DLL_SUFFIX.len());
    string.push(DLL_PREFIX);
    string.push(name);
    string.push(DLL_SUFFIX);
    string
}

/// A loaded dynamic library (stub for WASM).
pub struct Library {
    _private: (),
}

impl Library {
    /// Open a dynamic library (not supported on WASM).
    pub unsafe fn new<P: AsRef<OsStr>>(_filename: P) -> Result<Library, Error> {
        Err(Error::DlOpen {
            desc: "dynamic library loading is not supported on WASM".into(),
        })
    }

    /// Get a pointer to a function or static variable by symbol name.
    pub unsafe fn get<'lib, T>(&'lib self, _symbol: &[u8]) -> Result<Symbol<'lib, T>, Error> {
        Err(Error::DlSym {
            desc: "dynamic library loading is not supported on WASM".into(),
        })
    }

    /// Unload the library.
    pub fn close(self) -> Result<(), Error> {
        Ok(())
    }
}

impl fmt::Debug for Library {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Library(wasm-stub)")
    }
}

impl Drop for Library {
    fn drop(&mut self) {}
}

// SAFETY: Library is a stub with no real state
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

/// Symbol from a library (stub for WASM).
pub struct Symbol<'lib, T: 'lib> {
    _marker: PhantomData<&'lib T>,
}

impl<'lib, T> Clone for Symbol<'lib, T> {
    fn clone(&self) -> Self {
        Symbol {
            _marker: PhantomData,
        }
    }
}

impl<'lib, T> fmt::Debug for Symbol<'lib, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Symbol(wasm-stub)")
    }
}

impl<'lib, T> std::ops::Deref for Symbol<'lib, T> {
    type Target = T;
    fn deref(&self) -> &T {
        panic!("Cannot dereference Symbol on WASM - dynamic library loading is not supported")
    }
}
