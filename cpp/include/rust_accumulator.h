#ifndef RUST_ACCUMULATOR_H
#define RUST_ACCUMULATOR_H

#include <stdint.h>

#include "ffi_status.h"

#ifdef __cplusplus
extern "C" {
#endif

// Opaque handle hiding the Rust `RustAccumulator` struct layout from C++ callers.
typedef struct RustAccumulatorHandle RustAccumulatorHandle;

// Allocates a new Rust accumulator initialized with `initial_total`.
// - initial_total: Starting integer sum.
// Returns an owned handle freed with `rust_accumulator_destroy`.
// Example: RustAccumulatorHandle* acc = rust_accumulator_new(10);
RustAccumulatorHandle* rust_accumulator_new(int64_t initial_total);

// Adds `amount` to the accumulator using checked arithmetic.
// - handle: Valid pointer created by `rust_accumulator_new`.
// - amount: Signed value to add.
// - out_total: Optional output receiving the updated total.
// Returns FFI_STATUS_OK on success, FFI_STATUS_NULL_POINTER, or FFI_STATUS_INVALID_ARGUMENT on overflow.
// Example: FfiStatus s = rust_accumulator_add(acc, 4, &total);
FfiStatus rust_accumulator_add(RustAccumulatorHandle* handle, int64_t amount, int64_t* out_total);

// Reads the current total from `handle` without modifying it.
// - handle: Valid pointer created by `rust_accumulator_new`.
// - out_total: Non-null output receiving the current total.
// Returns FFI_STATUS_OK on success.
// Example: FfiStatus s = rust_accumulator_total(acc, &total);
FfiStatus rust_accumulator_total(const RustAccumulatorHandle* handle, int64_t* out_total);

// Frees a handle created by `rust_accumulator_new`. Safe to call with NULL.
// - handle: Handle to destroy (no-op if NULL).
// Example: rust_accumulator_destroy(acc);
void rust_accumulator_destroy(RustAccumulatorHandle* handle);

#ifdef __cplusplus
}
#endif

#endif // RUST_ACCUMULATOR_H
