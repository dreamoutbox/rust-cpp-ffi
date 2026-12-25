#include "counter.hpp"

#include <limits>
#include <stdexcept>
#include <utility>

namespace ffi {

Counter::Counter(std::string label, std::int64_t initial_value)
    : label_(std::move(label)), value_(initial_value) {
    if (label_.empty()) {
        throw std::invalid_argument("counter label must not be empty");
    }
}

std::int64_t Counter::add(std::int64_t delta) {
    constexpr auto kMax = std::numeric_limits<std::int64_t>::max();
    constexpr auto kMin = std::numeric_limits<std::int64_t>::min();

    // Guard against signed integer overflow, which is undefined behavior in C++.
    if (delta > 0 && value_ > kMax - delta) {
        throw std::overflow_error("counter addition overflow");
    }
    if (delta < 0 && value_ < kMin - delta) {
        throw std::overflow_error("counter addition underflow");
    }

    value_ += delta;
    return value_;
}

std::int64_t Counter::value() const noexcept {
    return value_;
}

std::string Counter::summary() const {
    return label_ + ": " + std::to_string(value_);
}

} // namespace ffi
