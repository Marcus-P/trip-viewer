#!/usr/bin/env bash
# Keep the independent Intel test available even if a desktop prerequisite fails.
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
base=ed46fd8ea4f26edded1a73c566a3eb2e03f7edc6
git -C "$here" cat-file -e "$base^{commit}"
git -C "$here" diff --quiet "$base" HEAD -- scripts/real_app.py scripts/playback-test.py scripts/fake_documents.py
for tool in python3 ffmpeg ffprobe curl; do
    command -v "$tool" >/dev/null || { echo "Missing $tool"; exit 1; }
done
read -r -p "Closed archive, absolute path: " archive </dev/tty
[[ "$archive" == /* && -f "$archive/.tripviewer/tripviewer.db" ]] || { echo 'Missing archive database'; exit 1; }
root=$(pwd -P)
case "$root/" in "$(realpath "$archive")/"*) echo 'Run outside the archive'; exit 1;; esac
echo "Keep Trip Viewer visible. Close other heavy applications. Ctrl+C stops the test."
trap 'exit 130' INT TERM
run_lab() {
    timeout --foreground --kill-after=20s 120m python3 -u -B "$here/run.py" "$@" </dev/tty
}
rc=0
run_lab all --archive "$archive" --output "$root/results" || rc=$?
if (( rc )); then
    echo "Run incomplete (exit $rc). Completed cases remain saved."
    if (( rc == 130 || rc == 124 || rc == 137 )); then exit "$rc"; fi
    if ! python3 -c 'import json,sys;sys.exit("intel" not in json.load(open("results/report.json")))' 2>/dev/null; then
        run_lab intel --output "$root/intel-only"
    fi
    exit "$rc"
fi
echo "Primary results saved. Separate fork AppImage reference follows."
run_lab quick --archive "$archive" --output "$root/fork-reference" --versions fork-v0.14.1
