#ifndef POINT2D_ARRAY_H
#define POINT2D_ARRAY_H

#include <stddef.h>

#include "point2d.h"

#ifdef __cplusplus
extern "C" {
#endif

// Owned heap array of `Point2D` values returned across the C ABI boundary.
// Must be released using the matching `cpp_free_point2d_array` or `rust_free_point2d_array`.
// Field layout must match `Point2DArray` in `src/ffi/point2d_array.rs`.
typedef struct Point2DArray {
    Point2D* ptr;
    size_t len;
    size_t cap;
} Point2DArray;

#ifdef __cplusplus
}
#endif

#endif // POINT2D_ARRAY_H
