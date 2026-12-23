#!/bin/sh
set -eu
cd "$(dirname "$0")"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
command -v stararchive >/dev/null
install -Dm644 stararchive.desktop "$data/applications/stararchive.desktop"
install -Dm644 stararchive.xml "$data/mime/packages/stararchive.xml"
install -Dm644 ../../desktop/src-tauri/icons/128x128.png "$data/icons/hicolor/128x128/apps/stararchive.png"
install -Dm755 stararchive-actions.desktop "$data/kio/servicemenus/stararchive-actions.desktop"
update-mime-database "$data/mime"
update-desktop-database "$data/applications"

