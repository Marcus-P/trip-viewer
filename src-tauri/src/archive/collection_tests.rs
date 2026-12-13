use std::fs;
use std::path::Path;

use rusqlite::{params, Connection};
use uuid::Uuid;

use super::{catalog, stored};

fn database(root: &Path) -> Connection {
    fs::create_dir_all(root.join(".tripviewer")).unwrap();
    let mut conn = Connection::open(root.join(".tripviewer/tripviewer.db")).unwrap();
    crate::db::migrations::apply(&mut conn).unwrap();
    conn
}

fn trip(conn: &Connection, id: Uuid, segment: Uuid, path: &str) {
    conn.execute(
        "INSERT INTO trips (id,start_time_ms,end_time_ms,last_seen_ms,camera_kind,gps_supported)
         VALUES (?1,1000,11000,0,'generic',1)",
        [id.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO segments (id,trip_id,start_time_ms,duration_s,master_path,is_event,
          camera_kind,gps_supported,last_seen_ms,size_bytes,is_tombstone)
         VALUES (?1,?2,1000,10,?3,1,'generic',1,0,100,0)",
        params![segment.to_string(), id.to_string(), path],
    )
    .unwrap();
}

#[test]
fn parent_collection_reads_nested_stores_without_creating_a_parent_database() {
    let folder = tempfile::tempdir().unwrap();
    for group in ["Camera-A/Group-1/Movie", "Camera-A/Group-2/Movie"] {
        let owner = folder.path().join(group);
        let conn = database(&owner);
        trip(
            &conn,
            Uuid::new_v4(),
            Uuid::new_v4(),
            "2026_0101_120000_F.MP4",
        );
    }
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.owners.len(), 2);
    assert_eq!(snapshot.trips.len(), 2);
    assert_eq!(snapshot.trips[0].folder, "Camera-A/Group-1");
    assert!(!folder.path().join(".tripviewer").exists());
    for owner in snapshot.owners {
        assert!(!Path::new(&owner.root)
            .join(".tripviewer/archive-extras-v1.sqlite")
            .exists());
    }
}

#[test]
fn exact_overlap_prefers_the_specific_owner_but_retains_original_references_and_data() {
    let folder = tempfile::tempdir().unwrap();
    let child = folder.path().join("Group/Movie");
    let parent_id = Uuid::new_v4();
    let child_id = Uuid::new_v4();
    let parent = database(folder.path());
    let nested = database(&child);
    trip(
        &parent,
        parent_id,
        Uuid::new_v4(),
        "Group/Movie/2026_0101_120000_F.MP4",
    );
    trip(&nested, child_id, Uuid::new_v4(), "2026_0101_120000_F.MP4");
    parent.execute("INSERT INTO tags (trip_id,name,category,source,created_ms) VALUES (?1,'retained','user','user',0)", [parent_id.to_string()]).unwrap();
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 1);
    assert_eq!(snapshot.trips[0].reference.trip_id, child_id.to_string());
    assert_eq!(
        snapshot.trips[0].other_versions[0].reference.trip_id,
        parent_id.to_string()
    );
    assert_eq!(
        parent
            .query_row("SELECT COUNT(*) FROM tags", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        parent
            .query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))
            .unwrap(),
        13
    );
}

#[test]
fn colliding_local_ids_in_independent_owners_are_not_collapsed() {
    let folder = tempfile::tempdir().unwrap();
    let id = Uuid::new_v4();
    for name in ["A", "B"] {
        let conn = database(&folder.path().join(name));
        trip(&conn, id, Uuid::new_v4(), "2026_0101_120000_F.MP4");
    }
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 2);
    assert_ne!(
        snapshot.trips[0].reference.owner_root,
        snapshot.trips[1].reference.owner_root
    );
}

#[test]
fn unknown_store_does_not_block_healthy_archives_or_get_migrated() {
    let folder = tempfile::tempdir().unwrap();
    let good = database(&folder.path().join("Good"));
    trip(&good, Uuid::new_v4(), Uuid::new_v4(), "clip.mp4");
    let unknown = database(&folder.path().join("Unknown"));
    unknown.pragma_update(None, "user_version", 99).unwrap();
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 1);
    assert!(snapshot.owners.iter().any(|owner| owner.error.is_some()));
    assert_eq!(
        unknown
            .query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))
            .unwrap(),
        99
    );
}

