# Rust <-> C++ Bidirectional FFI Example (Raw `extern "C"`)

Zero-dependency example demonstrating bidirectional FFI between Rust and C++ using the C ABI (`extern "C"`).

## What It Demonstrates

1. **Primitives**: `cpp_add` (Rust -> C++) and `rust_multiply` (C++ -> Rust).
2. **Heap Strings & Allocator Ownership**:
   - C++ allocates with `new[]` and frees with `cpp_free_string`.
   - Rust allocates with `CString::into_raw` and frees with `rust_free_string`.
   - `cpp_format_greeting` shows a full `Rust -> C++ -> Rust -> C++ -> Rust` string round-trip.
3. **Shared Value Types & Status Enum**:
   - `Point2D` (`#[repr(C)]` struct) passed by value in both directions.
   - `FfiStatus` (`#[repr(C)]` enum) translating errors and caught C++ exceptions across the C ABI without unwinding.
4. **Opaque Object Lifecycle (RAII on Both Sides)**:
   - `CppCounter` wraps an opaque C++ `ffi::Counter*` handle and frees it via `Drop`.
   - `ffi::RustAccumulatorPtr` wraps an opaque Rust `RustAccumulator*` handle and frees it via `std::unique_ptr`.
5. **Callbacks & Bidirectional Flows**:
   - Rust passes a closure via C function-pointer trampoline (`CppProgressCallback`) into C++, which transforms a `Point2D` in Rust, triggers `rust_on_cpp_event`, and invokes the closure.
   - C++ orchestrates Rust exports directly (`cpp_orchestrate_rust_pipeline`) and can also run as a standalone C++ host linking `librust_cpp_ffi.a`.
6. **Arrays of Primitives, Strings, and Structs**:
   - Primitive numbers (`f64`): zero-copy borrowed sum (`cpp_sum_f64`) and in-place mutation (`rust_scale_f64_in_place`).
   - Strings (`StrSlice`): zero-copy UTF-8 slice arrays (`cpp_join_strings` and `rust_count_matching_prefix`).
   - Structs (`Point2D` / `Point2DArray`): borrowed `#[repr(C)]` struct arrays and heap-allocated owned array return values in both directions (`cpp_translate_points` / `cpp_free_point2d_array` and `rust_transform_points` / `rust_free_point2d_array`).

## Project Layout

```text
Cargo.toml                    # Builds rlib, staticlib, and rust-host binary
build.rs                      # Compiles cpp/src/*.cpp into libcpp_ffi.a via $CXX (default: g++)
cpp/
  include/                    # C ABI headers shared across Rust and C++
    ffi_status.h
    point2d.h
    point2d_array.h
    str_slice.h
    cpp_array_ffi.h
    cpp_counter.h
    rust_accumulator.h
    rust_array_ffi.h
    cpp_ffi.h
    rust_ffi.h
  src/                        # C++ implementation and standalone C++ host
    counter.hpp / counter.cpp
    ffi_helpers.hpp
    rust_string_ptr.hpp
    rust_accumulator_ptr.hpp
    rust_point2d_array_guard.hpp
    cpp_array_ffi.cpp
    cpp_counter_ffi.cpp
    cpp_ffi.cpp
    cpp_host_main.cpp
src/
  lib.rs                      # Public crate re-exports
  main.rs                     # Rust host entrypoint (Rust -> C++ -> Rust)
  ffi/
    ffi_status.rs
    point2d.rs
    point2d_array.rs
    str_slice.rs
    c_string_helper.rs
    slice_helper.rs
    cpp_bindings.rs
    cpp_array_bindings.rs
    cpp_bridge.rs
    cpp_array_bridge.rs
    cpp_counter.rs
    rust_accumulator.rs
    rust_exports.rs
    rust_array_exports.rs
tests/
  ffi_integration_test.rs     # End-to-end integration tests
  ffi_array_integration_test.rs # Array FFI integration tests
scripts/
  build.sh                    # Build Rust crate + C++ host
  run-rust-to-cpp.sh          # Run Rust host demo (Rust -> C++ -> Rust)
  run-cpp-to-rust.sh          # Run C++ host demo (C++ -> Rust -> C++)
  test.sh                     # Run cargo test + C++ host check
  shared/build_cpp_host.sh    # Shared C++ host link helper
```

## Quick Start

Run each entrypoint separately:

```bash
./scripts/run-rust-to-cpp.sh
./scripts/run-cpp-to-rust.sh
```

Run tests:

```bash
./scripts/test.sh
```

Or run just the Rust host directly via Cargo:

```bash
cargo run
cargo test
```
