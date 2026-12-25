use std::slice;

use crate::ffi::ffi_status::FfiStatus;

/// Reconstructs an immutable Rust slice from a raw FFI `(ptr, len)` pair.
///
/// Short-circuits on `len == 0` because `slice::from_raw_parts` requires a non-null,
/// aligned pointer even for empty slices.
///
/// - `ptr`: Raw pointer to `len` elements (may be null only when `len == 0`).
/// - `len`: Number of elements in the array.
///
/// # Safety
/// When `len > 0`, `ptr` must be properly aligned, non-null, valid for reads of
/// `len` initialized `T` values, and unmutated for lifetime `'a`.
///
/// Example: `let items = unsafe { borrow_slice(ptr, len)? };`
pub unsafe fn borrow_slice<'a, T>(ptr: *const T, len: usize) -> Result<&'a [T], FfiStatus> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err(FfiStatus::NullPointer);
    }

    // SAFETY: Non-empty slice with validated non-null pointer per caller contract.
    Ok(unsafe { slice::from_raw_parts(ptr, len) })
}

/// Reconstructs a mutable Rust slice from a raw FFI `(ptr, len)` pair.
///
/// Short-circuits on `len == 0` because `slice::from_raw_parts_mut` requires a non-null,
/// aligned pointer even for empty slices.
///
/// - `ptr`: Raw mutable pointer to `len` elements (may be null only when `len == 0`).
/// - `len`: Number of elements in the array.
///
/// # Safety
/// When `len > 0`, `ptr` must be properly aligned, non-null, exclusively accessible,
/// and valid for reads and writes of `len` initialized `T` values for lifetime `'a`.
///
/// Example: `let items = unsafe { borrow_slice_mut(ptr, len)? };`
pub unsafe fn borrow_slice_mut<'a, T>(ptr: *mut T, len: usize) -> Result<&'a mut [T], FfiStatus> {
    if len == 0 {
        return Ok(&mut []);
    }
    if ptr.is_null() {
        return Err(FfiStatus::NullPointer);
    }

    // SAFETY: Non-empty slice with validated non-null pointer per caller contract.
    Ok(unsafe { slice::from_raw_parts_mut(ptr, len) })
}
