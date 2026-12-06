#!/bin/sh
# Install researchbuddy from its Homebrew tap when it is missing.
set -eu
command -v researchbuddy >/dev/null && exit 0
brew install willemave/researchbuddy/researchbuddy