#[test]
fn child_scope_filters_an_ancestor_and_projects_partial_playback() {
    let folder = tempfile::tempdir().unwrap();
    let conn = database(folder.path());
    let id = Uuid::new_v4();
    trip(&conn, id, Uuid::new_v4(), "Chosen/front.mp4");
    conn.execute("INSERT INTO segments (id,trip_id,start_time_ms,duration_s,master_path,last_seen_ms) VALUES (?1,?2,12000,10,'Elsewhere/front.mp4',0)", params![Uuid::new_v4().to_string(), id.to_string()]).unwrap();
    fs::create_dir(folder.path().join("Chosen")).unwrap();
    let snapshot = catalog::read(&folder.path().join("Chosen")).unwrap();
    assert_eq!(snapshot.trips.len(), 1);
    assert_eq!(snapshot.trips[0].segment_count, 1);
    assert!(snapshot.trips[0].partial);
    catalog::validate_reference(&folder.path().join("Chosen"), &snapshot.trips[0].reference)
        .unwrap();
    let view = crate::db::open_view(folder.path(), &folder.path().join("Chosen")).unwrap();
    let hydrated = stored::hydrate(&view, &id.to_string()).unwrap();
    assert_eq!(hydrated.trips.len(), 1);
    assert_eq!(hydrated.trips[0].segments.len(), 1);
    assert!(super::view::projection(&view, &id.to_string())
        .unwrap()
        .is_some());
    assert!(super::view::require_complete(&view, &id.to_string()).is_err());
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM segments", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        2
    );
}

#[test]
fn hydration_keeps_manual_membership_and_reuses_cached_metadata() {
    let folder = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(folder.path()).unwrap();
    let db = crate::db::open(&root).unwrap();
    let id = Uuid::new_v4();
    let segment = Uuid::new_v4();
    let name = "2026_0101_120000_F.MP4";
    fs::write(
        root.join(name),
        b"not an mp4; the valid fingerprint cache must be reused",
    )
    .unwrap();
    let metadata = fs::metadata(root.join(name)).unwrap();
    let modified = metadata
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
        .to_string();
    {
        let conn = db.lock().unwrap();
        trip(&conn, id, segment, name);
        let other = "2026_0101_130000_F.MP4";
        fs::write(root.join(other), b"unselected media must not be probed").unwrap();
        trip(&conn, Uuid::new_v4(), Uuid::new_v4(), other);
        let payload = serde_json::to_string(&crate::model::ChannelMeta {
            duration_s: 10.0,
            width: 320,
            height: 180,
            fps_num: 30,
            fps_den: 1,
            codec: "avc1".into(),
            has_gpmd_track: false,
        })
        .unwrap();
        conn.execute("INSERT INTO extensions.metadata_cache_v1 (file_path,file_size,modified_ns,probe_version,payload_json) VALUES (?1,?2,?3,1,?4)", params![name, metadata.len() as i64, modified, payload]).unwrap();
    }
    let result = stored::hydrate(&db, &id.to_string()).unwrap();
    let selected = result.trips.iter().find(|trip| trip.id == id).unwrap();
    assert_eq!(selected.segments[0].id, segment);
    assert!(result.errors.is_empty());
    assert_eq!(selected.segments[0].channels[0].width, Some(320));
    assert_eq!(result.trips.len(), 2);
    let conn = db.lock().unwrap();
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM segments", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(
        conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))
            .unwrap(),
        13
    );
}

fn saved_trip(conn: &Connection, paths: &[String], merged: bool) -> Uuid {
    let id = Uuid::new_v4();
    conn.execute(
        "INSERT INTO trips (id,start_time_ms,end_time_ms,last_seen_ms,camera_kind,gps_supported)
         VALUES (?1,1000,51000,0,'generic',1)",
        [id.to_string()],
    )
    .unwrap();
    for (index, path) in paths.iter().enumerate() {
        conn.execute(
            "INSERT INTO segments (id,trip_id,start_time_ms,duration_s,master_path,last_seen_ms)
             VALUES (?1,?2,?3,10,?4,0)",
            params![
                Uuid::new_v4().to_string(),
                id.to_string(),
                1000 + index as i64 * 10000,
                path
            ],
        )
        .unwrap();
    }
    if merged {
        conn.execute(
            "INSERT INTO manual_trip_merges (absorbed_trip_id,primary_trip_id,created_ms)
             VALUES (?1,?2,0)",
            params![Uuid::new_v4().to_string(), id.to_string()],
        )
        .unwrap();
    }
    id
}

