#ifndef FFI_STATUS_H
#define FFI_STATUS_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// Shared status codes returned across the Rust <-> C++ C ABI boundary.
// Numeric discriminants must stay identical to `FfiStatus` in `src/ffi/ffi_status.rs`.
typedef enum FfiStatus {
    FFI_STATUS_OK = 0,
    FFI_STATUS_NULL_POINTER = 1,
    FFI_STATUS_INVALID_UTF8 = 2,
    FFI_STATUS_INVALID_ARGUMENT = 3,
    FFI_STATUS_INTERNAL_ERROR = 4
} FfiStatus;

#ifdef __cplusplus
}
#endif

#endif // FFI_STATUS_H
