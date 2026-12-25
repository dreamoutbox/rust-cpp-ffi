#!/usr/bin/env bash
# Builds and runs the Rust host demo (Rust -> C++ -> Rust).
#
# Example usage:
#   ./scripts/run-rust-to-cpp.sh
#   CXX=clang++ ./scripts/run-rust-to-cpp.sh

set -euo pipefail

cargo build --bin rust-host
./target/debug/rust-host
