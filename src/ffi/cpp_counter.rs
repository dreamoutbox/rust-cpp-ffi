use std::ptr::NonNull;

use crate::ffi::c_string_helper::{take_cpp_string, to_c_string};
use crate::ffi::cpp_bindings::{
    CppCounterHandle, cpp_counter_add, cpp_counter_destroy, cpp_counter_new, cpp_counter_summary,
    cpp_counter_value,
};
use crate::ffi::ffi_status::FfiStatus;

/// Safe Rust RAII wrapper around the heap-allocated C++ `ffi::Counter` object.
///
/// Automatically invokes `cpp_counter_destroy` on drop, preventing leaks across FFI.
pub struct CppCounter {
    handle: NonNull<CppCounterHandle>,
}

// SAFETY: `ffi::Counter` holds no thread-local state and ownership transfers exclusively with `CppCounter`.
unsafe impl Send for CppCounter {}

impl CppCounter {
    /// Constructs a new C++ counter with `label` and `initial_value`.
    ///
    /// - `label`: Non-empty UTF-8 counter label without interior NUL bytes.
    /// - `initial_value`: Starting counter value.
    ///
    /// Example: `let mut counter = CppCounter::new("requests", 0)?;`
    pub fn new(label: &str, initial_value: i64) -> Result<Self, FfiStatus> {
        let c_label = to_c_string(label)?;
        let mut status = FfiStatus::Ok;

        // SAFETY: `c_label` is a valid null-terminated string and `status` is writable.
        let raw = unsafe { cpp_counter_new(c_label.as_ptr(), initial_value, &mut status) };
        status.into_result()?;

        let handle = NonNull::new(raw).ok_or(FfiStatus::InternalError)?;
        Ok(Self { handle })
    }

    /// Adds `delta` to the C++ counter and returns its updated value.
    ///
    /// - `delta`: Signed amount to add (returns `FfiStatus::InvalidArgument` on overflow).
    ///
    /// Example: `let total = counter.add(5)?;`
    pub fn add(&mut self, delta: i64) -> Result<i64, FfiStatus> {
        let mut updated = 0_i64;
        // SAFETY: `self.handle` is live for the lifetime of `self`.
        let status = unsafe { cpp_counter_add(self.handle.as_ptr(), delta, &mut updated) };
        status.into_result()?;
        Ok(updated)
    }

    /// Reads the current value of the C++ counter without mutating it.
    ///
    /// Example: `let current = counter.value()?;`
    pub fn value(&self) -> Result<i64, FfiStatus> {
        let mut current = 0_i64;
        // SAFETY: `self.handle` is live and read-only here.
        let status = unsafe { cpp_counter_value(self.handle.as_ptr(), &mut current) };
        status.into_result()?;
        Ok(current)
    }

    /// Returns a formatted summary string produced by C++ (`"<label>: <value>"`).
    ///
    /// Example: `let text = counter.summary()?;`
    pub fn summary(&self) -> Result<String, FfiStatus> {
        let mut status = FfiStatus::Ok;
        // SAFETY: `self.handle` is live and `status` is writable.
        let raw = unsafe { cpp_counter_summary(self.handle.as_ptr(), &mut status) };
        // SAFETY: `raw` is a C++-allocated string paired with `cpp_free_string`.
        unsafe { take_cpp_string(raw, status) }
    }
}

impl Drop for CppCounter {
    fn drop(&mut self) {
        // SAFETY: `self.handle` was allocated by `cpp_counter_new` and is destroyed once.
        unsafe { cpp_counter_destroy(self.handle.as_ptr()) };
    }
}
