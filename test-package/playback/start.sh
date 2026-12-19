#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
export APPIMAGE="$PWD/TripViewer-VIOFO-Playback.AppImage"
export APPDIR="$PWD/squashfs-root"
if [[ ! -x "$APPDIR/AppRun" ]]; then
    "$APPIMAGE" --appimage-extract >/dev/null
fi
exec "$APPDIR/AppRun" "$@"
