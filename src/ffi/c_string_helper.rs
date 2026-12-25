use std::ffi::{CStr, CString, c_char};

use crate::ffi::cpp_bindings::cpp_free_string;
use crate::ffi::ffi_status::FfiStatus;

/// Writes `status` into an optional C out-pointer when non-null.
///
/// - `out_status`: Optional caller-supplied status pointer.
/// - `status`: Status code to store.
///
/// # Safety
/// If `out_status` is non-null, it must be valid for writes and properly aligned.
///
/// Example: `unsafe { write_status(out_status, FfiStatus::Ok) };`
pub unsafe fn write_status(out_status: *mut FfiStatus, status: FfiStatus) {
    if !out_status.is_null() {
        // SAFETY: Caller guarantees `out_status` is valid for writes when non-null.
        unsafe { *out_status = status };
    }
}

/// Borrows a null-terminated C string as a Rust `&str`.
///
/// - `raw`: Null-terminated C string pointer.
///
/// # Safety
/// If `raw` is non-null, it must point to a valid null-terminated byte sequence
/// that stays immutable for lifetime `'a`.
///
/// Example: `let text = unsafe { borrow_c_str(ptr)? };`
pub unsafe fn borrow_c_str<'a>(raw: *const c_char) -> Result<&'a str, FfiStatus> {
    if raw.is_null() {
        return Err(FfiStatus::NullPointer);
    }

    // SAFETY: Caller guarantees `raw` points to a valid null-terminated string.
    let c_str = unsafe { CStr::from_ptr(raw) };
    c_str.to_str().map_err(|_| FfiStatus::InvalidUtf8)
}

/// Converts a Rust `&str` into a `CString`, mapping interior NUL bytes to `InvalidArgument`.
///
/// - `text`: Rust string slice to convert for passing across C FFI.
///
/// Example: `let c_label = to_c_string("requests")?;`
pub fn to_c_string(text: &str) -> Result<CString, FfiStatus> {
    CString::new(text).map_err(|_| FfiStatus::InvalidArgument)
}

/// Copies a C++-allocated string into an owned Rust `String` and frees the C++ buffer.
///
/// - `raw`: Heap pointer returned by a `cpp_*` function (freed via `cpp_free_string`).
/// - `status`: Status reported alongside `raw` by the C++ function.
///
/// # Safety
/// `raw` must either be null or a valid null-terminated pointer allocated by C++
/// and freeable via `cpp_free_string`.
///
/// Example: `let owned = unsafe { take_cpp_string(ptr, status)? };`
pub unsafe fn take_cpp_string(raw: *mut c_char, status: FfiStatus) -> Result<String, FfiStatus> {
    if status != FfiStatus::Ok {
        if !raw.is_null() {
            // SAFETY: Non-null `raw` belongs to C++ and must be freed with `cpp_free_string`.
            unsafe { cpp_free_string(raw) };
        }
        return Err(status);
    }

    if raw.is_null() {
        return Err(FfiStatus::InternalError);
    }

    // Copy into Rust memory before freeing the C++ buffer so ownership never crosses allocators.
    // SAFETY: `raw` is non-null and valid until `cpp_free_string` runs below.
    let result = unsafe { CStr::from_ptr(raw) }
        .to_str()
        .map(str::to_owned)
        .map_err(|_| FfiStatus::InvalidUtf8);

    // SAFETY: `raw` was allocated by C++ and has not been freed yet.
    unsafe { cpp_free_string(raw) };
    result
}
