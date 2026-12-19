"""Packaging-only overrides for the pinned VIOFO/paused-zoom acceptance source."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import sys
import tarfile

root = Path.cwd()
tooling = root.parent / 'tooling'
source = os.environ['SOURCE_SHA']
short = source[:7]
version = os.environ.get('TRIPVIEWER_TEST_VERSION') or '0.3.4-rc.' + os.environ['GITHUB_RUN_ID']
identifier = 'com.tripviewer.viofozoomcheck'
product = 'Trip Viewer VIOFO Zoom Test'
platform = os.environ['TEST_PLATFORM']
out = Path(os.environ['RUNNER_TEMP']) / 'playback-download'


def configure():
    for name in ['prepare-release-licenses.py', 'native_diagnostics.py',
                 'check-appimage-codecs.sh', 'prepare-windows-nsis.py',
                 'validate-desktop-package.py', 'test_native_packaging.py']:
        shutil.copyfile(tooling / 'scripts' / name, root / 'scripts' / name)
    shutil.copyfile(tooling / 'THIRD_PARTY_NOTICES.md', root / 'THIRD_PARTY_NOTICES.md')
    for name in ['package.json', 'package-lock.json']:
        path = root / name
        data = json.loads(path.read_text(encoding='utf-8'))
        data['version'] = version
        if name == 'package-lock.json':
            data['packages']['']['version'] = version
        path.write_text(json.dumps(data, indent=2) + '\n', encoding='utf-8')
    path = root / 'src-tauri/Cargo.toml'
    text = path.read_text(encoding='utf-8')
    text, count = re.subn(r'(\[package\][\s\S]*?\nversion = )"[^"]+"',
                         lambda m: m[1] + '"' + version + '"', text, count=1)
    assert count == 1
    path.write_text(text, encoding='utf-8')
    path = root / 'src-tauri/Cargo.lock'
    text, count = re.subn(r'(name = "tripviewer"\nversion = )"[^"]+"',
                         lambda m: m[1] + '"' + version + '"',
                         path.read_text(encoding='utf-8'), count=1)
    assert count == 1
    path.write_text(text, encoding='utf-8')
    names = ['LICENSE', 'THIRD_PARTY_NOTICES.md', 'NODE_RUNTIME_LICENSES.txt',
             'RUST_DEPENDENCY_LICENSES.txt', 'NODE_RUNTIME_LICENSE_TEXTS.tar.gz',
             'RUST_DEPENDENCY_LICENSE_TEXTS.tar.gz']
    config = {
        'productName': product, 'version': version, 'identifier': identifier,
        'build': {'beforeBuildCommand': ''},
        'app': {'windows': [{
            'title': 'VIOFO Zoom Test ' + short,
            'width': 1280, 'height': 760, 'minWidth': 720, 'minHeight': 600,
            'visible': False, 'backgroundColor': '#0a0a0a'
        }]},
        'bundle': {
            'createUpdaterArtifacts': False, 'licenseFile': '../LICENSE',
            'resources': {'../release-assets/' + name: 'licenses/' + name for name in names},
            'linux': {'appimage': {'bundleMediaFramework': True}},
            'windows': {
                'allowDowngrades': False,
                'webviewInstallMode': {'type': 'downloadBootstrapper', 'silent': True},
                'nsis': {'installMode': 'currentUser', 'languages': ['English', 'German']}
            }
        },
        'plugins': {'updater': {'endpoints': []}}
    }
    (root / 'src-tauri/tauri.viofo-playback-test.conf.json').write_text(
        json.dumps(config, indent=2) + '\n', encoding='utf-8')
    print('Isolated test version:', version, identifier, flush=True)


def info():
    return (f'VIOFO paused-zoom acceptance test\nVersion: {version}\n'
            f'Application source: {source}\nCamera base: c27cfa2c68968ccf45ff3ae558ee885d7db61d97\n'
            'Linux fix: 287b915ad8b8d9075977cac56046000ef5cc3f41\n'
            'Playback PR26: 00b7d51eed5653630b1697ea43e215910e560d47\n'
            'Paused zoom: 7aa0f795d1762e4fbb9cfe5f06749e9f65a70f85\n'
            f'Identifier: {identifier}\nShared archive schema: 13\n'
            + ('Build: local Ubuntu 24.04 container; verified package download.\n' if 'TRIPVIEWER_TEST_VERSION' in os.environ else f'Build: https://github.com/{os.environ["GITHUB_REPOSITORY"]}/actions/runs/{os.environ["GITHUB_RUN_ID"]}\n')
            + 'No NVENC, GPS-cache database, settings redesign or fork 0.15 archive changes.\n'
            'Original source authorship, icons and MIT notices retained. Codex assisted preparation.\n')


def package():
    out.mkdir(exist_ok=True)
    if platform == 'Windows':
        files = list((root / 'src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis').glob('*.exe'))
        assert len(files) == 1, files
        asset = out / f'TripViewer-VIOFO-Zoom-{short}-Windows-x64-Setup.exe'
        shutil.copyfile(files[0], asset)
        (out / 'BUILD_INFO-Windows.txt').write_text(info(), encoding='utf-8')
    else:
        files = list((root / 'src-tauri/target/release/bundle/appimage').glob('*.AppImage'))
        assert len(files) == 1, files
        folder = out / ('TripViewer-VIOFO-Zoom-' + short)
        folder.mkdir()
        image = folder / 'TripViewer-VIOFO-Zoom.AppImage'
        shutil.copyfile(files[0], image)
        image.chmod(0o755)
        shutil.copytree(root / 'release-assets', folder / 'licenses')
        appdir = root / 'src-tauri/target/release/bundle/appimage' / (product + '.AppDir')
        if (appdir / 'usr/share/doc').is_dir():
            with tarfile.open(folder / 'licenses/BUNDLED_NATIVE_COPYRIGHTS.tar.gz', 'w:gz') as archive:
                archive.add(appdir / 'usr/share/doc', arcname='.')
        shutil.copyfile(Path(__file__).with_name('start.sh'), folder / 'start.sh')
        (folder / 'start.sh').chmod(0o755)
        (folder / 'BUILD_INFO.txt').write_text(info(), encoding='utf-8')
        (folder / 'README.md').write_text('''# VIOFO paused-zoom test

Chris' camera branch plus the isolated Linux startup and PR26 playback fixes, with paused-frame zoom.
This is not the full fork or the separate NVENC contribution. Shared schema is 13.
Separate test application settings and disabled updates do not replace the stable app.
Original recordings are unchanged. Select the intended recording folder explicitly.

Ubuntu x86_64: run ./start.sh. Extraction happens once and is reused on later starts.
Built on Ubuntu 24.04; Ubuntu 26.04 is an additional owner acceptance target.
Check Original x1 with 2CH/3CH driving, parking and RO clips: Play then quickly Pause,
seek and resume, seek while playing, switch the enlarged camera, fullscreen/Pause/Play.
Pause and scroll to zoom, drag to pan, and use the zoom/reset buttons. Resume or change segment to restore the normal view.
Only the enlarged camera should be audible. Report any remaining echo separately
from visible picture drift. No new long timelapse generation run is needed.
Native build/codec/start checks are not camera or GPU hardware certification.
Copyright and dependency notices are included under licenses/.
''', encoding='utf-8')
        asset = out / f'TripViewer-VIOFO-Zoom-{short}-Ubuntu-x86_64.tar.gz'
        with tarfile.open(asset, 'w:gz', compresslevel=1) as archive:
            archive.add(folder, arcname=folder.name)
    digest = hashlib.file_digest(asset.open('rb'), 'sha256').hexdigest()
    (out / f'SHA256SUMS-{platform}.txt').write_text(digest + '  ' + asset.name + '\n', encoding='utf-8')
    print(asset.name, digest, flush=True)


{'configure': configure, 'package': package}[sys.argv[1]]()
