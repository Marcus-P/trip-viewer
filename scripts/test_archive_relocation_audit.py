"""Synthetic preflight coverage; no actual archive or media is touched."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('relocation_audit', Path(__file__).with_name('audit-archive-relocation.py'))
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)


class RelocationAuditTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.target = self.root / 'recordings'
        self.target.mkdir()
        (self.root / '.tripviewer').mkdir()
        (self.root / 'Timelapses').mkdir()
        self.db_path = self.root / '.tripviewer/tripviewer.db'
        with sqlite3.connect(self.db_path) as db:
            db.executescript('''PRAGMA user_version=13;
                CREATE TABLE trips(id TEXT);
                CREATE TABLE segments(trip_id TEXT, master_path TEXT);
                CREATE TABLE timelapse_jobs(status TEXT, output_path TEXT);
                INSERT INTO trips VALUES('inside'),('outside'),('mixed'),('archived');
                INSERT INTO segments VALUES('inside','recordings/clip.mp4'),
                  ('outside','elsewhere.mp4'),('mixed','recordings/clip.mp4'),
                  ('mixed','elsewhere.mp4');
                INSERT INTO timelapse_jobs VALUES('done','Timelapses/finished.mp4');''')
        (self.target / 'clip.mp4').write_bytes(b'original')
        (self.root / 'elsewhere.mp4').write_bytes(b'unrelated')
        (self.root / 'Timelapses/finished.mp4').write_bytes(b'finished')

    def test_classifies_other_and_mixed_trips_without_changing_database(self):
        before = self.db_path.read_bytes()
        result = audit.audit(self.root, self.target)
        self.assertEqual(result['segments']['inside_target'], 2)
        self.assertEqual(result['segments']['outside_target'], 2)
        self.assertEqual(result['trips'], {'only_inside_target': 1, 'only_outside_target': 1,
                                         'mixed_inside_and_outside': 1, 'membership_not_fully_established': 1})
        self.assertEqual(result['timelapse_jobs']['output_present'], 1)
        self.assertFalse(result['move_ready'])
        self.assertEqual(self.db_path.read_bytes(), before)
        self.assertFalse((self.target / '.tripviewer').exists())
        report = json.dumps(result)
        self.assertNotIn(str(self.root), report)
        self.assertNotIn('clip.mp4', report)

    def test_flags_existing_destination_missing_sources_and_auxiliary_references(self):
        (self.target / '.tripviewer').mkdir()
        (self.target / 'clip.mp4').unlink()
        with sqlite3.connect(self.root / '.tripviewer/archive-extras-v1.sqlite') as db:
            db.execute('CREATE TABLE metadata_cache_v1(file_path TEXT)')
            db.executemany('INSERT INTO metadata_cache_v1 VALUES(?)', [('recordings/clip.mp4',), ('elsewhere.mp4',)])
        result = audit.audit(self.root, self.target)
        self.assertTrue(result['target_has_archive_marker'])
        self.assertEqual(result['segments']['missing_original_files'], 2)
        counts = result['auxiliary_media_references']['archive-extras-v1.sqlite']['metadata_cache_v1']
        self.assertEqual(counts, {'inside_target': 1, 'outside_target': 1})

    def test_preserves_and_reports_unreferenced_outputs_and_temporary_files(self):
        (self.root / 'Timelapses/other.mp4').write_bytes(b'preserve')
        (self.root / 'Timelapses/.tmp').mkdir()
        (self.root / 'Timelapses/.tmp/output.mp4').write_bytes(b'preserve')
        result = audit.audit(self.root, self.target)
        self.assertEqual(result['render_directory']['mp4_files_not_referenced_by_jobs'], 1)
        self.assertEqual(result['render_directory']['temporary_files_not_for_automatic_deletion'], 1)
        self.assertTrue((self.root / 'Timelapses/.tmp/output.mp4').exists())

    def test_does_not_invent_resolution_for_foreign_platform_or_escaping_paths(self):
        self.assertIsNone(audit.locate('D:\\Archive\\clip.mp4', self.root))
        self.assertFalse(audit.within(audit.locate('../elsewhere.mp4', self.target), self.target))

    def test_unknown_table_names_and_contents_are_not_exposed(self):
        with sqlite3.connect(self.db_path) as db:
            db.execute('CREATE TABLE private_annotation_table(note TEXT)')
            db.execute("INSERT INTO private_annotation_table VALUES('do not publish')")
        result = audit.audit(self.root, self.target)
        self.assertEqual(result['databases']['tripviewer.db']['unknown_table_count'], 1)
        report = json.dumps(result)
        self.assertNotIn('private_annotation_table', report)
        self.assertNotIn('do not publish', report)

    def test_missing_database_does_not_create_one(self):
        self.db_path.unlink()
        with self.assertRaises(sqlite3.Error):
            audit.audit(self.root, self.target)
        self.assertFalse(self.db_path.exists())


if __name__ == '__main__':
    unittest.main()
