//! Transactional undo for newly recorded merges without rendered outputs.
//! A receipt retains only affected rows. Later edits or renders disable undo;
//! historical directives alone are insufficient evidence of their before-state.
use crate::{db::DbHandle, error::AppError};
use rusqlite::{
    types::{ToSqlOutput, ValueRef},
    Connection, OptionalExtension,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize)]
enum Cell {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}
impl rusqlite::ToSql for Cell {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(match self {
            Self::Null => ToSqlOutput::Owned(rusqlite::types::Value::Null),
            Self::Integer(value) => (*value).into(),
            Self::Real(value) => (*value).into(),
            Self::Text(value) => value.as_str().into(),
            Self::Blob(value) => value.as_slice().into(),
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Table {
    name: String,
    columns: Vec<String>,
    rows: Vec<Vec<Cell>>,
}
#[derive(Serialize, Deserialize)]
pub(super) struct Snapshot {
    version: u32,
    ids: Vec<String>,
    tables: Vec<Table>,
}

const TABLES: &[(&str, &str, &str)] = &[
    ("trips", "id", "id"),
    ("segments", "trip_id", "id"),
    ("tags", "tag_scope", "id"),
    ("scan_runs", "segment_scope", "segment_id,scan_id"),
    ("timelapse_jobs", "trip_id", "trip_id,tier,channel"),
    ("trip_gps", "trip_id", "trip_id"),
    ("manual_trip_merges", "merge_scope", "absorbed_trip_id"),
    ("extensions.trip_bookmarks", "trip_id", "trip_id,time_ms"),
    (
        "extensions.gps_segment_checkpoints",
        "trip_id",
        "trip_id,segment_id",
    ),
    ("extensions.trip_gps_provenance", "trip_id", "trip_id"),
];

fn predicate(key: &str, ids: &[String]) -> String {
    let slots = (1..=ids.len())
        .map(|index| format!("?{index}"))
        .collect::<Vec<_>>()
        .join(",");
    match key {
        "tag_scope" => format!("trip_id IN ({slots}) OR segment_id IN (SELECT id FROM segments WHERE trip_id IN ({slots}))"),
        "segment_scope" => format!("segment_id IN (SELECT id FROM segments WHERE trip_id IN ({slots}))"),
        "merge_scope" => format!("absorbed_trip_id IN ({slots}) OR primary_trip_id IN ({slots})"),
        _ => format!("{key} IN ({slots})"),
    }
}

fn snapshot(conn: &Connection, ids: &[String]) -> Result<Snapshot, AppError> {
    let mut tables = Vec::new();
    for (name, key, order) in TABLES {
        let mut query = conn.prepare(&format!(
            "SELECT * FROM {name} WHERE {} ORDER BY {order}",
            predicate(key, ids)
        ))?;
        let columns = query
            .column_names()
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let mut rows = Vec::new();
        let mut query_rows = query.query(rusqlite::params_from_iter(ids))?;
        while let Some(row) = query_rows.next()? {
            let mut cells = Vec::new();
            for index in 0..columns.len() {
                cells.push(match row.get_ref(index)? {
                    ValueRef::Null => Cell::Null,
                    ValueRef::Integer(value) => Cell::Integer(value),
                    ValueRef::Real(value) => Cell::Real(value),
                    ValueRef::Text(value) => {
                        Cell::Text(String::from_utf8(value.to_vec()).map_err(|error| {
                            AppError::Db(format!("Merge receipt text is invalid: {error}"))
                        })?)
                    }
                    ValueRef::Blob(value) => Cell::Blob(value.to_vec()),
                });
            }
            rows.push(cells);
        }
        tables.push(Table {
            name: (*name).into(),
            columns,
            rows,
        });
    }
    Ok(Snapshot {
        version: 1,
        ids: ids.to_vec(),
        tables,
    })
}

fn json(snapshot: &Snapshot) -> Result<String, AppError> {
    serde_json::to_string(snapshot)
        .map_err(|error| AppError::Db(format!("Merge receipt is invalid: {error}")))
}
fn hash(snapshot: &Snapshot) -> Result<String, AppError> {
    Ok(format!("{:x}", Sha256::digest(json(snapshot)?.as_bytes())))
}
fn no_jobs(snapshot: &Snapshot) -> bool {
    snapshot
        .tables
        .iter()
        .find(|table| table.name == "timelapse_jobs")
        .is_some_and(|table| table.rows.is_empty())
}

pub(super) fn before(conn: &Connection, ids: &[String]) -> Result<Option<Snapshot>, AppError> {
    let exists: bool = conn.query_row(
        &format!(
            "SELECT EXISTS(SELECT 1 FROM timelapse_jobs WHERE {})",
            predicate("trip_id", ids)
        ),
        rusqlite::params_from_iter(ids),
        |row| row.get(0),
    )?;
    if exists {
        return Ok(None);
    }
    let snapshot = snapshot(conn, ids)?;
    Ok(no_jobs(&snapshot).then_some(snapshot))
}

pub(super) fn record(
    conn: &Connection,
    primary: &str,
    before: Option<Snapshot>,
) -> Result<bool, AppError> {
    let Some(before) = before else {
        return Ok(false);
    };
    let after = snapshot(conn, &before.ids)?;
    if !no_jobs(&after) {
        return Ok(false);
    }
    conn.execute("INSERT INTO extensions.trip_merge_receipts(id,primary_trip_id,before_json,before_hash,after_hash,created_ms)
        VALUES(?1,?2,?3,?4,?5,?6)", rusqlite::params![uuid::Uuid::new_v4().to_string(), primary, json(&before)?, hash(&before)?, hash(&after)?, chrono::Utc::now().timestamp_millis()])?;
    Ok(true)
}

fn receipt(
    conn: &Connection,
    primary: &str,
) -> Result<Option<(String, Snapshot, String)>, AppError> {
    let row: Option<(String, String, String, String)> = conn
        .query_row(
            "SELECT id,before_json,after_hash,before_hash
        FROM extensions.trip_merge_receipts WHERE primary_trip_id=?1 ORDER BY rowid DESC LIMIT 1",
            [primary],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some((id, before, expected, before_hash)) = row else {
        return Ok(None);
    };
    let before: Snapshot = serde_json::from_str(&before)
        .map_err(|error| AppError::Db(format!("Merge receipt cannot be read: {error}")))?;
    if hash(&before)? != before_hash
        || before.version != 1
        || before.ids.is_empty()
        || !before.ids.iter().any(|id| id == primary)
        || !no_jobs(&before)
        || before.tables.len() != TABLES.len()
        || before
            .tables
            .iter()
            .zip(TABLES)
            .any(|(table, (name, _, _))| table.name != *name)
    {
        return Ok(None);
    }
    if hash(&snapshot(conn, &before.ids)?)? != expected {
        return Ok(None);
    }
    Ok(Some((id, before, expected)))
}

/// Preserve both available and already-unavailable undo states while rebasing
/// a private archive copy. Use the same typed serialization as normal undo.
pub(crate) fn relocation_state(conn: &Connection) -> Result<Vec<(i64, bool)>, AppError> {
    let mut query = conn.prepare(
        "SELECT rowid,before_json,before_hash,after_hash FROM extensions.trip_merge_receipts",
    )?;
    let rows = query
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut states = Vec::new();
    for (row, raw, before_hash, expected) in rows {
        let before: Snapshot = serde_json::from_str(&raw)
            .map_err(|error| AppError::Db(format!("Merge receipt cannot be rebased: {error}")))?;
        if before.version != 1
            || before.ids.is_empty()
            || hash(&before)? != before_hash
            || before.tables.len() != TABLES.len()
            || before
                .tables
                .iter()
                .zip(TABLES)
                .any(|(table, (name, _, _))| table.name != *name)
        {
            return Err(AppError::Db(
                "Unknown or damaged merge receipt; original archive retained".into(),
            ));
        }
        states.push((row, hash(&snapshot(conn, &before.ids)?)? == expected));
    }
    Ok(states)
}

pub(crate) fn rebase_receipts(
    conn: &Connection,
    rebase: &crate::relocation::Rebase,
    states: Vec<(i64, bool)>,
) -> Result<(), AppError> {
    for (row, matched) in states {
        let (raw, expected): (String, String) = conn.query_row(
            "SELECT before_json,after_hash FROM extensions.trip_merge_receipts WHERE rowid=?1",
            [row],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let mut before: Snapshot = serde_json::from_str(&raw)
            .map_err(|error| AppError::Db(format!("Merge receipt cannot be rebased: {error}")))?;
        for table in &mut before.tables {
            for (index, column) in table.columns.iter().enumerate() {
                if !matches!(
                    column.as_str(),
                    "master_path" | "output_path" | "file_path" | "source_signature"
                ) {
                    continue;
                }
                for cells in &mut table.rows {
                    if let Some(Cell::Text(value)) = cells.get_mut(index) {
                        *value = if column == "source_signature" {
                            rebase.signature(value)?
                        } else {
                            rebase.path(value)?
                        };
                    }
                }
            }
        }
        let current = hash(&snapshot(conn, &before.ids)?)?;
        if !matched && current == expected {
            return Err(AppError::Db(
                "Relocation would enable an invalidated merge undo".into(),
            ));
        }
        conn.execute("UPDATE extensions.trip_merge_receipts SET before_json=?1,before_hash=?2,after_hash=?3 WHERE rowid=?4",
            rusqlite::params![json(&before)?,hash(&before)?,if matched { current } else { expected },row])?;
    }
    Ok(())
}

pub(crate) fn available(db: &DbHandle, primary: &str) -> Result<bool, AppError> {
    if crate::archive::view::require_complete(db, primary).is_err() {
        return Ok(false);
    }
    let conn = db
        .lock()
        .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
    let tx = conn.unchecked_transaction()?;
    Ok(receipt(&tx, primary)?.is_some())
}

pub(crate) fn undo(db: &DbHandle, primary: &str) -> Result<(), AppError> {
    crate::archive::view::require_complete(db, primary)?;
    let mut conn = db
        .lock()
        .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
    let tx = conn.transaction()?;
    let (id, before, _) = receipt(&tx, primary)?.ok_or_else(|| {
        AppError::Db("This merge cannot be undone safely after subsequent edits or encoding".into())
    })?;
    // Children first while segment membership still exists for scoped predicates.
    for index in [2, 3, 7, 8, 9, 4, 5, 6, 1, 0] {
        let (name, key, _) = TABLES[index];
        tx.execute(
            &format!("DELETE FROM {name} WHERE {}", predicate(key, &before.ids)),
            rusqlite::params_from_iter(&before.ids),
        )?;
    }
    for table in &before.tables {
        let columns = table
            .columns
            .iter()
            .map(|column| format!("\"{}\"", column.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(",");
        let slots = std::iter::repeat_n("?", table.columns.len())
            .collect::<Vec<_>>()
            .join(",");
        for row in &table.rows {
            tx.execute(
                &format!("INSERT INTO {} ({columns}) VALUES ({slots})", table.name),
                rusqlite::params_from_iter(row),
            )?;
        }
    }
    tx.execute(
        "DELETE FROM extensions.trip_merge_receipts WHERE id=?1",
        [id],
    )?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (DbHandle, uuid::Uuid, uuid::Uuid) {
        let db = crate::db::open_in_memory().unwrap();
        let a = uuid::Uuid::new_v4();
        let b = uuid::Uuid::new_v4();
        {
            let conn = db.lock().unwrap();
            for (id, time) in [(a, 0), (b, 20000)] {
                conn.execute("INSERT INTO trips(id,start_time_ms,end_time_ms,last_seen_ms) VALUES(?1,?2,?2+10000,0)", rusqlite::params![id.to_string(), time]).unwrap();
                conn.execute("INSERT INTO segments(id,trip_id,start_time_ms,duration_s,master_path,last_seen_ms) VALUES(?1,?1,?2,10,?3,0)", rusqlite::params![id.to_string(), time, format!("{id}.mp4")]).unwrap();
                conn.execute("INSERT INTO tags(trip_id,name,category,source,created_ms) VALUES(?1,'keep','user','user',0)", [id.to_string()]).unwrap();
                conn.execute(
                    "INSERT INTO extensions.trip_bookmarks VALUES(?1,1000)",
                    [id.to_string()],
                )
                .unwrap();
                crate::db::trip_gps::upsert(
                    &conn,
                    &id.to_string(),
                    &[],
                    crate::gps::GPS_PARSER_VERSION,
                )
                .unwrap();
            }
        }
        (db, a, b)
    }

    fn merge(db: &DbHandle, a: uuid::Uuid, b: uuid::Uuid) {
        crate::trips::merge::merge_trips(
            db,
            a,
            &[b],
            crate::trips::merge::TimelapseMergeStrategy::DiscardAll,
            None,
        )
        .unwrap();
    }

    #[test]
    fn relocation_preserves_available_undo_and_rebased_restoration() {
        let (db, a, b) = fixture();
        merge(&db, a, b);
        assert!(available(&db, &a.to_string()).unwrap());
        {
            let conn = db.lock().unwrap();
            let tx = conn.unchecked_transaction().unwrap();
            let states = relocation_state(&tx).unwrap();
            let rebase = crate::relocation::Rebase {
                source: std::env::temp_dir().join("old-owner"),
                target: std::env::temp_dir().join("old-owner/recordings"),
            };
            let mut query = tx.prepare("SELECT id,master_path FROM segments").unwrap();
            let rows = query
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            drop(query);
            for (id, path) in rows {
                tx.execute(
                    "UPDATE segments SET master_path=?1 WHERE id=?2",
                    rusqlite::params![rebase.path(&path).unwrap(), id],
                )
                .unwrap();
            }
            rebase_receipts(&tx, &rebase, states).unwrap();
            tx.commit().unwrap();
        }
        assert!(available(&db, &a.to_string()).unwrap());
        undo(&db, &a.to_string()).unwrap();
        let conn = db.lock().unwrap();
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM segments", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            2
        );
        for id in [a, b] {
            let path: String = conn
                .query_row(
                    "SELECT master_path FROM segments WHERE id=?1",
                    [id.to_string()],
                    |row| row.get(0),
                )
                .unwrap();
            assert!(std::path::Path::new(&path).is_absolute());
            assert_eq!(
                conn.query_row(
                    "SELECT COUNT(*) FROM tags WHERE trip_id=?1",
                    [id.to_string()],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
                1
            );
        }
    }

    #[test]
    fn relocation_does_not_reenable_undo_invalidated_by_later_edits() {
        let (db, a, b) = fixture();
        merge(&db, a, b);
        {
            let conn = db.lock().unwrap();
            conn.execute("UPDATE tags SET note='later edit'", [])
                .unwrap();
            let tx = conn.unchecked_transaction().unwrap();
            let states = relocation_state(&tx).unwrap();
            assert!(states.iter().all(|(_, matched)| !matched));
            rebase_receipts(
                &tx,
                &crate::relocation::Rebase {
                    source: std::env::temp_dir().join("old-owner"),
                    target: std::env::temp_dir().join("old-owner/recordings"),
                },
                states,
            )
            .unwrap();
            tx.commit().unwrap();
        }
        assert!(!available(&db, &a.to_string()).unwrap());
    }

    #[test]
    fn restores_original_membership_annotations_bookmarks_and_gps_in_schema_13() {
        let (db, a, b) = fixture();
        merge(&db, a, b);
        assert!(available(&db, &a.to_string()).unwrap());
        undo(&db, &a.to_string()).unwrap();
        let conn = db.lock().unwrap();
        for id in [a, b] {
            assert_eq!(
                conn.query_row(
                    "SELECT trip_id FROM segments WHERE id=?1",
                    [id.to_string()],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
                id.to_string()
            );
            assert_eq!(
                conn.query_row(
                    "SELECT time_ms FROM extensions.trip_bookmarks WHERE trip_id=?1",
                    [id.to_string()],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
                1000
            );
        }
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM tags", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM trip_gps", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM manual_trip_merges", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            13
        );
    }

    #[test]
    fn later_annotations_or_encoding_disable_undo_without_discarding_changes() {
        let (db, a, b) = fixture();
        merge(&db, a, b);
        db.lock().unwrap().execute("INSERT INTO tags(trip_id,name,category,source,created_ms) VALUES(?1,'later','user','user',0)", [a.to_string()]).unwrap();
        assert!(!available(&db, &a.to_string()).unwrap());
        assert!(undo(&db, &a.to_string()).is_err());
        assert_eq!(
            db.lock()
                .unwrap()
                .query_row("SELECT COUNT(*) FROM tags WHERE name='later'", [], |row| {
                    row.get::<_, i64>(0)
                })
                .unwrap(),
            1
        );
    }

    #[test]
    fn restoration_error_rolls_back_every_affected_table_and_keeps_receipt() {
        let (db, a, b) = fixture();
        merge(&db, a, b);
        db.lock().unwrap().execute_batch("CREATE TRIGGER reject_restore BEFORE INSERT ON tags BEGIN SELECT RAISE(ABORT,'synthetic restore failure'); END;").unwrap();
        assert!(undo(&db, &a.to_string()).is_err());
        assert!(available(&db, &a.to_string()).unwrap());
        assert_eq!(
            db.lock()
                .unwrap()
                .query_row(
                    "SELECT COUNT(*) FROM segments WHERE trip_id=?1",
                    [a.to_string()],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
            2
        );
        db.lock()
            .unwrap()
            .execute_batch("DROP TRIGGER reject_restore")
            .unwrap();
        undo(&db, &a.to_string()).unwrap();
    }

    #[test]
    fn merges_with_render_jobs_and_historical_directives_do_not_offer_unsafe_undo() {
        let (db, a, b) = fixture();
        assert!(!available(&db, &a.to_string()).unwrap());
        crate::db::timelapse_jobs::upsert_pending(&db.lock().unwrap(), &a.to_string(), "8x", "F")
            .unwrap();
        merge(&db, a, b);
        assert!(!available(&db, &a.to_string()).unwrap());
        assert!(undo(&db, &a.to_string()).is_err());
    }
}
