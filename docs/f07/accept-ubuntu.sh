#!/usr/bin/env bash
set -euo pipefail
umask 077

base=23f872447751285a3e2633d6a2adefbb9b016243
lab=955b8c8605796fe24abbf9312f858e34a260a453
fp=/usr/bin/flatpak

[[ $EUID -ne 0 && $(uname -m) == x86_64 ]] || { echo "Use an unprivileged x86-64 Ubuntu desktop."; exit 1; }
for tool in git node npm rustup python3; do
    command -v "$tool" >/dev/null || { echo "Missing $tool."; exit 1; }
done
for runtime in org.gnome.Sdk//51 org.gnome.Platform//51; do
    "$fp" info "$runtime" >/dev/null || { echo "Missing $runtime. No packages were installed."; exit 1; }
done
archive=${1:-"/media/$(id -un)/Seagate Expansion Drive/TripViewer-PR21-Testarchiv-5dbdaf9"}
archive=$(realpath -e -- "$archive")
[[ -f "$archive/.tripviewer/tripviewer.db" ]] || { echo "Missing archive database."; exit 1; }

work=$(realpath -m "$HOME/Downloads/TripViewer-F12-135750f/f07-acceptance")
case "$work/" in "$archive/"*) echo "Keep the build outside the archive."; exit 1 ;; esac
mkdir -p "$work"
source_dir="$work/source"
if [[ ! -d "$source_dir/.git" ]]; then
    git init -q "$source_dir"
fi
if ! git -C "$source_dir" cat-file -e "$base^{commit}" 2>/dev/null; then
    git -C "$source_dir" fetch --no-tags https://github.com/chrisl8/trip-viewer.git "$base"
fi
lab_source="$HOME/Downloads/TripViewer-F12-135750f/source"
if ! git -C "$lab_source" cat-file -e "$lab^{commit}" 2>/dev/null; then
    lab_source="$source_dir"
    git -C "$lab_source" fetch --no-tags --depth=1 https://github.com/Marcus-P/trip-viewer.git "$lab"
fi
lab_tools="$work/lab-tools"
mkdir -p "$lab_tools"
git -C "$lab_source" archive "$lab" scripts | tar -xf - -C "$lab_tools"

for branch in work/upstream-map-following work/upstream-map-following-settings; do
    cd -- "$source_dir"
    case "$branch" in
        work/upstream-map-following) expected=c5ba15a1408b0472442ae39983242325bf8bc4ab ;;
        work/upstream-map-following-settings) expected=4b5a3628913764c2a6ebc5f5b85047f5c8ef3970 ;;
    esac
    if ! git cat-file -e "$expected^{commit}" 2>/dev/null; then
        git fetch --no-tags https://github.com/Marcus-P/trip-viewer.git "$expected"
    fi
    git switch --detach "$expected"
    revision=$(git rev-parse HEAD)
    [[ "$revision" == "$expected" ]] || { echo "Unexpected candidate revision."; exit 1; }
    out="$work/$revision"
    mkdir -p "$out"
    bundle="$out/candidate.flatpak"
    if [[ ! -f "$bundle" ]]; then
        [[ -d node_modules ]] || npm ci
        bash flatpak/build.sh "$work/flatpak-build"
        cp -- "$work/flatpak-build/trip-viewer_0.10.3_x86_64.flatpak" "$bundle"
    fi
    if [[ ! -f "$out/session-path" ]]; then
        session=$(mktemp -d "$out/session-XXXXXX")
        python3 -I -B - "$lab_tools/scripts/lab" "$archive" "$bundle" "$session" <<'PY'
from pathlib import Path
import sys
sys.path.insert(0, sys.argv[1])
from linux import prepare, snapshot

archive, bundle, session = map(Path, sys.argv[2:])
seed = session / "seed"
snapshot(archive, seed)
launcher = prepare(bundle, session, archive, seed)
# Reuse the lab's mount checks without starting WebDriver.
script = launcher.read_text()
inspector = ' "--env=WEBKIT_INSPECTOR_SERVER=${WEBKIT_INSPECTOR_SERVER:?}" '
if script.count(inspector) != 1:
    raise SystemExit("Unexpected playback lab launcher.")
script = script.replace(inspector, " ")
for flag in ("--env=TAURI_AUTOMATION=true ", "--env=TAURI_WEBVIEW_AUTOMATION=true "):
    script = script.replace(flag, "", 1)
launcher.write_text(script)
PY
        printf '%s\n' "$session" > "$out/session-path"
    fi
    session=$(cat "$out/session-path")
    printf '\nTesting %s (%s). Close the app to continue.\nPrivate restart command: bash %q\n' "$branch" "$revision" "$session/start"
    bash "$session/start" >"$out/player.log" 2>&1 || {
        tail -40 "$out/player.log" >&2
        exit 1
    }
done