fn partition_fixture(merged: bool) -> (tempfile::TempDir, Uuid, Vec<Uuid>) {
    let folder = tempfile::tempdir().unwrap();
    let nested = database(&folder.path().join("Group/Movie"));
    let parent = database(folder.path());
    let names: Vec<_> = (0..5)
        .map(|index| format!("recording-{index}.mp4"))
        .collect();
    let primary = saved_trip(&nested, &names, merged);
    let paths: Vec<_> = names
        .iter()
        .map(|name| format!("Group/Movie/{name}"))
        .collect();
    let first = saved_trip(&parent, &paths[..2], false);
    let second = saved_trip(&parent, &paths[2..], false);
    nested.execute("INSERT INTO tags (trip_id,name,category,source,created_ms) VALUES (?1,'retained-primary','user','user',0)", [primary.to_string()]).unwrap();
    parent.execute("INSERT INTO tags (trip_id,name,category,source,created_ms) VALUES (?1,'retained-component','user','user',0)", [first.to_string()]).unwrap();
    nested.execute("INSERT INTO timelapse_jobs (trip_id,tier,channel,status,created_at_ms) VALUES (?1,'8x','F','done',0)", [primary.to_string()]).unwrap();
    parent.execute("INSERT INTO timelapse_jobs (trip_id,tier,channel,status,created_at_ms) VALUES (?1,'8x','R','done',0)", [first.to_string()]).unwrap();
    (folder, primary, vec![first, second])
}

#[test]
fn recorded_manual_merge_contains_saved_components_without_changing_original_stores() {
    let (folder, primary, parts) = partition_fixture(true);
    let parent_path = folder.path().join(".tripviewer/tripviewer.db");
    let nested_path = folder.path().join("Group/Movie/.tripviewer/tripviewer.db");
    let parent_before = fs::read(&parent_path).unwrap();
    let nested_before = fs::read(&nested_path).unwrap();
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 1);
    let trip = &snapshot.trips[0];
    assert_eq!(trip.reference.trip_id, primary.to_string());
    assert!(trip.manual_merge);
    assert_eq!(trip.segment_count, 5);
    assert_eq!(trip.timelapse_count, 1);
    assert_eq!(trip.tag_count, 1);
    assert_eq!(trip.contained_trips.len(), 2);
    for part in &parts {
        assert!(trip
            .contained_trips
            .iter()
            .any(|entry| entry.reference.trip_id == part.to_string()));
    }
    assert_eq!(
        trip.contained_trips
            .iter()
            .map(|entry| entry.tag_count)
            .sum::<usize>(),
        1
    );
    assert_eq!(
        trip.contained_trips
            .iter()
            .map(|entry| entry.timelapse_count)
            .sum::<usize>(),
        1
    );
    assert_eq!(fs::read(parent_path).unwrap(), parent_before);
    assert_eq!(fs::read(nested_path).unwrap(), nested_before);
}

#[test]
fn a_larger_saved_group_without_a_manual_directive_is_not_an_authoritative_merge() {
    let (folder, _, _) = partition_fixture(false);
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 3);
    assert!(snapshot
        .trips
        .iter()
        .all(|trip| trip.contained_trips.is_empty()));
    assert!(snapshot.trips.iter().any(|trip| trip.overlap_conflict));
}

#[test]
fn crossing_manual_merges_have_no_guessed_winner_for_a_shared_component() {
    let folder = tempfile::tempdir().unwrap();
    let outer = database(folder.path());
    let middle = database(&folder.path().join("Group"));
    let inner = database(&folder.path().join("Group/Movie"));
    saved_trip(
        &outer,
        &["Group/Movie/a.mp4".into(), "Group/Movie/b.mp4".into()],
        true,
    );
    saved_trip(&middle, &["Movie/b.mp4".into(), "Movie/c.mp4".into()], true);
    saved_trip(&inner, &["b.mp4".into()], false);
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 3);
    assert!(snapshot
        .trips
        .iter()
        .all(|trip| trip.contained_trips.is_empty()));
    assert!(snapshot.trips.iter().all(|trip| trip.overlap_conflict));
}

