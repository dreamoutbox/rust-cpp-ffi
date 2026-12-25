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

    if [[ "$(uname -s)" == "Darwin" ]]; then
        "${cxx}" -std=c++17 -Wall -Wextra -Werror -O2 \
            -Icpp/include -Icpp/src \
            cpp/src/cpp_host_main.cpp \
            cpp/src/counter.cpp \
            cpp/src/cpp_array_ffi.cpp \
            cpp/src/cpp_counter_ffi.cpp \
            cpp/src/cpp_ffi.cpp \
            "${rust_lib}" \
            -lpthread -ldl -lm \
            -o "${output_bin}"
    else
        "${cxx}" -std=c++17 -Wall -Wextra -Werror -O2 \
            -Icpp/include -Icpp/src \
            cpp/src/cpp_host_main.cpp \
            cpp/src/counter.cpp \
            cpp/src/cpp_array_ffi.cpp \
            cpp/src/cpp_counter_ffi.cpp \
            cpp/src/cpp_ffi.cpp \
            -Wl,--start-group "${rust_lib}" -Wl,--end-group \
            -lpthread -ldl -lm \
            -o "${output_bin}"
    fi
}
