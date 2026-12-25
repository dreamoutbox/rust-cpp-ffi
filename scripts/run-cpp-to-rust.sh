#!/usr/bin/env bash
# Builds the Rust staticlib and standalone C++ host, then runs the C++ host demo (C++ -> Rust -> C++).
#
# Example usage:
#   ./scripts/run-cpp-to-rust.sh
#   CXX=clang++ ./scripts/run-cpp-to-rust.sh

set -euo pipefail

source scripts/shared/build_cpp_host.sh

cargo build --lib
build_cpp_host
./target/debug/cpp-host
