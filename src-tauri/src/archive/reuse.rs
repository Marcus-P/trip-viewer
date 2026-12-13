//! Read-through render references. No output or row is copied between owners.
//! Equivalent persisted source membership is required; local UUIDs alone never
//! identify the same footage. Paths are resolved again on every collection use.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use super::{catalog, discovery, stored};
use crate::db::{
    timelapse_jobs::{self, TimelapseJobRow},
    DbHandle,
};
use crate::error::AppError;

fn rows(conn: &Connection, root: &Path) -> Result<Vec<TimelapseJobRow>, AppError> {
    let mut rows = timelapse_jobs::list_all(conn)?;
    for row in &mut rows {
        let Some(stored) = row.output_path.as_deref() else {
            continue;
        };
        let path = stored::resolve_master(root, stored)?;
        if row.status == timelapse_jobs::STATUS_DONE {
            match std::fs::metadata(&path) {
                Ok(metadata)
                    if metadata.is_file()
                        && metadata.len() > 0
                        && row
                            .output_size_bytes
                            .is_none_or(|size| size >= 0 && size as u64 == metadata.len()) => {}
                Ok(_) => {
                    row.status = timelapse_jobs::STATUS_PENDING.into();
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    row.status = timelapse_jobs::STATUS_PENDING.into();
                }
                Err(error) => return Err(error.into()),
            }
        }
        row.output_path = Some(path.to_string_lossy().into_owned());
    }
    Ok(rows)
}

/// Keep the current owner's rows authoritative and supplement missing completed
/// tuples from complete equivalent trips. Returned absolute paths are runtime
/// locators only. Regeneration remains an explicit operation at the active owner.
pub(crate) fn list_jobs(db: &DbHandle) -> Result<Vec<TimelapseJobRow>, AppError> {
    lookup(db, false)
}

pub(crate) fn jobs_for_preparation(db: &DbHandle) -> Result<Vec<TimelapseJobRow>, AppError> {
    lookup(db, true)
}

fn lookup(db: &DbHandle, strict: bool) -> Result<Vec<TimelapseJobRow>, AppError> {
    let root = db.archive_root();
    let scope = db.view_scope().unwrap_or(root);
    let visible: HashSet<_> = super::view::visible_trip_ids(db)?.into_iter().collect();
    if db.view_scope().is_none() {
        let conn = db
            .lock()
            .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
        return rows(&conn, root);
    }
    let (mut result, current) = {
        let conn = db
            .lock()
            .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
        let snapshot = conn.unchecked_transaction()?;
        let (_, current) = catalog::read_owner_snapshot(&snapshot, root, root)?;
        let result = rows(&snapshot, root)?;
        snapshot.commit()?;
        (result, current)
    };
    result.retain(|row| visible.contains(&row.trip_id));
    let mut by_membership: HashMap<Vec<String>, Vec<String>> = HashMap::new();
    for trip in current {
        if visible.contains(&trip.reference.trip_id)
            && !trip.partial
            && !trip.unresolved_paths
            && !trip.recordings.is_empty()
        {
            by_membership
                .entry(trip.membership)
                .or_default()
                .push(trip.reference.trip_id);
        }
    }
    let found = discovery::discover(scope)?;
    let mut locations = found.owners;
    locations.extend(found.ancestors);
    locations.sort_by(|a, b| a.root.cmp(&b.root));
    for owner in locations {
        if owner.root == root {
            continue;
        }
        if owner.state != discovery::StoreState::DatabaseFound {
            if strict {
                return Err(AppError::Db("A related saved archive is unavailable; refresh after reconnecting it before preparing duplicate work".into()));
            }
            continue;
        }
        let read = || -> Result<_, AppError> {
            let conn = Connection::open_with_flags(
                owner.root.join(".tripviewer/tripviewer.db"),
                OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )?;
            conn.busy_timeout(std::time::Duration::from_millis(250))?;
            let snapshot = conn.unchecked_transaction()?;
            let (_, candidates) = catalog::read_owner_snapshot(&snapshot, &owner.root, &owner.root)?;
            let jobs = rows(&snapshot, &owner.root)?;
            snapshot.commit()?;
            Ok((candidates, jobs))
        };
        let (candidates, jobs) = match read() {
            Ok(value) => value,
            Err(error) if strict => return Err(error),
            Err(_) => continue,
        };
        let matches: HashMap<_, _> = candidates
            .into_iter()
            .filter_map(|trip| {
                if trip.partial || trip.unresolved_paths || trip.recordings.is_empty() {
                    return None;
                }
                by_membership
                    .get(&trip.membership)
                    .map(|ids| (trip.reference.trip_id, ids.clone()))
            })
            .collect();
        if matches.is_empty() {
            continue;
        }
        for row in jobs {
            let Some(ids) = matches.get(&row.trip_id) else {
                continue;
            };
            if row.status != timelapse_jobs::STATUS_DONE || row.output_path.is_none() {
                continue;
            }
            let Some(curve) = row
                .speed_curve_json
                .as_deref()
                .and_then(crate::timelapse::speed_curve::deserialize_curve)
            else {
                continue;
            };
            if curve.is_empty()
                || curve.iter().any(|part| {
                    !part.concat_start.is_finite()
                        || !part.concat_end.is_finite()
                        || part.concat_start < 0.0
                        || part.concat_end <= part.concat_start
                        || part.rate == 0
                })
            {
                continue;
            }
            for id in ids {
                let same = |candidate: &TimelapseJobRow| {
                    candidate.trip_id == *id
                        && candidate.tier == row.tier
                        && candidate.channel == row.channel
                };
                if result.iter().any(|candidate| {
                    same(candidate) && candidate.status == timelapse_jobs::STATUS_DONE
                }) {
                    continue;
                }
                result.retain(|candidate| !same(candidate));
                let mut reference = row.clone();
                reference.trip_id = id.clone();
                result.push(reference);
            }
        }
    }
    for row in &mut result {
        if row.status != timelapse_jobs::STATUS_DONE { continue; }
        if let Some(view) = super::view::projection(db, &row.trip_id)? {
            match row.speed_curve_json.as_deref().and_then(|json| view.curve(json)) {
                Some(curve) => row.speed_curve_json = Some(curve),
                None => {
                    row.status = timelapse_jobs::STATUS_PENDING.into();
                    row.output_path = None;
                    row.error_message = Some("This saved render has no supported timeline for a folder subset. Open its complete archive to use it.".into());
                }
            }
        }
    }
    Ok(result)
}

pub(super) fn normalized_signature(value: &str, root: &Path) -> Option<serde_json::Value> {
    let mut value: serde_json::Value = serde_json::from_str(value).ok()?;
    for segment in value.as_array_mut()? {
        let fields = segment.as_array_mut()?;
        if !(4..=5).contains(&fields.len()) {
            return None;
        }
        fields[0] = serde_json::Value::Null;
        for file in fields[3].as_array_mut()? {
            let fields = file.as_array_mut()?;
            if fields.len() != 3 {
                return None;
            }
            let path = stored::resolve_master(root, fields[0].as_str()?).ok()?;
            fields[0] = serde_json::Value::String(path.to_string_lossy().into_owned());
        }
    }
    Some(value)
}

/// Reuse only a current GPS payload whose own hash/parser provenance and
/// normalized source/health fingerprint match the requested physical sources.
/// No payload or absolute locator is copied into another archive's database.
pub(crate) fn find_gps(
    db: &DbHandle,
    trip_id: &str,
    signature: &str,
) -> Result<Option<Vec<crate::model::GpsPoint>>, AppError> {
    use rusqlite::OptionalExtension;
    use sha2::{Digest, Sha256};
    let Some(scope) = db.view_scope() else {
        return Ok(None);
    };
    let Some(expected) = normalized_signature(signature, db.archive_root()) else {
        return Ok(None);
    };
    let (_, entries) = catalog::read_owner(db.archive_root(), db.archive_root())?;
    let Some(current) = entries.into_iter().find(|trip| {
        trip.reference.trip_id == trip_id
            && !trip.partial
            && !trip.unresolved_paths
            && !trip.recordings.is_empty()
    }) else {
        return Ok(None);
    };
    let found = discovery::discover(scope)?;
    for owner in found.owners.into_iter().chain(found.ancestors) {
        if owner.root == db.archive_root() || owner.state != discovery::StoreState::DatabaseFound {
            continue;
        }
        let conn = Connection::open_with_flags(
            owner.root.join(".tripviewer/tripviewer.db"),
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        conn.busy_timeout(std::time::Duration::from_millis(250))?;
        let snapshot = conn.unchecked_transaction()?;
        let Ok((version, entries)) = catalog::read_owner_snapshot(&snapshot, &owner.root, scope)
        else {
            continue;
        };
        for candidate in entries.into_iter().filter(|trip| {
            !trip.partial && !trip.unresolved_paths && trip.membership == current.membership
        }) {
            let id = candidate.reference.trip_id;
            let row: Option<(String, i32)> = snapshot
                .query_row(
                    "SELECT points_json, parser_version FROM trip_gps WHERE trip_id = ?1",
                    [&id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            let Some((payload, parser)) = row else {
                continue;
            };
            if parser != crate::gps::GPS_PARSER_VERSION {
                continue;
            }
            let provenance: Option<String> = if version >= 15 {
                snapshot
                    .query_row(
                        "SELECT source_signature FROM trip_gps WHERE trip_id = ?1",
                        [&id],
                        |row| row.get::<_, Option<String>>(0),
                    )
                    .optional()?
                    .flatten()
            } else {
                let extra = owner.root.join(".tripviewer/archive-extras-v1.sqlite");
                if !std::fs::symlink_metadata(&extra).is_ok_and(|meta| meta.file_type().is_file()) {
                    continue;
                }
                let extra = Connection::open_with_flags(extra, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                extra.busy_timeout(std::time::Duration::from_millis(250))?;
                let extra_version: i32 =
                    extra.query_row("PRAGMA user_version", [], |row| row.get(0))?;
                if extra_version != 1 {
                    continue;
                }
                let hash = format!("{:x}", Sha256::digest(payload.as_bytes()));
                extra
                    .query_row(
                        "SELECT source_signature FROM trip_gps_provenance
                    WHERE trip_id = ?1 AND parser_version = ?2 AND payload_hash = ?3",
                        rusqlite::params![id, parser, hash],
                        |row| row.get(0),
                    )
                    .optional()?
            };
            if provenance
                .as_deref()
                .and_then(|value| normalized_signature(value, &owner.root))
                .as_ref()
                == Some(&expected)
            {
                let points = serde_json::from_str(&payload).map_err(|error| {
                    AppError::Db(format!("Saved GPS payload is invalid: {error}"))
                })?;
                return Ok(Some(points));
            }
        }
    }
    Ok(None)
}
