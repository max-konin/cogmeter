#!/bin/sh
# Every Rust check, in the order of cost. The pre-push hook and CI run this.
set -eu
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings

# CI passes --coverage: the tests run once, and `cargo llvm-cov report` reads the result.
if [ "${1:-}" = "--coverage" ]; then
  cargo llvm-cov --workspace --locked --no-report
else
  cargo test --workspace --locked
fi
