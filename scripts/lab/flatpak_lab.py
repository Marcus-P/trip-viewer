"""Use Flatpak's own process-local mounts. Never load a security profile."""

import os
from pathlib import Path
import shlex
import stat
import subprocess

FLATPAK = "/usr/bin/flatpak"
RUNTIME = "org.gnome.Platform/x86_64/51"


def check_tool(path=FLATPAK):
    info = Path(path).stat()
    if (
        not stat.S_ISREG(info.st_mode)
        or info.st_uid
        or info.st_mode & (0o022 | stat.S_ISUID | stat.S_ISGID)
    ):
        raise RuntimeError("Need a system-owned, non-setuid Flatpak")
    if os.getuid() == 0 or os.geteuid() != os.getuid():
        raise RuntimeError("Use an ordinary desktop account")


def install(bundle, root, app_id):
    # Same temporary installation as upstream real_app.install_flatpak, without
    # touching .var/app or using the desktop's user installation as a target.
    private = root / "installed"
    config = root / "install-config"
    config.mkdir()
    env = dict(
        os.environ,
        LC_ALL="C.UTF-8",
        FLATPAK_USER_DIR=str(private),
        FLATPAK_CONFIG_DIR=str(config),
        XDG_DATA_HOME=str(root / "install-data"),
        XDG_CACHE_HOME=str(root / "install-cache"),
        XDG_CONFIG_HOME=str(root / "install-settings"),
    )
    subprocess.run(
        [FLATPAK, "install", "--user", "--noninteractive", "--no-deps", "--no-related", str(bundle)],
        env=env,
        cwd=root,
        check=True,
        timeout=120,
    )
    deployment = (private / "app" / app_id / "x86_64/master/active").resolve(strict=True)
    if not deployment.is_relative_to(private) or not (deployment / "files/bin/tripviewer").is_file():
        raise RuntimeError("Unexpected temporary deployment")
    if "runtime=" + RUNTIME not in (deployment / "metadata").read_text().splitlines():
        raise RuntimeError("Unexpected Flatpak runtime")
    return deployment


# Run within the *same* mount namespace as the measured process. No test
# writes to the original archive. stat -c follows the actual bind mounts.
CHECK = r"""
set -eu
fail() { echo "F12 isolation check failed. Trip Viewer was not started." >&2; exit 78; }
[ "$(id -u)" != 0 ] || fail
[ "$(stat -Lc '%d:%i' "$1")" = "$2" ] || fail
[ ! -w "$1" ] && [ -r "$1" ] || fail
# Require an actual read-only mount, not merely a non-writable directory.
found=no
while read -r mid parent dev root mount opts rest; do
    case "$mount" in
        "$6/.tripviewer") continue ;;
        "$6") found=yes ;;
        "$6"/*) ;;
        *) continue ;;
    esac
    case ",$opts," in *,ro,*) ;; *) fail ;; esac
done < /proc/self/mountinfo
[ "$found" = yes ] || fail
[ "$(stat -Lc '%d:%i' "$1/.tripviewer")" = "$3" ] || fail
[ -w "$1/.tripviewer" ] && [ -f "$1/.tripviewer/tripviewer.db" ] || fail
[ "$(stat -Lc '%d:%i' "$XDG_DATA_HOME")" = "$4" ] || fail
[ -f "$XDG_DATA_HOME/com.tripviewer.app/settings.json" ] || fail
[ ! -e "$5" ] || fail
shift 6
exec /app/bin/tripviewer "$@"
"""


def identity(path):
    s = path.stat()
    return f"{s.st_dev}:{s.st_ino}"


def launcher(root, archive, deployment, app_id, write_program):
    # flatpak build defaults to host access. Always reset it, ignore the
    # package's Context grants, and explicitly expose only the required paths.
    if any(c in str(archive) for c in ":=\n\r\\") or archive == Path("/"):
        raise ValueError("Unsupported archive path for Flatpak mounts")
    profile, private = root / "profile", root / "metadata"
    meta = deployment / "lab-metadata"
    meta.write_text(f"[Application]\nname={app_id}\nruntime={RUNTIME}\n")
    canary = root / "outside"
    canary.touch()
    base = "/var/tmp/f12"
    options = [
        FLATPAK,
        "build",
        "--runtime",
        "--readonly",
        "--die-with-parent",
        "--metadata=lab-metadata",
        "--nofilesystem=host:reset",
        f"--filesystem={archive}:ro",
        f"--bind-mount={archive}/.tripviewer={private}",
        f"--bind-mount={base}={profile}",
        "--build-dir=/app",
        "--share=network",
        "--share=ipc",
        "--device=dri",
        "--socket=pulseaudio",
        "--socket=wayland" if os.environ.get("WAYLAND_DISPLAY") else "--socket=x11",
        "--env=TAURI_AUTOMATION=true",
        "--env=TAURI_WEBVIEW_AUTOMATION=true",
        f"--env=HOME={base}",
        f"--env=XDG_DATA_HOME={base}/data",
        f"--env=XDG_CONFIG_HOME={base}/config",
        f"--env=XDG_CACHE_HOME={base}/cache",
        f"--env=XDG_STATE_HOME={base}/state",
    ]
    # Flatpak's build environment can omit locale variables. Forward only
    # locale settings, while keeping host CLI tools' messages in English.
    for name in (
        "LANG",
        "LANGUAGE",
        "LC_ALL",
        "LC_MESSAGES",
        "LC_CTYPE",
        "LC_NUMERIC",
        "LC_TIME",
        "LC_COLLATE",
        "LC_MONETARY",
        "LC_PAPER",
        "LC_NAME",
        "LC_ADDRESS",
        "LC_TELEPHONE",
        "LC_MEASUREMENT",
        "LC_IDENTIFICATION",
    ):
        if name in os.environ:
            options.append(f"--env={name}={os.environ[name]}")
    args = [
        str(deployment),
        "/bin/sh",
        "-c",
        CHECK,
        "lab",
        str(archive),
        identity(archive),
        identity(private),
        identity(profile / "data"),
        str(canary),
        str(archive).replace(" ", r"\040").replace("\t", r"\011"),
    ]
    return write_program(
        root / "start",
        "exec env LC_ALL=C.UTF-8 "
        + shlex.join(options)
        + ' "--env=WEBKIT_INSPECTOR_SERVER=${WEBKIT_INSPECTOR_SERVER:?}" '
        + shlex.join(args)
        + ' "$@"',
    )
