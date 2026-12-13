#!/usr/bin/env python3
"""Activate a native rc.9 prepared archive on Ubuntu without copying media.

Close Trip Viewer first. Source archives are never changed or deleted.
The private activation journal retains exact old/new Evidence Test settings.
Without --apply, only validate. Reports contain aggregate counts, no private paths.
"""
import argparse
import base64
from contextlib import contextmanager, closing
import ctypes
import errno
import fcntl
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import sqlite3
import stat
import sys
import tempfile
import time

DATABASES = ('tripviewer.db', 'archive-extras-v1.sqlite')
JOURNAL = 'ACTIVATION.json'


class ActivationError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise ActivationError(message)


def regular(path):
    require(path.is_file() and not path.is_symlink(), 'Expected a regular file; stopped without overwriting data.')
    return path


def directory(path):
    require(path.is_dir() and not path.is_symlink(), 'Expected a real directory; stopped without overwriting data.')
    return path


def digest(path):
    with regular(path).open('rb') as stream:
        value = hashlib.sha256()
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            value.update(chunk)
    return value.hexdigest()


def encoded_hash(value):
    require(isinstance(value, str) and re.fullmatch('[0-9a-f]{64}', value), 'Invalid checksum in local recovery metadata.')
    return value


def sync_directory(path):
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def move_no_replace(source, target):
    # Both staged directories are already on the destination filesystem.
    # Linux RENAME_NOREPLACE refuses even a racing empty destination directory.
    libc = ctypes.CDLL(None, use_errno=True)
    rename = getattr(libc, 'renameat2', None)
    require(rename is not None, 'Atomic no-overwrite rename is unavailable on this system.')
    rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    rename.restype = ctypes.c_int
    if rename(-100, os.fsencode(source), -100, os.fsencode(target), 1):
        value = ctypes.get_errno()
        raise OSError(value, 'Atomic publication refused; original archives are retained.')
    sync_directory(source.parent)
    sync_directory(target.parent)


def atomic_write(path, data, replace):
    fd, temporary = tempfile.mkstemp(prefix='.tripviewer-activation-', dir=path.parent)
    temporary = Path(temporary)
    try:
        with os.fdopen(fd, 'wb') as stream:
            os.fchmod(stream.fileno(), 0o600)
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
        if replace:
            require(not path.is_symlink(), 'Refusing to replace linked activation data.')
            os.replace(temporary, path)
            sync_directory(path.parent)
        else:
            move_no_replace(temporary, path)
    finally:
        if temporary.exists():
            temporary.unlink()


def read_json(path):
    return json.loads(regular(path).read_text(encoding='utf-8'))


def save_journal(stage, journal, replace=True):
    atomic_write(stage / JOURNAL, (json.dumps(journal, indent=2) + '\n').encode(), replace)


@contextmanager
def exclusive_activation(stage):
    flags = os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW
    fd = os.open(stage / '.activation.lock', flags, 0o600)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield
    finally:
        os.close(fd)


def assert_closed(source, target):
    for proc in Path('/proc').iterdir():
        if not proc.name.isdigit() or int(proc.name) == os.getpid():
            continue
        try:
            if proc.stat().st_uid != os.getuid():
                continue
            name = (proc / 'comm').read_text().strip().casefold()
            require(not name.startswith(('tripviewer', 'trip-viewer')), 'Close every Trip Viewer instance before activation.')
            for fd in (proc / 'fd').iterdir():
                try:
                    opened = Path(os.readlink(fd))
                except OSError:
                    continue
                if opened in {root / '.tripviewer' / name for root in (source, target) for name in DATABASES}:
                    raise ActivationError('A database tool still has this archive open. Close it before activation.')
        except (FileNotFoundError, PermissionError, ProcessLookupError):
            continue


def connection(path):
    db = sqlite3.connect(regular(path).as_uri() + '?mode=ro', uri=True, timeout=2)
    db.execute('PRAGMA query_only=ON')
    return db


def original_path(root, value):
    require(isinstance(value, str) and value and '\\' not in value, 'Unsupported stored path; no activation performed.')
    path = Path(value)
    require('..' not in path.parts, 'Parent traversal is not a verified archive path.')
    return (path if path.is_absolute() else root / path).resolve()


def planned_settings(raw, target, opened_ms):
    data = json.loads(raw)
    require(isinstance(data, dict), 'Unknown Evidence Test settings layout.')
    version = data.get('schema_version', 0)
    require(type(version) is int and version in (0, 1), 'Unknown Evidence Test settings schema.')
    roots = data.get('cross_os_migrated_archives', [])
    recent = data.get('recent_archives', [])
    require(isinstance(roots, list) and all(isinstance(value, str) for value in roots), 'Invalid archive migration settings.')
    require(isinstance(recent, list) and all(isinstance(value, dict) and isinstance(value.get('path'), str) for value in recent), 'Invalid recent-archive settings.')
    data['last_archive'] = str(target)
    # Native preparation already verified and normalized the new root while
    # retaining original UUIDs. Do not run legacy ID rebuilding at startup.
    data['cross_os_migrated_archives'] = roots if str(target) in roots else roots + [str(target)]
    data['recent_archives'] = [{'path': str(target), 'label': target.name, 'last_opened_ms': opened_ms}] + [value for value in recent if value['path'] != str(target)]
    return (json.dumps(data, indent=2, ensure_ascii=False) + '\n').encode()


def load_plan(stage, settings):
    require(sys.platform.startswith('linux'), 'This tested activation helper requires Linux.')
    require(not stage.is_symlink(), 'Linked preparation directories are not supported.')
    stage = directory(stage.resolve(strict=True))
    require(stage.stat().st_uid == os.getuid() and stat.S_IMODE(stage.stat().st_mode) & 0o077 == 0, 'Preparation must be private to the current account before storing recovery settings.')
    require(stage.name.startswith('.tripviewer-relocation-') and not (stage / 'INCOMPLETE').exists(), 'Preparation is incomplete or unrecognized.')
    manifest_file = stage / 'PREPARED.json'
    manifest = read_json(manifest_file)
    require(manifest.get('version') == 1, 'Unknown preparation format.')
    source = directory(Path(manifest['source']))
    target = directory(Path(manifest['target']))
    require(source.is_absolute() and target.is_absolute() and source.resolve() == source and target.resolve() == target, 'Recovery roots are not canonical.')
    require(source != target and source in target.parents and stage.parent == target, 'Preparation does not belong to this recording subtree.')
    report = manifest['report']
    require(report['stage_directory'] == stage.name and report['activated'] is False and report['source_retained'] is True and report['shared_schema'] == 13, 'Preparation report does not match the requested activation.')
    settings = regular(settings.absolute())
    require(settings.name == 'settings.json' and settings.parent.name == 'com.tripviewer.evidencetest', 'Only the Evidence Test settings may be updated.')
    require(settings.resolve() == settings, 'Linked settings paths are not supported.')
    manifest_hash = digest(manifest_file)
    journal = read_json(stage / JOURNAL) if (stage / JOURNAL).exists() else None
    if journal:
        require(journal.get('version') == 1 and journal['manifest_sha256'] == manifest_hash and journal['settings_file'] == str(settings), 'Activation journal does not match this preparation or profile.')
    return stage, source, target, manifest, manifest_hash, settings, journal


def location(stage_path, target_path, resuming):
    staged = stage_path.exists()
    published = target_path.exists()
    require(staged != published, 'Conflicting or missing prepared directories; nothing was overwritten.')
    if published:
        require(resuming, 'The destination already exists; refusing to overwrite it.')
        return directory(target_path)
    return directory(stage_path)


