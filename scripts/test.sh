#!/usr/bin/env bash
# Runs Rust FFI integration tests and verifies the standalone C++ host binary exits cleanly.
#
# Example usage:
#   ./scripts/test.sh

set -euo pipefail

source scripts/shared/build_cpp_host.sh

cargo test
cargo build --lib
build_cpp_host
./target/debug/cpp-host
