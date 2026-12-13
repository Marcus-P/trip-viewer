//! Offline preparation only. Never activate, delete or rewrite the old owner.
//! Keep unrelated rows and exact original identities; outside source references
//! remain absolute rather than being rebound by filename or silently omitted.
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use rusqlite::{Connection, DatabaseName, OpenFlags};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{db, error::AppError};

type Result<T> = std::result::Result<T, AppError>;

pub(crate) struct Rebase {
    pub(crate) source: PathBuf,
    pub(crate) target: PathBuf,
}

impl Rebase {
    /// Resolve against the old owner first. Only the recording subtree and
    /// generated output tree acquire a new relative location.
    pub(crate) fn path(&self, stored: &str) -> Result<String> {
        if stored.is_empty() {
            return Ok(String::new());
        }
        if !cfg!(windows)
            && (stored.contains('\\') || (stored.len() >= 2 && stored.as_bytes()[1] == b':'))
        {
            return Err(AppError::Internal(
                "Foreign-platform paths need explicit mapping".into(),
            ));
        }
        let input = Path::new(stored);
        if input
            .components()
            .any(|part| matches!(part, Component::ParentDir))
        {
            return Err(AppError::Internal(
                "Parent traversal needs explicit mapping".into(),
            ));
        }
        let old = if input.is_absolute() {
            input.to_path_buf()
        } else {
            self.source.join(input)
        };
        if old.exists() && dunce::canonicalize(&old)? != old {
            return Err(reject("Linked original paths need explicit mapping"));
        }
        let mapped = if old.starts_with(self.source.join("Timelapses")) {
            self.target
                .join("Timelapses")
                .join(old.strip_prefix(self.source.join("Timelapses")).unwrap())
        } else {
            old
        };
        Ok(mapped
            .strip_prefix(&self.target)
            .unwrap_or(&mapped)
            .to_string_lossy()
            .replace('\\', "/"))
    }

    pub(crate) fn signature(&self, raw: &str) -> Result<String> {
        let mut signature: serde_json::Value = serde_json::from_str(raw)
            .map_err(|error| AppError::Db(format!("Invalid GPS source signature: {error}")))?;
        let segments = signature
            .as_array_mut()
            .ok_or_else(|| AppError::Db("Unknown GPS signature layout".into()))?;
        for segment in segments {
            let files = segment
                .get_mut(3)
                .and_then(|files| files.as_array_mut())
                .ok_or_else(|| AppError::Db("Unknown GPS segment signature layout".into()))?;
            for file in files {
                let stored = file
                    .get(0)
                    .and_then(|path| path.as_str())
                    .ok_or_else(|| AppError::Db("Unknown GPS file signature layout".into()))?;
                file[0] = serde_json::Value::String(self.path(stored)?);
            }
        }
        serde_json::to_string(&signature).map_err(|error| AppError::Db(error.to_string()))
    }
}

#[derive(Serialize)]
pub struct Prepared {
    pub stage_directory: String,
    pub activated: bool,
    pub source_retained: bool,
    pub trips_preserved: i64,
    pub segments_preserved: i64,
    pub outside_target_segments_preserved: usize,
    pub original_files_missing_before_preparation: usize,
    pub missing_inside_target_originals: usize,
    pub missing_outside_target_originals: usize,
    pub verified_render_files: usize,
    pub verified_render_bytes: u64,
    pub shared_schema: i32,
}

struct StageGuard {
    path: PathBuf,
    complete: bool,
}

