#ifndef RUST_FFI_H
#define RUST_FFI_H

#include <stdint.h>

#include "ffi_status.h"
#include "point2d.h"

#ifdef __cplusplus
extern "C" {
#endif

// Multiplies two 32-bit signed integers in Rust (wrapping on overflow).
// - left: First factor.
// - right: Second factor.
// Returns `left * right`.
// Example: int32_t product = rust_multiply(6, 7);
int32_t rust_multiply(int32_t left, int32_t right);

// Reverses a UTF-8 string by Unicode scalar values in Rust.
// - input: Null-terminated UTF-8 string; must not be null.
// - out_status: Optional status output.
// Returns a Rust-allocated C string freed with `rust_free_string`, or NULL on error.
// Example: char* rev = rust_reverse_string("hello", &status);
char* rust_reverse_string(const char* input, FfiStatus* out_status);

// Frees a string returned by `rust_reverse_string`. Safe to call with NULL.
// - text: Pointer previously returned by a `rust_*` function.
// Example: rust_free_string(rev);
void rust_free_string(char* text);

// Applies a deterministic transform in Rust: reflects across y = x and shifts x by +1.0.
// - point: Input 2D point passed by value.
// Returns the transformed `Point2D` by value.
// Example: Point2D shifted = rust_transform_point({1.0, 2.0});
Point2D rust_transform_point(Point2D point);

// Event hook exported by Rust so C++ can notify Rust of lifecycle/computation events.
// - tag: Null-terminated UTF-8 event name.
// - value: Integer metric associated with the event.
// Example: rust_on_cpp_event("pipeline_done", 52);
void rust_on_cpp_event(const char* tag, int64_t value);

// Returns how many events Rust has received through `rust_on_cpp_event`.
// Example: uint64_t count = rust_event_count();
uint64_t rust_event_count(void);

#ifdef __cplusplus
}
#endif

#endif // RUST_FFI_H
