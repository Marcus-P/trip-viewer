//! Runtime-only projections onto an owner's saved trip clock. Source IDs,
//! databases and rendered video files remain untouched by a folder view.

use super::stored::{self, StoredTrip};
use crate::db::DbHandle;
use crate::error::AppError;
use crate::model::GpsPoint;
use std::path::Path;

pub(crate) struct Span {
    pub index: usize,
    pub source: f64,
    pub target: f64,
    pub duration: f64,
}

pub(crate) struct Projection {
    pub spans: Vec<Span>,
}

pub(crate) fn includes(root: &Path, scope: &Path, saved: &StoredTrip) -> bool {
    root.starts_with(scope)
        || saved.trip.segments.iter().any(|segment| {
            stored::resolve_master(root, &saved.masters[&segment.id])
                .is_ok_and(|path| path.starts_with(scope))
        })
}

pub(crate) fn visible_trip_ids(db: &DbHandle) -> Result<Vec<String>, AppError> {
    let Some(scope) = db.view_scope() else {
        return stored::visible_trip_ids(db);
    };
    let conn = db
        .lock()
        .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
    Ok(stored::read_trips(&conn)?
        .into_iter()
        .filter(|saved| includes(db.archive_root(), scope, saved))
        .map(|saved| saved.trip.id.to_string())
        .collect())
}

pub(crate) fn projection(db: &DbHandle, trip: &str) -> Result<Option<Projection>, AppError> {
    let Some(scope) = db.view_scope() else {
        return Ok(None);
    };
    if db.archive_root().starts_with(scope) {
        return Ok(None);
    }
    let conn = db
        .lock()
        .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
    let saved = stored::read_trips(&conn)?
        .into_iter()
        .find(|saved| saved.trip.id.to_string() == trip)
        .ok_or_else(|| AppError::Db("Saved trip is no longer available".into()))?;
    let mut source = 0.0;
    let mut target = 0.0;
    let mut spans = Vec::new();
    for (index, segment) in saved.trip.segments.iter().enumerate() {
        if stored::resolve_master(db.archive_root(), &saved.masters[&segment.id])?
            .starts_with(scope)
        {
            spans.push(Span {
                index,
                source,
                target,
                duration: segment.duration_s,
            });
            target += segment.duration_s;
        }
        source += segment.duration_s;
    }
    if spans.len() == saved.trip.segments.len() {
        return Ok(None);
    }
    if spans.is_empty() {
        return Err(AppError::Db("Trip is outside the selected folder".into()));
    }
    Ok(Some(Projection { spans }))
}

impl Projection {
    pub fn from_source(&self, time: f64) -> Option<f64> {
        self.spans
            .iter()
            .find(|span| time >= span.source && time < span.source + span.duration)
            .map(|span| span.target + time - span.source)
    }

    pub fn bookmark_from_source(&self, time: f64) -> Option<f64> {
        self.from_source(time).or_else(|| self.spans.last()
            .filter(|span| time == span.source + span.duration)
            .map(|span| span.target + span.duration))
    }

    pub fn to_source(&self, time: f64) -> Option<f64> {
        self.spans
            .iter()
            .find(|span| time >= span.target && time < span.target + span.duration)
            .or_else(|| {
                self.spans
                    .last()
                    .filter(|span| time == span.target + span.duration)
            })
            .map(|span| span.source + time - span.target)
    }

    pub fn points(&self, points: Vec<GpsPoint>) -> Vec<GpsPoint> {
        points
            .into_iter()
            .filter_map(|mut point| {
                point.t_offset_s = self.from_source(point.t_offset_s)?;
                Some(point)
            })
            .collect()
    }