def verify(stage, source, target, manifest, journal, progress):
    assert_closed(source, target)
    source_db = directory(source / '.tripviewer')
    directory(source / 'Timelapses')
    staged_root = directory(stage / 'prepared')
    db_root = location(staged_root / '.tripviewer', target / '.tripviewer', journal is not None)
    render_root = location(staged_root / 'Timelapses', target / 'Timelapses', journal is not None)
    for root in (source_db, db_root):
        require({path.name for path in root.iterdir()} == set(DATABASES), 'Unknown database files or live journals require inspection first.')
        for name in DATABASES:
            regular(root / name)
    checksums = manifest['database_checksums']
    require(len(checksums) == 2 and {value['name'] for value in checksums} == set(DATABASES), 'Unexpected database checksum inventory.')
    for value in checksums:
        name = value['name']
        require(digest(source_db / name) == encoded_hash(value['source_sha256']), 'The source database changed after preparation. Nothing was activated.')
        require(digest(stage / 'original-snapshots' / name) == encoded_hash(value['snapshot_sha256']), 'A recovery snapshot changed after preparation.')
        require(digest(db_root / name) == encoded_hash(value['prepared_sha256']), 'A prepared database changed after preparation.')
    report = manifest['report']
    with closing(connection(db_root / 'tripviewer.db')) as new, closing(connection(source_db / 'tripviewer.db')) as old:
        require(new.execute('PRAGMA user_version').fetchone()[0] == 13, 'Prepared shared schema is not 13.')
        require(new.execute('PRAGMA quick_check').fetchall() == [('ok',)], 'Prepared database consistency check failed.')
        require(new.execute('SELECT COUNT(*) FROM trips').fetchone()[0] == report['trips_preserved'], 'Prepared trip count differs from the verified report.')
        before = dict(old.execute('SELECT id,master_path FROM segments'))
        after = dict(new.execute('SELECT id,master_path FROM segments'))
        require(before.keys() == after.keys() and len(after) == report['segments_preserved'], 'Prepared segment identities differ.')
        missing = 0
        for key, path in before.items():
            if path and not original_path(source, path).is_file():
                missing += 1
            require((not path and not after[key]) or original_path(source, path) == original_path(target, after[key]), 'An original recording would be rebound to a different file.')
        require(missing == report['original_files_missing_before_preparation'], 'Original file availability changed after preparation; review before switching.')
    with closing(connection(db_root / 'archive-extras-v1.sqlite')) as extra:
        require(extra.execute('PRAGMA user_version').fetchone()[0] == 1, 'Prepared extension schema is not 1.')
        require(extra.execute('PRAGMA quick_check').fetchall() == [('ok',)], 'Prepared extension consistency check failed.')
        for path, size, modified in extra.execute('SELECT file_path,file_size,modified_ns FROM metadata_cache_v1'):
            media = original_path(target, path)
            info = media.stat()
            require(info.st_size == size and str(info.st_mtime_ns) == modified, 'An original file fingerprint changed; cached analysis needs review before switching.')
    items = manifest['render_checksums']
    require(len(items) == report['verified_render_files'], 'Render checksum inventory differs from the verified report.')
    expected = set()
    total = 0
    for index, value in enumerate(items):
        relative = PurePosixPath(value['path'])
        require(relative.parts and not relative.is_absolute() and '..' not in relative.parts and '\\' not in str(relative), 'Unsafe rendered-file path in recovery metadata.')
        require(str(relative) not in expected, 'Duplicate rendered-file path in recovery metadata.')
        expected.add(str(relative))
        old_file = regular(source / 'Timelapses' / str(relative))
        new_file = regular(render_root / str(relative))
        require(old_file.resolve().is_relative_to((source / 'Timelapses').resolve()) and new_file.resolve().is_relative_to(render_root.resolve()), 'Linked render paths are not supported.')
        expected_hash = encoded_hash(value['sha256'])
        require(digest(old_file) == expected_hash and digest(new_file) == expected_hash, 'A source or prepared render changed after preparation.')
        total += new_file.stat().st_size
        if progress:
            print(f'Checked render {index + 1}/{len(items)}', file=sys.stderr, flush=True)
    actual = set()
    for path in render_root.rglob('*'):
        require(not path.is_symlink(), 'Linked render entries are not supported.')
        if path.is_file():
            actual.add(path.relative_to(render_root).as_posix())
    source_files = set()
    for path in (source / 'Timelapses').rglob('*'):
        require(not path.is_symlink(), 'Linked source render entries are not supported.')
        if path.is_file():
            source_files.add(path.relative_to(source / 'Timelapses').as_posix())
    require(source_files == expected, 'The source render inventory changed after preparation.')
    require(actual == expected and total == report['verified_render_bytes'], 'Rendered files no longer match the prepared inventory.')
    if journal:
        current = settings_hash(Path(journal['settings_file']))
        require(current in {journal['settings_before_sha256'], journal['settings_after_sha256']}, 'Test settings changed during an incomplete activation; retained settings require review.')
    return db_root, render_root


def retain_source_mode(source, prepared):
    # The stage's private parent no longer protects a published directory.
    # Do not expose bits that the original file/directory did not allow.
    old = source.stat()
    new = prepared.stat()
    mode = stat.S_IMODE(old.st_mode) & stat.S_IMODE(new.st_mode) & 0o777
    if old.st_gid != new.st_gid:
        mode &= ~0o070
    if stat.S_IMODE(new.st_mode) != mode:
        os.chmod(prepared, mode)


def retain_published_modes(source, db_root, render_root, target):
    if db_root != target / '.tripviewer':
        retain_source_mode(source / '.tripviewer', db_root)
        for name in DATABASES:
            retain_source_mode(source / '.tripviewer' / name, db_root / name)
    if render_root != target / 'Timelapses':
        retain_source_mode(source / 'Timelapses', render_root)
        for path in render_root.rglob('*'):
            retain_source_mode(source / 'Timelapses' / path.relative_to(render_root), path)


