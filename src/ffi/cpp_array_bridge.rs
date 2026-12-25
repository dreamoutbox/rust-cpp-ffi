use crate::ffi::c_string_helper::take_cpp_string;
use crate::ffi::cpp_array_bindings::{cpp_join_strings, cpp_sum_f64, cpp_translate_points};
use crate::ffi::ffi_status::FfiStatus;
use crate::ffi::point2d::Point2D;
use crate::ffi::point2d_array::Point2DArray;
use crate::ffi::str_slice::StrSlice;

/// Sums a slice of `f64` values inside C++ without copying the array.
///
/// - `values`: Borrowed slice of numbers.
///
/// Example: `assert_eq!(sum_f64_in_cpp(&[1.5, 2.5, 6.0])?, 10.0);`
pub fn sum_f64_in_cpp(values: &[f64]) -> Result<f64, FfiStatus> {
    let mut sum = 0.0_f64;
    // SAFETY: `values` stays alive for the duration of the synchronous FFI call.
    let status = unsafe { cpp_sum_f64(values.as_ptr(), values.len(), &mut sum) };
    status.into_result()?;
    Ok(sum)
}

/// Joins a slice of Rust `&str` values in C++ using zero-copy `StrSlice` views.
///
/// - `items`: Slice of UTF-8 strings to join.
/// - `separator`: Separator inserted between adjacent items.
///
/// Example: `assert_eq!(join_strings_in_cpp(&["a", "b"], ", ")?, "a, b");`
pub fn join_strings_in_cpp(items: &[&str], separator: &str) -> Result<String, FfiStatus> {
    let slices: Vec<StrSlice> = items.iter().map(|text| StrSlice::from_utf8(text)).collect();
    let c_separator = StrSlice::from_utf8(separator);
    let mut status = FfiStatus::Ok;

    // SAFETY: `slices`, `items`, and `separator` remain live until `cpp_join_strings` returns.
    let raw = unsafe { cpp_join_strings(slices.as_ptr(), slices.len(), c_separator, &mut status) };
    // SAFETY: `raw` is a C++-allocated string paired with `cpp_free_string`.
    unsafe { take_cpp_string(raw, status) }
}

/// Translates every `Point2D` in `points` by `offset` inside C++, returning a Rust `Vec<Point2D>`.
///
/// - `points`: Borrowed slice of `Point2D` structs passed zero-copy to C++.
/// - `offset`: Translation vector applied to every point.
///
/// Example: `let moved = translate_points_in_cpp(&[Point2D::new(1.0, 2.0)], Point2D::new(3.0, 4.0))?;`
pub fn translate_points_in_cpp(
    points: &[Point2D],
    offset: Point2D,
) -> Result<Vec<Point2D>, FfiStatus> {
    let mut status = FfiStatus::Ok;
    // SAFETY: `points` stays live for the call; returned `Point2DArray` is reclaimed below.
    let raw = unsafe { cpp_translate_points(points.as_ptr(), points.len(), offset, &mut status) };
    // SAFETY: `raw` was produced by `cpp_translate_points` and freed via `cpp_free_point2d_array`.
    unsafe { Point2DArray::take_cpp_owned(raw, status) }
}
