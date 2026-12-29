#!/usr/bin/env bash
# Launch a pinned upstream build with isolated writable archive state.
set -euo pipefail
umask 077

tripCommit=${1:?Supply the exact application commit}
tripSource=$(realpath -e -- "${2:?Supply the application source directory}")
tripArchive=$(realpath -e -- "${3:?Supply the existing test archive}")
tripTrack=${4:-upstream}
tripSeedCommit=${5:-}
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
tripCheck=()
case "$tripTrack" in
    route-click-check|route-archived-check)
        [[ -n "$tripSeedCommit" ]] || { echo "A completed benchmark is required." >&2; exit 1; }
        tripCheck=(--verify-seeded)
        ;;
esac
tripResolvedRoot=$(realpath -m -- "$tripRoot")
tripResolvedState=$(realpath -m -- "$tripState")
if [[ -L "$tripState" || -L "$tripView" || -L "$tripState/.tripviewer" || -L "$tripState/Timelapses" ||
      "$tripResolvedRoot/" = "$tripArchive/"* || "$tripResolvedState/" = "$tripArchive/"* ]]; then
    echo 'Choose an archive outside the benchmark workspace.' >&2
    exit 1
fi
mkdir -p -- "$tripRoot" "$tripState" "$tripView" "$tripProfile"
if (( ${#tripCheck[@]} )); then
    # Keep both the earlier failed run and each recheck.
    tripState=$(mktemp -d -- "$tripState/run.XXXXXX")
    tripProfile=$(mktemp -d -- "$tripProfile/run.XXXXXX")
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

tripRenders="$tripState/Timelapses"
tripArchiveOnly=0
if [[ "$tripTrack" = route-archived || "$tripTrack" = route-archived-check ]]; then
    [[ -n "$tripSeedCommit" ]] || { echo "Run the upstream benchmark first." >&2; exit 1; }
    tripArchiveOnly=1
    mkdir -p -- "$tripView/.tripviewer" "$tripView/Timelapses"
fi
if [[ -n "$tripSeedCommit" ]]; then
    [[ "$tripSeedCommit" =~ ^[0-9a-f]{40}$ && "$tripTrack" != upstream ]]
    tripSeed="$(dirname -- "$tripArchive")/.tripviewer-upstream-${tripSeedCommit:0:7}"
    [[ "$(<"$tripSeed/.source")" = "$tripArchive" && -f "$tripSeed/.tripviewer/tripviewer.db" ]]
    exec 8<"$tripSeed/.launch-lock"
    flock -n -s 8 || { echo "Close the benchmark before reusing its state." >&2; exit 1; }
    tripRenders="$tripSeed/Timelapses"
    if [[ ! -e "$tripState/.tripviewer/tripviewer.db" ]]; then
        python3 - "$tripSeed/.tripviewer" "$tripState/.tripviewer" <<'PY_BACKUP'
from pathlib import Path
import sqlite3
import sys

source, target = map(Path, sys.argv[1:])
for name in ("gps_cache.db", "tripviewer.db"):
    if (source / name).is_file():
        with sqlite3.connect((source / name).as_uri() + "?mode=ro", uri=True) as original:
            with sqlite3.connect(target / name) as copy:
                original.backup(copy)
PY_BACKUP
    fi
fi

if (( ${#tripCheck[@]} )); then
    # Native startup opens the archive before App.tsx fetches its job list.
    python3 - "$tripProfile" "$tripView" <<'PY_PROFILE'
from pathlib import Path
import json
import sys
profile, view = map(Path, sys.argv[1:])
data = profile / "data/com.tripviewer.app"
data.mkdir(parents=True)
with (data / "settings.json").open("x") as file:
    json.dump({"last_archive": str(view.resolve())}, file)
PY_PROFILE
fi

export CARGO_TARGET_DIR="$tripSource/src-tauri/target"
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
    renders=$4
    archive_only=$5
    readonly_renders=$6
    uid=$7
    gid=$8
    shift 8
    mount --bind -- "$arch" "$arch"
    mount -o remount,bind,ro -- "$arch"
    if [[ "$archive_only" = 1 ]]; then
        mount --bind -- "$view" "$view"
    else
        mount --bind -- "$arch" "$view"
    fi
    mount -o remount,bind,ro -- "$view"
    mount --bind -- "$state/.tripviewer" "$view/.tripviewer"
    mount --bind -- "$renders" "$view/Timelapses"
    if [[ -n "$readonly_renders" ]]; then
        mount -o remount,bind,ro -- "$view/Timelapses"
    fi
    readonly_paths=("$arch" "$view")
    if [[ -n "$readonly_renders" ]]; then readonly_paths+=("$view/Timelapses"); fi
    for path in "${readonly_paths[@]}"; do
        case ",$(findmnt -rn -o VFS-OPTIONS --target "$path")," in
            *,ro,*) ;;
            *) echo "Read-only archive mount verification failed." >&2; exit 1 ;;
        esac
    done
    exec setpriv --reuid "$uid" --regid "$gid" --init-groups -- "$@"
' tripviewer-acceptance "$tripArchive" "$tripView" "$tripState" "$tripRenders" \
    "$tripArchiveOnly" "$tripSeedCommit" "$(id -u)" "$(id -g)" \
    env "HOME=$HOME" "USER=$(id -un)" "LOGNAME=$(id -un)" \
    "PATH=/usr/bin:/bin" "LANG=${LANG:-C.UTF-8}" \
    "DISPLAY=${DISPLAY:-}" "WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-}" \
    "XAUTHORITY=${XAUTHORITY:-$HOME/.Xauthority}" "XDG_SESSION_TYPE=${XDG_SESSION_TYPE:-}" \
    "XDG_RUNTIME_DIR=$tripRuntime" \
    "DBUS_SESSION_BUS_ADDRESS=${DBUS_SESSION_BUS_ADDRESS:-unix:path=$tripRuntime/bus}" \
    "XDG_CONFIG_HOME=$tripProfile/config" "XDG_DATA_HOME=$tripProfile/data" \
    "XDG_CACHE_HOME=$tripProfile/cache" "XDG_STATE_HOME=$tripProfile/state" \
    python3 "$tripSidecar" --upstream --commit "$tripCommit" --archive "$tripView" \
    --reports "$tripRoot/reports" "${tripCheck[@]}" "$CARGO_TARGET_DIR/debug/tripviewer"
