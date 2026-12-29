#!/usr/bin/env bash
# Launch a pinned upstream build with isolated writable archive state.
set -euo pipefail
umask 077

tripCommit=${1:?Supply the exact application commit}
tripSource=${2:?Supply the application source directory}
tripArchive=$(realpath -e -- "${3:?Supply the existing test archive}")
tripTrack=${4:-upstream}
tripSidecar="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/measure-acceptance.py"

[[ "$tripCommit" =~ ^[0-9a-f]{40}$ && "$tripTrack" =~ ^[a-z][a-z0-9-]*$ ]]
[[ -d "$tripArchive" && "$tripArchive" != / ]]
[[ "$(git -C "$tripSource" rev-parse HEAD)" = "$tripCommit" ]]
[[ -z "$(git -C "$tripSource" status --porcelain --untracked-files=no)" ]]
for tripDir in .tripviewer Timelapses; do
    if [[ ! -d "$tripArchive/$tripDir" || -L "$tripArchive/$tripDir" ]]; then
        printf 'The existing test archive must contain a real %s directory.\n' "$tripDir" >&2
        exit 1
    fi
done
# Detect nested mounts before making the read-only view, including paths with spaces.
python3 - "$tripArchive" <<'PY_MOUNTS'
from pathlib import Path
import re
import sys

prefix = sys.argv[1] + "/"
for line in Path("/proc/self/mountinfo").read_text().splitlines():
    mount = re.sub(r"\\([0-7]{3})", lambda match: chr(int(match[1], 8)), line.split()[4])
    if mount.startswith(prefix):
        sys.exit("The archive contains a nested mount. Unmount it before this test.")
PY_MOUNTS

for tripTool in sudo unshare setpriv ffmpeg python3; do
    command -v "$tripTool" >/dev/null
done
tripRoot="$HOME/Downloads/TripViewer-${tripTrack}-${tripCommit:0:7}"
tripState="$(dirname -- "$tripArchive")/.tripviewer-${tripTrack}-${tripCommit:0:7}"
tripView="$tripRoot/archive"
tripProfile="$tripRoot/profile"
mkdir -p -- "$tripRoot" "$tripState" "$tripView" "$tripProfile"
if [[ -L "$tripState" || -L "$tripView" || -L "$tripState/.tripviewer" || -L "$tripState/Timelapses" ||
      "$tripArchive" = "$tripRoot" || "$tripArchive" = "$tripState" ||
      "$tripRoot/" = "$tripArchive/"* || "$tripState/" = "$tripArchive/"* ]]; then
    echo 'Choose an archive outside the benchmark workspace.' >&2
    exit 1
fi
exec 9>"$tripState/.launch-lock"
flock -n 9 || { echo "This measurement workspace is already in use." >&2; exit 1; }
if [[ ! -e "$tripState/.source" ]]; then
    printf '%s\n' "$tripArchive" >"$tripState/.source"
fi
[[ "$(<"$tripState/.source")" = "$tripArchive" ]] || {
    echo 'This measurement workspace already belongs to a different archive.' >&2
    exit 1
}
mkdir -p -- "$tripState/.tripviewer" "$tripState/Timelapses"

export CARGO_TARGET_DIR="$tripRoot/target"
if [[ ! -x "$CARGO_TARGET_DIR/debug/tripviewer" ]]; then
    (
        cd -- "$tripSource"
        npm ci
        npm run build
        cargo build --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
    )
fi
if [[ -n "${XDG_RUNTIME_DIR:-}" ]]; then
    tripRuntime=$XDG_RUNTIME_DIR
else
    tripRuntime="/run/user/$(id -u)"
fi

printf 'Select this archive in Trip Viewer: %s\n' "$tripView"

# sudo is used only for the private bind mounts and dropping privileges.
# The unprivileged application sees the originals on the same filesystem.
sudo unshare --mount --propagation private /bin/bash -eu -c '
    arch=$1
    view=$2
    state=$3
    uid=$4
    gid=$5
    shift 5
    mount --bind -- "$arch" "$arch"
    mount -o remount,bind,ro -- "$arch"
    mount --bind -- "$arch" "$view"
    mount -o remount,bind,ro -- "$view"
    mount --bind -- "$state/.tripviewer" "$view/.tripviewer"
    mount --bind -- "$state/Timelapses" "$view/Timelapses"
    for path in "$arch" "$view"; do
        case ",$(findmnt -rn -o VFS-OPTIONS --target "$path")," in
            *,ro,*) ;;
            *) echo "Read-only archive mount verification failed." >&2; exit 1 ;;
        esac
    done
    exec setpriv --reuid "$uid" --regid "$gid" --init-groups -- "$@"
' tripviewer-acceptance "$tripArchive" "$tripView" "$tripState" "$(id -u)" "$(id -g)" \
    env "HOME=$HOME" "USER=$(id -un)" "LOGNAME=$(id -un)" \
    "PATH=/usr/bin:/bin" "LANG=${LANG:-C.UTF-8}" \
    "DISPLAY=${DISPLAY:-}" "WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-}" \
    "XAUTHORITY=${XAUTHORITY:-$HOME/.Xauthority}" "XDG_SESSION_TYPE=${XDG_SESSION_TYPE:-}" \
    "XDG_RUNTIME_DIR=$tripRuntime" \
    "DBUS_SESSION_BUS_ADDRESS=${DBUS_SESSION_BUS_ADDRESS:-unix:path=$tripRuntime/bus}" \
    "XDG_CONFIG_HOME=$tripProfile/config" "XDG_DATA_HOME=$tripProfile/data" \
    "XDG_CACHE_HOME=$tripProfile/cache" "XDG_STATE_HOME=$tripProfile/state" \
    python3 "$tripSidecar" --upstream --commit "$tripCommit" --archive "$tripView" \
    --reports "$tripRoot/reports" "$CARGO_TARGET_DIR/debug/tripviewer"
