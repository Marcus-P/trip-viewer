//! A partial folder view may reuse the full saved payload or write independent
//! segment checkpoints. It never replaces the owner's complete trip GPS row.
use super::*;

pub(super) fn ensure(
    db: &crate::db::DbHandle,
    trip: &str,
    full: &[TripGpsSegmentRequest],
    selected: &[TripGpsSegmentRequest],
    view: &crate::archive::view::Projection,
    force: bool,
    mut select: impl FnMut(&TripGpsSegmentSource) -> BatchGps,
    mut progress: impl FnMut(TripGpsProgress),
) -> Result<Vec<GpsPoint>, AppError> {
    for attempt in 1..=3 {
        let (preparation, signature, sources, available, saved_signature, current_parser) = {
            let conn = db
                .lock()
                .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
            let (signature, sources, available) =
                trip_gps_sources(&conn, db.archive_root(), selected)?;
            (
                prepare_trip_gps(&conn, db.archive_root(), trip, full, force)?,
                signature,
                sources,
                available,
                crate::db::trip_gps::source_signature(&conn, trip)?,
                crate::db::trip_gps::has_current(&conn, trip, GPS_PARSER_VERSION)?,
            )
        };
        let full_work = match preparation {
            GpsPreparation::Cached(points) => return Ok(view.points(points)),
            GpsPreparation::Extract(work) => work,
        };
        if !force {
            // Changes outside the view must not invalidate an unchanged cached
            // selected span. The provenance helper already verifies payload hash.
            let saved: Option<Vec<serde_json::Value>> = saved_signature
                .as_deref()
                .and_then(|value| serde_json::from_str(value).ok());
            let current: Vec<serde_json::Value> = serde_json::from_str(&signature)
                .map_err(|error| AppError::Db(format!("Invalid GPS source signature: {error}")))?;
            if current_parser
                && saved.as_ref().is_some_and(|saved| {
                    view.spans
                        .iter()
                        .enumerate()
                        .all(|(index, span)| saved.get(span.index) == current.get(index))
                })
            {
                return Ok(view.points(full_work.cached.unwrap_or_default()));
            }
            if let Some(points) = crate::archive::reuse::find_gps(db, trip, &full_work.signature)? {
                return Ok(view.points(points));
            }
        }
        let cached = full_work.cached.map(|points| view.points(points));
        if !available.iter().any(|available| *available) {
            return Ok(cached.unwrap_or_default());
        }
        let work = GpsWork {
            reuse_foreign: !force,
            signature,
            sources,
            available,
            cached,
        };
        let total = selected.len();
        progress(TripGpsProgress::Started { attempt, total });
        let mut points = extract_trip_gps_checkpointed_ordered(
            db,
            trip,
            selected,
            &work,
            |index| view.spans[index].index == view.spans[index - 1].index + 1,
            &mut select,
            |completed, mut updates| {
                restore_archived_progress(&work, &mut updates);
                progress(TripGpsProgress::Segment {
                    attempt,
                    completed,
                    total,
                    updates,
                });
            },
        )?;
        let conn = db
            .lock()
            .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
        if trip_gps_sources(&conn, db.archive_root(), selected)?.0 != work.signature {
            continue;
        }
        // Preserve unavailable original spans on the view clock, as normal
        // whole-trip preparation does, but do not persist a partial trip row.
        if let Some(cached) = &work.cached {
            let mut cursor = 0.0;
            for (index, source) in work.sources.iter().enumerate() {
                let end = cursor + source.duration_s;
                if !work.available[index] {
                    points.retain(|point| point.t_offset_s < cursor || point.t_offset_s >= end);
                    points.extend(
                        cached
                            .iter()
                            .filter(|point| point.t_offset_s >= cursor && point.t_offset_s < end)
                            .cloned(),
                    );
                }
                cursor = end;
            }
            points.sort_by(|a, b| a.t_offset_s.total_cmp(&b.t_offset_s));
        }
        return Ok(points);
    }
    Err(AppError::Internal(
        "GPS sources changed during folder-view preparation".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subset_checkpoints_are_reused_without_replacing_full_trip_payload() {
        let directory = tempfile::tempdir().unwrap();
        let chosen = directory.path().join("chosen");
        std::fs::create_dir(&chosen).unwrap();
        let outside = directory.path().join("outside.mp4");
        let inside = chosen.join("inside.mp4");
        for path in [&outside, &inside] {
            std::fs::write(path, b"input").unwrap();
        }
        let db = crate::db::open_view(directory.path(), &chosen).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        db.lock()
            .unwrap()
            .execute(
                "INSERT INTO trips(id,start_time_ms,end_time_ms,last_seen_ms) VALUES(?1,0,20000,0)",
                [&id],
            )
            .unwrap();
        let requests: Vec<_> = [&outside, &inside]
            .into_iter()
            .enumerate()
            .map(|(index, path)| TripGpsSegmentRequest {
                segment_id: format!("segment-{index}"),
                duration_s: 10.0,
                camera_kind: CameraKind::Generic,
                channels: vec![TripGpsChannelRequest {
                    label: "Source".into(),
                    path: path.to_string_lossy().into_owned(),
                }],
            })
            .collect();
        let view = crate::archive::view::Projection {
            spans: vec![crate::archive::view::Span {
                index: 1,
                source: 10.0,
                target: 0.0,
                duration: 10.0,
            }],
        };
        let item = |source: &TripGpsSegmentSource| {
            BatchGps::Plain(GpsBatchItem {
                file_path: source.paths[0].clone(),
                points: vec![GpsPoint {
                    t_offset_s: 1.0,
                    lat: 1.0,
                    lon: 2.0,
                    speed_mps: 0.0,
                    heading_deg: 0.0,
                    altitude_m: 0.0,
                    fix_ok: true,
                }],
            })
        };
        let points = ensure(
            &db,
            &id,
            &requests,
            &requests[1..],
            &view,
            false,
            |source| {
                assert_eq!(source.paths, vec![inside.to_string_lossy().into_owned()]);
                item(source)
            },
            |_| {},
        )
        .unwrap();
        assert_eq!(points[0].t_offset_s, 1.0);
        assert!(crate::db::trip_gps::load(&db.lock().unwrap(), &id)
            .unwrap()
            .is_none());
        ensure(
            &db,
            &id,
            &requests,
            &requests[1..],
            &view,
            false,
            |_| panic!("completed subset checkpoint must be reused"),
            |_| {},
        )
        .unwrap();
        let mut outside_reads = 0;
        ensure_trip_gps_unlocked(&db, &id, &requests, false, |work| {
            extract_trip_gps_checkpointed_using(
                &db,
                &id,
                &requests,
                work,
                |source| {
                    assert_eq!(source.paths, vec![outside.to_string_lossy().into_owned()]);
                    outside_reads += 1;
                    item(source)
                },
                |_, _| {},
            )
        })
        .unwrap();
        assert_eq!(outside_reads, 1);
        let before = crate::db::trip_gps::load(&db.lock().unwrap(), &id)
            .unwrap()
            .unwrap();
        assert_eq!(before.len(), 2);
        std::fs::write(outside, b"changed outside the view").unwrap();
        let points = ensure(
            &db,
            &id,
            &requests,
            &requests[1..],
            &view,
            false,
            |_| panic!("changes outside the view must not re-extract selected GPS"),
            |_| {},
        )
        .unwrap();
        assert_eq!(points.len(), 1);
        assert_eq!(points[0].t_offset_s, 1.0);
        assert_eq!(
            crate::db::trip_gps::load(&db.lock().unwrap(), &id)
                .unwrap()
                .unwrap()
                .len(),
            2
        );
    }
}
