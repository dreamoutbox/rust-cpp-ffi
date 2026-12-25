#include <array>
#include <cstdint>
#include <iostream>
#include <vector>

#include "cpp_ffi.h"
#include "ffi_helpers.hpp"
#include "ffi_status.h"
#include "point2d.h"
#include "rust_accumulator.h"
#include "rust_accumulator_ptr.hpp"
#include "rust_array_ffi.h"
#include "rust_ffi.h"
#include "rust_point2d_array_guard.hpp"
#include "rust_string_ptr.hpp"

namespace {

// Prints a failure message and exits non-zero when an FFI status is not OK.
// - step: Human-readable label of the FFI call being checked.
// - status: Returned `FfiStatus` code.
// Returns true on OK, false otherwise.
bool check_status(const char* step, FfiStatus status) {
    if (status == FFI_STATUS_OK) {
        return true;
    }
    std::cerr << "[FAIL] " << step << " returned FfiStatus=" << static_cast<int>(status) << "\n";
    return false;
}

} // namespace

// Standalone C++ host binary calling directly into the Rust static library (`librust_cpp_ffi.a`).
int main() {
    std::cout << "=== C++ Host Calling Rust (and C++ -> Rust -> C++) ===\n";

    // 1. Primitive call: C++ -> Rust.
    int32_t product = rust_multiply(6, 7);
    std::cout << "1. rust_multiply(6, 7) = " << product << "\n";

    // 2. Heap string owned by Rust, freed with `rust_free_string`.
    FfiStatus status = FFI_STATUS_OK;
    ffi::RustStringPtr reversed(rust_reverse_string("Rust FFI", &status));
    if (!check_status("rust_reverse_string", status) || reversed == nullptr) {
        return 1;
    }
    std::cout << "2. rust_reverse_string(\"Rust FFI\") = \"" << reversed.get() << "\"\n";

    // 3. Shared POD struct by value: C++ -> Rust -> C++.
    Point2D original{2.0, 5.0};
    Point2D transformed = rust_transform_point(original);
    std::cout << "3. rust_transform_point({2.0, 5.0}) = {"
              << transformed.x << ", " << transformed.y << "}\n";

    // 4. Opaque Rust object lifecycle managed from C++ via RAII.
    ffi::RustAccumulatorPtr acc(rust_accumulator_new(100));
    int64_t total = 0;
    if (!check_status("rust_accumulator_add", rust_accumulator_add(acc.get(), 25, &total))) {
        return 1;
    }
    std::cout << "4. RustAccumulator(100) + 25 = " << total << "\n";

    // 5. C++ orchestrating multiple Rust calls and firing the Rust event hook.
    int64_t pipeline_result = 0;
    status = cpp_orchestrate_rust_pipeline(8, 9, 10, &pipeline_result);
    if (!check_status("cpp_orchestrate_rust_pipeline", status)) {
        return 1;
    }
    std::cout << "5. cpp_orchestrate_rust_pipeline(8, 9, 10) = " << pipeline_result
              << " (rust_event_count=" << rust_event_count() << ")\n";

    // 6. Mutable primitive array mutated in-place by Rust (zero-copy).
    std::vector<double> numbers{1.5, 2.0, 4.0};
    if (!check_status(
            "rust_scale_f64_in_place",
            rust_scale_f64_in_place(numbers.data(), numbers.size(), 2.0)
        )
    ) {
        return 1;
    }
    std::cout << "6. rust_scale_f64_in_place({1.5, 2.0, 4.0}, 2.0) = {"
              << numbers[0] << ", " << numbers[1] << ", " << numbers[2] << "}\n";

    // 7. Zero-copy UTF-8 string slice array passed from C++ to Rust.
    const std::array<StrSlice, 4> tags{
        ffi::make_str_slice("ffi_add"),
        ffi::make_str_slice("core_init"),
        ffi::make_str_slice("ffi_join"),
        ffi::make_str_slice("ffi_free"),
    };
    size_t match_count = 0;
    status = rust_count_matching_prefix(
        tags.data(), tags.size(), ffi::make_str_slice("ffi_"), &match_count);
    if (!check_status("rust_count_matching_prefix", status)) {
        return 1;
    }
    std::cout << "7. rust_count_matching_prefix(4 tags, \"ffi_\") = " << match_count << "\n";

    // 8. Struct array passed by pointer+len, returning a Rust-owned Point2DArray freed via RAII.
    const std::array<Point2D, 2> points{Point2D{1.0, 2.0}, Point2D{3.0, 4.0}};
    ffi::RustPoint2DArrayGuard transformed_points(
        rust_transform_points(points.data(), points.size(), &status)
    );
    if (!check_status("rust_transform_points", status)) {
        return 1;
    }
    std::cout << "8. rust_transform_points(2 points) = [";
    for (size_t idx = 0; idx < transformed_points.size(); ++idx) {
        if (idx > 0) {
            std::cout << ", ";
        }
        const Point2D& pt = transformed_points.data()[idx];
        std::cout << "{" << pt.x << ", " << pt.y << "}";
    }
    std::cout << "]\n";

    return 0;
}
