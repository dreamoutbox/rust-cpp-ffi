#ifndef RUST_ACCUMULATOR_PTR_HPP
#define RUST_ACCUMULATOR_PTR_HPP

#include <memory>

#include "rust_accumulator.h"

namespace ffi {

// Custom deleter ensuring opaque Rust accumulator handles are always freed by Rust.
struct RustAccumulatorDeleter {
    void operator()(RustAccumulatorHandle* handle) const noexcept {
        rust_accumulator_destroy(handle);
    }
};

using RustAccumulatorPtr = std::unique_ptr<RustAccumulatorHandle, RustAccumulatorDeleter>;

} // namespace ffi

#endif // RUST_ACCUMULATOR_PTR_HPP
