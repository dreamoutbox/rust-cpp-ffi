#ifndef COUNTER_HPP
#define COUNTER_HPP

#include <cstdint>
#include <string>

namespace ffi {

// Stateful C++ class exposed across FFI solely through the opaque `CppCounterHandle`.
class Counter {
public:
    // Creates a counter with a non-empty `label` and `initial_value`.
    // Throws `std::invalid_argument` if `label` is empty.
    // Example: ffi::Counter counter("requests", 0);
    Counter(std::string label, std::int64_t initial_value);

    // Adds `delta` with overflow checking and returns the updated value.
    // Throws `std::overflow_error` if the sum would overflow `int64_t`.
    // Example: int64_t next = counter.add(5);
    std::int64_t add(std::int64_t delta);

    // Returns the current counter value without modifying state.
    std::int64_t value() const noexcept;

    // Formats "<label>: <value>" using C++ string operations.
    std::string summary() const;

private:
    std::string label_;
    std::int64_t value_;
};

} // namespace ffi

#endif // COUNTER_HPP
