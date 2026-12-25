#ifndef CPP_ARRAY_FFI_H
#define CPP_ARRAY_FFI_H

#include <stddef.h>

#include "ffi_status.h"
#include "point2d.h"
#include "point2d_array.h"
#include "str_slice.h"

#ifdef __cplusplus
extern "C" {
#endif

// Sums a borrowed array of 64-bit floats in C++.
// - items: Pointer to `len` doubles (may be NULL only when `len == 0`).
// - len: Number of elements in `items`.
// - out_sum: Non-null output receiving the sum (0.0 when `len == 0`).
// Returns FFI_STATUS_OK on success or FFI_STATUS_NULL_POINTER on invalid pointers.
// Example: FfiStatus s = cpp_sum_f64(values, 3, &total);
FfiStatus cpp_sum_f64(const double* items, size_t len, double* out_sum);

// Joins a borrowed array of UTF-8 slices with `separator` in C++.
// - items: Pointer to `len` `StrSlice` elements (may be NULL only when `len == 0`).
// - len: Number of slices in `items`.
// - separator: Borrowed UTF-8 separator placed between adjacent elements.
// - out_status: Optional status output.
// Returns a C++-allocated string freed with `cpp_free_string`, or NULL on error.
// Example: char* joined = cpp_join_strings(slices, 3, sep, &status);
char* cpp_join_strings(
    const StrSlice* items,
    size_t len,
    StrSlice separator,
    FfiStatus* out_status);

// Translates every `Point2D` in `items` by `offset`, returning a C++-owned `Point2DArray`.
// - items: Pointer to `len` points (may be NULL only when `len == 0`).
// - len: Number of points in `items`.
// - offset: Translation vector added to each point.
// - out_status: Optional status output.
// Returns a `Point2DArray` freed with `cpp_free_point2d_array` (empty on error or `len == 0`).
// Example: Point2DArray moved = cpp_translate_points(pts, 2, {1.0, -1.0}, &status);
Point2DArray cpp_translate_points(
    const Point2D* items,
    size_t len,
    Point2D offset,
    FfiStatus* out_status);

// Frees a `Point2DArray` returned by `cpp_translate_points`. Safe on empty/null arrays.
// - array: Owned descriptor allocated by C++.
// Example: cpp_free_point2d_array(moved);
void cpp_free_point2d_array(Point2DArray array);

#ifdef __cplusplus
}
#endif

#endif // CPP_ARRAY_FFI_H
