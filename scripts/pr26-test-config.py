"""Packaging overrides; application source is PR26 commit 06c48df."""
import json
import os
import re
from pathlib import Path
version = "0.5.1-rc." + os.environ["GITHUB_RUN_ID"]
for filename in ["package.json", "package-lock.json"]:
    path = Path(filename)
    data = json.loads(path.read_text())
    data["version"] = version
    if "packages" in data:
        data["packages"][""]["version"] = version
    path.write_text(json.dumps(data, indent=2) + "\n")
for filename, pattern in [
    ("src-tauri/Cargo.toml", r'(\[package\][\s\S]*?\nversion = )"[^" ]+"'),
    ("src-tauri/Cargo.lock", r'(name = "tripviewer"\nversion = )"[^" ]+"'),
]:
    path = Path(filename)
    text, count = re.subn(pattern, lambda m: m[1] + '"' + version + '"', path.read_text(), count=1)
    assert count == 1
    path.write_text(text)
config = {
    "identifier": "com.tripviewer.pr26review",
    "productName": "Trip Viewer PR26 Test",
    "version": version,
    "bundle": {"createUpdaterArtifacts": False, "linux": {"appimage": {"bundleMediaFramework": True}}},
    "plugins": {"updater": {"endpoints": []}},
}
Path("src-tauri/tauri.pr26-test.conf.json").write_text(json.dumps(config))
