#ifndef CPP_COUNTER_H
#define CPP_COUNTER_H

#include <stdint.h>

#include "ffi_status.h"

#ifdef __cplusplus
extern "C" {
#endif

// Opaque handle hiding the C++ `ffi::Counter` class layout from Rust callers.
typedef struct CppCounterHandle CppCounterHandle;

// Allocates a new C++ counter initialized with `label` and `initial_value`.
// - label: Null-terminated UTF-8 label; must not be null.
// - initial_value: Starting counter value.
// - out_status: Optional status output; receives FFI_STATUS_OK on success.
// Returns an owned handle freed with `cpp_counter_destroy`, or NULL on error.
// Example: CppCounterHandle* h = cpp_counter_new("hits", 0, &status);
CppCounterHandle* cpp_counter_new(const char* label, int64_t initial_value, FfiStatus* out_status);

// Adds `delta` to the counter and writes the updated value to `out_value` when non-null.
// - handle: Valid pointer created by `cpp_counter_new`.
// - delta: Signed increment applied to the counter.
// - out_value: Optional output receiving the new counter value.
// Returns FFI_STATUS_OK on success or an error code if `handle` is null or overflows.
// Example: FfiStatus s = cpp_counter_add(h, 5, &total);
FfiStatus cpp_counter_add(CppCounterHandle* handle, int64_t delta, int64_t* out_value);

// Reads the current value of `handle` without mutating it.
// - handle: Valid pointer created by `cpp_counter_new`.
// - out_value: Non-null output receiving the current counter value.
// Returns FFI_STATUS_OK on success.
// Example: FfiStatus s = cpp_counter_value(h, &current);
FfiStatus cpp_counter_value(const CppCounterHandle* handle, int64_t* out_value);

// Formats a summary string owned by C++ ("<label>: <value>").
// - handle: Valid pointer created by `cpp_counter_new`.
// - out_status: Optional status output.
// Returns a C++-allocated string freed with `cpp_free_string`, or NULL on error.
// Example: char* text = cpp_counter_summary(h, &status);
char* cpp_counter_summary(const CppCounterHandle* handle, FfiStatus* out_status);

// Destroys a handle created by `cpp_counter_new`. Safe to call with NULL.
// - handle: Handle to destroy (no-op if NULL).
// Example: cpp_counter_destroy(h);
void cpp_counter_destroy(CppCounterHandle* handle);

#ifdef __cplusplus
}
#endif

#endif // CPP_COUNTER_H
