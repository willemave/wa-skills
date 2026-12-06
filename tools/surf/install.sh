#!/bin/sh
# Install the surf CLI and its Chrome native host when surf is missing. surf links its own skill.
set -eu
command -v surf >/dev/null && exit 0
command -v npm >/dev/null || brew install node
npm install -g surf-cli
surf install
echo "surf: in chrome://extensions turn on Developer mode, click Load unpacked, and choose $(surf extension-path)"
