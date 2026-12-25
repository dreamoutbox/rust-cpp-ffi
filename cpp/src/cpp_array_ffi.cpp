#include "cpp_array_ffi.h"

#include <string>
#include <string_view>

#include "ffi_helpers.hpp"

namespace {

constexpr Point2DArray kEmptyPoint2DArray{nullptr, 0, 0};

} // namespace

extern "C" {

FfiStatus cpp_sum_f64(const double* items, size_t len, double* out_sum) {
    if (out_sum == nullptr) {
        return FFI_STATUS_NULL_POINTER;
    }
    if (len == 0) {
        *out_sum = 0.0;
        return FFI_STATUS_OK;
    }
    if (items == nullptr) {
        return FFI_STATUS_NULL_POINTER;
    }

    double sum = 0.0;
    for (size_t idx = 0; idx < len; ++idx) {
        sum += items[idx];
    }

    *out_sum = sum;
    return FFI_STATUS_OK;
}

char* cpp_join_strings(
    const StrSlice* items,
    size_t len,
    StrSlice separator,
    FfiStatus* out_status) {
    if (len > 0 && items == nullptr) {
        ffi::write_status(out_status, FFI_STATUS_NULL_POINTER);
        return nullptr;
    }

    std::string_view sep_view;
    FfiStatus sep_status = ffi::borrow_str_slice(separator, &sep_view);
    if (sep_status != FFI_STATUS_OK) {
        ffi::write_status(out_status, sep_status);
        return nullptr;
    }

    try {
        std::string joined;
        for (size_t idx = 0; idx < len; ++idx) {
            std::string_view element_view;
            FfiStatus elem_status = ffi::borrow_str_slice(items[idx], &element_view);
            if (elem_status != FFI_STATUS_OK) {
                ffi::write_status(out_status, elem_status);
                return nullptr;
            }
            if (idx > 0) {
                joined.append(sep_view);
            }
            joined.append(element_view);
        }

        char* owned = ffi::duplicate_string(joined);
        ffi::write_status(out_status, FFI_STATUS_OK);
        return owned;
    } catch (...) {
        ffi::write_status(out_status, FFI_STATUS_INTERNAL_ERROR);
        return nullptr;
    }
}

Point2DArray cpp_translate_points(
    const Point2D* items,
    size_t len,
    Point2D offset,
    FfiStatus* out_status) {
    if (len == 0) {
        ffi::write_status(out_status, FFI_STATUS_OK);
        return kEmptyPoint2DArray;
    }
    if (items == nullptr) {
        ffi::write_status(out_status, FFI_STATUS_NULL_POINTER);
        return kEmptyPoint2DArray;
    }

    try {
        // Paired with `delete[]` in `cpp_free_point2d_array` so allocators never mismatch.
        auto* buffer = new Point2D[len];
        for (size_t idx = 0; idx < len; ++idx) {
            buffer[idx] = Point2D{items[idx].x + offset.x, items[idx].y + offset.y};
        }

        ffi::write_status(out_status, FFI_STATUS_OK);
        return Point2DArray{buffer, len, len};
    } catch (...) {
        ffi::write_status(out_status, FFI_STATUS_INTERNAL_ERROR);
        return kEmptyPoint2DArray;
    }
}

void cpp_free_point2d_array(Point2DArray array) {
    delete[] array.ptr;
}

} // extern "C"
