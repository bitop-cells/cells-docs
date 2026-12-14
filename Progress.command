#!/bin/bash
set -eu
cd "$(dirname "$0")"
export PATH="$PATH:/opt/homebrew/bin:/usr/local/bin:/etc/profiles/per-user/$(id -un)/bin"
exec python3 -B progress/track.py --watch --open