#[test]
fn nested_manual_merges_form_a_finite_source_membership_hierarchy() {
    let folder = tempfile::tempdir().unwrap();
    let outer = database(folder.path());
    let middle = database(&folder.path().join("Group"));
    let inner = database(&folder.path().join("Group/Movie"));
    saved_trip(
        &outer,
        &[
            "Group/Movie/a.mp4".into(),
            "Group/Movie/b.mp4".into(),
            "Group/Movie/c.mp4".into(),
        ],
        true,
    );
    saved_trip(&middle, &["Movie/a.mp4".into(), "Movie/b.mp4".into()], true);
    saved_trip(&inner, &["a.mp4".into()], false);
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 1);
    assert_eq!(snapshot.trips[0].contained_trips.len(), 1);
    assert_eq!(
        snapshot.trips[0].contained_trips[0].contained_trips.len(),
        1
    );
}

#[test]
fn an_unresolved_or_tombstoned_member_does_not_authorize_containment() {
    let (folder, _, _) = partition_fixture(true);
    let conn =
        Connection::open(folder.path().join("Group/Movie/.tripviewer/tripviewer.db")).unwrap();
    conn.execute(
        "UPDATE segments SET is_tombstone=1 WHERE master_path='recording-0.mp4'",
        [],
    )
    .unwrap();
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 3);
}

#[test]
fn a_manual_directive_takes_precedence_over_directory_depth_for_equal_membership() {
    let folder = tempfile::tempdir().unwrap();
    let outer = database(folder.path());
    let inner = database(&folder.path().join("Group/Movie"));
    let primary = saved_trip(&outer, &["Group/Movie/a.mp4".into()], true);
    let alternate = saved_trip(&inner, &["a.mp4".into()], false);
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 1);
    assert_eq!(snapshot.trips[0].reference.trip_id, primary.to_string());
    assert_eq!(
        snapshot.trips[0].other_versions[0].reference.trip_id,
        alternate.to_string()
    );
}

#[test]
fn a_subset_does_not_hide_unrelated_recordings_in_another_saved_trip() {
    let folder = tempfile::tempdir().unwrap();
    let outer = database(folder.path());
    let inner = database(&folder.path().join("Group/Movie"));
    saved_trip(
        &outer,
        &["Group/Movie/a.mp4".into(), "Group/Movie/b.mp4".into()],
        true,
    );
    saved_trip(&inner, &["b.mp4".into(), "c.mp4".into()], false);
    let snapshot = catalog::read(folder.path()).unwrap();
    assert_eq!(snapshot.trips.len(), 2);
    assert!(snapshot.trips.iter().all(|trip| trip.overlap_conflict));
    assert!(snapshot
        .trips
        .iter()
        .all(|trip| trip.contained_trips.is_empty()));
}

#[test]
fn a_nearer_empty_store_does_not_hide_a_complete_trip_in_a_higher_ancestor() {
    let folder = tempfile::tempdir().unwrap();
    let middle = folder.path().join("group");
    let scope = middle.join("recordings/Movie");
    fs::create_dir_all(&scope).unwrap();
    let parent = database(folder.path());
    let _nearer = database(&middle);
    let id = Uuid::new_v4();
    trip(
        &parent,
        id,
        Uuid::new_v4(),
        "group/recordings/Movie/front.mp4",
    );
    let snapshot = catalog::read(&scope).unwrap();
    assert_eq!(snapshot.owners.len(), 2);
    assert_eq!(snapshot.trips.len(), 1);
    assert!(!snapshot.trips[0].requires_full_archive);
    catalog::validate_reference(&scope, &snapshot.trips[0].reference).unwrap();
    let view = crate::db::open_view(folder.path(), &scope).unwrap();
    assert_eq!(
        stored::visible_trip_ids(&view).unwrap(),
        vec![id.to_string()]
    );
    assert!(!scope.join(".tripviewer").exists());
}