    pub fn curve(&self, json: &str) -> Option<String> {
        let curve = crate::timelapse::speed_curve::deserialize_curve(json)?;
        let mut projected = Vec::new();
        for span in &self.spans {
            let mut file = 0.0;
            for part in &curve {
                if part.rate == 0
                    || !part.concat_start.is_finite()
                    || !part.concat_end.is_finite()
                    || part.concat_end < part.concat_start
                {
                    return None;
                }
                let start = span.source.max(part.concat_start);
                let end = (span.source + span.duration).min(part.concat_end);
                if end > start {
                    projected.push(serde_json::json!({
                        "concatStart": span.target + start - span.source,
                        "concatEnd": span.target + end - span.source,
                        "rate": part.rate,
                        "fileStart": file + (start - part.concat_start) / part.rate as f64,
                    }));
                }
                file += (part.concat_end - part.concat_start) / part.rate as f64;
            }
        }
        if projected.is_empty() {
            return None;
        }
        Some(serde_json::json!({"version":1,"segments":projected}).to_string())
    }
}

pub(crate) fn require_complete(db: &DbHandle, trip: &str) -> Result<(), AppError> {
    if db.view_scope().is_some() && !stored::visible_trip_ids(db)?.iter().any(|id| id == trip) {
        return Err(AppError::Db("Open the complete original archive before changing an entire trip from a folder subset".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> Projection {
        Projection {
            spans: vec![
                Span {
                    index: 1,
                    source: 10.0,
                    target: 0.0,
                    duration: 10.0,
                },
                Span {
                    index: 3,
                    source: 30.0,
                    target: 10.0,
                    duration: 10.0,
                },
            ],
        }
    }

    #[test]
    fn disjoint_scope_maps_both_directions_without_including_hidden_spans() {
        let view = view();
        assert_eq!(view.from_source(12.5), Some(2.5));
        assert_eq!(view.from_source(25.0), None);
        assert_eq!(view.to_source(10.0), Some(30.0));
        assert_eq!(view.to_source(20.0), Some(40.0));
        assert_eq!(view.to_source(20.1), None);
    }

    #[test]
    fn projected_curve_keeps_actual_file_offsets_across_removed_recordings() {
        let json = crate::timelapse::speed_curve::serialize_curve(&[
            crate::timelapse::speed_curve::CurveSegment {
                concat_start: 0.0,
                concat_end: 40.0,
                rate: 8,
            },
        ]);
        let projected: serde_json::Value =
            serde_json::from_str(&view().curve(&json).unwrap()).unwrap();
        assert_eq!(projected["segments"][0]["fileStart"], 1.25);
        assert_eq!(projected["segments"][1]["fileStart"], 3.75);
        assert_eq!(projected["segments"][1]["concatStart"], 10.0);
    }
}

pub(crate) fn filter_tags(
    db: &DbHandle,
    mut tags: Vec<crate::tags::Tag>,
) -> Result<Vec<crate::tags::Tag>, AppError> {
    let Some(scope) = db.view_scope() else {
        return Ok(tags);
    };
    let conn = db
        .lock()
        .map_err(|_| AppError::Internal("db mutex poisoned".into()))?;
    let saved = stored::read_trips(&conn)?;
    let mut trips = std::collections::HashSet::new();
    let mut segments = std::collections::HashMap::new();
    for saved in saved {
        if includes(db.archive_root(), scope, &saved) {
            trips.insert(saved.trip.id.to_string());
        }
        for segment in &saved.trip.segments {
            if stored::resolve_master(db.archive_root(), &saved.masters[&segment.id])
                .is_ok_and(|path| path.starts_with(scope))
            {
                segments.insert(segment.id.to_string(), saved.trip.id.to_string());
            }
        }
    }
    tags.retain_mut(|tag| {
        if let Some(id) = &tag.segment_id {
            let Some(trip) = segments.get(id) else {
                return false;
            };
            tag.trip_id.get_or_insert_with(|| trip.clone());
            true
        } else {
            tag.trip_id.as_ref().is_some_and(|id| trips.contains(id))
        }
    });
    Ok(tags)
}
