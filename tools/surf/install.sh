#!/bin/sh
# Install the surf CLI and its Chrome native host. surf links its own skill.
set -eu
npm install -g surf-cli
surf install
echo "Then in chrome://extensions: turn on Developer mode, click Load unpacked, choose: $(surf extension-path)"