impl Drop for StageGuard {
    fn drop(&mut self) {
        if !self.complete {
            // Only our freshly-created UUID staging directory is removed.
            // Original archives, recordings and completed renders are separate.
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

const REFERENCES: &[(&str, &str)] = &[
    ("segments", "master_path"),
    ("timelapse_jobs", "output_path"),
    ("extensions.metadata_cache_v1", "file_path"),
    ("extensions.media_health_ranges", "file_path"),
    ("extensions.gps_segment_checkpoints", "source_signature"),
    ("extensions.trip_gps_provenance", "source_signature"),
];

fn file_hash(path: &Path) -> Result<String> {
    let mut input = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0_u8; 1024 * 1024];
    loop {
        let n = input.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn reject(message: &str) -> AppError {
    AppError::Internal(message.into())
}

fn inventory(root: &Path) -> Result<Vec<(PathBuf, u64)>> {
    let mut files = Vec::new();
    if !root.exists() {
        return Ok(files);
    }
    for entry in walkdir::WalkDir::new(root).follow_links(false) {
        let entry = entry.map_err(|error| reject(&error.to_string()))?;
        if entry.file_type().is_symlink()
            || (!entry.file_type().is_dir() && !entry.file_type().is_file())
        {
            return Err(reject(
                "Linked or special render files require explicit handling",
            ));
        }
        if entry.file_type().is_file() {
            files.push((
                entry.path().strip_prefix(root).unwrap().to_path_buf(),
                entry
                    .metadata()
                    .map_err(|error| reject(&error.to_string()))?
                    .len(),
            ));
        }
    }
    Ok(files)
}

fn copy_verified(source: &Path, destination: &Path) -> Result<String> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    let before = source.metadata()?;
    let mut input = File::open(source)?;
    let mut output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(destination)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0_u8; 1024 * 1024];
    loop {
        let n = input.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        output.write_all(&buffer[..n])?;
    }
    output.set_times(fs::FileTimes::new().set_modified(before.modified()?))?;
    output.sync_all()?;
    drop(output);
    let digest = format!("{:x}", hash.finalize());
    let mut copy = File::open(destination)?;
    let mut check = Sha256::new();
    loop {
        let n = copy.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        check.update(&buffer[..n]);
    }
    let after = source.metadata()?;
    if before.len() != after.len()
        || before.modified()? != after.modified()?
        || digest != format!("{:x}", check.finalize())
    {
        return Err(reject(
            "A render changed or its copied checksum did not match",
        ));
    }
    Ok(digest)
}

fn rewrite_column(conn: &Connection, table: &str, column: &str, rebase: &Rebase) -> Result<()> {
    // Table/column names come only from the fixed lists below, never user input.
    let mut query = conn.prepare(&format!(
        "SELECT rowid, {column} FROM {table} WHERE {column} IS NOT NULL"
    ))?;
    let rows = query
        .query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    drop(query);
    for (row, old) in rows {
        let mapped = if column == "source_signature" {
            rebase.signature(&old)?
        } else {
            rebase.path(&old)?
        };
        conn.execute(
            &format!("UPDATE {table} SET {column}=?1 WHERE rowid=?2"),
            rusqlite::params![mapped, row],
        )?;
    }
    Ok(())
}

fn table_names(conn: &Connection, schema: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(&format!("SELECT name FROM {schema}.sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name"))?;
    let names = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(names)
}

fn rows(conn: &Connection, sql: &str) -> Result<Vec<Vec<rusqlite::types::Value>>> {
    let mut stmt = conn.prepare(sql)?;
    let count = stmt.column_count();
    let rows = stmt
        .query_map([], |row| {
            (0..count)
                .map(|column| row.get(column))
                .collect::<std::result::Result<Vec<_>, _>>()
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn validate_shape(conn: &Connection) -> Result<()> {
    let reference = db::relocation_reference()?;
    for schema in ["main", "extensions"] {
        let names = table_names(conn, schema)?;
        if names != table_names(&reference, schema)? {
            return Err(reject(
                "Unknown archive tables require explicit relocation support",
            ));
        }
        for name in names {
            let sql = format!("PRAGMA {schema}.table_info({name})");
            if rows(conn, &sql)? != rows(&reference, &sql)? {
                return Err(reject(
                    "Unknown archive columns require explicit relocation support",
                ));
            }
        }
    }
    Ok(())
}

fn verify_payloads(original: &Connection, staged: &Connection) -> Result<()> {
    for schema in ["main", "extensions"] {
        for table in table_names(original, schema)? {
            let query = original.prepare(&format!("SELECT * FROM {schema}.{table} LIMIT 0"))?;
            let columns = query
                .column_names()
                .into_iter()
                .filter(|column| {
                    !matches!(
                        *column,
                        "master_path" | "output_path" | "file_path" | "source_signature"
                    ) && !(table == "trip_merge_receipts"
                        && matches!(*column, "before_json" | "before_hash" | "after_hash"))
                })
                .map(|column| format!("\"{column}\""))
                .collect::<Vec<_>>();
            drop(query);
            let sql = format!(
                "SELECT rowid,{} FROM {schema}.{table} ORDER BY rowid",
                columns.join(",")
            );
            if rows(original, &sql)? != rows(staged, &sql)? {
                return Err(reject(
                    "Relocation changed an identity, annotation or cached payload",
                ));
            }
        }
    }
    Ok(())
}

/// Produce an isolated, rebased copy under a hidden target staging directory.
/// The application must be closed. This does not change settings or active roots.
pub fn prepare(source: &Path, target: &Path) -> Result<Prepared> {
    let source = dunce::canonicalize(source)?;
    let target = dunce::canonicalize(target)?;
    if !source.is_dir() || !target.is_dir() || source == target || !target.starts_with(&source) {
        return Err(reject(
            "Preparation requires a recording subtree below its old owner",
        ));
    }
    if target.join(".tripviewer").exists() || target.join("Timelapses").exists() {
        return Err(reject(
            "Destination already contains archive data; nothing was overwritten",
        ));
    }
    for name in [".tripviewer", "Timelapses"] {
        let path = source.join(name);
        if path
            .symlink_metadata()
            .is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            return Err(reject(
                "Linked source archive directories need explicit handling",
            ));
        }
    }
    let source_dir = source.join(".tripviewer");
    for entry in fs::read_dir(&source_dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !matches!(name.as_str(), "tripviewer.db" | "archive-extras-v1.sqlite") {
            return Err(reject(
                "Unexpected archive files or live journals require inspection first",
            ));
        }
        if !entry.file_type()?.is_file() {
            return Err(reject("Archive databases must be regular files"));
        }
    }
    if fs::read_dir(&target)?
        .filter_map(|entry| entry.ok())
        .any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with(".tripviewer-relocation-")
        })
    {
        return Err(reject(
            "A previous preparation exists; review it before creating another copy",
        ));
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
    let original = Connection::open_with_flags(source_dir.join("tripviewer.db"), flags)?;
    original.busy_timeout(std::time::Duration::from_secs(2))?;
    let uri = tauri::Url::from_file_path(source_dir.join("archive-extras-v1.sqlite"))
        .map_err(|_| reject("Cannot encode extension database path"))?;
    original.execute(
        "ATTACH DATABASE ?1 AS extensions",
        [format!("{uri}?mode=ro")],
    )?;
    original.execute_batch("PRAGMA query_only=ON; BEGIN;")?;
    if original.query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))? != 13
        || original.query_row("PRAGMA extensions.user_version", [], |row| {
            row.get::<_, i32>(0)
        })? != 1
    {
        return Err(reject(
            "Only verified schema 13 with extension schema 1 is supported",
        ));
    }
    if original.query_row(
        "SELECT COUNT(*) FROM timelapse_jobs WHERE status IN ('pending','running')",
        [],
        |row| row.get::<_, i64>(0),
    )? != 0
    {
        return Err(reject(
            "Finish or cancel outstanding encoding before preparing relocation",
        ));
    }
    validate_shape(&original)?;
    let trips = original.query_row("SELECT COUNT(*) FROM trips", [], |row| row.get::<_, i64>(0))?;
    let segments = original.query_row("SELECT COUNT(*) FROM segments", [], |row| {
        row.get::<_, i64>(0)
    })?;
    let rebase = Rebase {
        source: source.clone(),
        target: target.clone(),
    };
    let mut outside = 0;
    let mut missing = 0;
    let mut missing_inside = 0;
    let mut missing_outside = 0;
    let mut query = original.prepare("SELECT master_path FROM segments WHERE master_path != ''")?;
    for stored in query.query_map([], |row| row.get::<_, String>(0))? {
        let stored = stored?;
        let mapped = rebase.path(&stored)?;
        if Path::new(&mapped).is_absolute() {
            outside += 1;
        }
        if !source.join(stored).is_file() {
            missing += 1;
            if Path::new(&mapped).is_absolute() {
                missing_outside += 1;
            } else {
                missing_inside += 1;
            }
        }
    }
    drop(query);
    let renders = inventory(&source.join("Timelapses"))?;
    let bytes = renders
        .iter()
        .fold(0_u64, |total, (_, size)| total.saturating_add(*size));
    let db_bytes = source_dir.join("tripviewer.db").metadata()?.len()
        + source_dir
            .join("archive-extras-v1.sqlite")
            .metadata()?
            .len();
    let needed = bytes
        .saturating_add(db_bytes.saturating_mul(3))
        .saturating_add(64 * 1024 * 1024);
    if crate::import::diskspace::free_disk_space(&target)? < needed {
        return Err(AppError::StorageFull(
            "Not enough space for verified copies; old archive retained".into(),
        ));
    }
    let stage_name = format!(".tripviewer-relocation-{}", uuid::Uuid::new_v4());
    let stage = target.join(&stage_name);
    let mut directory = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        directory.mode(0o700);
    }
    directory.create(&stage)?;
    let mut guard = StageGuard {
        path: stage.clone(),
        complete: false,
    };
    // A failed/interrupted preparation remains hidden and never becomes active.
    fs::write(
        stage.join("INCOMPLETE"),
        b"Not an active archive. Preserve the old owner.\n",
    )?;
    let backup = stage.join("original-snapshots");
    let prepared = stage.join("prepared");
    fs::create_dir_all(&backup)?;
    fs::create_dir_all(prepared.join(".tripviewer"))?;
    original.backup(DatabaseName::Main, backup.join("tripviewer.db"), None)?;
    original.backup(
        DatabaseName::Attached("extensions"),
        backup.join("archive-extras-v1.sqlite"),
        None,
    )?;
    for name in ["tripviewer.db", "archive-extras-v1.sqlite"] {
        fs::copy(backup.join(name), prepared.join(".tripviewer").join(name))?;
    }
    let staged = db::open_at_path(&prepared.join(".tripviewer/tripviewer.db"), &target)?;
    {
        let conn = staged
            .lock()
            .map_err(|_| reject("Staged archive lock poisoned"))?;
        let tx = conn.unchecked_transaction()?;
        let receipts = crate::trips::undo::relocation_state(&tx)?;
        for (table, column) in REFERENCES {
            rewrite_column(&tx, table, column, &rebase)?;
        }
        for (table, column) in REFERENCES {
            let sql = format!(
                "SELECT rowid,{column} FROM {table} WHERE {column} IS NOT NULL ORDER BY rowid"
            );
            let mut expected = rows(&original, &sql)?;
            for values in &mut expected {
                if let rusqlite::types::Value::Text(value) = &mut values[1] {
                    *value = if *column == "source_signature" {
                        rebase.signature(value)?
                    } else {
                        rebase.path(value)?
                    };
                }
            }
            if expected != rows(&tx, &sql)? {
                return Err(reject(
                    "A staged path or GPS signature does not match the verified mapping",
                ));
            }
        }
        crate::trips::undo::rebase_receipts(&tx, &rebase, receipts)?;
        verify_payloads(&original, &tx)?;
        tx.commit()?;
        for schema in ["main", "extensions"] {
            let check: String =
                conn.query_row(&format!("PRAGMA {schema}.integrity_check"), [], |row| {
                    row.get(0)
                })?;
            if check != "ok" {
                return Err(reject("Staged database integrity check failed"));
            }
        }
        let mut jobs =
            conn.prepare("SELECT output_path FROM timelapse_jobs WHERE status='done'")?;
        for output in jobs.query_map([], |row| row.get::<_, String>(0))? {
            let output = output?;
            if !output.starts_with("Timelapses/")
                || !renders.iter().any(|(path, _)| {
                    output == format!("Timelapses/{}", path.to_string_lossy().replace('\\', "/"))
                })
            {
                return Err(reject(
                    "A completed output is missing or outside the verified render tree",
                ));
            }
        }
    }
    drop(staged);
    let mut checksums = Vec::new();
    for (index, (path, _)) in renders.iter().enumerate() {
        let digest = copy_verified(
            &source.join("Timelapses").join(path),
            &prepared.join("Timelapses").join(path),
        )?;
        checksums.push(serde_json::json!({"path": path, "sha256": digest}));
        eprintln!("Verified render {}/{}", index + 1, renders.len());
    }
    let report = Prepared {
        stage_directory: stage_name,
        activated: false,
        source_retained: true,
        trips_preserved: trips,
        segments_preserved: segments,
        outside_target_segments_preserved: outside,
        original_files_missing_before_preparation: missing,
        missing_inside_target_originals: missing_inside,
        missing_outside_target_originals: missing_outside,
        verified_render_files: renders.len(),
        verified_render_bytes: bytes,
        shared_schema: 13,
    };
    // Local recovery metadata contains paths; do not publish this manifest.
    let mut database_checksums = Vec::new();
    for name in ["tripviewer.db", "archive-extras-v1.sqlite"] {
        database_checksums.push(serde_json::json!({"name":name,
            "source_sha256":file_hash(&source_dir.join(name))?,
            "snapshot_sha256":file_hash(&backup.join(name))?,
            "prepared_sha256":file_hash(&prepared.join(".tripviewer").join(name))?}));
    }
    let manifest = serde_json::json!({"version":1,"source":source,"target":target,
        "report":report,"render_checksums":checksums,"database_checksums":database_checksums});
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(stage.join("PREPARED.json"))?;
    file.write_all(serde_json::to_string_pretty(&manifest).unwrap().as_bytes())?;
    file.sync_all()?;
    fs::remove_file(stage.join("INCOMPLETE"))?;
    guard.complete = true;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("recordings");
        fs::create_dir(&target).unwrap();
        let db = db::open(root.path()).unwrap();
        let conn = db.lock().unwrap();
        for trip in 0..4 {
            conn.execute(
                "INSERT INTO trips(id,start_time_ms,end_time_ms,last_seen_ms) VALUES(?1,0,10,0)",
                [format!("trip-{trip}")],
            )
            .unwrap();
        }
        for i in 0..40 {
            let path = if i < 39 {
                format!("recordings/clip-{i}.mp4")
            } else {
                "unrelated/missing.mp4".into()
            };
            let trip = if i < 39 { i / 13 } else { 3 };
            conn.execute("INSERT INTO segments(id,trip_id,start_time_ms,duration_s,master_path,last_seen_ms) VALUES(?1,?2,0,10,?3,0)", rusqlite::params![format!("segment-{i}"),format!("trip-{trip}"),path]).unwrap();
            if i < 39 {
                fs::write(root.path().join(&path), b"original recording unchanged").unwrap();
                let signature = serde_json::json!([[
                    format!("segment-{i}"),
                    10,
                    "viofo",
                    [[path, [28, 1234], []]]
                ]])
                .to_string();
                conn.execute("INSERT INTO extensions.gps_segment_checkpoints VALUES(?1,?2,?3,1,'{\"Viofo\":{\"timed\":[]}}')",rusqlite::params![format!("trip-{trip}"),format!("segment-{i}"),signature]).unwrap();
                for channel in ["F", "I", "R"] {
                    let file = format!("recordings/source-{i}-{channel}.mp4");
                    fs::write(root.path().join(&file), b"original").unwrap();
                    let stamp = root
                        .path()
                        .join(&file)
                        .metadata()
                        .unwrap()
                        .modified()
                        .unwrap()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                        .to_string();
                    let meta = serde_json::to_string(&crate::model::ChannelMeta {
                        duration_s: 1.0,
                        width: 1920,
                        height: 1080,
                        fps_num: 30,
                        fps_den: 1,
                        codec: "h264".into(),
                        has_gpmd_track: false,
                    })
                    .unwrap();
                    conn.execute(
                        "INSERT INTO extensions.metadata_cache_v1 VALUES(?1,8,?2,1,?3)",
                        rusqlite::params![file, stamp, meta],
                    )
                    .unwrap();
                }
            }
        }
        fs::create_dir(root.path().join("Timelapses")).unwrap();
        for trip in 0..3 {
            let points = vec![crate::model::GpsPoint {
                t_offset_s: 0.0,
                lat: 0.0,
                lon: 0.0,
                speed_mps: 0.0,
                heading_deg: 0.0,
                altitude_m: 0.0,
                fix_ok: true,
            }];
            db::trip_gps::upsert(
                &conn,
                &format!("trip-{trip}"),
                &points,
                crate::gps::GPS_PARSER_VERSION,
            )
            .unwrap();
            let signature = serde_json::json!([[
                format!("segment-{}", trip * 13),
                10,
                "viofo",
                [[format!("recordings/clip-{}.mp4", trip * 13), [28, 1234], []]]
            ]])
            .to_string();
            db::trip_gps::set_source_signature(&conn, &format!("trip-{trip}"), &signature).unwrap();
            for tier in ["8x", "16x", "60x"] {
                for channel in ["F", "I", "R"] {
                    let path = format!("Timelapses/trip-{trip}-{tier}-{channel}.mp4");
                    fs::write(root.path().join(&path), b"completed video").unwrap();
                    conn.execute("INSERT INTO timelapse_jobs(trip_id,tier,channel,status,output_path,created_at_ms) VALUES(?1,?2,?3,'done',?4,0)",rusqlite::params![format!("trip-{trip}"),tier,channel,path]).unwrap();
                }
            }
        }
        drop(conn);
        drop(db);
        (root, target)
    }

    #[test]
    fn relocation_prepares_all_rows_caches_outputs_and_preserves_outside_missing_record() {
        let (root, target) = fixture();
        let old_main = fs::read(root.path().join(".tripviewer/tripviewer.db")).unwrap();
        let old_extra = fs::read(root.path().join(".tripviewer/archive-extras-v1.sqlite")).unwrap();
        let report = prepare(root.path(), &target).unwrap();
        assert_eq!((report.trips_preserved, report.segments_preserved), (4, 40));
        assert_eq!(report.outside_target_segments_preserved, 1);
        assert_eq!(report.original_files_missing_before_preparation, 1);
        assert_eq!(report.missing_inside_target_originals, 0);
        assert_eq!(report.missing_outside_target_originals, 1);
        assert_eq!(report.verified_render_files, 27);
        assert!(!report.activated);
        assert!(prepare(root.path(), &target).is_err());
        assert!(!target.join(".tripviewer").exists());
        assert!(!target.join("Timelapses").exists());
        let stage = target.join(report.stage_directory);
        assert!(stage.join("PREPARED.json").is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                stage.metadata().unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        assert!(!stage.join("INCOMPLETE").exists());
        let copy =
            db::open_at_path(&stage.join("prepared/.tripviewer/tripviewer.db"), &target).unwrap();
        let conn = copy.lock().unwrap();
        let records = db::segments::all_segments(&conn, &target).unwrap();
        assert_eq!(
            records
                .iter()
                .filter(|record| Path::new(&record.master_path).is_file())
                .count(),
            39
        );
        assert!(records.iter().any(|record| record.master_path
            == root.path().join("unrelated/missing.mp4").to_string_lossy()));
        let paths = conn
            .prepare("SELECT file_path FROM extensions.metadata_cache_v1")
            .unwrap()
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<std::result::Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(paths.len(), 117);
        assert!(paths.iter().all(|path| target.join(path).is_file()));
        let cache = crate::metadata::cache::MetadataCache::load(&conn, &target).unwrap();
        for path in &paths {
            cache
                .probe_with(&target.join(path), || {
                    Err(reject("Metadata must not be recalculated"))
                })
                .unwrap();
        }
        assert_eq!(cache.hits.load(std::sync::atomic::Ordering::Relaxed), 117);
        for trip in 0..3 {
            assert_eq!(
                db::trip_gps::load(&conn, &format!("trip-{trip}"))
                    .unwrap()
                    .unwrap()
                    .len(),
                1
            );
            let signature = db::trip_gps::source_signature(&conn, &format!("trip-{trip}"))
                .unwrap()
                .unwrap();
            let signature: serde_json::Value = serde_json::from_str(&signature).unwrap();
            assert_eq!(signature[0][3][0][0], format!("clip-{}.mp4", trip * 13));
        }
        let signature: String = conn.query_row("SELECT source_signature FROM extensions.gps_segment_checkpoints WHERE segment_id='segment-0'",[],|row| row.get(0)).unwrap();
        let signature: serde_json::Value = serde_json::from_str(&signature).unwrap();
        assert_eq!(signature[0][3][0][0], "clip-0.mp4");
        assert_eq!(signature[0][3][0][1], serde_json::json!([28, 1234]));
        assert_eq!(
            fs::read(root.path().join(".tripviewer/tripviewer.db")).unwrap(),
            old_main
        );
        assert_eq!(
            fs::read(root.path().join(".tripviewer/archive-extras-v1.sqlite")).unwrap(),
            old_extra
        );
        for entry in fs::read_dir(stage.join("prepared/Timelapses")).unwrap() {
            assert_eq!(fs::read(entry.unwrap().path()).unwrap(), b"completed video");
        }
    }

    #[test]
    fn relocation_refuses_existing_destination_and_unknown_schema_without_touching_source() {
        let (root, target) = fixture();
        fs::create_dir(target.join("Timelapses")).unwrap();
        assert!(prepare(root.path(), &target).is_err());
        fs::remove_dir(target.join("Timelapses")).unwrap();
        {
            let conn = Connection::open(root.path().join(".tripviewer/tripviewer.db")).unwrap();
            conn.execute("CREATE TABLE additional_user_data(note TEXT)", [])
                .unwrap();
        }
        assert!(prepare(root.path(), &target).is_err());
        assert!(!target.join(".tripviewer").exists());
        assert_eq!(
            fs::read_dir(&target)
                .unwrap()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".tripviewer-relocation-"))
                .count(),
            0
        );
    }

    #[test]
    fn relocation_stops_on_missing_completed_output_without_publishing_a_ready_copy() {
        let (root, target) = fixture();
        fs::remove_file(root.path().join("Timelapses/trip-0-8x-F.mp4")).unwrap();
        assert!(prepare(root.path(), &target).is_err());
        assert!(!target.join(".tripviewer").exists());
        for entry in fs::read_dir(&target)
            .unwrap()
            .filter_map(|entry| entry.ok())
        {
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(".tripviewer-relocation-")
            {
                assert!(entry.path().join("INCOMPLETE").is_file());
                assert!(!entry.path().join("PREPARED.json").exists());
            }
        }
    }

    #[test]
    fn relocation_checks_space_before_creating_staging_or_reading_render_payloads() {
        let (root, target) = fixture();
        let free = crate::import::diskspace::free_disk_space(&target).unwrap();
        let huge = OpenOptions::new()
            .write(true)
            .open(root.path().join("Timelapses/trip-0-8x-F.mp4"))
            .unwrap();
        huge.set_len(free.saturating_add(128 * 1024 * 1024))
            .unwrap();
        assert!(matches!(
            prepare(root.path(), &target),
            Err(AppError::StorageFull(_))
        ));
        assert!(!target.join(".tripviewer").exists());
        assert_eq!(
            fs::read_dir(&target)
                .unwrap()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".tripviewer-relocation-"))
                .count(),
            0
        );
    }

    #[test]
    fn relocation_never_guesses_foreign_or_parent_traversal_paths() {
        let root = tempfile::tempdir().unwrap();
        let rebase = Rebase {
            source: root.path().into(),
            target: root.path().join("recordings"),
        };
        assert!(rebase.path("../other.mp4").is_err());
        #[cfg(not(windows))]
        assert!(rebase.path("D:\\clip.mp4").is_err());
        assert_eq!(rebase.path("").unwrap(), "");
    }
}
