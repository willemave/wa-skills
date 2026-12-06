#!/bin/sh
# Format, lint and test the Rust tools. Run before you commit tool changes.
set -eu
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --release --all-targets --quiet -- -D warnings
cargo test --release --quiet
