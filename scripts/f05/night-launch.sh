#!/usr/bin/env bash
# One privileged setup for both read-only source mounts and the optional Intel sampler.
set -euo pipefail
umask 077
tools=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
nvme=$(realpath -e -- "${1:?NVMe archive required}")
usb=$(realpath -e -- "${2:?USB archive required}")
legacy=$(realpath -m -- "${3:?Previous benchmark required}")
work=$(realpath -m -- "${4:?New NVMe workspace required}")
repo=$(realpath -e -- "${5:?Pinned Git checkout required}")
tool_commit=${6:?Tool commit required}

for tool in systemd-inhibit timeout sudo unshare mount setpriv findmnt python3 git tar     cargo rustc ffmpeg ffprobe; do
    command -v "$tool" >/dev/null || { printf 'Fehlendes Werkzeug: %s\n' "$tool" >&2; exit 1; }
done
python3 - "$nvme" "$usb" "$legacy" "$work" "$repo" "$tools" <<'PY'
from pathlib import Path
import os
import re
import sys

nvme, usb, old, work, repo, tools = map(Path, sys.argv[1:])
if (any(not path.is_dir() or path == path.parent for path in (nvme, usb))
        or nvme.stat().st_dev == usb.stat().st_dev or usb.parent.stat().st_dev != usb.stat().st_dev):
    sys.exit("Separate NVMe-/USB-Archive und einen USB-Nachbarordner verwenden.")
if any(path.is_relative_to(original) for path in (old, work, repo, tools) for original in (nvme, usb)):
    sys.exit("Werkzeuge und Benchmark-Daten müssen außerhalb der Originalarchive liegen.")
if work.is_relative_to(old) or old.is_relative_to(work):
    sys.exit("Alten Benchmark und Arbeitsordner des Nachtlaufs getrennt halten.")
for line in Path("/proc/self/mountinfo").read_text().splitlines():
    point = re.sub(r"\\([0-7]{3})", lambda match: chr(int(match[1], 8)), line.split()[4])
    if any(point.startswith(str(original) + "/") for original in (nvme, usb)):
        sys.exit("Ein Archiv enthält einen weiteren Mount. Nachtbenchmark gestoppt.")
work.mkdir(parents=True, exist_ok=True)
if work.stat().st_dev != nvme.stat().st_dev:
    sys.exit("Berichte und NVMe-Ausgaben müssen auf der NVMe liegen.")
# Verify free space and the ability to create a private test sibling before sudo.
if os.statvfs(work).f_bavail * os.statvfs(work).f_frsize < 16 * 1024**3:
    sys.exit("Mindestens 16 GiB frei auf NVMe erforderlich.")
if os.statvfs(usb.parent).f_bavail * os.statvfs(usb.parent).f_frsize < 4 * 1024**3:
    sys.exit("Mindestens 4 GiB frei auf USB erforderlich.")
if not os.access(usb.parent, os.W_OK):
    sys.exit("Der USB-Nachbarordner ist nicht beschreibbar.")
PY

sudo -v
# Optional package only. A missing package or unsupported counters do not stop the benchmark.
if [[ ! -x /usr/bin/intel_gpu_top ]] &&
   /usr/bin/grep -qsx 0x8086 /sys/class/drm/card*/device/vendor; then
    sudo -n /usr/bin/timeout --kill-after=10s 180s /usr/bin/env DEBIAN_FRONTEND=noninteractive \
        /usr/bin/apt-get -o Acquire::Retries=0 -o DPkg::Lock::Timeout=0         -y --no-install-recommends install intel-gpu-tools ||
        printf '%s\n' 'intel_gpu_top nicht verfügbar. Sonstige Messungen laufen weiter.' >&2
fi
run=$(mktemp -d "$work/run-$(date -u +%Y%m%dT%H%M%SZ)-XXXXXX")
printf 'Lokale Berichte: %s\n' "$run"
systemd-inhibit --what=sleep:idle --mode=block --why="Trip Viewer timed local benchmark"     sudo -n unshare --mount --propagation private /bin/bash -eu -c '
    nvme=$1; usb=$2; uid=$3; gid=$4
    tools=$5; gpu_log=$6
    shift 6
    for original in "$nvme" "$usb"; do
        mount --bind -- "$original" "$original"
        mount -o remount,bind,ro -- "$original"
        case ",$(findmnt -rn -o VFS-OPTIONS --target "$original")," in
          *,ro,*) ;;
          *) echo "Read-only archive mount failed." >&2; exit 1 ;;
        esac
    done
    monitor=; reader=; fifo_dir=; worker=
    cleanup() {
        if [[ -n "$worker" ]]; then kill -TERM "$worker" 2>/dev/null || true; wait "$worker" 2>/dev/null || true; fi
        if [[ -n "$monitor" ]]; then kill -TERM "$monitor" 2>/dev/null || true; wait "$monitor" 2>/dev/null || true; fi
        if [[ -n "$reader" ]]; then wait "$reader" 2>/dev/null || true; fi
        if [[ -n "$fifo_dir" ]]; then rm -f -- "$fifo_dir/stream"; rmdir -- "$fifo_dir"; fi
    }
    trap cleanup EXIT
    trap "exit 130" INT TERM
    if [[ -x /usr/bin/intel_gpu_top ]]; then
        fifo_dir=$(mktemp -d)
        mkfifo "$fifo_dir/stream"
        /usr/bin/timeout --kill-after=5s 28780s             /usr/bin/intel_gpu_top -J -s 1000 -o - >"$fifo_dir/stream" 2>/dev/null &
        monitor=$!
        setpriv --reuid "$uid" --regid "$gid" --init-groups --             /usr/bin/python3 -I "$tools/night_telemetry.py" "$gpu_log" <"$fifo_dir/stream" &
        reader=$!
    fi
    setpriv --reuid "$uid" --regid "$gid" --init-groups --         /usr/bin/timeout --signal=TERM --kill-after=10s 28780s "$@" </dev/null &
    worker=$!
    status=0
    wait "$worker" || status=$?
    worker=
    exit "$status"
' f05-night "$nvme" "$usb" "$(id -u)" "$(id -g)" "$tools" "$run/gpu.jsonl"     env "HOME=$HOME" "PATH=$PATH" "CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}"     "RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}"     /usr/bin/python3 "$tools/night.py" --nvme "$nvme" --usb "$usb"     --legacy "$legacy" --work "$work" --run "$run" --repo "$repo" --tools "$tool_commit"
