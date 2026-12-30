"""Populate a disposable upstream archive view with a small timelapse fixture."""
from contextlib import closing
import datetime
import json
import os
from pathlib import Path
import re
import shutil
import sqlite3
import tempfile


def seed(source, view):
    """Reuse the shared index and a few outputs. Writes go only to the view."""
    source_db = source / ".tripviewer" / "tripviewer.db"
    db_dir = view / ".tripviewer"
    renders = view / "Timelapses"
    marker = db_dir / "timelapse-test.json"
    if marker.is_file():
        return json.loads(marker.read_text())
    if any(db_dir.iterdir()) or any(renders.iterdir()):
        raise RuntimeError("The test view already contains state without a seed marker.")
    if source_db.parent.is_symlink() or not source_db.is_file() or source_db.is_symlink():
        raise RuntimeError("The original test archive needs a real Trip Viewer database.")
    if (source / "Timelapses").is_symlink():
        raise RuntimeError("The original Timelapses folder must be a real directory.")

    with tempfile.TemporaryDirectory(prefix="seed-", dir=db_dir) as temporary:
        database = Path(temporary) / "tripviewer.db"
        # The source app must be closed. Copy any WAL with the main file and
        # let SQLite recover only the copy, without opening the source DB.
        shutil.copyfile(source_db, database)
        wal = source_db.with_name("tripviewer.db-wal")
        if wal.exists():
            if wal.is_symlink():
                raise RuntimeError("An archive WAL must be a real file.")
            shutil.copyfile(wal, database.with_name("tripviewer.db-wal"))

        with closing(sqlite3.connect(database)) as conn:
            if conn.execute("PRAGMA user_version").fetchone()[0] != 13:
                raise RuntimeError("The test archive needs the shared schema 13.")
            conn.execute("PRAGMA journal_mode=DELETE")
            rows = conn.execute("""
                SELECT trip_id, tier, channel, output_path
                FROM timelapse_jobs WHERE status = 'done'
            """).fetchall()
            by_trip = {}
            for trip, tier, channel, rel in rows:
                if not re.fullmatch(r"[a-zA-Z0-9-]+", trip):
                    continue
                name = f"{trip}_{tier}_{channel}.mp4"
                if tier not in ("8x", "16x", "60x") or channel not in ("F", "I", "R"):
                    continue
                file = source / "Timelapses" / name
                if rel == f"Timelapses/{name}" and not file.is_symlink() and file.is_file():
                    by_trip.setdefault(trip, {})[(tier, channel)] = file

            required = [("60x", channel) for channel in "FIR"]
            for trip, start in conn.execute("""
                SELECT trips.id, MIN(segments.start_time_ms)
                FROM trips JOIN segments ON segments.trip_id = trips.id
                WHERE segments.is_tombstone = 0
                GROUP BY trips.id HAVING COUNT(*) = 4
                ORDER BY EXISTS (
                    SELECT 1 FROM manual_trip_merges WHERE primary_trip_id = trips.id
                ) DESC, MIN(segments.start_time_ms), trips.id
            """):
                outputs = by_trip.get(trip, {})
                if all(key in outputs for key in required):
                    break
            else:
                raise RuntimeError("No four-clip trip with all three saved 60x outputs was found.")

            keep = {key: outputs[key] for key in (("60x", "F"), ("60x", "R"))}
            other_tiers = [key for key in outputs if key[0] != "60x"]
            if other_tiers:
                key = min(other_tiers, key=lambda item: (outputs[item].stat().st_size, item))
                keep[key] = outputs[key]

            with conn:
                # Clear rows that have no file in the view, including stale paths.
                kept_paths = tuple(f"Timelapses/{file.name}" for file in keep.values())
                placeholders = ", ".join("?" for _ in kept_paths)
                conn.execute(
                    f"DELETE FROM timelapse_jobs WHERE trip_id != ? OR status != 'done' "
                    f"OR output_path IS NULL OR output_path NOT IN ({placeholders})",
                    (trip, *kept_paths),
                )

        for file in keep.values():
            shutil.copy2(file, renders / file.name)
        os.replace(database, db_dir / database.name)

    result = {
        "trip": datetime.datetime.fromtimestamp(start / 1000).strftime("%Y-%m-%d %H:%M"),
        "controls": [" ".join(key) for key in keep],
        "copied_bytes": sum(file.stat().st_size for file in keep.values()),
    }
    marker.write_text(json.dumps(result) + "\n")
    return result


def prepare(source, view):
    if not os.statvfs(source).f_flag & os.ST_RDONLY:
        raise RuntimeError("The source archive must be mounted read-only before seeding.")
    if source.resolve() == view.resolve() or any((view / name).is_symlink() for name in (".tripviewer", "Timelapses")):
        raise RuntimeError("Use a separate view with real scratch directories.")
    result = seed(source, view)
    print(f"Testfahrt: {result['trip']} (4 Clips). Kontrollausgaben: {', '.join(result['controls'])}.",
          flush=True)
