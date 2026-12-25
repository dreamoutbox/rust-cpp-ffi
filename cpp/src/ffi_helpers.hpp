#ifndef FFI_HELPERS_HPP
#define FFI_HELPERS_HPP

#include <cstring>
#include <string>
#include <string_view>

#include "ffi_status.h"
#include "str_slice.h"

namespace ffi {

// Writes `status` to `out_status` when the caller supplied a non-null out pointer.
// - out_status: Optional caller-provided status pointer.
// - status: Status code to record.
// Example: write_status(out_status, FFI_STATUS_OK);
inline void write_status(FfiStatus* out_status, FfiStatus status) noexcept {
    if (out_status != nullptr) {
        *out_status = status;
    }
}

// Copies a `std::string` into a C++-owned heap buffer freed with `cpp_free_string`.
// Uses `new[]` so `cpp_free_string` can always pair it with `delete[]`.
// - source: UTF-8 string to duplicate.
// Returns a newly allocated null-terminated buffer.
// Example: char* raw = duplicate_string("hello");
inline char* duplicate_string(const std::string& source) {
    char* buffer = new char[source.size() + 1];
    std::memcpy(buffer, source.c_str(), source.size() + 1);
    return buffer;
}

// Wraps a `std::string_view` as a zero-copy `StrSlice` for passing into Rust.
// - text: Borrowed UTF-8 view that must outlive the FFI call.
// Example: StrSlice view = make_str_slice("rust");
inline StrSlice make_str_slice(std::string_view text) noexcept {
    return StrSlice{
        reinterpret_cast<const uint8_t*>(text.data()),
        text.size(),
    };
}

// Converts a C ABI `StrSlice` into a `std::string_view`, validating non-null when non-empty.
// - slice: Incoming UTF-8 byte slice.
// - out_view: Output view populated on success.
// Returns FFI_STATUS_OK or FFI_STATUS_NULL_POINTER when `len > 0 && ptr == nullptr`.
// Example: FfiStatus s = borrow_str_slice(slice, &view);
inline FfiStatus borrow_str_slice(StrSlice slice, std::string_view* out_view) noexcept {
    if (out_view == nullptr) {
        return FFI_STATUS_NULL_POINTER;
    }
    if (slice.len == 0) {
        *out_view = std::string_view{};
        return FFI_STATUS_OK;
    }
    if (slice.ptr == nullptr) {
        return FFI_STATUS_NULL_POINTER;
    }
    *out_view = std::string_view(reinterpret_cast<const char*>(slice.ptr), slice.len);
    return FFI_STATUS_OK;
}

} // namespace ffi

#endif // FFI_HELPERS_HPP
