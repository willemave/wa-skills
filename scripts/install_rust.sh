#!/bin/sh
# Install the Rust toolchain, which builds the tools in this repo, when cargo is missing.
set -eu
command -v cargo >/dev/null && exit 0
test -x "$HOME/.cargo/bin/cargo" && exit 0
curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal
