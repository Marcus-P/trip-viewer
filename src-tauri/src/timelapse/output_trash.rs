//! Explicit, channel-local removal of generated media using the OS trash.

use std::{fs, path::Path};

use super::types::Tier;
use crate::{db::DbHandle, error::AppError};

fn output_identity(filename: &str) -> Result<(&str, &str, &str), AppError> {
    let invalid = || AppError::Internal("Select a recognized timelapse MP4 filename".into());
    let stem = filename.strip_suffix(".mp4").ok_or_else(invalid)?;
    let parts: Vec<_> = stem.rsplitn(3, '_').collect();
    if parts.len() != 3
        || uuid::Uuid::parse_str(parts[2]).is_err()
        || Tier::from_str(parts[1]).is_none()
        || !matches!(parts[0], "F" | "I" | "R")
    {
        return Err(invalid());
    }
    Ok((parts[2], parts[1], parts[0]))
}

fn output_folder(db: &DbHandle) -> Result<std::path::PathBuf, AppError> {
    let folder = db.archive_root().join("Timelapses");
    let meta = fs::symlink_metadata(&folder)?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(AppError::Internal(
            "Timelapses must be a regular archive directory".into(),
        ));
    }
    Ok(folder)
}

/// Filename inventory only: no GPS extraction, frame decoding or recovery.
pub fn list_outputs(db: &DbHandle) -> Result<Vec<String>, AppError> {
    if !db.archive_root().join("Timelapses").try_exists()? {
        return Ok(Vec::new());
    }
    let folder = output_folder(db)?;
    let conn = db
        .lock()
        .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let filename = entry.file_name().to_string_lossy().into_owned();
        let Ok((trip, _, _)) = output_identity(&filename) else {
            continue;
        };
        if entry.file_type()?.is_file()
            && conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM trips WHERE id=?1)",
                [trip],
                |row| row.get::<_, bool>(0),
            )?
        {
            files.push(filename);
        }
    }
    files.sort();
    Ok(files)
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashResult {
    pub filename: String,
    pub warning: Option<String>,
}

pub fn trash_output(
    db: &DbHandle,
    filename: &str,
    expected_archive_root: &Path,
) -> Result<TrashResult, AppError> {
    if db.archive_root() != expected_archive_root {
        return Err(AppError::Internal(
            "The selected archive changed; select the video again".into(),
        ));
    }
    trash_output_with(db, filename, |path| {
        trash::delete(path).map_err(|error| {
            AppError::Internal(format!("Could not move file to OS trash: {error}"))
        })
    })
}

fn trash_output_with(
    db: &DbHandle,
    filename: &str,
    mut move_to_trash: impl FnMut(&Path) -> Result<(), AppError>,
) -> Result<TrashResult, AppError> {
    let (trip, tier, channel) = output_identity(filename)?;
    let folder = output_folder(db)?;
    let video = folder.join(filename);
    let receipt = video.with_extension("mp4.tripviewer.json");
    if !fs::symlink_metadata(&video)?.is_file() {
        return Err(AppError::Internal(
            "The selected video must be a regular file, not a link".into(),
        ));
    }
    let receipt_present = match fs::symlink_metadata(&receipt) {
        Ok(meta) if meta.is_file() => true,
        Ok(_) => {
            return Err(AppError::Internal(
                "The completion record must be a regular file, not a link".into(),
            ))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => return Err(error.into()),
    };
    let conn = db
        .lock()
        .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
    if !conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM trips WHERE id=?1)",
        [trip],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(AppError::Internal(
            "This video has no matching trip in the selected archive".into(),
        ));
    }
    if let Some(row) = crate::db::timelapse_jobs::get(&conn, trip, tier, channel)? {
        if row.status == crate::db::timelapse_jobs::STATUS_RUNNING {
            return Err(AppError::Internal(
                "This video has a running job; wait for encoding to finish".into(),
            ));
        }
        if row.output_path.as_ref().is_some_and(|path| {
            crate::paths::from_archive_relative(path, db.archive_root()) != video
        }) {
            return Err(AppError::Internal(
                "The job references a different output; nothing was moved".into(),
            ));
        }
    }
    // Prepare the DB change first. If trash fails, dropping the transaction
    // retains the completed row and its timing; no permanent-delete fallback.
    let transaction = conn.unchecked_transaction()?;
    transaction.execute(
        "DELETE FROM timelapse_jobs WHERE trip_id=?1 AND tier=?2 AND channel=?3",
        rusqlite::params![trip, tier, channel],
    )?;
    move_to_trash(&video)?;
    let warning = if receipt_present {
        move_to_trash(&receipt).err().map(|error| {
            format!("Video moved to trash, but its completion JSON could not be moved: {error}")
        })
    } else {
        None
    };
    transaction.commit().map_err(|error| AppError::Internal(format!(
        "Video moved to trash, but its database entry could not be cleared: {error}. Resolve the database error and restore the video from trash before retrying."
    )))?;
    Ok(TrashResult {
        filename: filename.into(),
        warning,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const TRIP: &str = "00000000-0000-0000-0000-000000000001";
    const FILE: &str = "00000000-0000-0000-0000-000000000001_60x_F.mp4";

    fn fixture() -> (tempfile::TempDir, DbHandle) {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("Timelapses")).unwrap();
        fs::create_dir(root.path().join("recycle")).unwrap();
        let db = crate::db::open_in_memory_with_root(root.path()).unwrap();
        let conn = db.lock().unwrap();
        conn.execute("INSERT INTO trips (id,start_time_ms,end_time_ms,camera_kind,gps_supported,last_seen_ms) VALUES (?1,0,1000,'viofo',1,0)", [TRIP]).unwrap();
        for channel in ["F", "I"] {
            let name = format!("{TRIP}_60x_{channel}.mp4");
            let path = root.path().join("Timelapses").join(&name);
            fs::write(&path, format!("completed-{channel}")).unwrap();
            fs::write(path.with_extension("mp4.tripviewer.json"), "receipt").unwrap();
            crate::db::timelapse_jobs::upsert_pending(&conn, TRIP, "60x", channel).unwrap();
            conn.execute("UPDATE timelapse_jobs SET status='done',output_path=?1 WHERE trip_id=?2 AND channel=?3",
                rusqlite::params![format!("Timelapses/{name}"), TRIP, channel]).unwrap();
        }
        fs::write(root.path().join("original.MP4"), "original").unwrap();
        drop(conn);
        (root, db)
    }

    #[test]
    fn selected_output_and_receipt_move_without_other_channels_or_originals() {
        let (root, db) = fixture();
        assert_eq!(list_outputs(&db).unwrap().len(), 2);
        trash_output_with(&db, FILE, |path| {
            fs::rename(
                path,
                root.path().join("recycle").join(path.file_name().unwrap()),
            )?;
            Ok(())
        })
        .unwrap();
        assert_eq!(
            fs::read(root.path().join("recycle").join(FILE)).unwrap(),
            b"completed-F"
        );
        assert!(root
            .path()
            .join("recycle")
            .join(format!("{FILE}.tripviewer.json"))
            .is_file());
        assert_eq!(
            list_outputs(&db).unwrap(),
            vec![format!("{TRIP}_60x_I.mp4")]
        );
        let conn = db.lock().unwrap();
        assert!(crate::db::timelapse_jobs::get(&conn, TRIP, "60x", "F")
            .unwrap()
            .is_none());
        assert_eq!(
            crate::db::timelapse_jobs::get(&conn, TRIP, "60x", "I")
                .unwrap()
                .unwrap()
                .status,
            "done"
        );
        assert_eq!(
            fs::read(root.path().join("original.MP4")).unwrap(),
            b"original"
        );
    }

    #[test]
    fn archive_switch_is_rejected_before_touching_media() {
        let (root, db) = fixture();
        assert!(trash_output(&db, FILE, &root.path().join("another-archive")).is_err());
        assert!(root.path().join("Timelapses").join(FILE).is_file());
        assert_eq!(list_outputs(&db).unwrap().len(), 2);
    }

    #[test]
    fn trash_failure_keeps_video_receipt_and_completed_job() {
        let (root, db) = fixture();
        assert!(trash_output_with(&db, FILE, |_| Err(AppError::Internal(
            "trash unavailable".into()
        )))
        .is_err());
        assert!(root.path().join("Timelapses").join(FILE).is_file());
        assert!(root
            .path()
            .join("Timelapses")
            .join(format!("{FILE}.tripviewer.json"))
            .is_file());
        assert_eq!(
            crate::db::timelapse_jobs::get(&db.lock().unwrap(), TRIP, "60x", "F")
                .unwrap()
                .unwrap()
                .status,
            "done"
        );
    }

    #[test]
    fn invalid_paths_and_db_failure_never_move_files() {
        let (_root, db) = fixture();
        for filename in [
            "../original.MP4",
            "../x_60x_F.mp4",
            "unknown_60x_F.mp4",
            "00000000-0000-0000-0000-000000000001_2x_F.mp4",
        ] {
            assert!(
                trash_output_with(&db, filename, |_| panic!("must never trash invalid paths"))
                    .is_err()
            );
        }
        db.lock().unwrap().execute_batch("CREATE TRIGGER refuse_delete BEFORE DELETE ON timelapse_jobs BEGIN SELECT RAISE(ABORT,'read only'); END;").unwrap();
        assert!(trash_output_with(&db, FILE, |_| panic!(
            "DB failure must precede any file move"
        ))
        .is_err());
    }

    #[test]
    fn legacy_video_without_job_or_receipt_can_be_trashed() {
        let (root, db) = fixture();
        db.lock()
            .unwrap()
            .execute("DELETE FROM timelapse_jobs WHERE channel='F'", [])
            .unwrap();
        fs::remove_file(
            root.path()
                .join("Timelapses")
                .join(format!("{FILE}.tripviewer.json")),
        )
        .unwrap();
        let mut moved = 0;
        let result = trash_output_with(&db, FILE, |path| {
            moved += 1;
            fs::rename(
                path,
                root.path().join("recycle").join(path.file_name().unwrap()),
            )?;
            Ok(())
        })
        .unwrap();
        assert_eq!(moved, 1);
        assert!(result.warning.is_none());
        assert_eq!(list_outputs(&db).unwrap().len(), 1);
    }

    #[test]
    fn running_or_differently_located_jobs_are_protected() {
        let (_root, db) = fixture();
        for (status, path) in [
            ("running", format!("Timelapses/{FILE}")),
            ("done", "elsewhere/video.mp4".into()),
        ] {
            db.lock()
                .unwrap()
                .execute(
                    "UPDATE timelapse_jobs SET status=?1, output_path=?2 WHERE channel='F'",
                    rusqlite::params![status, path],
                )
                .unwrap();
            assert!(trash_output_with(&db, FILE, |_| panic!(
                "must not move an active or conflicting output"
            ))
            .is_err());
        }
    }

    #[test]
    fn sidecar_failure_is_reported_without_hiding_successful_video_removal() {
        let (root, db) = fixture();
        let result = trash_output_with(&db, FILE, |path| {
            if path.extension().is_some_and(|ext| ext == "json") {
                return Err(AppError::Internal("receipt locked".into()));
            }
            fs::rename(
                path,
                root.path().join("recycle").join(path.file_name().unwrap()),
            )?;
            Ok(())
        })
        .unwrap();
        assert!(result.warning.is_some());
        assert!(
            crate::db::timelapse_jobs::get(&db.lock().unwrap(), TRIP, "60x", "F")
                .unwrap()
                .is_none()
        );
        assert!(!root.path().join("Timelapses").join(FILE).exists());
        assert!(root
            .path()
            .join("Timelapses")
            .join(format!("{FILE}.tripviewer.json"))
            .is_file());
    }

    #[test]
    #[cfg(unix)]
    fn linked_output_directory_or_files_are_never_followed() {
        let (root, db) = fixture();
        fs::remove_file(root.path().join("Timelapses").join(FILE)).unwrap();
        std::os::unix::fs::symlink(
            root.path().join("original.MP4"),
            root.path().join("Timelapses").join(FILE),
        )
        .unwrap();
        assert!(trash_output_with(&db, FILE, |_| panic!("must not follow links")).is_err());
        assert_eq!(list_outputs(&db).unwrap().len(), 1);
        fs::rename(
            root.path().join("Timelapses"),
            root.path().join("elsewhere"),
        )
        .unwrap();
        std::os::unix::fs::symlink(
            root.path().join("elsewhere"),
            root.path().join("Timelapses"),
        )
        .unwrap();
        assert!(list_outputs(&db).is_err());
    }
}
