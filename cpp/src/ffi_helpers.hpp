#ifndef FFI_HELPERS_HPP
#define FFI_HELPERS_HPP

#include <cstring>
#include <string>

#include "ffi_status.h"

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

} // namespace ffi

#endif // FFI_HELPERS_HPP
