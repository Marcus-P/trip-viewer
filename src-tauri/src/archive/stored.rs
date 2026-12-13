//! Read persisted trip membership without regrouping or garbage collection.
//! Channel metadata can be completed from the existing scanner adapters, but
//! database IDs, manual merges and tombstones remain authoritative.

use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};

use chrono::{DateTime, Utc};
use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::metadata::cache::MetadataCache;
use crate::model::{Channel, ScanResult, Segment, Trip};
use crate::scan::{grouping::GroupingInput, naming, walker};

pub(crate) struct StoredTrip {
    pub trip: Trip,
    pub masters: BTreeMap<Uuid, String>,
}

fn timestamp(value: i64) -> Result<chrono::NaiveDateTime, AppError> {
    DateTime::<Utc>::from_timestamp_millis(value)
        .map(|time| time.naive_utc())
        .ok_or_else(|| AppError::Db("Invalid stored recording timestamp".into()))
}

/// Accept portable paths and still-valid legacy absolute paths inside this
/// owner. Never guess a replacement for an old mount point or escape the owner.
pub(crate) fn resolve_master(root: &Path, stored: &str) -> Result<PathBuf, AppError> {
    let normalized = stored.replace('\\', "/");
    let path = Path::new(&normalized);
    let relative = if path.is_absolute() {
        path.strip_prefix(root).map_err(|_| {
            AppError::Db("Stored source path requires an explicit archive path migration".into())
        })?
    } else {
        path
    };
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        || (!path.is_absolute() && normalized.as_bytes().get(1) == Some(&b':'))
    {
        return Err(AppError::Db(
            "Stored source path is not archive-relative".into(),
        ));
    }
    let resolved = root.join(relative);
    if let Ok(canonical) = dunce::canonicalize(&resolved) {
        if !canonical.starts_with(root) {
            return Err(AppError::Db(
                "Stored source resolves outside its archive".into(),
            ));
        }
    }
    Ok(resolved)
}

pub(crate) fn read_trips(conn: &Connection) -> Result<Vec<StoredTrip>, AppError> {
    let transaction = conn.unchecked_transaction()?;
    let trips = read_trip_rows(&transaction)?;
    transaction.commit()?;
    Ok(trips)
}

/// The caller owns the snapshot when reading membership with other saved data.
pub(super) fn read_trip_rows(conn: &Connection) -> Result<Vec<StoredTrip>, AppError> {
    let mut trips = BTreeMap::new();
    {
        let mut statement = conn.prepare(
            "SELECT id, start_time_ms, end_time_ms, camera_kind, gps_supported
             FROM trips ORDER BY start_time_ms, id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, bool>(4)?,
            ))
        })?;
        for row in rows {
            let (id, start, end, kind, gps) = row?;
            let id = Uuid::parse_str(&id).map_err(|error| AppError::Db(error.to_string()))?;
            trips.insert(
                id,
                StoredTrip {
                    trip: Trip {
                        id,
                        start_time: timestamp(start)?,
                        end_time: timestamp(end)?,
                        camera_kind: crate::db::segments::camera_kind_from_str(&kind),
                        gps_supported: gps,
                        archive_only: true,
                        segments: Vec::new(),
                    },
                    masters: BTreeMap::new(),
                },
            );
        }
    }
    {
        let mut statement = conn.prepare(
            "SELECT id, trip_id, start_time_ms, duration_s, is_event, camera_kind,
                    gps_supported, size_bytes, is_tombstone, master_path
             FROM segments ORDER BY start_time_ms, id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, f64>(3)?,
                row.get::<_, bool>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, bool>(6)?,
                row.get::<_, Option<i64>>(7)?,
                row.get::<_, bool>(8)?,
                row.get::<_, String>(9)?,
            ))
        })?;
        for row in rows {
            let (id, trip, start, duration, event, kind, gps, size, tombstone, master) = row?;
            let id = Uuid::parse_str(&id).map_err(|error| AppError::Db(error.to_string()))?;
            let trip = Uuid::parse_str(&trip).map_err(|error| AppError::Db(error.to_string()))?;
            let Some(saved) = trips.get_mut(&trip) else {
                continue;
            };
            if !duration.is_finite() || duration < 0.0 || size.is_some_and(|size| size < 0) {
                return Err(AppError::Db("Invalid stored recording metadata".into()));
            }
            saved.trip.archive_only &= tombstone;
            saved.masters.insert(id, master);
            saved.trip.segments.push(Segment {
                id,
                start_time: timestamp(start)?,
                duration_s: duration,
                is_event: event,
                camera_kind: crate::db::segments::camera_kind_from_str(&kind),
                gps_supported: gps,
                size_bytes: size.map(|size| size as u64),
                is_tombstone: tombstone,
                channels: Vec::new(),
            });
        }
    }
    let mut trips: Vec<_> = trips.into_values().collect();
    trips.sort_by_key(|saved| (saved.trip.start_time, saved.trip.id));
    Ok(trips)
}

