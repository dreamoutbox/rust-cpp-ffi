#include "cpp_ffi.h"

#include <cmath>
#include <string>

#include "ffi_helpers.hpp"
#include "rust_accumulator.h"
#include "rust_accumulator_ptr.hpp"
#include "rust_ffi.h"
#include "rust_string_ptr.hpp"

extern "C" {

int32_t cpp_add(int32_t left, int32_t right) {
    return left + right;
}

char* cpp_format_greeting(const char* name, FfiStatus* out_status) {
    if (name == nullptr) {
        ffi::write_status(out_status, FFI_STATUS_NULL_POINTER);
        return nullptr;
    }

    try {
        FfiStatus rust_status = FFI_STATUS_OK;
        ffi::RustStringPtr reversed(rust_reverse_string(name, &rust_status));
        if (rust_status != FFI_STATUS_OK || reversed == nullptr) {
            ffi::write_status(out_status, rust_status);
            return nullptr;
        }

        std::string greeting = "Hello from C++, ";
        greeting += name;
        greeting += " (reversed by Rust: ";
        greeting += reversed.get();
        greeting += ")";

        char* owned = ffi::duplicate_string(greeting);
        ffi::write_status(out_status, FFI_STATUS_OK);
        return owned;
    } catch (...) {
        ffi::write_status(out_status, FFI_STATUS_INTERNAL_ERROR);
        return nullptr;
    }
}

void cpp_free_string(char* text) {
    delete[] text;
}

FfiStatus cpp_compute_and_callback(
    Point2D origin,
    Point2D target,
    CppProgressCallback callback,
    void* user_data,
    double* out_distance) {
    if (out_distance == nullptr) {
        return FFI_STATUS_NULL_POINTER;
    }

    try {
        // Call back into Rust to transform `origin` before measuring distance in C++.
        Point2D transformed = rust_transform_point(origin);
        double dx = target.x - transformed.x;
        double dy = target.y - transformed.y;
        double distance = std::hypot(dx, dy);

        *out_distance = distance;

        int64_t rounded = static_cast<int64_t>(std::llround(distance));
        rust_on_cpp_event("cpp_compute_and_callback", rounded);

        if (callback != nullptr) {
            callback("distance_computed", rounded, user_data);
        }

        return FFI_STATUS_OK;
    } catch (...) {
        return FFI_STATUS_INTERNAL_ERROR;
    }
}

FfiStatus cpp_orchestrate_rust_pipeline(
    int32_t factor_a,
    int32_t factor_b,
    int64_t bonus,
    int64_t* out_result) {
    if (out_result == nullptr) {
        return FFI_STATUS_NULL_POINTER;
    }

    try {
        int32_t product = rust_multiply(factor_a, factor_b);

        ffi::RustAccumulatorPtr accumulator(rust_accumulator_new(static_cast<int64_t>(product)));
        if (accumulator == nullptr) {
            return FFI_STATUS_INTERNAL_ERROR;
        }

        int64_t total = 0;
        FfiStatus status = rust_accumulator_add(accumulator.get(), bonus, &total);
        if (status != FFI_STATUS_OK) {
            return status;
        }

        rust_on_cpp_event("cpp_orchestrate_rust_pipeline", total);
        *out_result = total;
        return FFI_STATUS_OK;
    } catch (...) {
        return FFI_STATUS_INTERNAL_ERROR;
    }
}

} // extern "C"
