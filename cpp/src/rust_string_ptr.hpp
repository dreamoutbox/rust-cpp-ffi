#ifndef RUST_STRING_PTR_HPP
#define RUST_STRING_PTR_HPP

#include <memory>

#include "rust_ffi.h"

namespace ffi {

// Custom deleter ensuring Rust-allocated C strings are always freed by Rust's allocator.
struct RustStringDeleter {
    void operator()(char* ptr) const noexcept {
        rust_free_string(ptr);
    }
};

using RustStringPtr = std::unique_ptr<char, RustStringDeleter>;

} // namespace ffi

#endif // RUST_STRING_PTR_HPP