fn rendered(conn: &Connection, root: &Path, id: Uuid, tier: &str) -> std::path::PathBuf {
    fs::create_dir_all(root.join("Timelapses")).unwrap();
    let output = format!("Timelapses/{id}-{tier}.mp4");
    fs::write(root.join(&output), b"synthetic existing rendered output").unwrap();
    let curve = crate::timelapse::speed_curve::serialize_curve(&[
        crate::timelapse::speed_curve::CurveSegment {
            concat_start: 0.0,
            concat_end: 10.0,
            rate: 8,
        },
    ]);
    crate::db::timelapse_jobs::upsert_pending(conn, &id.to_string(), tier, "F").unwrap();
    crate::db::timelapse_jobs::mark_done(
        conn,
        &id.to_string(),
        tier,
        "F",
        &output,
        "test-ffmpeg",
        "test-encoder",
        0,
        &curve,
        None,
    )
    .unwrap();
    root.join(output)
}

#[test]
fn equivalent_trips_reuse_complementary_outputs_without_copying_rows_or_files() {
    let folder = tempfile::tempdir().unwrap();
    let child = folder.path().join("group/Movie");
    let parent = database(folder.path());
    let nested = database(&child);
    let upper = Uuid::new_v4();
    let lower = Uuid::new_v4();
    trip(&parent, upper, Uuid::new_v4(), "group/Movie/front.mp4");
    trip(&nested, lower, Uuid::new_v4(), "front.mp4");
    let output8 = rendered(&parent, folder.path(), upper, "8x");
    let output16 = rendered(&nested, &child, lower, "16x");
    let view = crate::db::open_view(&child, &child).unwrap();
    let rows = super::reuse::jobs_for_preparation(&view).unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.trip_id == lower.to_string()));
    assert!(rows
        .iter()
        .any(|row| row.output_path.as_deref() == output8.to_str()));
    assert!(rows
        .iter()
        .any(|row| row.output_path.as_deref() == output16.to_str()));
    for conn in [&parent, &nested] {
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM timelapse_jobs", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            13
        );
    }
    assert_eq!(fs::read_dir(child.join("Timelapses")).unwrap().count(), 1);
    fs::remove_file(output8).unwrap();
    assert_eq!(super::reuse::list_jobs(&view).unwrap().len(), 1);
}

#[test]
fn equal_local_ids_or_partial_membership_do_not_authorize_render_reuse() {
    let folder = tempfile::tempdir().unwrap();
    let child = folder.path().join("group/Movie");
    let parent = database(folder.path());
    let nested = database(&child);
    let id = Uuid::new_v4();
    trip(&parent, id, Uuid::new_v4(), "group/Movie/other.mp4");
    trip(&nested, id, Uuid::new_v4(), "front.mp4");
    let output = rendered(&parent, folder.path(), id, "8x");
    let view = crate::db::open_view(&child, &child).unwrap();
    assert!(super::reuse::list_jobs(&view).unwrap().is_empty());
    assert!(output.is_file());
}

#[test]
fn scoped_hydration_does_not_include_sibling_trips_or_create_a_child_database() {
    let folder = tempfile::tempdir().unwrap();
    let scope = folder.path().join("chosen");
    fs::create_dir(&scope).unwrap();
    let conn = database(folder.path());
    let selected = Uuid::new_v4();
    trip(&conn, selected, Uuid::new_v4(), "chosen/front.mp4");
    trip(&conn, Uuid::new_v4(), Uuid::new_v4(), "sibling/front.mp4");
    let view = crate::db::open_view(folder.path(), &scope).unwrap();
    let result = stored::hydrate(&view, &selected.to_string()).unwrap();
    assert_eq!(result.trips.len(), 1);
    assert_eq!(result.trips[0].id, selected);
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM trips", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert!(!scope.join(".tripviewer").exists());
}

