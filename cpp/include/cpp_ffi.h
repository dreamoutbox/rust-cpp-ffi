#ifndef CPP_FFI_H
#define CPP_FFI_H

#include <stdint.h>

#include "ffi_status.h"
#include "point2d.h"

#ifdef __cplusplus
extern "C" {
#endif

// Callback signature invoked by C++ to report computed results back to Rust.
// - tag: Null-terminated UTF-8 event label (borrowed only for the duration of the call).
// - score: Computed integer payload.
// - user_data: Opaque caller context pointer passed through unchanged.
typedef void (*CppProgressCallback)(const char* tag, int64_t score, void* user_data);

// Adds two 32-bit signed integers in C++.
// - left: First operand.
// - right: Second operand.
// Returns the sum `left + right`.
// Example: int32_t sum = cpp_add(20, 22);
int32_t cpp_add(int32_t left, int32_t right);

// Allocates a C++ greeting string for `name` and calls back into Rust to reverse it too.
// - name: Null-terminated UTF-8 name; must not be null.
// - out_status: Optional status output.
// Returns a C++-allocated string freed with `cpp_free_string`, or NULL on error.
// Example: char* msg = cpp_format_greeting("Rust", &status);
char* cpp_format_greeting(const char* name, FfiStatus* out_status);

// Frees any heap string returned by a `cpp_*` function. Safe to call with NULL.
// - text: Pointer previously returned by a `cpp_*` function.
// Example: cpp_free_string(msg);
void cpp_free_string(char* text);

// Computes Euclidean distance between two points after asking Rust to transform `origin`,
// then invokes both the Rust exported event hook and the optional `callback`.
// - origin: Starting 2D point (passed to Rust `rust_transform_point` before measuring).
// - target: Destination 2D point.
// - callback: Optional function pointer notified with the rounded distance.
// - user_data: Opaque context forwarded to `callback`.
// - out_distance: Non-null output receiving the Euclidean distance.
// Returns FFI_STATUS_OK on success.
// Example: FfiStatus s = cpp_compute_and_callback(a, b, on_progress, ctx, &dist);
FfiStatus cpp_compute_and_callback(
    Point2D origin,
    Point2D target,
    CppProgressCallback callback,
    void* user_data,
    double* out_distance);

// Demonstrates C++ driving multiple Rust exports in one call:
// multiplies inputs in Rust, sums them via `RustAccumulator`, and notifies `rust_on_cpp_event`.
// - factor_a: First multiplier passed to Rust.
// - factor_b: Second multiplier passed to Rust.
// - bonus: Extra integer added via Rust's opaque accumulator.
// - out_result: Non-null output receiving `(factor_a * factor_b) + bonus`.
// Returns FFI_STATUS_OK on success.
// Example: FfiStatus s = cpp_orchestrate_rust_pipeline(6, 7, 10, &result);
FfiStatus cpp_orchestrate_rust_pipeline(
    int32_t factor_a,
    int32_t factor_b,
    int64_t bonus,
    int64_t* out_result);

#ifdef __cplusplus
}
#endif

#endif // CPP_FFI_H
