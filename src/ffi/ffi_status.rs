use std::fmt;

/// Shared C ABI status codes exchanged between Rust and C++.
///
/// Discriminants must match `FfiStatus` in `cpp/include/ffi_status.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FfiStatus {
    Ok = 0,
    NullPointer = 1,
    InvalidUtf8 = 2,
    InvalidArgument = 3,
    InternalError = 4,
}

impl FfiStatus {
    /// Converts this status into `Ok(())` when `FfiStatus::Ok`, or `Err(self)` otherwise.
    ///
    /// Example: `status.into_result()?;`
    pub fn into_result(self) -> Result<(), Self> {
        if self == Self::Ok {
            Ok(())
        } else {
            Err(self)
        }
    }
}

impl fmt::Display for FfiStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ok => write!(f, "ok"),
            Self::NullPointer => write!(f, "null pointer"),
            Self::InvalidUtf8 => write!(f, "invalid UTF-8"),
            Self::InvalidArgument => write!(f, "invalid argument"),
            Self::InternalError => write!(f, "internal error"),
        }
    }
}

impl std::error::Error for FfiStatus {}
