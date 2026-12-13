//! Explicit additive discovery. Existing groups, IDs, annotations and outputs
//! are retained; a subtree inventory is never passed to archive-wide GC.
use super::{discovery, stored};
use crate::{db, error::AppError, model::ChannelMeta, scan};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReconcileReport {
    pub added_trips: usize,
    pub added_segments: usize,
    pub retained_segments: usize,
    pub issues: Vec<String>,
}

fn masters(root: &Path) -> Result<HashSet<PathBuf>, AppError> {
    let conn = Connection::open_with_flags(
        root.join(".tripviewer/tripviewer.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    conn.busy_timeout(std::time::Duration::from_millis(250))?;
    let tx = conn.unchecked_transaction()?;
    let version: i32 = tx.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if !(13..=17).contains(&version) {
        return Err(AppError::Db(
            "Reconciliation requires a supported saved archive".into(),
        ));
    }
    let mut paths = HashSet::new();
    for saved in stored::read_trip_rows(&tx)? {
        for segment in saved.trip.segments.iter().filter(|segment| !segment.is_tombstone) {
            let path = &saved.masters[&segment.id];
            if !path.is_empty() { paths.insert(stored::resolve_master(root, path)?); }
        }
    }
    Ok(paths)
}

pub fn reconcile(scope: &Path) -> Result<ReconcileReport, AppError> {
    reconcile_using(scope, &crate::metadata::mp4_probe::probe)
}

fn reconcile_using(
    scope: &Path,
    probe: &(impl Fn(&Path) -> Result<ChannelMeta, AppError> + Sync),
) -> Result<ReconcileReport, AppError> {
    let found = discovery::discover(scope)?;
    let scope = found.scope;
    let mut owners = found.owners;
    owners.extend(found.ancestors);
    owners.sort_by_key(|owner| std::cmp::Reverse(owner.root.components().count()));
    let mut known = HashSet::new();
    for owner in &owners {
        if owner.state != discovery::StoreState::DatabaseFound {
            return Err(AppError::Db(
                "A saved archive boundary is unavailable; reconnect it before adding recordings"
                    .into(),
            ));
        }
        known.extend(masters(&owner.root)?);
    }
    // Complete filename inventory first. Documents and generated outputs are
    // ignored by the normal walker; existing media never needs another probe.
    let mut inputs = scan::walker::find_video_files_checked(&scope)?
        .into_iter()
        .filter_map(|path| {
            scan::naming::parse_path(&path)
                .ok()
                .map(|parsed| scan::grouping::GroupingInput { path, parsed })
        })
        .collect::<Vec<_>>();
    let paths: HashSet<_> = inputs.iter().map(|input| input.path.clone()).collect();
    for path in known
        .iter()
        .filter(|path| path.starts_with(&scope) && !paths.contains(*path))
    {
        if let Ok(parsed) = scan::naming::parse_path(path) {
            inputs.push(scan::grouping::GroupingInput {
                path: path.clone(),
                parsed,
            });
        }
    }
    let mut plans: BTreeMap<PathBuf, Vec<scan::grouping::GroupingInput>> = BTreeMap::new();
    let mut report = ReconcileReport::default();
    for segment in scan::group_recording_sources(inputs, &scope)
        .into_iter()
        .flat_map(|trip| trip.segments)
    {
        if segment
            .channels
            .iter()
            .any(|channel| known.contains(Path::new(&channel.file_path)))
        {
            report.retained_segments += 1;
            continue;
        }
        let destinations: HashSet<PathBuf> = segment
            .channels
            .iter()
            .map(|channel| {
                owners
                    .iter()
                    .find(|owner| Path::new(&channel.file_path).starts_with(&owner.root))
                    .map_or_else(|| scope.clone(), |owner| owner.root.clone())
            })
            .collect();
        if destinations.len() != 1 {
            report.issues.push("A recording crosses existing archive boundaries; its stores were retained without guessing an owner".into());
            continue;
        }
        let owner = destinations.into_iter().next().unwrap();
        for channel in segment.channels {
            let path = PathBuf::from(channel.file_path);
            let parsed = scan::naming::parse_path(&path)?;
            plans
                .entry(owner.clone())
                .or_default()
                .push(scan::grouping::GroupingInput { path, parsed });
        }
    }
    for (owner, inputs) in plans {
        let operation = || -> Result<(usize, usize, Vec<String>), AppError> {
            let existing = owners.iter().any(|candidate| candidate.root == owner);
            let mut handle = if existing {
                Some(db::open(&owner)?)
            } else {
                None
            };
            let cache = if let Some(db) = &handle {
                let conn = db
                    .lock()
                    .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
                crate::metadata::cache::MetadataCache::load(&conn, &owner)?
            } else {
                crate::metadata::cache::MetadataCache::empty(&owner)
            };
            let stamps = inputs
                .iter()
                .map(|input| {
                    let metadata = std::fs::metadata(&input.path)?;
                    Ok((input.path.clone(), metadata.len(), metadata.modified()?))
                })
                .collect::<Result<Vec<_>, std::io::Error>>()?;
            let grouped = scan::group_recording_sources(inputs, &owner);
            let result = scan::probe_grouped_trips(
                grouped,
                &owner,
                &|path, _| cache.probe_with(path, || probe(path)),
                &|_, _, _| {},
            );
            let mut issues = result
                .errors
                .into_iter()
                .map(|error| error.message)
                .collect::<Vec<_>>();
            let segments = result
                .trips
                .into_iter()
                .flat_map(|trip| trip.segments)
                .filter(|segment| {
                    segment.duration_s > 0.0
                        && segment
                            .channels
                            .first()
                            .is_some_and(|channel| channel.width.is_some())
                })
                .collect();
            let trips = scan::remerge_recording_sources(segments, &owner);
            if trips.is_empty() {
                return Ok((0, 0, issues));
            }
            for (path, size, modified) in &stamps {
                let current = std::fs::metadata(path)?;
                if current.len() != *size || current.modified()? != *modified {
                    return Err(AppError::Internal("Recordings changed during metadata preparation; no new membership was committed for this owner".into()));
                }
            }
            if handle.is_none() {
                handle = Some(db::open(&owner)?);
            }
            let db = handle.as_ref().unwrap();
            let mut conn = db
                .lock()
                .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
            let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let known_now: HashSet<_> = stored::read_trip_rows(&tx)?
                .into_iter()
                .flat_map(|saved| saved.masters.into_values())
                .filter(|path| !path.is_empty())
                .map(|path| stored::resolve_master(&owner, &path))
                .collect::<Result<_, _>>()?;
            let mut added_trips = 0;
            let mut added_segments = 0;
            for mut trip in trips {
                trip.segments.retain(|segment| {
                    !segment
                        .channels
                        .iter()
                        .any(|channel| known_now.contains(Path::new(&channel.file_path)))
                });
                if trip.segments.is_empty() {
                    continue;
                }
                trip.id = crate::model::derive_trip_id(trip.segments[0].id);
                let collides: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM trips WHERE id=?1)",
                    [trip.id.to_string()],
                    |row| row.get(0),
                )?;
                if collides {
                    return Err(AppError::Db("A new recording collides with a saved trip identity; saved grouping was preserved".into()));
                }
                for segment in &trip.segments {
                    let collides: bool = tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM segments WHERE id=?1)",
                        [segment.id.to_string()],
                        |row| row.get(0),
                    )?;
                    if collides {
                        return Err(AppError::Db("A new recording collides with a saved segment identity; saved data was preserved".into()));
                    }
                }
                if let (Some(first), Some(last)) = (trip.segments.first(), trip.segments.last()) {
                    trip.start_time = first.start_time;
                    trip.end_time = last.start_time
                        + chrono::Duration::milliseconds((last.duration_s * 1000.0).round() as i64);
                }
                let now = chrono::Utc::now().timestamp_millis();
                db::segments::upsert_trip(&tx, &trip, now)?;
                for segment in &trip.segments {
                    db::segments::upsert_segment(&tx, segment, &trip.id.to_string(), now, &owner)?;
                }
                added_trips += 1;
                added_segments += trip.segments.len();
            }
            tx.commit()?;
            if let Err(error) = cache.flush(&conn) {
                issues.push(format!(
                    "Recordings were added, but metadata reuse could not be saved: {error}"
                ));
            }
            Ok((added_trips, added_segments, issues))
        };
        match operation() {
            Ok((trips, segments, issues)) => {
                report.added_trips += trips;
                report.added_segments += segments;
                report.issues.extend(issues);
            }
            Err(error) => report.issues.push(error.to_string()),
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn meta() -> ChannelMeta {
        ChannelMeta {
            duration_s: 10.0,
            width: 320,
            height: 180,
            fps_num: 30,
            fps_den: 1,
            codec: "avc1".into(),
            has_gpmd_track: false,
        }
    }

    #[test]
    fn only_new_media_is_probed_and_existing_results_survive_repeated_child_discovery() {
        let folder = tempfile::tempdir().unwrap();
        let movie = folder.path().join("group/Movie");
        std::fs::create_dir_all(&movie).unwrap();
        let original = movie.join("2026_0101_120000_F.MP4");
        std::fs::write(&original, b"original").unwrap();
        let reads = AtomicUsize::new(0);
        let first = reconcile_using(folder.path(), &|_| {
            reads.fetch_add(1, Ordering::Relaxed);
            Ok(meta())
        })
        .unwrap();
        assert_eq!(first.added_segments, 1);
        let db = db::open(folder.path()).unwrap();
        let id: String = db
            .lock()
            .unwrap()
            .query_row("SELECT id FROM trips", [], |row| row.get(0))
            .unwrap();
        db.lock().unwrap().execute("INSERT INTO tags(trip_id,name,category,source,created_ms) VALUES(?1,'keep','user','user',0)", [&id]).unwrap();
        let before: String = db
            .lock()
            .unwrap()
            .query_row("SELECT id FROM segments", [], |row| row.get(0))
            .unwrap();
        std::fs::write(movie.join("2026_0101_130000_F.MP4"), b"new recording").unwrap();
        std::fs::write(movie.join("notes.pdf"), b"ignored document").unwrap();
        let next = reconcile_using(&movie, &|path| {
            assert_ne!(path, original);
            reads.fetch_add(1, Ordering::Relaxed);
            Ok(meta())
        })
        .unwrap();
        assert_eq!(next.added_segments, 1);
        assert_eq!(reads.load(Ordering::Relaxed), 2);
        assert!(!movie.join(".tripviewer").exists());
        let again = reconcile_using(&movie, &|_| {
            panic!("unchanged existing recordings must not be probed")
        })
        .unwrap();
        assert_eq!(again.added_segments, 0);
        assert_eq!(
            db.lock()
                .unwrap()
                .query_row("SELECT COUNT(*) FROM segments", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            db.lock()
                .unwrap()
                .query_row("SELECT COUNT(*) FROM tags WHERE trip_id=?1", [&id], |row| {
                    row.get::<_, i64>(0)
                })
                .unwrap(),
            1
        );
        assert_eq!(db.lock().unwrap().query_row("SELECT id FROM segments WHERE master_path='group/Movie/2026_0101_120000_F.MP4'", [], |row| row.get::<_, String>(0)).unwrap(), before);
        assert_eq!(
            db.lock()
                .unwrap()
                .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            13
        );
    }

    #[test]
    fn an_empty_ancestor_archive_discovers_one_trip_across_a_renamed_ro_container() {
        let folder = tempfile::tempdir().unwrap();
        let scope = folder.path().join("Group");
        std::fs::create_dir_all(scope.join("RO")).unwrap();
        let owner = db::open(folder.path()).unwrap();
        for path in [
            "2026_0101_120000_F.MP4",
            "RO/2026_0101_120300_F.MP4",
            "2026_0101_120600_F.MP4",
        ] {
            std::fs::write(scope.join(path), b"synthetic camera source").unwrap();
        }
        assert!(super::super::catalog::read(&scope)
            .unwrap()
            .trips
            .is_empty());
        let result = reconcile_using(&scope, &|_| {
            let mut value = meta();
            value.duration_s = 180.0;
            Ok(value)
        })
        .unwrap();
        assert_eq!((result.added_trips, result.added_segments), (1, 3));
        assert!(result.issues.is_empty());
        let catalog = super::super::catalog::read(&scope).unwrap();
        assert_eq!(catalog.trips.len(), 1);
        assert_eq!(catalog.trips[0].event_count, 1);
        assert_eq!(catalog.trips[0].segment_count, 3);
        assert!(!scope.join(".tripviewer").exists());
        let repeated = reconcile_using(&scope, &|_| panic!("saved files must be reused")).unwrap();
        assert_eq!((repeated.added_trips, repeated.retained_segments), (0, 3));
        assert_eq!(
            owner
                .lock()
                .unwrap()
                .query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))
                .unwrap(),
            13
        );
    }

    #[test]
    fn invalid_or_changing_sources_do_not_create_a_replacement_store() {
        let folder = tempfile::tempdir().unwrap();
        let source = folder.path().join("2026_0101_120000_F.MP4");
        std::fs::write(&source, b"incomplete").unwrap();
        let result = reconcile_using(folder.path(), &|_| {
            Err(AppError::Internal("synthetic invalid clip".into()))
        })
        .unwrap();
        assert_eq!(result.added_segments, 0);
        assert!(!folder.path().join(".tripviewer").exists());
        let result = reconcile_using(folder.path(), &|_| {
            std::fs::write(&source, b"still being copied").unwrap();
            Ok(meta())
        })
        .unwrap();
        assert_eq!(result.added_segments, 0);
        assert!(!result.issues.is_empty());
        assert!(!folder.path().join(".tripviewer").exists());
    }
}
