#ifndef RUST_ARRAY_FFI_H
#define RUST_ARRAY_FFI_H

#include <stddef.h>

#include "ffi_status.h"
#include "point2d.h"
#include "point2d_array.h"
#include "str_slice.h"

#ifdef __cplusplus
extern "C" {
#endif

// Multiplies every element in a caller-owned `double` array by `factor` in place inside Rust.
// - items: Mutable pointer to `len` doubles (may be NULL only when `len == 0`).
// - len: Number of elements in `items`.
// - factor: Scalar multiplier applied to each element.
// Returns FFI_STATUS_OK on success or FFI_STATUS_NULL_POINTER on invalid pointers.
// Example: FfiStatus s = rust_scale_f64_in_place(values.data(), values.size(), 2.5);
FfiStatus rust_scale_f64_in_place(double* items, size_t len, double factor);

// Counts how many UTF-8 slices in `items` start with `prefix` inside Rust.
// - items: Pointer to `len` `StrSlice` elements (may be NULL only when `len == 0`).
// - len: Number of slices in `items`.
// - prefix: Borrowed UTF-8 prefix to match against each element.
// - out_count: Non-null output receiving the match count.
// Returns FFI_STATUS_OK, FFI_STATUS_NULL_POINTER, or FFI_STATUS_INVALID_UTF8.
// Example: FfiStatus s = rust_count_matching_prefix(items, 3, prefix, &count);
FfiStatus rust_count_matching_prefix(
    const StrSlice* items,
    size_t len,
    StrSlice prefix,
    size_t* out_count);

// Applies `Point2D::transformed()` to each element of `items`, returning a Rust-owned `Point2DArray`.
// - items: Pointer to `len` points (may be NULL only when `len == 0`).
// - len: Number of points in `items`.
// - out_status: Optional status output.
// Returns a `Point2DArray` freed with `rust_free_point2d_array` (empty on error or `len == 0`).
// Example: Point2DArray out = rust_transform_points(pts.data(), pts.size(), &status);
Point2DArray rust_transform_points(
    const Point2D* items,
    size_t len,
    FfiStatus* out_status);

// Frees a `Point2DArray` returned by `rust_transform_points`. Safe on empty/null arrays.
// - array: Owned descriptor allocated by Rust.
// Example: rust_free_point2d_array(out);
void rust_free_point2d_array(Point2DArray array);

#ifdef __cplusplus
}
#endif

#endif // RUST_ARRAY_FFI_H
