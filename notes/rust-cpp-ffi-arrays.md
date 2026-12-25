# Passing Arrays Across Rust and C++ FFI

**Date:** 2026-12-25

## Summary
Discussed how to pass arrays of primitive numbers, strings, and structs across
a raw `extern "C"` FFI boundary between Rust and C++. Decided to add
bidirectional examples to this repository covering borrowed slices and
heap-allocated owned return arrays for all three categories.

## Key points
- **Primitive number arrays (`f64`, `i32`, `u8`):** Pass zero-copy as
  `(const T* ptr, size_t len)` (or mutable `T*` for in-place updates).
- **Empty-slice Rust gotcha:** `std::slice::from_raw_parts` requires `ptr` to
  be non-null and aligned even when `len == 0`. Always short-circuit
  `if len == 0` before calling `from_raw_parts`.
- **String arrays:** `String` and `std::string` are not ABI-compatible. Pass
  either `const char* const*` (null-terminated) or an array of zero-copy
  `StrSlice { const uint8_t* ptr; size_t len; }` views.
- **Struct arrays (`#[repr(C)]`):** POD structs like `Point2D` pass zero-copy
  as `(const Point2D* ptr, size_t len)` because `#[repr(C)]` fixes field order,
  padding, and stride.
- **Rich objects / heap-owning structs:** Cannot pass by value; use an array of
  opaque handles (`const Handle* const*`), a `#[repr(C)]` view/DTO struct, or a
  bridge generator like `cxx`.
- **Returning owned arrays:** Return a `{ ptr, len, cap }` descriptor paired
  with a matching `*_free_*` function so the allocating language frees its own
  memory.

## Code / commands
```c
typedef struct StrSlice {
    const uint8_t* ptr;
    size_t len;
} StrSlice;

typedef struct Point2DArray {
    Point2D* ptr;
    size_t len;
    size_t cap;
} Point2DArray;
```

## Open questions / next steps
- Implement bidirectional array examples (numbers, `StrSlice`, `Point2DArray`)
  in C++ and Rust with integration tests and verify both host demos.
