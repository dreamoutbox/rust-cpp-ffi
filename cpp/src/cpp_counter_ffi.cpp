#include "cpp_counter.h"

#include <stdexcept>
#include <string>

#include "counter.hpp"
#include "ffi_helpers.hpp"

struct CppCounterHandle {
    ffi::Counter inner;
};

extern "C" {

CppCounterHandle* cpp_counter_new(const char* label, int64_t initial_value, FfiStatus* out_status) {
    if (label == nullptr) {
        ffi::write_status(out_status, FFI_STATUS_NULL_POINTER);
        return nullptr;
    }

    try {
        auto* handle = new CppCounterHandle{ffi::Counter(std::string(label), initial_value)};
        ffi::write_status(out_status, FFI_STATUS_OK);
        return handle;
    } catch (const std::invalid_argument&) {
        ffi::write_status(out_status, FFI_STATUS_INVALID_ARGUMENT);
        return nullptr;
    } catch (...) {
        // C++ exceptions must never unwind across an `extern "C"` boundary.
        ffi::write_status(out_status, FFI_STATUS_INTERNAL_ERROR);
        return nullptr;
    }
}

FfiStatus cpp_counter_add(CppCounterHandle* handle, int64_t delta, int64_t* out_value) {
    if (handle == nullptr) {
        return FFI_STATUS_NULL_POINTER;
    }

    try {
        int64_t updated = handle->inner.add(delta);
        if (out_value != nullptr) {
            *out_value = updated;
        }
        return FFI_STATUS_OK;
    } catch (const std::overflow_error&) {
        return FFI_STATUS_INVALID_ARGUMENT;
    } catch (...) {
        return FFI_STATUS_INTERNAL_ERROR;
    }
}

FfiStatus cpp_counter_value(const CppCounterHandle* handle, int64_t* out_value) {
    if (handle == nullptr || out_value == nullptr) {
        return FFI_STATUS_NULL_POINTER;
    }

    *out_value = handle->inner.value();
    return FFI_STATUS_OK;
}

char* cpp_counter_summary(const CppCounterHandle* handle, FfiStatus* out_status) {
    if (handle == nullptr) {
        ffi::write_status(out_status, FFI_STATUS_NULL_POINTER);
        return nullptr;
    }

    try {
        std::string summary = handle->inner.summary();
        char* owned = ffi::duplicate_string(summary);
        ffi::write_status(out_status, FFI_STATUS_OK);
        return owned;
    } catch (...) {
        ffi::write_status(out_status, FFI_STATUS_INTERNAL_ERROR);
        return nullptr;
    }
}

void cpp_counter_destroy(CppCounterHandle* handle) {
    delete handle;
}

} // extern "C"
