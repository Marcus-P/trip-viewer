//! A collection is a read-only index of existing owners, not another archive.
//! References retain the original owner and UUID; overlapping stores are never
//! merged, migrated, deleted or garbage-collected while browsing.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};
use serde::Serialize;

use super::{arrangements, discovery, stored};
use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TripReference {
    pub owner_root: String,
    pub trip_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedTripVersion {
    #[serde(flatten)]
    pub reference: TripReference,
    pub segment_count: usize,
    pub timelapse_count: usize,
    pub tag_count: usize,
    pub requires_full_archive: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrip {
    #[serde(flatten)]
    pub reference: TripReference,
    pub start_time: chrono::NaiveDateTime,
    pub end_time: chrono::NaiveDateTime,
    pub duration_s: f64,
    pub segment_count: usize,
    pub event_count: usize,
    pub size_bytes: Option<u64>,
    pub folder: String,
    pub archive_only: bool,
    /// A subset of a merged trip needs a clock projection before playback.
    pub partial: bool,
    pub requires_full_archive: bool,
    pub unresolved_paths: bool,
    /// Exact equivalent membership in other stores remains selectable.
    pub other_versions: Vec<SavedTripVersion>,
    pub manual_merge: bool,
    pub timelapse_count: usize,
    pub tag_count: usize,
    pub contained_trips: Vec<CatalogTrip>,
    pub overlap_conflict: bool,
    #[serde(skip)]
    pub(super) membership: Vec<String>,
    #[serde(skip)]
    pub(super) recordings: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogOwner {
    pub root: String,
    pub schema_version: Option<i32>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionCatalog {
    pub root: String,
    pub label: String,
    pub owners: Vec<CatalogOwner>,
    pub trips: Vec<CatalogTrip>,
}

fn common_directory(paths: &[PathBuf], scope: &Path) -> String {
    let Some(first) = paths.first() else {
        return String::new();
    };
    let mut directory = first.parent().unwrap_or(scope);
    while !paths.iter().all(|path| path.starts_with(directory)) {
        let Some(parent) = directory.parent() else {
            return String::new();
        };
        directory = parent;
    }
    directory
        .strip_prefix(scope)
        .ok()
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default()
}

pub(super) fn read_owner(root: &Path, scope: &Path) -> Result<(i32, Vec<CatalogTrip>), AppError> {
    let conn = Connection::open_with_flags(
        root.join(".tripviewer/tripviewer.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(Duration::from_millis(250))?;
    let snapshot = conn.unchecked_transaction()?;
    let result = read_owner_snapshot(&snapshot, root, scope)?;
    snapshot.commit()?;
    Ok(result)
}

pub(super) fn read_owner_snapshot(
    snapshot: &Connection,
    root: &Path,
    scope: &Path,
) -> Result<(i32, Vec<CatalogTrip>), AppError> {
    let version: i32 = snapshot.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    // These known versions share the required trip/segment columns. Reading
    // them is not approval of a legacy migration; db::open validates that later.
    if !(13..=17).contains(&version) {
        return Err(AppError::Db(format!(
            "Archive schema {version} cannot be indexed without a supported migration"
        )));
    }
    let saved = stored::read_trip_rows(&snapshot)?;
    let merges: HashSet<String> = crate::db::manual_trip_merges::list_merges(&snapshot)?
        .into_values()
        .collect();
    let counts = |sql: &str| -> Result<HashMap<String, usize>, AppError> {
        let mut query = snapshot.prepare(sql)?;
        let rows = query.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    };
    let timelapses = counts(
        "SELECT trip_id, COUNT(*) FROM timelapse_jobs WHERE status = 'done' GROUP BY trip_id",
    )?;
    let annotations = counts("SELECT COALESCE(segments.trip_id, tags.trip_id), COUNT(*) FROM tags LEFT JOIN segments ON tags.segment_id = segments.id WHERE COALESCE(segments.trip_id, tags.trip_id) IS NOT NULL GROUP BY COALESCE(segments.trip_id, tags.trip_id)")?;
    let owner_in_scope = root.starts_with(scope);
    let mut trips = Vec::new();
    for saved in saved {
        let mut members = Vec::new();
        let mut paths = Vec::new();
        let mut unresolved = false;
        for segment in &saved.trip.segments {
            let raw = &saved.masters[&segment.id];
            if raw.is_empty() {
                if owner_in_scope {
                    members.push(segment)
                }
                continue;
            }
            match stored::resolve_master(root, raw) {
                Ok(path) => {
                    if path.starts_with(scope) {
                        paths.push(path);
                        members.push(segment);
                    }
                }
                Err(_) => {
                    unresolved = true;
                    if owner_in_scope {
                        members.push(segment)
                    }
                }
            }
        }
        if members.is_empty() && !owner_in_scope {
            continue;
        }
        let partial = members.len() != saved.trip.segments.len();
        let start = members
            .first()
            .map_or(saved.trip.start_time, |segment| segment.start_time);
        let end = members.last().map_or(saved.trip.end_time, |segment| {
            segment.start_time
                + chrono::Duration::milliseconds((segment.duration_s * 1000.0) as i64)
        });
        let membership = members
            .iter()
            .map(|segment| {
                let raw = &saved.masters[&segment.id];
                let path = stored::resolve_master(root, raw).ok();
                // Tombstones cannot be equated across owners from missing paths.
                format!(
                    "{}|{}|{}|{}",
                    path.map(|path| path.to_string_lossy().into_owned())
                        .unwrap_or_else(|| format!("{}:{}", root.display(), segment.id)),
                    segment.start_time,
                    segment.duration_s,
                    segment.is_event
                )
            })
            .collect();
        let folder_paths: Vec<_> = paths
            .iter()
            .map(|path| {
                crate::scan::directories::recording_directory(path, scope)
                    .map(|directory| scope.join(directory).join("recording"))
                    .unwrap_or_else(|| path.clone())
            })
            .collect();
        let trip_id = saved.trip.id.to_string();
        // A tombstone or unresolved member cannot prove cross-owner containment.
        let mut recordings: Vec<_> = if paths.len() == members.len()
            && !members.iter().any(|segment| segment.is_tombstone)
        {
            paths
                .iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect()
        } else {
            Vec::new()
        };
        recordings.sort();
        recordings.dedup();
        if recordings.len() != members.len() {
            recordings.clear();
        }
        trips.push(CatalogTrip {
            reference: TripReference {
                owner_root: root.to_string_lossy().into_owned(),
                trip_id: saved.trip.id.to_string(),
            },
            start_time: start,
            end_time: end,
            duration_s: members.iter().map(|segment| segment.duration_s).sum(),
            segment_count: members.len(),
            event_count: members.iter().filter(|segment| segment.is_event).count(),
            size_bytes: members.iter().map(|segment| segment.size_bytes).sum(),
            folder: common_directory(&folder_paths, scope),
            archive_only: saved.trip.archive_only,
            partial,
            requires_full_archive: partial,
            unresolved_paths: unresolved,
            other_versions: Vec::new(),
            manual_merge: merges.contains(&trip_id),
            timelapse_count: timelapses.get(&trip_id).copied().unwrap_or(0),
            tag_count: annotations.get(&trip_id).copied().unwrap_or(0),
            contained_trips: Vec::new(),
            overlap_conflict: false,
            membership,
            recordings,
        });
    }
    Ok((version, trips))
}

pub fn read(scope: &Path) -> Result<CollectionCatalog, AppError> {
    let discovered = discovery::discover(scope)?;
    let mut locations = discovered.owners;
    locations.extend(discovered.ancestors);
    locations.sort_by(|a, b| {
        b.root
            .components()
            .count()
            .cmp(&a.root.components().count())
            .then(a.root.cmp(&b.root))
    });
    let mut owners = Vec::new();
    let mut trips: Vec<CatalogTrip> = Vec::new();
    for location in locations {
        let result = if location.state == discovery::StoreState::DatabaseFound {
            read_owner(&location.root, &discovered.scope)
        } else {
            Err(AppError::Db(
                "Saved archive is incomplete or unavailable".into(),
            ))
        };
        let (version, error) = match result {
            Ok((version, entries)) => {
                trips.extend(entries);
                (Some(version), None)
            }
            Err(error) => (None, Some(error.to_string())),
        };
        owners.push(CatalogOwner {
            root: location.root.to_string_lossy().into_owned(),
            schema_version: version,
            error,
        });
    }
    let mut trips = arrangements::project(trips);
    trips.sort_by(|a, b| {
        a.start_time
            .cmp(&b.start_time)
            .then(a.reference.owner_root.cmp(&b.reference.owner_root))
            .then(a.reference.trip_id.cmp(&b.reference.trip_id))
    });
    Ok(CollectionCatalog {
        label: discovered
            .scope
            .file_name()
            .unwrap_or(discovered.scope.as_os_str())
            .to_string_lossy()
            .into_owned(),
        root: discovered.scope.to_string_lossy().into_owned(),
        owners,
        trips,
    })
}

/// Verify the current membership again before switching the writable owner.
/// A catalog refresh or another application's edit cannot authorize a broader
/// merged trip than the user selected.
pub(crate) fn validate_reference(scope: &Path, reference: &TripReference) -> Result<(), AppError> {
    let owner = dunce::canonicalize(&reference.owner_root)?;
    let discovered = discovery::discover(scope)?;
    if !discovered
        .owners
        .iter()
        .chain(discovered.ancestors.iter())
        .any(|location| {
            location.root == owner && location.state == discovery::StoreState::DatabaseFound
        })
    {
        return Err(AppError::Db(
            "The selected archive is no longer part of this collection".into(),
        ));
    }
    let (_, entries) = read_owner(&owner, &discovered.scope)?;
    let entry = entries
        .iter()
        .find(|entry| entry.reference.trip_id == reference.trip_id)
        .ok_or_else(|| AppError::Db("The selected trip is no longer in this folder".into()))?;
    if entry.requires_full_archive || entry.unresolved_paths {
        return Err(AppError::Db("Open the original archive to view this complete trip; its saved timeline cannot be projected safely yet".into()));
    }
    Ok(())
}
