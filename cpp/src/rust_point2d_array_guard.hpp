#ifndef RUST_POINT2D_ARRAY_GUARD_HPP
#define RUST_POINT2D_ARRAY_GUARD_HPP

#include <cstddef>

#include "point2d_array.h"
#include "rust_array_ffi.h"

namespace ffi {

// RAII owner for a `Point2DArray` allocated by Rust and freed via `rust_free_point2d_array`.
class RustPoint2DArrayGuard {
public:
    explicit RustPoint2DArrayGuard(Point2DArray array) noexcept : array_(array) {}

    ~RustPoint2DArrayGuard() noexcept {
        rust_free_point2d_array(array_);
    }

    RustPoint2DArrayGuard(const RustPoint2DArrayGuard&) = delete;
    RustPoint2DArrayGuard& operator=(const RustPoint2DArrayGuard&) = delete;

    const Point2D* data() const noexcept {
        return array_.ptr;
    }

    std::size_t size() const noexcept {
        return array_.len;
    }

private:
    Point2DArray array_;
};

} // namespace ffi

#endif // RUST_POINT2D_ARRAY_GUARD_HPP
