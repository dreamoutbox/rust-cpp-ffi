use std::ffi::{CString, c_char};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::ffi::c_string_helper::{borrow_c_str, write_status};
use crate::ffi::ffi_status::FfiStatus;
use crate::ffi::point2d::Point2D;

static CPP_EVENT_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Multiplies two 32-bit signed integers in Rust (wrapping on overflow).
///
/// - `left`: First factor.
/// - `right`: Second factor.
///
/// Example (C++): `int32_t product = rust_multiply(6, 7);`
#[unsafe(no_mangle)]
pub extern "C" fn rust_multiply(left: i32, right: i32) -> i32 {
    left.wrapping_mul(right)
}

/// Reverses a UTF-8 C string by Unicode scalar values and returns a Rust-owned C string.
///
/// The caller must free non-null return pointers with `rust_free_string`.
/// - `input`: Null-terminated UTF-8 string.
/// - `out_status`: Optional status output pointer.
///
/// # Safety
/// `input` must be null or point to a valid null-terminated string.
/// `out_status` must be null or valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_reverse_string(
    input: *const c_char,
    out_status: *mut FfiStatus,
) -> *mut c_char {
    // SAFETY: Validity of `input` is required by the C ABI contract.
    let text = match unsafe { borrow_c_str(input) } {
        Ok(valid) => valid,
        Err(status) => {
            // SAFETY: `out_status` is checked for null inside `write_status`.
            unsafe { write_status(out_status, status) };
            return ptr::null_mut();
        }
    };

    let reversed: String = text.chars().rev().collect();
    match CString::new(reversed) {
        Ok(c_string) => {
            // SAFETY: `out_status` is checked for null inside `write_status`.
            unsafe { write_status(out_status, FfiStatus::Ok) };
            c_string.into_raw()
        }
        Err(_) => {
            // SAFETY: `out_status` is checked for null inside `write_status`.
            unsafe { write_status(out_status, FfiStatus::InternalError) };
            ptr::null_mut()
        }
    }
}

/// Frees a C string previously returned by `rust_reverse_string`. Safe on null.
///
/// - `text`: Pointer returned by `CString::into_raw`.
///
/// # Safety
/// `text` must be null or a live, unfreed pointer returned by a `rust_*` function.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: Reclaims the allocation produced by `CString::into_raw` using Rust's allocator.
    unsafe {
        drop(CString::from_raw(text));
    }
}

/// Transforms a `Point2D` passed by value from C++ and returns the result by value.
///
/// - `point`: Input coordinates.
///
/// Example (C++): `Point2D shifted = rust_transform_point({2.0, 5.0});`
#[unsafe(no_mangle)]
pub extern "C" fn rust_transform_point(point: Point2D) -> Point2D {
    point.transformed()
}

/// Records an event emitted by C++ and logs it for visibility.
///
/// - `tag`: Null-terminated UTF-8 event label.
/// - `value`: Integer metric associated with the event.
///
/// # Safety
/// `tag` must be null or point to a valid null-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_on_cpp_event(tag: *const c_char, value: i64) {
    // SAFETY: `tag` is borrowed only for the duration of this call.
    let label = unsafe { borrow_c_str(tag) }.unwrap_or("<unknown>");
    let sequence = CPP_EVENT_COUNTER.fetch_add(1, Ordering::SeqCst) + 1;
    println!("  [rust_on_cpp_event #{sequence}] tag={label}, value={value}");
}

/// Returns the total number of events received through `rust_on_cpp_event`.
///
/// Example (C++): `uint64_t count = rust_event_count();`
#[unsafe(no_mangle)]
pub extern "C" fn rust_event_count() -> u64 {
    CPP_EVENT_COUNTER.load(Ordering::SeqCst)
}