/// Complete saved trips inside the chosen view retain their original IDs.
/// Partial merged trips need a clock projection and must not become full trips
/// merely because their owner is above the selected directory.
pub(crate) fn visible_trip_ids(db: &crate::db::DbHandle) -> Result<Vec<String>, AppError> {
    let conn = db
        .lock()
        .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
    if db.view_scope().is_none() {
        let mut query = conn.prepare("SELECT id FROM trips ORDER BY start_time_ms, id")?;
        let ids = query.query_map([], |row| row.get::<_, String>(0))?;
        return Ok(ids.collect::<Result<_, _>>()?);
    }
    Ok(read_trips(&conn)?
        .into_iter()
        .filter(|saved| in_scope(saved, db))
        .map(|saved| saved.trip.id.to_string())
        .collect())
}

fn in_scope(saved: &StoredTrip, db: &crate::db::DbHandle) -> bool {
    let Some(scope) = db.view_scope() else {
        return true;
    };
    if db.archive_root().starts_with(scope) {
        return true;
    }
    !saved.trip.segments.is_empty()
        && saved.trip.segments.iter().all(|segment| {
            resolve_master(db.archive_root(), &saved.masters[&segment.id])
                .is_ok_and(|path| path.starts_with(scope))
        })
}

/// Load existing trips for playback. Only selected-owner metadata is probed;
/// cached probes are reused and written back beside that owner's database.
/// This deliberately never calls persist_and_gc or changes trip membership.
pub(crate) fn hydrate(
    db: &crate::db::DbHandle,
    selected_trip_id: &str,
) -> Result<ScanResult, AppError> {
    hydrate_using(db, selected_trip_id, true)
}

pub(crate) fn hydrate_full(
    db: &crate::db::DbHandle,
    selected_trip_id: &str,
) -> Result<ScanResult, AppError> {
    hydrate_using(db, selected_trip_id, false)
}