#[test]
fn shared_gps_references_require_matching_physical_fingerprints_and_payload_provenance() {
    let folder = tempfile::tempdir().unwrap();
    let child = folder.path().join("group/Movie");
    let parent = crate::db::open(folder.path()).unwrap();
    fs::create_dir_all(&child).unwrap();
    let nested = crate::db::open_view(&child, &child).unwrap();
    let upper = Uuid::new_v4();
    let lower = Uuid::new_v4();
    let signature = |id: Uuid, path: &str, size: i64| {
        serde_json::json!([[id.to_string(), 10.0, "generic", [[path, [size, 1000], []]]]])
            .to_string()
    };
    {
        let conn = parent.lock().unwrap();
        trip(&conn, upper, Uuid::new_v4(), "group/Movie/front.mp4");
        let points = vec![crate::model::GpsPoint {
            t_offset_s: 0.0,
            lat: 1.0,
            lon: 2.0,
            speed_mps: 0.0,
            heading_deg: 0.0,
            altitude_m: 0.0,
            fix_ok: true,
        }];
        crate::db::trip_gps::upsert(
            &conn,
            &upper.to_string(),
            &points,
            crate::gps::GPS_PARSER_VERSION,
        )
        .unwrap();
        crate::db::trip_gps::set_source_signature(
            &conn,
            &upper.to_string(),
            &signature(upper, "group/Movie/front.mp4", 100),
        )
        .unwrap();
    }
    {
        let conn = nested.lock().unwrap();
        trip(&conn, lower, Uuid::new_v4(), "front.mp4");
    }
    assert_eq!(
        super::reuse::find_gps(
            &nested,
            &lower.to_string(),
            &signature(lower, "front.mp4", 100)
        )
        .unwrap()
        .unwrap()
        .len(),
        1
    );
    assert!(super::reuse::find_gps(
        &nested,
        &lower.to_string(),
        &signature(lower, "front.mp4", 101)
    )
    .unwrap()
    .is_none());
    assert!(
        crate::db::trip_gps::load(&nested.lock().unwrap(), &lower.to_string())
            .unwrap()
            .is_none()
    );
    parent
        .lock()
        .unwrap()
        .execute(
            "UPDATE trip_gps SET points_json = '[]' WHERE trip_id = ?1",
            [upper.to_string()],
        )
        .unwrap();
    assert!(super::reuse::find_gps(
        &nested,
        &lower.to_string(),
        &signature(lower, "front.mp4", 100)
    )
    .unwrap()
    .is_none());
}

#[test]
fn a_whole_owner_view_retains_render_only_trips_without_segments() {
    let folder = tempfile::tempdir().unwrap();
    let conn = database(folder.path());
    let id = Uuid::new_v4();
    conn.execute(
        "INSERT INTO trips(id,start_time_ms,end_time_ms,last_seen_ms) VALUES(?1,0,10000,0)",
        [id.to_string()],
    )
    .unwrap();
    rendered(&conn, folder.path(), id, "8x");
    let view = crate::db::open_view(folder.path(), folder.path()).unwrap();
    assert_eq!(
        stored::visible_trip_ids(&view).unwrap(),
        vec![id.to_string()]
    );
    assert_eq!(
        stored::hydrate(&view, &id.to_string()).unwrap().trips.len(),
        1
    );
    assert_eq!(super::reuse::list_jobs(&view).unwrap().len(), 1);
}

#[test]
fn partial_view_reuses_the_containing_render_without_mutating_owner_clock_or_annotations() {
    let folder = tempfile::tempdir().unwrap();
    let scope = folder.path().join("chosen");
    fs::create_dir(&scope).unwrap();
    let conn = database(folder.path());
    let id = Uuid::new_v4();
    let first = Uuid::new_v4();
    let second = Uuid::new_v4();
    trip(&conn, id, first, "outside/front.mp4");
    conn.execute("INSERT INTO segments(id,trip_id,start_time_ms,duration_s,master_path,last_seen_ms) VALUES(?1,?2,12000,10,'chosen/front.mp4',0)", params![second.to_string(), id.to_string()]).unwrap();
    let output = rendered(&conn, folder.path(), id, "8x");
    let curve = crate::timelapse::speed_curve::serialize_curve(&[
        crate::timelapse::speed_curve::CurveSegment {
            concat_start: 0.0,
            concat_end: 20.0,
            rate: 8,
        },
    ]);
    conn.execute("UPDATE timelapse_jobs SET speed_curve_json=?1", [&curve])
        .unwrap();
    conn.execute("INSERT INTO tags(segment_id,name,category,source,created_ms) VALUES(?1,'keep','user','user',0)", [first.to_string()]).unwrap();
    conn.execute("INSERT INTO tags(segment_id,name,category,source,created_ms) VALUES(?1,'keep','user','user',0)", [second.to_string()]).unwrap();
    let db = crate::db::open_view(folder.path(), &scope).unwrap();
    let saved = stored::hydrate(&db, &id.to_string()).unwrap();
    assert_eq!(saved.trips[0].segments[0].id, second);
    let rows = super::reuse::list_jobs(&db).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].output_path.as_deref(), output.to_str());
    let json: serde_json::Value =
        serde_json::from_str(rows[0].speed_curve_json.as_deref().unwrap()).unwrap();
    assert_eq!(json["segments"][0]["fileStart"], 1.25);
    assert_eq!(json["segments"][0]["concatStart"], 0.0);
    let tags = crate::db::tags::all_tags(&db.lock().unwrap()).unwrap();
    assert_eq!(super::view::filter_tags(&db, tags).unwrap().len(), 1);
    assert_eq!(
        conn.query_row("SELECT speed_curve_json FROM timelapse_jobs", [], |row| row
            .get::<_, String>(0))
            .unwrap(),
        curve
    );
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM segments", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM tags", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert!(!scope.join(".tripviewer").exists());
}

