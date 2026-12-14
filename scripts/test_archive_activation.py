"""Synthetic activation and interruption tests. No owner media or settings."""
import base64
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
import uuid

spec = importlib.util.spec_from_file_location('archive_activation', Path(__file__).with_name('activate-prepared-archive.py'))
activation = importlib.util.module_from_spec(spec)
spec.loader.exec_module(activation)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class ArchiveActivationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.source = Path(self.temp.name) / 'old'
        self.target = self.source / 'recordings'
        self.target.mkdir(parents=True)
        (self.target / 'clip.mp4').write_bytes(b'original unmodified')
        self.stage = self.target / ('.tripviewer-relocation-' + str(uuid.uuid4()))
        self.stage.mkdir(mode=0o700)
        self.snapshots = self.stage / 'original-snapshots'
        self.snapshots.mkdir()
        self.db = self.stage / 'prepared/.tripviewer'
        self.db.mkdir(parents=True)
        self.renders = self.stage / 'prepared/Timelapses'
        self.renders.mkdir()
        old_db = self.source / '.tripviewer'
        old_db.mkdir()
        (self.source / 'Timelapses').mkdir()
        self.settings = Path(self.temp.name) / 'profile/com.tripviewer.evidencetest/settings.json'
        self.settings.parent.mkdir(parents=True)
        self.old_settings = {'schema_version': 1, 'last_archive': str(self.source),
                             'ffmpeg_path': '/path/to/ffmpeg', 'unknown_preference': {'retain': True},
                             'cross_os_migrated_archives': [str(self.source)],
                             'recent_archives': [{'path': str(self.source), 'label': 'old', 'last_opened_ms': 123}]}
        self.settings.write_text(json.dumps(self.old_settings))
        self.settings_before = self.settings.read_bytes()
        with sqlite3.connect(old_db / 'tripviewer.db') as db:
            db.executescript('''PRAGMA user_version=13;
                CREATE TABLE trips(id TEXT);
                CREATE TABLE segments(id TEXT, master_path TEXT);
                INSERT INTO trips VALUES('inside'),('outside');
                INSERT INTO segments VALUES('inside','recordings/clip.mp4'),('outside','missing.mp4');''')
        with sqlite3.connect(old_db / 'archive-extras-v1.sqlite') as db:
            db.execute('PRAGMA user_version=1')
            db.execute('CREATE TABLE metadata_cache_v1(file_path TEXT,file_size INTEGER,modified_ns TEXT)')
            info = (self.target / 'clip.mp4').stat()
            db.execute('INSERT INTO metadata_cache_v1 VALUES(?,?,?)', ('recordings/clip.mp4', info.st_size, str(info.st_mtime_ns)))
        checksums = []
        for name in activation.DATABASES:
            with sqlite3.connect(old_db / name) as db, sqlite3.connect(self.snapshots / name) as snapshot:
                db.backup(snapshot)
            (self.db / name).write_bytes((self.snapshots / name).read_bytes())
        with sqlite3.connect(self.db / 'tripviewer.db') as db:
            db.execute("UPDATE segments SET master_path='clip.mp4' WHERE id='inside'")
            db.execute("UPDATE segments SET master_path=? WHERE id='outside'", (str(self.source / 'missing.mp4'),))
        with sqlite3.connect(self.db / 'archive-extras-v1.sqlite') as db:
            db.execute("UPDATE metadata_cache_v1 SET file_path='clip.mp4'")
        for name in activation.DATABASES:
            checksums.append({'name': name, 'source_sha256': sha(old_db / name),
                              'snapshot_sha256': sha(self.snapshots / name), 'prepared_sha256': sha(self.db / name)})
        render_checksums = []
        for i in range(2):
            old = self.source / 'Timelapses' / f'render-{i}.mp4'
            old.write_bytes(b'completed bytes')
            (self.renders / old.name).write_bytes(old.read_bytes())
            render_checksums.append({'path': old.name, 'sha256': sha(old)})
        self.manifest = {'version': 1, 'source': str(self.source), 'target': str(self.target),
                         'report': {'stage_directory': self.stage.name, 'activated': False,
                                    'source_retained': True, 'shared_schema': 13,
                                    'trips_preserved': 2, 'segments_preserved': 2,
                                    'outside_target_segments_preserved': 1, 'original_files_missing_before_preparation': 1,
                                    'verified_render_files': 2, 'verified_render_bytes': 30},
                         'database_checksums': checksums, 'render_checksums': render_checksums}
        self.write_manifest()
        self.source_before = {name: sha(old_db / name) for name in activation.DATABASES}

    def write_manifest(self):
        (self.stage / 'PREPARED.json').write_text(json.dumps(self.manifest))

    def apply(self):
        return activation.activate(self.stage, self.settings, apply=True)

    def assert_source_unchanged(self):
        self.assertEqual(self.source_before, {name: sha(self.source / '.tripviewer' / name) for name in activation.DATABASES})
        self.assertEqual((self.target / 'clip.mp4').read_bytes(), b'original unmodified')
        self.assertEqual(len(list((self.source / 'Timelapses').glob('*.mp4'))), 2)

    def test_diagnosis_distinguishes_empty_destination_collision_without_media_reads(self):
        (self.target / 'Timelapses').mkdir()
        original = activation.digest
        def no_video(path):
            if path.suffix == '.mp4':
                raise AssertionError('diagnosis must not read video payloads')
            return original(path)
        with mock.patch.object(activation, 'digest', side_effect=no_video):
            report = activation.diagnose(self.stage, self.settings)
        self.assertEqual(report['directory_states'], {'database': 'prepared_only', 'render': 'both_exist'})
        self.assertTrue(report['destination_renders']['empty'])
        self.assertTrue(report['prepared_renders']['matches_expected_inventory_and_size'])
        self.assertFalse(report['files_changed'])
        self.assertFalse((self.stage / activation.JOURNAL).exists())
        self.assertEqual(self.settings.read_bytes(), self.settings_before)
        self.assertNotIn(str(self.source), json.dumps(report))
        self.assert_source_unchanged()

    def test_diagnosis_detects_nonempty_destination_and_missing_preparation(self):
        (self.target / '.tripviewer').mkdir()
        (self.target / '.tripviewer/unknown-file').write_bytes(b'preserve')
        report = activation.diagnose(self.stage, self.settings)
        self.assertEqual(report['directory_states']['database'], 'both_exist')
        self.assertFalse(report['destination_database']['empty'])
        self.assertEqual(report['destination_database']['unexpected_entry_count'], 1)
        for path in self.renders.iterdir():
            path.unlink()
        self.renders.rmdir()
        report = activation.diagnose(self.stage, self.settings)
        self.assertEqual(report['directory_states']['render'], 'neither_exists')
        self.assertEqual((self.target / '.tripviewer/unknown-file').read_bytes(), b'preserve')

    def test_diagnosis_recognizes_completed_publication(self):
        self.apply()
        report = activation.diagnose(self.stage, self.settings)
        self.assertEqual(report['directory_states'], {'database': 'destination_only', 'render': 'destination_only'})
        self.assertEqual(report['journal']['state'], 'complete')
        self.assertTrue(report['test_settings']['remembers_target'])
        self.assertTrue(report['destination_renders']['matches_expected_inventory_and_size'])

    def test_diagnosis_separates_header_changes_from_changed_database_rows(self):
        with sqlite3.connect(self.source / '.tripviewer/tripviewer.db') as db:
            db.execute('PRAGMA user_version=13')
        report = activation.diagnose(self.stage, self.settings)
        self.assertFalse(report['source_databases']['tripviewer.db']['matches_preparation'])
        self.assertTrue(report['source_databases']['tripviewer.db']['logical_contents_match_snapshot'])
        with sqlite3.connect(self.source / '.tripviewer/tripviewer.db') as db:
            db.execute("INSERT INTO trips VALUES('different-data')")
        report = activation.diagnose(self.stage, self.settings)
        self.assertFalse(report['source_databases']['tripviewer.db']['logical_contents_match_snapshot'])

    def test_diagnosis_does_not_certify_a_changed_recovery_snapshot(self):
        (self.snapshots / 'tripviewer.db').write_bytes(b'changed recovery file')
        report = activation.diagnose(self.stage, self.settings)
        status = report['source_databases']['tripviewer.db']
        self.assertTrue(status['matches_preparation'])
        self.assertFalse(status['snapshot_checksum_valid'])
        self.assertIsNone(status['logical_contents_match_snapshot'])

    def test_check_only_does_not_publish_directories_or_change_settings(self):
        result = activation.activate(self.stage, self.settings)
        self.assertFalse(result['activated'])
        self.assertFalse((self.target / '.tripviewer').exists())
        self.assertFalse((self.stage / activation.JOURNAL).exists())
        self.assertEqual(self.settings.read_bytes(), self.settings_before)
        self.assert_source_unchanged()

    def test_activation_preserves_payloads_updates_only_test_settings_and_keeps_recovery(self):
        result = self.apply()
        self.assertTrue(result['activated'])
        self.assertFalse(result['recalculation_performed'])
        self.assertTrue((self.target / '.tripviewer/tripviewer.db').is_file())
        self.assertEqual(len(list((self.target / 'Timelapses').glob('*.mp4'))), 2)
        settings = json.loads(self.settings.read_bytes())
        self.assertEqual(settings['last_archive'], str(self.target))
        self.assertIn(str(self.target), settings['cross_os_migrated_archives'])
        self.assertEqual(settings['unknown_preference'], self.old_settings['unknown_preference'])
        self.assertEqual(settings['ffmpeg_path'], self.old_settings['ffmpeg_path'])
        self.assertEqual(settings['recent_archives'][1], self.old_settings['recent_archives'][0])
        journal = json.loads((self.stage / activation.JOURNAL).read_bytes())
        self.assertEqual(base64.b64decode(journal['settings_before_base64']), self.settings_before)
        self.assertEqual(journal['state'], 'complete')
        self.assert_source_unchanged()

    def test_fresh_native_settings_schema_zero_is_preserved(self):
        data = dict(self.old_settings, schema_version=0)
        self.settings.write_text(json.dumps(data))
        self.assertTrue(self.apply()['activated'])
        result = json.loads(self.settings.read_bytes())
        self.assertEqual(result['schema_version'], 0)
        self.assertEqual(result['ffmpeg_path'], data['ffmpeg_path'])

    def test_unsupported_settings_stop_before_expensive_media_validation(self):
        self.settings.write_text(json.dumps(dict(self.old_settings, schema_version=2)))
        with mock.patch.object(activation, 'verify', side_effect=AssertionError('must not read media')):
            with self.assertRaises(activation.ActivationError):
                self.apply()
        self.assertFalse((self.target / '.tripviewer').exists())

    def test_resume_after_each_directory_move_without_duplicate_copies(self):
        original = activation.move_no_replace
        for stop_after in (1, 2):
            with self.subTest(stop_after=stop_after):
                # State 1 is resumed into state 2 and interrupted again.
                count = 0
                def interrupted(source, target):
                    nonlocal count
                    original(source, target)
                    if target in (self.target / 'Timelapses', self.target / '.tripviewer'):
                        count += 1
                        raise OSError('synthetic interruption after durable rename')
                with mock.patch.object(activation, 'move_no_replace', side_effect=interrupted):
                    with self.assertRaises(OSError):
                        self.apply()
                self.assert_source_unchanged()
                self.assertEqual(self.settings.read_bytes(), self.settings_before)
        self.assertTrue(self.apply()['activated'])
        self.assertTrue(self.apply()['already_activated'])
        self.assertEqual(len(list(self.target.glob('.tripviewer-relocation-*'))), 1)

    def test_resume_after_settings_publication_before_complete_journal(self):
        original = activation.save_journal
        def interrupted(stage, journal, replace=True):
            if journal['state'] == 'complete':
                raise OSError('synthetic crash before completion receipt')
            return original(stage, journal, replace)
        with mock.patch.object(activation, 'save_journal', side_effect=interrupted):
            with self.assertRaises(OSError):
                self.apply()
        self.assertEqual(json.loads(self.settings.read_bytes())['last_archive'], str(self.target))
        self.assertTrue(self.apply()['activated'])
        self.assert_source_unchanged()

    def test_publication_does_not_weaken_original_permission_bits(self):
        (self.source / '.tripviewer').chmod(0o700)
        (self.source / '.tripviewer/tripviewer.db').chmod(0o600)
        (self.source / 'Timelapses/render-0.mp4').chmod(0o600)
        self.assertTrue(self.apply()['activated'])
        self.assertEqual((self.target / '.tripviewer').stat().st_mode & 0o777, 0o700)
        self.assertEqual((self.target / '.tripviewer/tripviewer.db').stat().st_mode & 0o777, 0o600)
        self.assertEqual((self.target / 'Timelapses/render-0.mp4').stat().st_mode & 0o777, 0o600)

    def test_completed_retry_does_not_overwrite_later_user_settings(self):
        self.apply()
        changed = json.loads(self.settings.read_bytes())
        changed['ffmpeg_path'] = '/different/user/choice'
        self.settings.write_text(json.dumps(changed))
        self.assertTrue(self.apply()['already_activated'])
        self.assertEqual(json.loads(self.settings.read_bytes()), changed)

    def test_changed_source_stops_before_publication(self):
        with sqlite3.connect(self.source / '.tripviewer/tripviewer.db') as db:
            db.execute("INSERT INTO trips VALUES('later change')")
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assertFalse((self.target / '.tripviewer').exists())
        self.assertEqual(self.settings.read_bytes(), self.settings_before)

    def test_changed_prepared_database_stops_before_publication(self):
        with sqlite3.connect(self.db / 'tripviewer.db') as db:
            db.execute("DELETE FROM trips")
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assert_source_unchanged()
        self.assertFalse((self.target / 'Timelapses').exists())

    def test_changed_original_fingerprint_stops_before_publication(self):
        (self.target / 'clip.mp4').write_bytes(b'a changed original')
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assertFalse((self.target / '.tripviewer').exists())

    def test_changed_render_or_new_source_render_stops_before_publication(self):
        (self.renders / 'render-0.mp4').write_bytes(b'changed')
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assert_source_unchanged()

    def test_new_source_render_after_preparation_is_rejected(self):
        (self.source / 'Timelapses/new-result.mp4').write_bytes(b'later result')
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assertFalse((self.target / '.tripviewer').exists())
        self.assertTrue((self.source / 'Timelapses/new-result.mp4').is_file())

    def test_reappearing_external_original_requires_review(self):
        (self.source / 'missing.mp4').write_bytes(b'new outside recording')
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assertFalse((self.target / '.tripviewer').exists())

    def test_no_replace_refuses_even_an_empty_racing_destination(self):
        first = Path(self.temp.name) / 'first'
        second = Path(self.temp.name) / 'second'
        first.mkdir()
        second.mkdir()
        with self.assertRaises(OSError):
            activation.move_no_replace(first, second)
        self.assertTrue(first.is_dir())
        self.assertTrue(second.is_dir())

    def test_conflicting_destination_is_never_overwritten(self):
        (self.target / '.tripviewer').mkdir()
        (self.target / '.tripviewer/user-data').write_bytes(b'preserve')
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assertEqual((self.target / '.tripviewer/user-data').read_bytes(), b'preserve')
        self.assert_source_unchanged()

    def test_interrupted_settings_change_is_not_silently_overwritten(self):
        original = activation.move_no_replace
        def interrupted(source, target):
            original(source, target)
            if target == self.target / '.tripviewer':
                raise OSError('synthetic crash')
        with mock.patch.object(activation, 'move_no_replace', side_effect=interrupted):
            with self.assertRaises(OSError):
                self.apply()
        self.settings.write_text(json.dumps({'schema_version': 1, 'ffmpeg_path': 'new choice'}))
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assertEqual(json.loads(self.settings.read_bytes())['ffmpeg_path'], 'new choice')

    def test_path_escape_or_nonprivate_preparation_is_rejected(self):
        self.manifest['render_checksums'][0]['path'] = '../other.mp4'
        self.write_manifest()
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.stage.chmod(0o755)
        with self.assertRaises(activation.ActivationError):
            self.apply()
        self.assert_source_unchanged()

    def test_open_archive_in_another_process_blocks_activation(self):
        child = subprocess.Popen([sys.executable, '-c',
            "import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); print('ready',flush=True); sys.stdin.read()",
            str(self.source / '.tripviewer/tripviewer.db')], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        try:
            self.assertEqual(child.stdout.readline().strip(), 'ready')
            with self.assertRaises(activation.ActivationError):
                self.apply()
            self.assertFalse((self.target / 'Timelapses').exists())
        finally:
            child.stdin.close()
            child.wait(timeout=5)
            child.stdout.close()


if __name__ == '__main__':
    unittest.main()