fn hydrate_using(
    db: &crate::db::DbHandle,
    selected_trip_id: &str,
    scoped: bool,
) -> Result<ScanResult, AppError> {
    let root = db.archive_root();
    let (mut saved, cache) = {
        let conn = db
            .lock()
            .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
        (read_trips(&conn)?, MetadataCache::load(&conn, root).ok())
    };
    let scope = if scoped {
        db.view_scope().filter(|scope| scope.starts_with(root)).unwrap_or(root)
    } else {
        root
    };
    saved.retain(|saved| super::view::includes(root, scope, saved));
    if !root.starts_with(scope) {
        for saved in &mut saved {
            saved.trip.segments.retain(|segment| {
                resolve_master(root, &saved.masters[&segment.id])
                    .is_ok_and(|path| path.starts_with(scope))
            });
            if let (Some(first), Some(last)) =
                (saved.trip.segments.first(), saved.trip.segments.last())
            {
                saved.trip.start_time = first.start_time;
                saved.trip.end_time = last.start_time
                    + chrono::Duration::milliseconds((last.duration_s * 1000.0).round() as i64);
            }
        }
    }
    let files = if scoped {
        walker::find_video_files_checked(scope)?
    } else {
        saved.retain(|saved| saved.trip.id.to_string() == selected_trip_id);
        let mut directories = std::collections::BTreeSet::new();
        for saved in &saved {
            for raw in saved.masters.values().filter(|raw| !raw.is_empty()) {
                if let Some(parent) = resolve_master(root, raw)?.parent() {
                    directories.insert(parent.to_path_buf());
                }
            }
        }
        let mut files = Vec::new();
        for directory in directories {
            let entries = match std::fs::read_dir(directory) {
                Ok(entries) => entries,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            for entry in entries {
                let entry = entry?;
                if entry.file_type()?.is_file() {
                    files.push(entry.path());
                }
            }
        }
        files
    };
    let mut inputs: Vec<GroupingInput> = files
        .into_iter()
        .filter_map(|path| {
            naming::parse_path(&path)
                .ok()
                .map(|parsed| GroupingInput { path, parsed })
        })
        .collect();
    // A saved master may be unavailable while a healthy sibling remains.
    // Seed its known name into the existing grouper, without probing or
    // inventing a replacement identity. Source files still stay immutable.
    let present: std::collections::HashSet<_> =
        inputs.iter().map(|input| input.path.clone()).collect();
    for saved in &saved {
        for segment in saved
            .trip
            .segments
            .iter()
            .filter(|segment| !segment.is_tombstone)
        {
            let raw = &saved.masters[&segment.id];
            if raw.is_empty() {
                continue;
            }
            let path = resolve_master(root, raw)?;
            if path.starts_with(scope) && !present.contains(&path) {
                if let Ok(parsed) = naming::parse_path(&path) {
                    inputs.push(GroupingInput { path, parsed });
                }
            }
        }
    }
    let templates = crate::scan::group_recording_sources(inputs, root);
    let mut channels_by_master = HashMap::new();
    for segment in templates.into_iter().flat_map(|trip| trip.segments) {
        for channel in &segment.channels {
            channels_by_master.insert(
                channel.file_path.clone(),
                (segment.channels.clone(), segment.is_event),
            );
        }
    }
    let mut recording_directories = BTreeMap::new();
    let mut errors = Vec::new();
    for saved in &mut saved {
        let selected = saved.trip.id.to_string() == selected_trip_id;
        for segment in &mut saved.trip.segments {
            if segment.is_tombstone {
                continue;
            }
            let master = resolve_master(root, &saved.masters[&segment.id])?;
            let master_string = master.to_string_lossy().into_owned();
            let parsed = naming::parse_path(&master).ok();
            let (mut channels, event) = channels_by_master
                .get(&master_string)
                .cloned()
                .unwrap_or_else(|| {
                    (
                        vec![Channel {
                            label: parsed
                                .as_ref()
                                .map(|parsed| parsed.channel_label.clone())
                                .unwrap_or_else(|| "Source".into()),
                            file_path: master_string.clone(),
                            width: None,
                            height: None,
                            fps_num: None,
                            fps_den: None,
                            codec: None,
                            has_gpmd_track: false,
                        }],
                        false,
                    )
                });
            if let Some(position) = channels
                .iter()
                .position(|channel| channel.file_path == master_string)
            {
                channels.swap(0, position);
            }
            segment.is_event |= event;
            for channel in &mut channels {
                let path = Path::new(&channel.file_path);
                if let Some(directory) = crate::scan::directories::recording_directory(path, root) {
                    recording_directories.insert(channel.file_path.clone(), directory);
                }
                if !selected || !scoped {
                    continue;
                }
                let metadata = cache.as_ref().map_or_else(
                    || crate::metadata::mp4_probe::probe(path),
                    |cache| cache.probe(path),
                );
                match metadata {
                    Ok(metadata) => {
                        channel.width = Some(metadata.width);
                        channel.height = Some(metadata.height);
                        channel.fps_num = Some(metadata.fps_num);
                        channel.fps_den = Some(metadata.fps_den);
                        channel.codec = Some(metadata.codec);
                        channel.has_gpmd_track = metadata.has_gpmd_track;
                    }
                    Err(error) => errors.push(crate::scan::make_scan_error(path, &error)),
                }
            }
            segment.channels = channels;
        }
    }
    if let Some(cache) = cache {
        let conn = db
            .lock()
            .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
        cache.flush(&conn)?;
    }
    Ok(ScanResult {
        trips: saved.into_iter().map(|saved| saved.trip).collect(),
        errors,
        recording_directories,
    })
}