#[test]
fn saved_missing_master_keeps_its_id_and_finds_an_available_camera_sibling() {
    let folder = tempfile::tempdir().unwrap();
    let db = crate::db::open(folder.path()).unwrap();
    let id = Uuid::new_v4();
    let segment = Uuid::new_v4();
    let rear = folder.path().join("2026_0101_120000_R.MP4");
    fs::write(&rear, b"header represented by a verified metadata cache").unwrap();
    {
        let conn = db.lock().unwrap();
        trip(&conn, id, segment, "2026_0101_120000_F.MP4");
        let metadata = fs::metadata(&rear).unwrap();
        let modified = metadata
            .modified()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
            .to_string();
        let payload = serde_json::to_string(&crate::model::ChannelMeta {
            duration_s: 10.0,
            width: 320,
            height: 180,
            fps_num: 30,
            fps_den: 1,
            codec: "avc1".into(),
            has_gpmd_track: false,
        })
        .unwrap();
        conn.execute(
            "INSERT INTO extensions.metadata_cache_v1 VALUES(?1,?2,?3,1,?4)",
            params![
                rear.file_name().unwrap().to_string_lossy(),
                metadata.len() as i64,
                modified,
                payload
            ],
        )
        .unwrap();
    }
    let hydrated = stored::hydrate(&db, &id.to_string()).unwrap();
    let saved = &hydrated.trips[0].segments[0];
    assert_eq!(saved.id, segment);
    assert!(saved
        .channels
        .iter()
        .any(|channel| channel.file_path == rear.to_string_lossy() && channel.width == Some(320)));
    assert_eq!(
        db.lock()
            .unwrap()
            .query_row("SELECT COUNT(*) FROM segments", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
}


#[test]
fn a_partial_parent_merge_and_its_equal_visible_child_appear_once() {
    let folder = tempfile::tempdir().unwrap();
    let scope = folder.path().join("chosen");
    let parent = database(folder.path());
    let child = database(&scope);
    let full = Uuid::new_v4();
    trip(&parent, full, Uuid::new_v4(), "chosen/front.mp4");
    parent.execute("INSERT INTO segments(id,trip_id,start_time_ms,duration_s,master_path,last_seen_ms) VALUES(?1,?2,12000,10,'outside/front.mp4',0)", params![Uuid::new_v4().to_string(), full.to_string()]).unwrap();
    let subset = Uuid::new_v4();
    trip(&child, subset, Uuid::new_v4(), "front.mp4");
    let catalog = catalog::read(&scope).unwrap();
    assert_eq!(catalog.trips.len(), 1);
    assert_eq!(catalog.trips[0].other_versions.len(), 1);
    assert_eq!(catalog.trips[0].segment_count, 1);
    assert_ne!(catalog.trips[0].partial, catalog.trips[0].other_versions[0].partial);
    assert_eq!(parent.query_row("SELECT COUNT(*) FROM segments", [], |row| row.get::<_, i32>(0)).unwrap(), 2);
    assert_eq!(child.query_row("SELECT COUNT(*) FROM segments", [], |row| row.get::<_, i32>(0)).unwrap(), 1);
}