def settings_hash(path):
    return digest(path)


def result(manifest, activated, already=False):
    report = manifest['report']
    return {'activated': activated, 'already_activated': already, 'source_retained': all((Path(manifest['source']) / '.tripviewer' / name).is_file() for name in DATABASES) and (Path(manifest['source']) / 'Timelapses').is_dir(),
            'shared_schema': 13, 'trips_preserved': report['trips_preserved'],
            'segments_preserved': report['segments_preserved'],
            'outside_target_segments_preserved': report['outside_target_segments_preserved'],
            'verified_render_files': report['verified_render_files'],
            'verified_render_bytes': report['verified_render_bytes'],
            'recalculation_performed': False}


def activate(stage, settings, apply=False, progress=False):
    stage, source, target, manifest, manifest_hash, settings, journal = load_plan(stage, settings)
    if journal and journal['state'] == 'complete':
        directory(target / '.tripviewer')
        directory(target / 'Timelapses')
        return result(manifest, True, already=True)
    if not apply:
        planned_settings(regular(settings).read_bytes(), target, 0)
        verify(stage, source, target, manifest, journal, progress)
        return result(manifest, False)
    with exclusive_activation(stage):
        # Re-read after acquiring the lock: another activation might have ended.
        stage, source, target, manifest, manifest_hash, settings, journal = load_plan(stage, settings)
        if journal and journal['state'] == 'complete':
            return result(manifest, True, already=True)
        if journal is None:
            before = regular(settings).read_bytes()
            after = planned_settings(before, target, int(time.time() * 1000))
        else:
            require(settings_hash(settings) in {journal['settings_before_sha256'], journal['settings_after_sha256']}, 'Test settings changed during an incomplete activation; retained settings require review.')
        db_root, render_root = verify(stage, source, target, manifest, journal, progress)
        if journal is None:
            require(regular(settings).read_bytes() == before, 'Test settings changed during validation; no activation was started.')
            journal = {'version': 1, 'state': 'checked', 'manifest_sha256': manifest_hash,
                       'settings_file': str(settings),
                       'settings_before_base64': base64.b64encode(before).decode(),
                       'settings_after_base64': base64.b64encode(after).decode(),
                       'settings_before_sha256': hashlib.sha256(before).hexdigest(),
                       'settings_after_sha256': hashlib.sha256(after).hexdigest()}
            save_journal(stage, journal, replace=False)
        before = base64.b64decode(journal['settings_before_base64'], validate=True)
        after = base64.b64decode(journal['settings_after_base64'], validate=True)
        require(hashlib.sha256(before).hexdigest() == journal['settings_before_sha256'] and hashlib.sha256(after).hexdigest() == journal['settings_after_sha256'], 'Settings recovery data is damaged.')
        assert_closed(source, target)
        retain_published_modes(source, db_root, render_root, target)
        if render_root != target / 'Timelapses':
            move_no_replace(render_root, target / 'Timelapses')
        journal['state'] = 'renders_published'
        save_journal(stage, journal)
        if db_root != target / '.tripviewer':
            move_no_replace(db_root, target / '.tripviewer')
        journal['state'] = 'archive_published'
        save_journal(stage, journal)
        assert_closed(source, target)
        current = settings_hash(settings)
        require(current in {journal['settings_before_sha256'], journal['settings_after_sha256']}, 'Test settings changed before publication; original archive retained.')
        if current != journal['settings_after_sha256']:
            atomic_write(settings, after, replace=True)
        journal['state'] = 'complete'
        save_journal(stage, journal)
        return result(manifest, True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--stage', type=Path, required=True)
    parser.add_argument('--settings', type=Path, required=True)
    parser.add_argument('--apply', action='store_true')
    args = parser.parse_args()
    try:
        report = activate(args.stage, args.settings, args.apply, progress=True)
    except (ActivationError, OSError, sqlite3.Error, ValueError, KeyError, TypeError) as error:
        # Never include paths or payloads from SQLite/OS/JSON exception messages.
        message = str(error) if isinstance(error, ActivationError) else 'Activation stopped. Source archive retained; rerun the same command with all apps closed or report this failure.'
        print(json.dumps({'activated': False, 'source_retained': True, 'error': message}, indent=2))
        return 1
    print(json.dumps(report, indent=2))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
