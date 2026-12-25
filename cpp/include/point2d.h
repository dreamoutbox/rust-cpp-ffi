#ifndef POINT2D_H
#define POINT2D_H

#ifdef __cplusplus
extern "C" {
#endif

// Plain-old-data 2D point shared by value across the C ABI boundary.
// Field order and types must match `Point2D` in `src/ffi/point2d.rs`.
typedef struct Point2D {
    double x;
    double y;
} Point2D;

#ifdef __cplusplus
}
#endif

#endif // POINT2D_H
