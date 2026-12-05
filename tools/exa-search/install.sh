#!/bin/sh
set -eu

script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
release=websearch-0.1.1
build_dir=$(mktemp -d)
trap 'rm -rf "$build_dir"' EXIT
cd "$build_dir"

curl --fail --silent --show-error --location \
    "https://static.crates.io/crates/websearch/$release.crate" -o "$release.crate"
echo "be7d40cde349b61440fa13a5f885698de0a6af896f8827411434dbbb2c1f8c95  $release.crate" | shasum -a 256 --check
tar -xf "$release.crate"
patch -d "$release" -p1 < "$script_dir/websearch-exa-0.1.1.patch"

cargo install --locked --force --root "$HOME/.cargo" --path "$release"
mkdir -p "$HOME/.local/bin"
install -m 755 "$script_dir/bin/exa-search" "$HOME/.local/bin/exa-search"
