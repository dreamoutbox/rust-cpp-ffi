#ifndef STR_SLICE_H
#define STR_SLICE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// Borrowed UTF-8 byte slice passed by value across the C ABI boundary without NUL scanning.
// Field layout must match `StrSlice` in `src/ffi/str_slice.rs`.
typedef struct StrSlice {
    const uint8_t* ptr;
    size_t len;
} StrSlice;

#ifdef __cplusplus
}
#endif

#endif // STR_SLICE_H
