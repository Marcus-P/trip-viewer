pub mod errors;
pub mod grouping;
pub mod naming;
pub mod viofo;
pub mod walker;

use crate::error::AppError;
use crate::metadata::{mp4_probe, cache as metadata_cache};
use crate::model::{ScanError, ScanResult, Segment, Trip};
use crate::scan::errors::classify;
use crate::scan::grouping::{GroupingInput, DEFAULT_TRIP_GAP_SECONDS};
use chrono::{DateTime, Duration, NaiveDateTime, Utc};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{atomic::Ordering, Mutex};
use std::time::{Duration as StdDuration, Instant};

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CameraModelPreference {
    #[default]
    Auto,
    ViofoA229Pro,
}

/// A queued scan must not write/garbage-collect a different archive after a switch.
fn scan_root_in_archive(path: &Path, archive_root: &Path) -> Result<PathBuf, AppError> {
    let root = dunce::canonicalize(path)?;
    if !root.starts_with(archive_root) {
        return Err(AppError::Internal(
            "The active archive changed before this scan started; select the folder again.".into(),
        ));
    }
    Ok(root)
}

/// Best-effort read of file size and last-modified time. Returns `(None, None)`
/// if the path is gone or unreadable — these fields are decorative, not load-bearing.
fn file_stats(path: &Path) -> (Option<u64>, Option<i64>) {
    let Ok(meta) = std::fs::metadata(path) else {
        return (None, None);
    };
    let size = Some(meta.len());
    let modified = meta
        .modified()
        .ok()
        .map(DateTime::<Utc>::from)
        .map(|dt| dt.timestamp_millis());
    (size, modified)
}

fn make_scan_error(path: &Path, err: &AppError) -> ScanError {
    let (size_bytes, modified_ms) = file_stats(path);
    let mut c = classify(err);
    // The parser's own error for these depends on the bytes it stumbles over.
    let repairable = matches!(err, AppError::Parse(_)) && crate::repair::is_unfinished(path);
    if repairable {
        c.kind = crate::model::ScanErrorKind::Mp4MoovMissing;
        c.message = "The camera was interrupted while writing this clip. A repair can probably recover it.".into();
    }
    ScanError {
        path: path.to_string_lossy().into_owned(),
        kind: c.kind,
        repairable,
        message: c.message,
        detail: c.detail,
        size_bytes,
        modified_ms,
    }
}

/// Is this the small copy a 70mai A410 makes of each front clip? Versions up to
/// 0.8.0 imported them, usually as `…F_1.MP4`. They are 640x360 H.264, and the
/// real clips are HEVC. Goes by the video, because `_1` can be a real clip too.
fn is_camera_preview(path: &Path) -> bool {
    // About 11 MB a minute. Skips opening most real clips a second time.
    const MAX_BYTES: u64 = 100_000_000;
    std::fs::metadata(path).is_ok_and(|m| m.len() <= MAX_BYTES)
        && mp4_probe::probe(path).is_ok_and(|m| m.codec == "h264" && m.height < 720)
}

