#!/usr/bin/env bash
# Builds the Rust crate (rlib, staticlib, rust-host) and the standalone C++ host binary.
#
# Example usage:
#   ./scripts/build.sh
#   CXX=clang++ ./scripts/build.sh

set -euo pipefail

source scripts/shared/build_cpp_host.sh

cargo build
build_cpp_host
echo "Built target/debug/rust-host and target/debug/cpp-host"
