#!/bin/sh
# codex-image runs the Codex CLI. Install Codex when it is missing.
set -eu
command -v codex >/dev/null || brew install --cask codex
codex login status 2>&1 | grep -q "Logged in using ChatGPT" ||
  echo "codex-image: run 'codex login' and sign in with ChatGPT so images use the subscription."
