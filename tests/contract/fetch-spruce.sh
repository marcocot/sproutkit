#!/bin/sh
# Downloads the spruce files the contract tests compare against.
# Usage: fetch-spruce.sh <ref>   (a tag such as v4.7.0, or a branch such as Development)
set -eu

[ $# -eq 1 ] || { echo "usage: $0 <ref>" >&2; exit 2; }
ref="$1"
root="$(cd "$(dirname "$0")/../.." && pwd)"
dest="$root/target/spruce/$ref"
base="https://raw.githubusercontent.com/spruceUI/spruceOS/$ref"

mkdir -p "$dest"
curl -fsSL "$base/spruce/scripts/helperFunctions.sh" -o "$dest/helperFunctions.sh"
curl -fsSL "$base/App/PyUI/main-ui/utils/realtime_message_network_listener.py" \
    -o "$dest/realtime_message_network_listener.py"
curl -fsSL "$base/App/PyUI/main-ui/option_select_ui.py" -o "$dest/option_select_ui.py"
echo "fetched spruce $ref into $dest"
