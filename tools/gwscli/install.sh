#!/bin/bash
# Install Google's Workspace CLI when it is missing.
set -euo pipefail
command -v gwscli >/dev/null && exit 0
if [ -x "$HOME/.local/bin/gwscli" ]; then
  echo "gwscli is installed in ~/.local/bin; add that directory to PATH."
  exit 0
fi
curl -fsSL https://dl.google.com/workspace-cli/install.sh | /bin/bash
echo "gwscli: configure an OAuth client and sign in; see https://developers.google.com/workspace/guides/workspace-cli"
