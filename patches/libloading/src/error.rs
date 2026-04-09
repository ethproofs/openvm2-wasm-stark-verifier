use std::fmt;

/// Errors that can occur when loading a dynamic library or symbol.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Error {
    /// An error from dlopen.
    DlOpen {
        /// The error description.
        desc: String,
    },
    /// An error from dlsym.
    DlSym {
        /// The error description.
        desc: String,
    },
    /// An error from dlclose.
    DlClose {
        /// The error description.
        desc: String,
    },
    /// An error from CreateToolhelp32Snapshot (Windows only).
    CreateToolhelp32Snapshot {
        /// The error description.
        desc: String,
    },
    /// An error from Module32First/Module32Next (Windows only).
    Module32 {
        /// The error description.
        desc: String,
    },
    /// A null byte was found in the provided string.
    NulError(std::ffi::NulError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::DlOpen { desc } => write!(f, "DlOpen error: {}", desc),
            Error::DlSym { desc } => write!(f, "DlSym error: {}", desc),
            Error::DlClose { desc } => write!(f, "DlClose error: {}", desc),
            Error::CreateToolhelp32Snapshot { desc } => {
                write!(f, "CreateToolhelp32Snapshot error: {}", desc)
            }
            Error::Module32 { desc } => write!(f, "Module32 error: {}", desc),
            Error::NulError(e) => write!(f, "NulError: {}", e),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::ffi::NulError> for Error {
    fn from(e: std::ffi::NulError) -> Self {
        Error::NulError(e)
    }
}
