#!/bin/sh
# Install Cua Driver (no admin rights needed) when it is missing.
set -eu
command -v cua-driver >/dev/null && exit 0
curl -fsSL https://cua.ai/driver/install.sh | /bin/bash -s -- --no-connect --no-test
echo "cua-driver: run 'cua-driver permissions grant' to allow Accessibility and Screen Recording."
