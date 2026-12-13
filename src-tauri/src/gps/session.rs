//! Bind queued analysis to its actual owner/view and saved membership.
use super::*;

pub(super) fn context(
    db: &crate::db::DbHandle,
    root: Option<&str>,
    scope: Option<&str>,
) -> Result<(), AppError> {
    if root.is_some_and(|root| Path::new(root) != db.archive_root())
        || scope
            .is_some_and(|scope| Path::new(scope) != db.view_scope().unwrap_or(db.archive_root()))
    {
        return Err(AppError::Internal(
            "Archive changed; retry GPS in the selected folder".into(),
        ));
    }
    Ok(())
}

pub(super) fn snapshot(
    conn: &rusqlite::Connection,
    db: &crate::db::DbHandle,
    trip: &str,
    requests: &[TripGpsSegmentRequest],
) -> Result<String, AppError> {
    let mut query = conn.prepare("SELECT id,start_time_ms,duration_s,master_path,camera_kind,is_tombstone FROM segments WHERE trip_id=?1 ORDER BY start_time_ms,id")?;
    let rows = query
        .query_map([trip], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, f64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, bool>(5)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let scope = db.view_scope().unwrap_or(db.archive_root());
    let selected = rows
        .iter()
        .filter(|row| {
            db.archive_root().starts_with(scope)
                || (!row.3.is_empty()
                    && crate::archive::stored::resolve_master(db.archive_root(), &row.3)
                        .is_ok_and(|path| path.starts_with(scope)))
        })
        .collect::<Vec<_>>();
    let unique: std::collections::HashSet<_> =
        requests.iter().map(|request| &request.segment_id).collect();
    if unique.len() != requests.len()
        || selected.len() != requests.len()
        || requests.iter().any(|request| {
            !selected.iter().any(|row| {
                row.0 == request.segment_id
                    && row.2 == request.duration_s
                    && crate::db::segments::camera_kind_from_str(&row.4) == request.camera_kind
            })
        })
    {
        return Err(AppError::Internal(
            "Saved trip membership changed; reopen the selected trip before GPS preparation".into(),
        ));
    }
    for request in requests {
        for channel in &request.channels {
            if !Path::new(&channel.path).is_absolute() {
                return Err(AppError::Internal(
                    "GPS source must be an explicit archive path".into(),
                ));
            }
            crate::archive::stored::resolve_master(db.archive_root(), &channel.path)?;
        }
    }
    serde_json::to_string(&rows)
        .map_err(|error| AppError::Internal(format!("GPS session snapshot: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_work_cannot_bind_to_another_owner_or_changed_trip_membership() {
        let root = tempfile::tempdir().unwrap();
        let db = crate::db::open(root.path()).unwrap();
        assert!(context(&db, Some("another-archive"), None).is_err());
        assert!(context(&db, None, Some("another-view")).is_err());
        let conn = db.lock().unwrap();
        conn.execute(
            "INSERT INTO trips(id,start_time_ms,end_time_ms,last_seen_ms) VALUES('trip',0,10000,0)",
            [],
        )
        .unwrap();
        conn.execute("INSERT INTO segments(id,trip_id,start_time_ms,duration_s,master_path,last_seen_ms) VALUES('first','trip',0,10,'first.mp4',0)", []).unwrap();
        let request = vec![TripGpsSegmentRequest {
            segment_id: "first".into(),
            duration_s: 10.0,
            camera_kind: CameraKind::Generic,
            channels: vec![TripGpsChannelRequest {
                label: "Source".into(),
                path: root.path().join("first.mp4").to_string_lossy().into_owned(),
            }],
        }];
        snapshot(&conn, &db, "trip", &request).unwrap();
        conn.execute("INSERT INTO segments(id,trip_id,start_time_ms,duration_s,master_path,last_seen_ms) VALUES('second','trip',10000,10,'second.mp4',0)", []).unwrap();
        assert!(snapshot(&conn, &db, "trip", &request).is_err());
    }
}
