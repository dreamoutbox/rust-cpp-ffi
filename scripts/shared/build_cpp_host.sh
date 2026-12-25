#!/usr/bin/env bash
# Shared helper: compiles and links the standalone C++ host binary against Rust's staticlib.
#
# Example usage:
#   source scripts/shared/build_cpp_host.sh
#   build_cpp_host

build_cpp_host() {
    local cxx="${CXX:-g++}"
    local rust_lib="target/debug/librust_cpp_ffi.a"
    local output_bin="target/debug/cpp-host"

    if [[ ! -f "${rust_lib}" ]]; then
        echo "Error: ${rust_lib} not found. Run 'cargo build' first." >&2
        return 1
    fi

    local compile_flags=(
        -std=c++17     # Use the C++17 standard (required for std::string_view, etc.)
        -Wall          # Enable standard compiler warnings
        -Wextra        # Enable additional warnings beyond -Wall
        -Werror        # Treat all warnings as build errors
        -O2            # Enable level-2 optimizations
        -Icpp/include  # Add public C ABI headers directory to #include search path
        -Icpp/src      # Add internal C++ headers directory to #include search path
    )

    local cpp_sources=(
        cpp/src/cpp_host_main.cpp
        cpp/src/counter.cpp
        cpp/src/cpp_array_ffi.cpp
        cpp/src/cpp_counter_ffi.cpp
        cpp/src/cpp_ffi.cpp
    )

    local rust_link_args=()
    if [[ "$(uname -s)" == "Darwin" ]]; then
        # macOS ld64 resolves archive symbols iteratively without --start-group/--end-group.
        rust_link_args=("${rust_lib}")
    else
        # -Wl,<flag> forwards flags directly to the GNU linker (ld):
        # --start-group / --end-group rescans the archive repeatedly to resolve cyclic
        # symbol references between the C++ objects and Rust's staticlib.
        rust_link_args=(-Wl,--start-group "${rust_lib}" -Wl,--end-group)
    fi

    local system_libs=(
        -lpthread  # POSIX threads (required by Rust std threading/sync)
        -ldl       # Dynamic loader APIs like dlopen/dlsym (required by Rust std on Linux)
        -lm        # C math library (used by std::hypot, std::llround, and float math)
    )

    # -o sets the output executable path.
    "${cxx}" \
        "${compile_flags[@]}" \
        "${cpp_sources[@]}" \
        "${rust_link_args[@]}" \
        "${system_libs[@]}" \
        -o "${output_bin}"
}
