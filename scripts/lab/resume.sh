#!/bin/bash
# Existing workspace as cwd. No Intel encode, no AppImage and no system changes.
set -euo pipefail
umask 077
export PATH=/usr/bin:/bin
unset LD_PRELOAD LD_LIBRARY_PATH BASH_ENV ENV PYTHONPATH PYTHONHOME FLATPAK_BWRAP FLATPAK_USER_DIR FLATPAK_CONFIG_DIR FLATPAK_SYSTEM_DIR TRIPVIEWER_TEST_DRIVER
[[ $EUID -ne 0 ]] || { echo "Run without sudo"; exit 1; }
here=$(cd -- "$(dirname -- "$0")" && pwd -P)
archive=${1:-}
if [[ -z "$archive" ]]; then
    read -r -p "Closed archive, absolute path: " archive </dev/tty
fi
[[ "$archive" == /* ]] || { echo 'Absolute archive path required'; exit 1; }
exec /usr/bin/python3 -I -B "$here/guard.py" "$archive"
