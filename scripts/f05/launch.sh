#!/usr/bin/env bash
# Enter a private mount namespace; run the build and benchmark unprivileged.
set -euo pipefail
umask 077

tools=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
originals=$(realpath -e -- "${1:?Original test archive required}")
work=$(realpath -m -- "${2:?Writable benchmark directory required}")
source=$(realpath -e -- "${3:?Pinned source checkout required}")
base=${4:?Upstream commit required}
candidate=${5:?Encoder candidate commit required}
tool_commit=${6:?Tool commit required}

for tool in sudo unshare mount setpriv findmnt python3 git tar cargo rustc ffmpeg ffprobe; do
    command -v "$tool" >/dev/null || { printf 'Fehlendes Werkzeug: %s\n' "$tool" >&2; exit 1; }
done
[[ "$originals" != / && "$work/" != "$originals/"* && "$source/" != "$originals/"* ]]
python3 - "$originals" <<'PY'
from pathlib import Path
import re
import sys
prefix = sys.argv[1] + "/"
for line in Path("/proc/self/mountinfo").read_text().splitlines():
    point = re.sub(r"\\([0-7]{3})", lambda match: chr(int(match[1], 8)), line.split()[4])
    if point.startswith(prefix):
        sys.exit("Das Originalarchiv enthält einen weiteren Mount. Test nicht gestartet.")
PY
mkdir -p -- "$work"
printf '%s\n' 'Erstlauf: mindestens 24 GiB frei. Grobe Laufzeit: 1–4 Stunden bei nutzbarer VA-API, plus Erstbuild.'
printf '%s\n' 'Trip Viewer und andere Programme, die das Originalarchiv nutzen, vor dem Lauf schließen.'
sudo unshare --mount --propagation private /bin/bash -eu -c '
    originals=$1
    uid=$2
    gid=$3
    shift 3
    mount --bind -- "$originals" "$originals"
    mount -o remount,bind,ro -- "$originals"
    case ",$(findmnt -rn -o VFS-OPTIONS --target "$originals")," in
      *,ro,*) ;;
      *) echo "Read-only archive mount failed." >&2; exit 1 ;;
    esac
    exec setpriv --reuid "$uid" --regid "$gid" --init-groups -- "$@"
' tripviewer-f05 "$originals" "$(id -u)" "$(id -g)"     env "HOME=$HOME" "PATH=$PATH" "CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}"     "RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}"     /usr/bin/python3 "$tools/benchmark.py" --archive "$originals" --work "$work"     --repo "$source" --base "$base" --candidate "$candidate" --tools "$tool_commit"
