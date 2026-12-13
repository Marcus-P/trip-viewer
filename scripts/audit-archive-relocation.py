#!/usr/bin/env python3
"""Read-only relocation preflight. No media parsing, writes or uploads.

Close Trip Viewer first. Report aggregates only: no paths, filenames, GPS,
absolute recording times, tag contents or user annotations are printed.
This is an inventory, never permission to move/delete an archive.
"""
import argparse
from collections import Counter, defaultdict
from contextlib import closing
import json
import ntpath
from pathlib import Path
import sqlite3


def connect(path):
    db = sqlite3.connect(path.resolve().as_uri() + '?mode=ro', uri=True, timeout=2)
    db.execute('PRAGMA query_only=ON')
    db.execute('BEGIN')
    return db


def tables(db):
    return {row[0] for row in db.execute(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"
    )}


KNOWN_TABLES = {
    'segments', 'trips', 'tags', 'scan_runs', 'places', 'timelapse_jobs',
    'manual_trip_merges', 'trip_gps', 'settings', 'trip_merge_receipts',
    'media_health_ranges', 'gps_segment_checkpoints', 'trip_bookmarks',
    'trip_gps_provenance', 'metadata_cache_v1',
}


def table_counts(db, names):
    counts = {
        name: db.execute('SELECT COUNT(*) FROM ' + quote(name)).fetchone()[0]
        for name in sorted(names & KNOWN_TABLES)
    }
    counts['unknown_table_count'] = len(names - KNOWN_TABLES)
    return counts


def quote(name):
    return '"' + name.replace('"', '""') + '"'


def locate(value, root):
    if not isinstance(value, str) or not value:
        return None
    # Do not interpret another operating system's absolute paths as relative.
    if ntpath.splitdrive(value)[0] or '\\' in value:
        return None
    path = Path(value)
    return (path if path.is_absolute() else root / path).resolve()


def within(path, root):
    return path == root or root in path.parents


def audit(source, target):
    source = source.resolve(strict=True)
    target = target.resolve(strict=True)
    if not source.is_dir() or not target.is_dir() or source == target:
        raise ValueError('distinct existing folders required')
    result = {
        'report_version': 1,
        'operation': 'read_only_inventory_no_move',
        'target_has_archive_marker': (target / '.tripviewer').exists(),
        'target_has_timelapses': (target / 'Timelapses').exists(),
        'source_archive_directory_is_symlink': (source / '.tripviewer').is_symlink(),
        'source_render_directory_is_symlink': (source / 'Timelapses').is_symlink(),
        'databases': {},
    }
    database_dir = source / '.tripviewer'
    trip_membership = defaultdict(set)
    main = database_dir / 'tripviewer.db'
    with closing(connect(main)) as db:
        names = tables(db)
        required = {'segments', 'trips', 'timelapse_jobs'}
        if not required <= names:
            raise ValueError('required archive tables missing')
        result['schema'] = db.execute('PRAGMA user_version').fetchone()[0]
        result['main_quick_check_ok'] = db.execute('PRAGMA quick_check').fetchall() == [('ok',)]
        counters = Counter(dict.fromkeys(('total', 'inside_target', 'outside_target',
                                          'empty_path', 'unresolved_path', 'missing_original_files'), 0))
        for trip, stored in db.execute('SELECT trip_id, master_path FROM segments'):
            counters['total'] += 1
            path = locate(stored, source)
            if path is None:
                group = 'empty_path' if not stored else 'unresolved_path'
            else:
                group = 'inside_target' if within(path, target) else 'outside_target'
                if not path.is_file():
                    counters['missing_original_files'] += 1
            counters[group] += 1
            trip_membership[trip].add(group)
        result['segments'] = dict(counters)
        groups = Counter(dict.fromkeys(('only_inside_target', 'only_outside_target',
                                        'mixed_inside_and_outside', 'membership_not_fully_established'), 0))
        for (trip,) in db.execute('SELECT id FROM trips'):
            membership = trip_membership[trip]
            if membership == {'inside_target'}:
                group = 'only_inside_target'
            elif 'inside_target' in membership and 'outside_target' in membership:
                group = 'mixed_inside_and_outside'
            elif membership == {'outside_target'}:
                group = 'only_outside_target'
            else:
                group = 'membership_not_fully_established'
            groups[group] += 1
        result['trips'] = dict(groups)
        jobs = Counter()
        referenced_outputs = set()
        for status, stored in db.execute('SELECT status, output_path FROM timelapse_jobs'):
            jobs['status_' + (status if status in {'done', 'failed', 'pending', 'running'} else 'other')] += 1
            if not stored:
                continue
            path = locate(stored, source)
            if path is None:
                jobs['unresolved_output_path'] += 1
                continue
            referenced_outputs.add(path)
            jobs['output_present' if path.is_file() else 'output_missing'] += 1
            if not within(path, source / 'Timelapses'):
                jobs['output_outside_source_timelapses'] += 1
        result['timelapse_jobs'] = dict(jobs)
        result['databases']['tripviewer.db'] = table_counts(db, names)
    for filename in ('archive-extras-v1.sqlite', 'analysis-cache-v1.sqlite'):
        path = database_dir / filename
        if not path.is_file():
            continue
        with closing(connect(path)) as db:
            names = tables(db)
            result['databases'][filename] = table_counts(db, names)
            references = {}
            for name in sorted(names & {'metadata_cache_v1', 'media_health_ranges'}):
                columns = {row[1] for row in db.execute('PRAGMA table_info(' + quote(name) + ')')}
                if 'file_path' not in columns:
                    continue
                counts = Counter()
                for (stored,) in db.execute('SELECT file_path FROM ' + quote(name)):
                    media = locate(stored, source)
                    group = 'unresolved' if media is None else (
                        'inside_target' if within(media, target) else 'outside_target'
                    )
                    counts[group] += 1
                references[name] = dict(counts)
            result.setdefault('auxiliary_media_references', {})[filename] = references
    files = Counter()
    renders = source / 'Timelapses'
    if renders.is_dir():
        for path in renders.rglob('*'):
            if not path.is_file():
                continue
            if '.tmp' in path.relative_to(renders).parts:
                files['temporary_files_not_for_automatic_deletion'] += 1
            elif path.suffix.lower() == '.mp4':
                files['finished_mp4_files'] += 1
                if path.resolve() not in referenced_outputs:
                    files['mp4_files_not_referenced_by_jobs'] += 1
    result['render_directory'] = dict(files)
    result['other_archive_directory_files'] = sum(
        1 for path in database_dir.iterdir() if path.is_file() and
        path.name not in {'tripviewer.db', 'archive-extras-v1.sqlite', 'analysis-cache-v1.sqlite'}
        and not path.name.endswith(('-wal', '-shm', '-journal'))
    )
    result['move_ready'] = False
    result['next_step'] = 'Review inventory; prepare verified copies and path rebasing before any move.'
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, required=True)
    parser.add_argument('--target-root', type=Path, required=True)
    args = parser.parse_args()
    try:
        result = audit(args.source_root, args.target_root)
    except (OSError, sqlite3.Error, ValueError, RuntimeError):
        # Exceptions can contain private paths. Do not copy them into the report.
        print(json.dumps({'report_version': 1, 'operation': 'read_only_inventory_no_move',
                          'error': 'Could not complete the inventory. No move was performed.'}, indent=2))
        return 1
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
