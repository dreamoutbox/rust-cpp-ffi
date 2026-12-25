use crate::ffi::c_string_helper::write_status;
use crate::ffi::ffi_status::FfiStatus;
use crate::ffi::point2d::Point2D;
use crate::ffi::point2d_array::Point2DArray;
use crate::ffi::slice_helper::{borrow_slice, borrow_slice_mut};
use crate::ffi::str_slice::StrSlice;

/// Multiplies every element of a C++-owned `double` array by `factor` in place.
///
/// - `items`: Mutable pointer to `len` doubles (may be null only when `len == 0`).
/// - `len`: Number of elements in `items`.
/// - `factor`: Scalar multiplier.
///
/// # Safety
/// When `len > 0`, `items` must point to `len` writable, exclusively accessible `f64` values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_scale_f64_in_place(
    items: *mut f64,
    len: usize,
    factor: f64,
) -> FfiStatus {
    // SAFETY: Caller guarantees `items` is valid for `len` writable elements.
    let slice = match unsafe { borrow_slice_mut(items, len) } {
        Ok(valid) => valid,
        Err(status) => return status,
    };

    for value in slice {
        *value *= factor;
    }
    FfiStatus::Ok
}

/// Counts how many UTF-8 slices in `items` start with `prefix`.
///
/// - `items`: Pointer to `len` `StrSlice` elements (may be null only when `len == 0`).
/// - `len`: Number of slices in `items`.
/// - `prefix`: Borrowed UTF-8 prefix to match.
/// - `out_count`: Non-null output pointer receiving the match count.
///
/// # Safety
/// `items` and each `StrSlice::ptr` inside it (and `prefix.ptr`) must be valid for reads
/// of their respective lengths for the duration of this call; `out_count` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_count_matching_prefix(
    items: *const StrSlice,
    len: usize,
    prefix: StrSlice,
    out_count: *mut usize,
) -> FfiStatus {
    if out_count.is_null() {
        return FfiStatus::NullPointer;
    }

    // SAFETY: Caller guarantees `prefix` bytes are readable for this call.
    let prefix_str = match unsafe { prefix.as_str() } {
        Ok(valid) => valid,
        Err(status) => return status,
    };

    // SAFETY: Caller guarantees `items` is readable for `len` elements.
    let slices = match unsafe { borrow_slice(items, len) } {
        Ok(valid) => valid,
        Err(status) => return status,
    };

    let mut matches = 0_usize;
    for item in slices {
        // SAFETY: Caller guarantees each `StrSlice` buffer is readable for this call.
        let text = match unsafe { item.as_str() } {
            Ok(valid) => valid,
            Err(status) => return status,
        };
        if text.starts_with(prefix_str) {
            matches += 1;
        }
    }

    // SAFETY: `out_count` was checked for null above.
    unsafe { *out_count = matches };
    FfiStatus::Ok
}

/// Transforms every `Point2D` in `items` and returns a Rust-owned `Point2DArray`.
///
/// Caller must free non-empty results with `rust_free_point2d_array`.
/// - `items`: Pointer to `len` `Point2D` values (may be null only when `len == 0`).
/// - `len`: Number of points in `items`.
/// - `out_status`: Optional status output pointer.
///
/// # Safety
/// When `len > 0`, `items` must point to `len` initialized `Point2D` values.
/// `out_status` must be null or valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_transform_points(
    items: *const Point2D,
    len: usize,
    out_status: *mut FfiStatus,
) -> Point2DArray {
    // SAFETY: Caller guarantees `items` is valid for `len` elements.
    let points = match unsafe { borrow_slice(items, len) } {
        Ok(valid) => valid,
        Err(status) => {
            // SAFETY: `write_status` checks `out_status` for null.
            unsafe { write_status(out_status, status) };
            return Point2DArray::empty();
        }
    };

    let transformed: Vec<Point2D> = points.iter().map(|point| point.transformed()).collect();
    // SAFETY: `write_status` checks `out_status` for null.
    unsafe { write_status(out_status, FfiStatus::Ok) };
    Point2DArray::from_vec(transformed)
}

/// Frees a `Point2DArray` returned by `rust_transform_points`. Safe on empty/null arrays.
///
/// - `array`: Owned descriptor previously returned by `rust_transform_points`.
///
/// # Safety
/// `array` must be empty or an unfreed descriptor returned by `rust_transform_points`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_free_point2d_array(array: Point2DArray) {
    // SAFETY: Contract requires `array` came from `Point2DArray::from_vec`.
    unsafe { array.drop_rust_owned() };
}
