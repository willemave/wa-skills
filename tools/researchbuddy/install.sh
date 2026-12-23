#!/bin/sh
# Install researchbuddy from its Homebrew tap, or upgrade a version that lacks
# `start --domain`, which the guidance in this folder needs.
set -eu

supports_domain() {
  "$1" start --help 2>/dev/null | grep -q -e --domain
}

if command -v researchbuddy >/dev/null && supports_domain researchbuddy; then
  exit 0
fi

brew update --quiet
brew install willemave/researchbuddy/researchbuddy
if ! supports_domain "$(brew --prefix)/bin/researchbuddy"; then
  echo "researchbuddy: the Homebrew formula is still a version without 'start --domain'; run the sync again when the tap is updated." >&2
  exit 1
fi

# Before Homebrew, researchbuddy was a uv tool. ~/.local/bin comes first on
# PATH, so an old copy there hides the Homebrew one.
if ! supports_domain researchbuddy && uv tool list 2>/dev/null | grep -q '^researchbuddy '; then
  uv tool uninstall researchbuddy
fi
if ! supports_domain researchbuddy; then
  echo "researchbuddy: an older copy at $(command -v researchbuddy) hides the Homebrew one; remove it." >&2
  exit 1
fi