fn parse_filename(
    name: &str,
    camera_model: CameraModelPreference,
) -> Result<naming::ParsedName, AppError> {
    match camera_model {
        CameraModelPreference::Auto => naming::parse(name),
        CameraModelPreference::ViofoA229Pro => naming::parse(name)
            .ok()
            .filter(|parsed| parsed.camera_kind == naming::CameraKind::Viofo)
            .ok_or_else(|| AppError::Parse(format!("not a VIOFO A229 Pro filename: {name}"))),
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveScanProgress {
    phase: &'static str,
    completed: usize,
    total: Option<usize>,
    cached: usize,
}

#[tauri::command]
pub async fn scan_folder(
    path: String,
    camera_model: Option<CameraModelPreference>,
    progress: Option<tauri::ipc::JavaScriptChannelId>,
    webview: tauri::Webview,
    slot: tauri::State<'_, crate::archive::ArchiveSlot>,
    settings: tauri::State<'_, crate::app_settings::AppSettingsHandle>,
) -> Result<ScanResult, AppError> {
    let progress = progress.map(|id| id.channel_on::<_, ArchiveScanProgress>(webview));
    let db = crate::archive::require_db(&slot)?;
    let archive_root = db.archive_root().to_path_buf();
    let scan_root = scan_root_in_archive(Path::new(&path), &archive_root)?;
    // A scan must not persist a new inventory against outdated path IDs.
    if !crate::migration_v2::is_rebuilt(&settings, &archive_root) {
        crate::migration_v2::rebuild_for_cross_os(&db, &settings).map_err(|error| {
            AppError::Internal(format!(
                "This library couldn't be updated before scanning. Nothing was scanned. ({error})"
            ))
        })?;
    }
    tauri::async_runtime::spawn_blocking(move || {
        let started = Instant::now();
        let cache = db
            .lock()
            .ok()
            .and_then(|conn| metadata_cache::MetadataCache::load(&conn, &archive_root).ok());
        let completed = Mutex::new((0usize, Instant::now()));
        let phase_timing = Mutex::new(("", Instant::now()));
        let report = |phase, current, total| {
            if let Ok(mut previous) = phase_timing.lock() {
                if previous.0 != phase {
                    if !previous.0.is_empty() {
                        eprintln!(
                            "[archive] phase={} elapsed_ms={}",
                            previous.0,
                            previous.1.elapsed().as_millis()
                        );
                    }
                    *previous = (phase, Instant::now());
                }
            }
            if let Some(channel) = &progress {
                let _ = channel.send(ArchiveScanProgress {
                    phase,
                    completed: current,
                    total,
                    cached: cache.as_ref().map_or(0, |c| c.hits.load(Ordering::Relaxed)),
                });
            }
        };
        let probe = |path: &Path, total| {
            let result = cache
                .as_ref()
                .map_or_else(|| mp4_probe::probe(path), |c| c.probe(path));
            if let Ok(mut count) = completed.lock() {
                count.0 += 1;
                // Coalesce IPC only. Time never determines completed work.
                if count.0 == total || count.1.elapsed() >= StdDuration::from_millis(50) {
                    report("metadata", count.0, Some(total));
                    count.1 = Instant::now();
                }
            }
            result
        };
        let mut result = scan_folder_with_probe(
            &scan_root,
            &archive_root,
            camera_model.unwrap_or_default(),
            &probe,
            &report,
        )?;
        report("persisting", 0, None);
        if let Some(cache) = &cache {
            if let Ok(conn) = db.lock() {
                if let Err(error) = cache.flush(&conn) {
                    eprintln!("[archive] metadata cache write failed: {error}");
                }
            }
        }
        let scan_started_ms = chrono::Utc::now().timestamp_millis();
        // Persistence is best-effort; a DB failure must not block the user
        // from seeing their scan results, they just won't have tags yet.
        // We swap in the merge-applied trip list so the frontend renders
        // the same view the DB now has: natural trips that match a
        // `manual_trip_merges` directive get folded into their primary.
        if let Ok(mut conn) = db.lock() {
            match crate::db::segments::persist_and_gc(
                &mut conn,
                &result.trips,
                scan_started_ms,
                &archive_root,
            ) {
                Ok(merged) => result.trips = merged,
                Err(e) => eprintln!("[db] persist_and_gc failed: {e}"),
            }
            // Hydrate tombstones (segments whose originals were deleted but
            // whose trip's timelapse archive remains). The scanner only
            // sees real files on disk; tombstones live only in the DB.
            // Inserting them into each trip's segments by start_time lets
            // the timeline render hatched gaps and the player auto-switch
            // to a tier across the deleted spans.
            let trip_ids: Vec<String> = result.trips.iter().map(|t| t.id.to_string()).collect();
            match crate::db::segments::load_tombstones_for_trips(&conn, &trip_ids) {
                Ok(by_trip) => {
                    for trip in result.trips.iter_mut() {
                        if let Some(extras) = by_trip.get(&trip.id.to_string()) {
                            if extras.is_empty() {
                                continue;
                            }
                            trip.segments.extend(extras.iter().cloned());
                            trip.segments.sort_by_key(|s| s.start_time);
                        }
                    }
                }
                Err(e) => eprintln!("[db] load_tombstones_for_trips failed: {e}"),
            }
        }
        report("ready", 1, Some(1));
        eprintln!(
            "[archive] scan complete in {}ms",
            started.elapsed().as_millis()
        );
        Ok(result)
    })
    .await
    .map_err(|e| AppError::Internal(format!("archive scan worker failed: {e}")))?
}

pub fn scan_folder_sync(root: &Path, archive_root: &Path) -> Result<ScanResult, AppError> {
    scan_folder_sync_with_camera_model(root, archive_root, CameraModelPreference::Auto)
}

pub fn scan_folder_sync_with_camera_model(
    root: &Path,
    archive_root: &Path,
    camera_model: CameraModelPreference,
) -> Result<ScanResult, AppError> {
    scan_folder_with_probe(
        root,
        archive_root,
        camera_model,
        &|path, _| mp4_probe::probe(path),
        &|_, _, _| {},
    )
}

fn scan_folder_with_probe(
    root: &Path,
    archive_root: &Path,
    camera_model: CameraModelPreference,
    probe: &(impl Fn(&Path, usize) -> Result<crate::model::ChannelMeta, AppError> + Sync),
    report: &(impl Fn(&'static str, usize, Option<usize>) + Sync),
) -> Result<ScanResult, AppError> {
    if !root.is_dir() {
        return Err(AppError::Internal(format!(
            "not a directory: {}",
            root.display()
        )));
    }

    report("discovering", 0, None);
    let files = walker::find_video_files_checked(root)?;
    eprintln!(
        "scan_folder: found {} video files under {}",
        files.len(),
        root.display()
    );

    // Stage 1: parse filenames. Auto mode checks VIOFO first because its A229
    // naming convention is brand-specific and its channel sequence numbers
    // deliberately differ across F/I/R. A manually selected VIOFO model uses
    // only the VIOFO parser so the setting acts as an explicit override rather
    // than silently falling back to another camera family.
    let mut parsed_inputs: Vec<GroupingInput> = Vec::with_capacity(files.len());
    let mut errors: Vec<ScanError> = Vec::new();
    let mut previews = 0;
    for file in files {
        let name = match file.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };
        match parse_filename(name, camera_model) {
            Ok(parsed)
                if parsed.camera_kind == naming::CameraKind::Mai70 && is_camera_preview(&file) =>
            {
                previews += 1;
            }
            Ok(parsed) => parsed_inputs.push(GroupingInput { path: file, parsed }),
            Err(e) => errors.push(make_scan_error(&file, &e)),
        }
    }

    if previews > 0 {
        eprintln!("scan_folder: ignored {previews} small previews made by the camera");
    }

    report("grouping", 0, None);
    // Stage 2: group parsed files into segments and trips. Any channel
    // count (1–N) is accepted. archive_root threads through so segment
    // UUIDs can be derived from archive-relative paths — same UUID on
    // every OS for the same file inside the same archive.
    let group_out = grouping::group(parsed_inputs, DEFAULT_TRIP_GAP_SECONDS, archive_root);
    let mut trips = group_out.trips;

    // Stage 3: parallel probe every channel file → fill metadata + real
    // durations. The master (first channel in canonical order) provides
    // the segment duration.
    let segment_paths: Vec<Vec<PathBuf>> = trips
        .iter()
        .flat_map(|t| t.segments.iter())
        .map(|seg| {
            seg.channels
                .iter()
                .map(|c| PathBuf::from(&c.file_path))
                .collect()
        })
        .collect();

    let total: usize = segment_paths.iter().map(Vec::len).sum();
    report("metadata", 0, Some(total));
    let probe_outcomes: Vec<SegmentProbe> = segment_paths
        .par_iter()
        .map(|paths| probe_segment_with(paths, &|path| probe(path, total)))
        .collect();

    // Only some Thinkware models record GPS, so look inside each clip.
    trips
        .par_iter_mut()
        .flat_map(|t| t.segments.par_iter_mut())
        .filter(|seg| seg.camera_kind == naming::CameraKind::Thinkware)
        .for_each(|seg| {
            seg.gps_supported = seg
                .channels
                .first()
                .is_some_and(|c| crate::gps::thinkware::has_gps_track(Path::new(&c.file_path)));
        });

    // Apply probe outcomes to segments.
    {
        let seg_iter = trips.iter_mut().flat_map(|t| t.segments.iter_mut());
        for (seg, probe) in seg_iter.zip(probe_outcomes.iter()) {
            if let Some(d) = probe.master_duration {
                seg.duration_s = d;
            }
            seg.size_bytes = probe.size_bytes;
            for (ch, pch) in seg.channels.iter_mut().zip(probe.channels.iter()) {
                ch.width = pch.width;
                ch.height = pch.height;
                ch.fps_num = pch.fps_num;
                ch.fps_den = pch.fps_den;
                ch.codec = pch.codec.clone();
                ch.has_gpmd_track = pch.has_gpmd_track;
            }
        }
    }
    for probe in probe_outcomes {
        errors.extend(probe.errors);
    }

    report("grouping", 0, None);
    // Stage 4: re-run trip merging with real durations. The stub 180s
    // assumption may have mis-merged short event segments.
    let all_segments: Vec<Segment> = trips.into_iter().flat_map(|t| t.segments).collect();
    let final_trips = remerge_trips(all_segments, DEFAULT_TRIP_GAP_SECONDS);

    Ok(ScanResult {
        trips: final_trips,
        errors,
    })
}

#[derive(Debug, Clone, Default)]
struct ProbedChannel {
    width: Option<u32>,
    height: Option<u32>,
    fps_num: Option<u32>,
    fps_den: Option<u32>,
    codec: Option<String>,
    has_gpmd_track: bool,
}

#[derive(Debug, Default)]
struct SegmentProbe {
    /// Duration of the master channel (first in canonical order).
    master_duration: Option<f64>,
    channels: Vec<ProbedChannel>,
    errors: Vec<ScanError>,
    /// Sum of `fs::metadata.len()` across every channel file in the
    /// segment. `None` only if every file failed to stat.
    size_bytes: Option<u64>,
}

#[cfg(test)]
fn probe_segment(paths: &[PathBuf]) -> SegmentProbe {
    probe_segment_with(paths, &mp4_probe::probe)
}

fn probe_segment_with(
    paths: &[PathBuf],
    probe: &impl Fn(&Path) -> Result<crate::model::ChannelMeta, AppError>,
) -> SegmentProbe {
    let mut out = SegmentProbe::default();
    let mut size_total: u64 = 0;
    let mut any_size = false;
    for (idx, path) in paths.iter().enumerate() {
        if let Ok(meta) = std::fs::metadata(path) {
            size_total = size_total.saturating_add(meta.len());
            any_size = true;
        }
        match probe(path) {
            Ok(meta) => {
                if idx == 0 {
                    out.master_duration = Some(meta.duration_s);
                }
                out.channels.push(ProbedChannel {
                    width: Some(meta.width),
                    height: Some(meta.height),
                    fps_num: Some(meta.fps_num),
                    fps_den: Some(meta.fps_den),
                    codec: Some(meta.codec),
                    has_gpmd_track: meta.has_gpmd_track,
                });
            }
            Err(e) => {
                out.errors.push(make_scan_error(path, &e));
                out.channels.push(ProbedChannel::default());
            }
        }
    }
    if any_size {
        out.size_bytes = Some(size_total);
    }
    out
}

fn remerge_trips(segments: Vec<Segment>, trip_gap_s: i64) -> Vec<Trip> {
    let mut segments = segments;
    segments.sort_by_key(|s| s.start_time);

    let mut trips: Vec<Trip> = Vec::new();
    let mut current: Vec<Segment> = Vec::new();
    let mut current_end: Option<NaiveDateTime> = None;

    for seg in segments {
        let seg_start = seg.start_time;
        let duration = if seg.duration_s > 0.0 {
            seg.duration_s
        } else {
            180.0
        };
        let seg_end = seg_start + Duration::seconds(duration as i64);

        match current_end {
            None => {
                current.push(seg);
                current_end = Some(seg_end);
            }
            Some(prev_end) => {
                let prev = current.last().expect("current_end implies a segment");
                if grouping::starts_new_trip(prev, prev_end, &seg, trip_gap_s) {
                    trips.push(close_trip(std::mem::take(&mut current)));
                }
                current.push(seg);
                current_end = Some(seg_end);
            }
        }
    }
    if !current.is_empty() {
        trips.push(close_trip(current));
    }
    trips
}

fn close_trip(segments: Vec<Segment>) -> Trip {
    let start_time = segments
        .first()
        .expect("close_trip on non-empty")
        .start_time;
    let last = segments.last().expect("close_trip on non-empty");
    let last_duration = if last.duration_s > 0.0 {
        last.duration_s
    } else {
        180.0
    };
    let end_time = last.start_time + Duration::seconds(last_duration as i64);
    let id = crate::model::derive_trip_id(segments[0].id);
    let camera_kind = segments[0].camera_kind;
    let gps_supported = segments.iter().any(|s| s.gps_supported);
    Trip {
        id,
        start_time,
        end_time,
        segments,
        camera_kind,
        gps_supported,
        archive_only: false,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn archive_scan_accepts_its_own_root_and_subfolders() {
        let folder = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(folder.path()).unwrap();
        let videos = root.join("Videos");
        std::fs::create_dir(&videos).unwrap();
        assert_eq!(super::scan_root_in_archive(&root, &root).unwrap(), root);
        assert_eq!(super::scan_root_in_archive(&videos, &root).unwrap(), videos);
    }

    #[test]
    fn archive_scan_rejects_a_previous_archive_even_with_a_shared_path_prefix() {
        let folder = tempfile::tempdir().unwrap();
        let active = folder.path().join("archive");
        let previous = folder.path().join("archive-old");
        std::fs::create_dir(&active).unwrap();
        std::fs::create_dir(&previous).unwrap();
        let active = dunce::canonicalize(active).unwrap();
        assert!(super::scan_root_in_archive(&previous, &active).is_err());
    }

    use super::*;
    use std::env::temp_dir;
    use std::fs;

    #[test]
    fn manual_viofo_model_accepts_a229_name() {
        let parsed = parse_filename(
            "2026_0831_065229_000646F.MP4",
            CameraModelPreference::ViofoA229Pro,
        )
        .unwrap();
        assert_eq!(parsed.channel_label, crate::model::LABEL_FRONT);
    }

    #[test]
    fn auto_and_manual_viofo_recognize_mixed_filename_generations() {
        for name in [
            "2025_0706_201953_F.MP4",
            "2025_0706_201953_I.MP4",
            "2025_0706_201953_000001R.MP4",
            "2025_0706_201953_PF.MP4",
        ] {
            let auto = parse_filename(name, CameraModelPreference::Auto).unwrap();
            let manual = parse_filename(name, CameraModelPreference::ViofoA229Pro).unwrap();
            assert_eq!(auto, manual);
            assert_eq!(auto, naming::parse(name).unwrap());
        }
    }

    #[test]
    fn manual_viofo_model_rejects_other_naming() {
        assert!(parse_filename(
            "2026_08_31_065229_00_F.MP4",
            CameraModelPreference::ViofoA229Pro,
        )
        .is_err());
    }

    #[test]
    fn probe_segment_sums_channel_file_sizes() {
        // Two scratch files with known sizes. mp4_probe will fail on
        // these (they're not real MP4s) and the channel records will
        // be empty defaults — that's fine; we're only asserting the
        // size aggregation path which runs independently of mp4_probe.
        let dir = temp_dir().join(format!(
            "tripviewer-probe-size-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0),
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let p1 = dir.join("a.bin");
        let p2 = dir.join("b.bin");
        fs::write(&p1, vec![0u8; 1_024]).unwrap();
        fs::write(&p2, vec![0u8; 2_048]).unwrap();

        let probe = probe_segment(&[p1.clone(), p2.clone()]);
        assert_eq!(probe.size_bytes, Some(3_072));

        // A path that doesn't exist is silently skipped — total only
        // reflects the files that stat'd successfully.
        let p_missing = dir.join("ghost.bin");
        let probe = probe_segment(&[p1.clone(), p_missing]);
        assert_eq!(probe.size_bytes, Some(1_024));

        // All paths missing → size_bytes is None, not Some(0). The
        // distinction lets the UI render "—" instead of misleadingly
        // claiming the trip is zero bytes.
        let only_missing = dir.join("nope.bin");
        let probe = probe_segment(&[only_missing]);
        assert!(probe.size_bytes.is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    fn write_clip(path: &Path, media_conf: mp4::MediaConfig) {
        let config = mp4::Mp4Config {
            major_brand: "isom".parse().unwrap(),
            minor_version: 0,
            compatible_brands: vec![],
            timescale: 1000,
        };
        let file = fs::File::create(path).unwrap();
        let mut writer = mp4::Mp4Writer::write_start(file, &config).unwrap();
        let track = mp4::TrackConfig {
            track_type: mp4::TrackType::Video,
            timescale: 1000,
            language: "und".into(),
            media_conf,
        };
        writer.add_track(&track).unwrap();
        writer.write_end().unwrap();
    }

    #[test]
    fn camera_previews_are_not_clips() {
        let dir = tempfile::tempdir().unwrap();
        let h264 = |width, height| {
            mp4::MediaConfig::AvcConfig(mp4::AvcConfig {
                width,
                height,
                seq_param_set: vec![0x67, 0x64, 0, 0x1f],
                pic_param_set: vec![0x68],
            })
        };
        let hevc = mp4::MediaConfig::HevcConfig(mp4::HevcConfig { width: 640, height: 360 });
        let clip = |name: &str| dir.path().join(name);
        write_clip(&clip("NO20260103-120010-000001F_1.MP4"), h264(640, 360));
        write_clip(&clip("NO20260103-120010-000001F.MP4"), h264(1920, 1080));
        write_clip(&clip("NO20260103-120010-000001R_1.MP4"), hevc);
        // Another brand's clips can be this small.
        write_clip(&clip("2026_01_03_130010_00_F.MP4"), h264(640, 360));

        let scan = scan_folder_sync(dir.path(), dir.path()).unwrap();
        let segments = scan.trips.iter().flat_map(|t| &t.segments);
        let mut found: Vec<PathBuf> = segments
            .flat_map(|s| &s.channels)
            .map(|c| PathBuf::from(&c.file_path))
            .collect();
        found.sort();
        let kept = [
            "2026_01_03_130010_00_F.MP4",
            "NO20260103-120010-000001F.MP4",
            "NO20260103-120010-000001R_1.MP4",
        ];
        assert_eq!(found, kept.map(clip));
    }
}
