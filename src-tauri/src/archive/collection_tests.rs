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
        snapshot.trips[0].other_versions[0].trip_id,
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
fn child_scope_filters_an_ancestor_and_refuses_unmapped_partial_playback() {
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
    assert!(catalog::validate_reference(
        &folder.path().join("Chosen"),
        &snapshot.trips[0].reference
    )
    .is_err());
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
