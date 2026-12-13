//! Read raw segment analysis through its original owner. Different saved trip
//! groupings do not require decoding the same physical camera file again.
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use rusqlite::{Connection, OpenFlags, OptionalExtension};

use super::{discovery, reuse};
use crate::db::DbHandle;

struct Store {
    root: PathBuf,
    conn: Connection,
}
struct Record {
    store: usize,
    trip: String,
    segment: String,
    signature: String,
}

pub(crate) struct Lookup {
    stores: Vec<Store>,
    records: HashMap<String, Vec<Record>>,
}

impl Lookup {
    /// Built only after a local checkpoint miss. Read signatures, not payloads;
    /// retain one read-only connection per eligible related store for this trip.
    pub(crate) fn new(db: &DbHandle) -> Self {
        let mut lookup = Self {
            stores: Vec::new(),
            records: HashMap::new(),
        };
        let Some(scope) = db.view_scope() else {
            return lookup;
        };
        let Ok(found) = discovery::discover(scope) else {
            return lookup;
        };
        for owner in found.owners.into_iter().chain(found.ancestors) {
            if owner.root == db.archive_root()
                || owner.state != discovery::StoreState::DatabaseFound
            {
                continue;
            }
            // An unavailable optional result must not prevent local analysis.
            let _ = lookup.add(owner.root);
        }
        lookup
    }

    fn add(&mut self, root: PathBuf) -> Result<(), crate::error::AppError> {
        let open = |path| -> Result<Connection, crate::error::AppError> {
            let conn = Connection::open_with_flags(
                path,
                OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )?;
            conn.busy_timeout(std::time::Duration::from_millis(250))?;
            Ok(conn)
        };
        let main = open(root.join(".tripviewer/tripviewer.db"))?;
        let version: i32 = main.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if !(13..=17).contains(&version) {
            return Ok(());
        }
        let known = {
            let mut query = main.prepare("SELECT trip_id,id FROM segments")?;
            let rows = query.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect::<Result<HashSet<_>, _>>()?
        };
        let conn = if version >= 16 {
            main
        } else {
            let path = root.join(".tripviewer/archive-extras-v1.sqlite");
            if !std::fs::symlink_metadata(&path).is_ok_and(|meta| meta.file_type().is_file()) {
                return Ok(());
            }
            let extra = open(path)?;
            let version: i32 = extra.query_row("PRAGMA user_version", [], |row| row.get(0))?;
            if version != 1 {
                return Ok(());
            }
            extra
        };
        let records = {
            let mut query = conn.prepare("SELECT trip_id,segment_id,source_signature FROM gps_segment_checkpoints WHERE parser_version=?1")?;
            let rows = query.query_map([crate::gps::GPS_PARSER_VERSION], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let index = self.stores.len();
        for (trip, segment, signature) in records {
            if !known.contains(&(trip.clone(), segment.clone())) {
                continue;
            }
            let Some(normalized) = reuse::normalized_signature(&signature, &root) else {
                continue;
            };
            self.records
                .entry(normalized.to_string())
                .or_default()
                .push(Record {
                    store: index,
                    trip,
                    segment,
                    signature,
                });
        }
        self.stores.push(Store { root, conn });
        Ok(())
    }

    pub(crate) fn load(&self, signature: &str, root: &std::path::Path) -> Vec<(String, PathBuf)> {
        let Some(normalized) = reuse::normalized_signature(signature, root) else {
            return Vec::new();
        };
        let Some(records) = self.records.get(&normalized.to_string()) else {
            return Vec::new();
        };
        records.iter().filter_map(|record| {
            let store = &self.stores[record.store];
            let payload = store.conn.query_row(
                "SELECT payload_json FROM gps_segment_checkpoints WHERE trip_id=?1 AND segment_id=?2 AND source_signature=?3 AND parser_version=?4",
                rusqlite::params![record.trip, record.segment, record.signature, crate::gps::GPS_PARSER_VERSION],
                |row| row.get::<_, String>(0),
            ).optional().ok().flatten()?;
            Some((payload, store.root.clone()))
        }).collect()
    }
}
