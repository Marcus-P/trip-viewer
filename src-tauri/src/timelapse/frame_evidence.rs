//! Bounded visual evidence for legacy renders without completion metadata.
//! Times locate candidate frames; acceptance requires matching image content.

use super::{ffmpeg, speed_curve::CurveSegment, CancelFlag};
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Read,
    path::Path,
    process::Stdio,
    sync::atomic::Ordering,
    thread,
    time::{Duration, Instant},
};

const WIDTH: usize = 32;
const HEIGHT: usize = 18;
const PIXELS: usize = WIDTH * HEIGHT;
const FPS: f64 = 30.0;

#[derive(Debug, Serialize, Deserialize)]
pub struct FrameMatch {
    pub window: usize,
    pub source: usize,
    pub source_time: f64,
    pub output_time: f64,
    pub difference: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaddingEvidence {
    pub window: usize,
    pub reference_time: f64,
    pub sample_time: f64,
    pub difference: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FrameEvidence {
    pub version: u32,
    pub output_sha256: String,
    pub file_durations: Vec<f64>,
    #[serde(default)]
    pub file_starts: Vec<f64>,
    #[serde(default)]
    pub padding: Vec<PaddingEvidence>,
    pub matches: Vec<FrameMatch>,
}

pub fn digest(path: &Path) -> Result<String, AppError> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut bytes = [0; 64 * 1024];
    loop {
        let count = file.read(&mut bytes)?;
        if count == 0 {
            break;
        }
        hash.update(&bytes[..count]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

/// The stored observations are checked against the unchanged rendered bytes.
/// Source fingerprints are checked by the containing completion receipt.
pub fn valid(
    evidence: &FrameEvidence,
    curve: &[CurveSegment],
    duration: f64,
    output: &Path,
) -> Result<bool, AppError> {
    if evidence.version != 1
        || evidence.file_durations.len() != curve.len()
        || evidence.file_starts.len() != curve.len()
        || evidence.padding.len() > curve.len() * 2
        || evidence.matches.len() < 6
        || evidence.matches.len() > 64
        || evidence.matches.iter().any(|m| m.window >= curve.len())
        || !duration.is_finite()
        || duration <= 0.0
        || !evidence
            .file_durations
            .iter()
            .all(|d| d.is_finite() && *d > 0.0)
        || (evidence.file_durations.iter().sum::<f64>() - duration).abs() > 1.0 / FPS
    {
        return Ok(false);
    }
    let mut output_start = 0.0;
    for (index, segment) in curve.iter().enumerate() {
        let content_start = evidence.file_starts[index];
        let output_end = output_start + evidence.file_durations[index];
        let span = segment.concat_end - segment.concat_start;
        let content_duration = (span / segment.rate.max(1) as f64).min(output_end - content_start);
        if !content_start.is_finite()
            || content_start < output_start - 0.001
            || (index > 0 && (content_start - output_start).abs() > 0.001)
            || (index == 0 && content_start > 0.1)
            || content_duration <= 0.0
        {
            return Ok(false);
        }
        let padding_start = content_start + content_duration;
        if output_end - padding_start > 3.0 / FPS {
            // A longer tail must have been checked as held images. The hash
            // below binds these observations to this exact output file.
            let samples: Vec<_> = evidence
                .padding
                .iter()
                .filter(|p| p.window == index)
                .collect();
            if samples.len() != 2
                || !samples.iter().all(|p| {
                    p.reference_time.is_finite()
                        && p.sample_time.is_finite()
                        && p.difference.is_finite()
                        && (0.0..=6.0).contains(&p.difference)
                        && p.reference_time >= padding_start
                        && p.reference_time <= padding_start + 2.0 / FPS
                        && p.sample_time > p.reference_time
                        && p.sample_time < output_end
                })
                || !samples
                    .iter()
                    .any(|p| p.sample_time >= output_end - 2.0 / FPS)
            {
                return Ok(false);
            }
        }
        let matches: Vec<_> = evidence
            .matches
            .iter()
            .filter(|m| m.window == index)
            .collect();
        if segment.rate == 0
            || !segment.concat_start.is_finite()
            || !segment.concat_end.is_finite()
            || segment.concat_end <= segment.concat_start
            || matches.len() < 2
        {
            return Ok(false);
        }
        let first = matches
            .iter()
            .map(|m| m.source_time)
            .min_by(f64::total_cmp)
            .unwrap();
        let last = matches
            .iter()
            .map(|m| m.source_time)
            .max_by(f64::total_cmp)
            .unwrap();
        if last - first < (segment.concat_end - segment.concat_start) * 0.2 {
            return Ok(false);
        }
        for m in matches {
            if !m.source_time.is_finite()
                || !m.output_time.is_finite()
                || !m.difference.is_finite()
                || m.difference > 6.0
                || m.difference < 0.0
                || m.output_time < 0.0
                || m.output_time > duration
                || m.source_time < segment.concat_start
                || m.source_time > segment.concat_end
                || (m.output_time
                    - content_start
                    - (m.source_time - segment.concat_start) / segment.rate as f64)
                    .abs()
                    > 0.10
                // Check the map actually presented by the player against the
                // observed images, rather than a fixed window-length allowance.
                || (m.output_time - content_start
                    - (m.source_time - segment.concat_start)
                        / (segment.concat_end - segment.concat_start)
                        * content_duration).abs() > 0.10
            {
                return Ok(false);
            }
        }
        output_start += evidence.file_durations[index];
    }
    Ok(digest(output)? == evidence.output_sha256)
}

fn frames(
    binary: &str,
    path: &Path,
    start: f64,
    seconds: f64,
    cancel: &CancelFlag,
    deadline: Instant,
) -> Result<Vec<Vec<u8>>, AppError> {
    let count = (seconds * FPS).ceil() as usize;
    let mut command = ffmpeg::ffmpeg_command(binary);
    command
        .args([
            "-nostdin",
            "-v",
            "error",
            "-threads",
            "1",
            "-filter_threads",
            "1",
            "-ss",
        ])
        .arg(format!("{start:.6}"))
        .arg("-i")
        .arg(path)
        .args([
            "-t",
            &format!("{seconds:.6}"),
            "-map",
            "0:v:0",
            "-an",
            "-sn",
            "-dn",
            "-vf",
            "fps=30,scale=32:18:flags=area,format=gray",
            "-frames:v",
            &count.to_string(),
            "-f",
            "rawvideo",
            "-pix_fmt",
            "gray",
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn()?;
    let stdout = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout
            .take((count * PIXELS + 1) as u64)
            .read_to_end(&mut bytes)
            .map(|_| bytes)
    });
    let limit = deadline.min(Instant::now() + Duration::from_secs(8));
    let status = loop {
        if cancel.load(Ordering::Relaxed) || Instant::now() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let bytes = reader.join().unwrap_or_else(|_| Ok(Vec::new()))?;
    if !status.is_some_and(|s| s.success())
        || bytes.len() > count * PIXELS
        || bytes.len() % PIXELS != 0
    {
        return Err(AppError::Internal(
            "visual verification cancelled, failed or timed out".into(),
        ));
    }
    Ok(bytes.chunks_exact(PIXELS).map(|b| b.to_vec()).collect())
}

fn hash(frame: &[u8]) -> u64 {
    let mut hash = 0;
    for y in 0..8 {
        for x in 0..8 {
            let row = y * (HEIGHT - 1) / 7 * WIDTH;
            let left = frame[row + x * (WIDTH - 1) / 8];
            let right = frame[row + (x + 1) * (WIDTH - 1) / 8];
            hash = (hash << 1) | u64::from(left > right);
        }
    }
    hash
}

fn difference(a: &[u8], b: &[u8]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (*a as f64 - *b as f64).abs())
        .sum::<f64>()
        / PIXELS as f64
}

fn best_match(
    originals: &[Vec<u8>],
    rendered: &[Vec<u8>],
    rate: u32,
) -> Option<(usize, usize, f64)> {
    let mut candidates = Vec::new();
    for (i, original) in originals.iter().enumerate() {
        let mean = original.iter().map(|p| *p as f64).sum::<f64>() / PIXELS as f64;
        let variance = original
            .iter()
            .map(|p| (*p as f64 - mean).powi(2))
            .sum::<f64>()
            / PIXELS as f64;
        if variance < 100.0 {
            continue;
        }
        let fingerprint = hash(original);
        for (j, render) in rendered.iter().enumerate() {
            if (fingerprint ^ hash(render)).count_ones() > 6 {
                continue;
            }
            let score = difference(original, render);
            if score <= 6.0 {
                candidates.push((i, j, score));
            }
        }
    }
    candidates.sort_by(|a, b| a.2.total_cmp(&b.2));
    let best = *candidates.first()?;
    // Static/repeated footage cannot identify an output position reliably.
    if candidates.iter().any(|other| {
        (((other.1 as f64 - best.1 as f64) - (other.0 as f64 - best.0 as f64) / rate as f64) / FPS)
            .abs()
            > 0.1
            && other.2 <= best.2 + 1.0
    }) {
        return None;
    }
    Some(best)
}

/// Full-coverage candidates only. Ambiguous/gappy/large curves remain protected.
/// No media files are written; sampled decoded pixels exist only in RAM.
pub fn verify(
    binary: &str,
    output: &Path,
    sources: &[String],
    source_durations: &[f64],
    curve: &[CurveSegment],
    output_duration: f64,
    cancel: &CancelFlag,
) -> Result<Option<FrameEvidence>, AppError> {
    if curve.is_empty()
        || curve.len() > 12
        || sources.len() != source_durations.len()
        || sources.is_empty()
        || sources.len() > 12
        || curve[0].concat_start.abs() > 0.001
        || curve
            .windows(2)
            .any(|s| (s[0].concat_end - s[1].concat_start).abs() > 0.001)
    {
        return Ok(None);
    }
    let total: f64 = source_durations.iter().sum();
    if !source_durations.iter().all(|s| s.is_finite() && *s > 0.0)
        || (curve.last().unwrap().concat_end - total).abs() > 0.1
    {
        return Ok(None);
    }
    let metadata = std::fs::metadata(output)?;
    let output_identity = (metadata.len(), metadata.modified()?);
    let deadline = Instant::now() + Duration::from_secs(90);
    let mut matches = Vec::new();
    let mut nominal_output = 0.0;
    let mut starts = Vec::new();
    for (index, segment) in curve.iter().enumerate() {
        let span = segment.concat_end - segment.concat_start;
        if segment.rate == 0 || !span.is_finite() || span < 4.0 {
            return Ok(None);
        }
        let mut positions = if curve.len() == 1 {
            vec![0.1, 0.25, 0.4, 0.6, 0.75, 0.9]
        } else {
            vec![0.25, 0.75]
        }
        .into_iter()
        .map(|fraction| segment.concat_start + span * fraction)
        .collect::<Vec<_>>();
        let mut source_cursor = 0.0;
        for duration in source_durations {
            let middle = source_cursor + duration / 2.0;
            if middle > segment.concat_start + 1.2
                && middle < segment.concat_end - 1.2
                && !positions
                    .iter()
                    .any(|position| (position - middle).abs() < 1.2)
            {
                positions.push(middle);
            }
            source_cursor += duration;
        }
        positions.sort_by(f64::total_cmp);
        let mut offsets = Vec::new();
        for position in positions {
            let fraction = (position - segment.concat_start) / span;
            let mut cursor = 0.0;
            let mut source_index = 0;
            while source_index < sources.len()
                && cursor + source_durations[source_index] <= position
            {
                cursor += source_durations[source_index];
                source_index += 1;
            }
            if source_index == sources.len() {
                return Ok(None);
            }
            // Adjacent windows can clone/re-encode the boundary image. Those
            // frames identify the picture but do not establish this window's
            // pacing. Keep the decoded search strictly inside the window.
            let inset = 3.0 / FPS;
            let source_start = (position - cursor - 2.4)
                .max(segment.concat_start - cursor + inset)
                .max(0.0);
            let source_end = (position - cursor + 2.4)
                .min(segment.concat_end - cursor - inset)
                .min(source_durations[source_index]);
            if source_end <= source_start {
                return Ok(None);
            }
            let nominal_time = nominal_output + span * fraction / segment.rate as f64;
            let output_start = (nominal_time - 0.8).max(0.0);
            let originals = frames(
                binary,
                Path::new(&sources[source_index]),
                source_start,
                source_end - source_start,
                cancel,
                deadline,
            )?;
            let rendered = frames(
                binary,
                output,
                output_start,
                1.6_f64.min(output_duration - output_start),
                cancel,
                deadline,
            )?;
            let Some((original, render, difference)) =
                best_match(&originals, &rendered, segment.rate)
            else {
                #[cfg(test)]
                eprintln!("visual evidence window {} has no unique frame match", index);
                return Ok(None);
            };
            let source_time = cursor + source_start + original as f64 / FPS;
            let output_time = output_start + render as f64 / FPS;
            if source_time < segment.concat_start || source_time > segment.concat_end {
                return Ok(None);
            }
            offsets.push(output_time - (source_time - segment.concat_start) / segment.rate as f64);
            matches.push(FrameMatch {
                window: index,
                source: source_index,
                source_time,
                output_time,
                difference,
            });
        }
        offsets.sort_by(f64::total_cmp);
        if offsets.last().unwrap() - offsets[0] > 0.1 {
            eprintln!("[timelapse] visual verification inconclusive in window {}: matched positions do not support the candidate pacing", index + 1);
            return Ok(None);
        }
        starts.push(offsets[offsets.len() / 2]);
        nominal_output += span / segment.rate as f64;
    }
    let covered = matches
        .iter()
        .map(|m| m.source)
        .collect::<std::collections::HashSet<_>>();
    if covered.len() != sources.len() || starts[0].abs() > 0.1 {
        return Ok(None);
    }
    // A sub-frame negative intercept can come from nearest-frame sampling.
    starts[0] = starts[0].max(0.0);
    let file_starts = starts.clone();
    starts[0] = 0.0;
    starts.push(output_duration);
    if starts.windows(2).any(|s| s[1] <= s[0]) {
        return Ok(None);
    }
    let file_durations = starts.windows(2).map(|s| s[1] - s[0]).collect();
    let mut padding = Vec::new();
    for (index, segment) in curve.iter().enumerate() {
        let end = starts[index + 1];
        let content_end =
            file_starts[index] + (segment.concat_end - segment.concat_start) / segment.rate as f64;
        if end - content_end <= 3.0 / FPS {
            continue;
        }
        let reference_time = content_end + 1.0 / FPS;
        let reference = frames(binary, output, reference_time, 3.0 / FPS, cancel, deadline)?;
        let Some(reference) = reference.first() else {
            return Ok(None);
        };
        for sample_time in [(content_end + end) / 2.0, end - 1.0 / FPS] {
            let sample = frames(binary, output, sample_time, 3.0 / FPS, cancel, deadline)?;
            let Some(sample) = sample.first() else {
                return Ok(None);
            };
            let difference = difference(reference, sample);
            if difference > 6.0 {
                return Ok(None);
            }
            padding.push(PaddingEvidence {
                window: index,
                reference_time,
                sample_time,
                difference,
            });
        }
    }
    let evidence = FrameEvidence {
        version: 1,
        output_sha256: digest(output)?,
        file_durations,
        file_starts,
        padding,
        matches,
    };
    let after = std::fs::metadata(output)?;
    if output_identity != (after.len(), after.modified()?)
        || !valid(&evidence, curve, output_duration, output)?
    {
        return Ok(None);
    }
    Ok(Some(evidence))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "linux")]
    fn actual_legacy_render_matches_originals_and_rejects_changed_media() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("2026_04_22_103001_00_F.MP4");
        std::fs::create_dir(root.path().join("Timelapses")).unwrap();
        let output = root.path().join("Timelapses/recovery-trip_60x_F.mp4");
        let run = |args: &[&str], path: &Path| {
            let result = std::process::Command::new("ffmpeg")
                .args(args)
                .arg(path)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
        };
        run(
            &[
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=s=160x90:r=30",
                "-t",
                "152",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-threads",
                "1",
                "-an",
            ],
            &source,
        );
        let curve = vec![
            CurveSegment {
                concat_start: 0.0,
                concat_end: 40.0,
                rate: 60,
            },
            CurveSegment {
                concat_start: 40.0,
                concat_end: 48.0,
                rate: 8,
            },
            CurveSegment {
                concat_start: 48.0,
                concat_end: 104.0,
                rate: 60,
            },
            CurveSegment {
                concat_start: 104.0,
                concat_end: 112.0,
                rate: 8,
            },
            CurveSegment {
                concat_start: 112.0,
                concat_end: 152.0,
                rate: 60,
            },
        ];
        let mut windows = Vec::new();
        for (index, window) in curve.iter().enumerate() {
            let path = root.path().join(format!("window-{index}.mp4"));
            run(
                &[
                    "-v",
                    "error",
                    "-ss",
                    &window.concat_start.to_string(),
                    "-t",
                    &(window.concat_end - window.concat_start).to_string(),
                    "-i",
                    source.to_str().unwrap(),
                    "-vf",
                    &format!(
                        "setpts=PTS/{},tpad=stop_mode=clone:stop_duration=0.066667",
                        window.rate
                    ),
                    "-c:v",
                    "libx264",
                    "-preset",
                    "ultrafast",
                    "-threads",
                    "1",
                    "-filter_threads",
                    "1",
                    "-fps_mode",
                    "cfr",
                    "-r",
                    "30",
                    "-an",
                ],
                &path,
            );
            windows.push(path);
        }
        let list = root.path().join("windows.txt");
        std::fs::write(
            &list,
            windows
                .iter()
                .map(|p| format!("file '{}'\n", p.display()))
                .collect::<String>(),
        )
        .unwrap();
        run(
            &[
                "-v",
                "error",
                "-f",
                "concat",
                "-safe",
                "0",
                "-i",
                list.to_str().unwrap(),
                "-c",
                "copy",
            ],
            &output,
        );
        let before = std::fs::read(&output).unwrap();
        let duration = crate::metadata::mp4_probe::probe(&output)
            .unwrap()
            .duration_s;
        let evidence = verify(
            "ffmpeg",
            &output,
            &[source.to_string_lossy().into_owned()],
            &[152.0],
            &curve,
            duration,
            &super::super::worker::new_cancel_flag(),
        )
        .unwrap();
        assert!(
            evidence.is_some(),
            "moving legacy render must be recognized from content"
        );
        let evidence = evidence.unwrap();
        assert!(valid(&evidence, &curve, duration, &output).unwrap());
        let mut extra_tail: FrameEvidence =
            serde_json::from_slice(&serde_json::to_vec(&evidence).unwrap()).unwrap();
        *extra_tail.file_durations.last_mut().unwrap() += 5.0;
        assert!(
            !valid(&extra_tail, &curve, duration + 5.0, &output).unwrap(),
            "matching earlier frames cannot certify an unrelated appended tail"
        );
        // FFmpeg versions differ in frame padding. Legacy60x registration must
        // require image evidence independently of that total-duration outcome.
        let db = crate::db::open_in_memory_with_root(root.path()).unwrap();
        {
            let conn = db.lock().unwrap();
            conn.execute("INSERT INTO trips (id,start_time_ms,end_time_ms,camera_kind,gps_supported,last_seen_ms) VALUES ('recovery-trip',0,152000,'wolfBox',1,0)", []).unwrap();
            conn.execute("INSERT INTO segments (id,trip_id,start_time_ms,duration_s,master_path,is_event,camera_kind,gps_supported,last_seen_ms,is_tombstone) VALUES ('segment','recovery-trip',0,152,'2026_04_22_103001_00_F.MP4',0,'wolfbox',1,0,0)", []).unwrap();
            crate::db::timelapse_jobs::upsert_pending(&conn, "recovery-trip", "60x", "F").unwrap();
            conn.execute(
                "UPDATE timelapse_jobs SET speed_curve_json=?1",
                [super::super::speed_curve::serialize_curve(&curve)],
            )
            .unwrap();
        }
        assert_eq!(
            super::super::worker::restore_existing_outputs_with_frames(
                &db,
                Some("ffmpeg"),
                &super::super::worker::new_cancel_flag(),
                None
            )
            .unwrap(),
            1
        );
        let receipt_path = output.with_extension("mp4.tripviewer.json");
        let receipt: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&receipt_path).unwrap()).unwrap();
        assert_eq!(receipt["timing_origin"], "reconstructed_and_frame_matched");
        let row = crate::db::timelapse_jobs::get(&db.lock().unwrap(), "recovery-trip", "60x", "F")
            .unwrap()
            .unwrap();
        assert_eq!(row.status, "done");
        let json = row.speed_curve_json.unwrap();
        assert!(json.contains("fileDurations"));
        assert_eq!(
            super::super::speed_curve::deserialize_curve(&json).unwrap(),
            curve,
            "old readers retain the nominal curve fields"
        );
        db.lock()
            .unwrap()
            .execute("DELETE FROM timelapse_jobs", [])
            .unwrap();
        assert_eq!(
            super::super::worker::restore_existing_outputs(&db).unwrap(),
            1
        );
        assert_eq!(std::fs::read(&output).unwrap(), before);
        let wrong = root.path().join("wrong.mp4");
        run(
            &[
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=s=160x90:r=30",
                "-t",
                "152",
                "-vf",
                "hflip",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-threads",
                "1",
                "-an",
            ],
            &wrong,
        );
        assert!(
            verify(
                "ffmpeg",
                &output,
                &[wrong.to_string_lossy().into_owned()],
                &[152.0],
                &curve,
                duration,
                &super::super::worker::new_cancel_flag()
            )
            .unwrap()
            .is_none(),
            "same filenames/format/duration cannot substitute for matching image content"
        );
        let appended = root.path().join("appended.mp4");
        let appended_list = root.path().join("appended.txt");
        std::fs::write(
            &appended_list,
            format!("file '{}'\nfile '{}'\n", output.display(), wrong.display()),
        )
        .unwrap();
        run(
            &[
                "-v",
                "error",
                "-f",
                "concat",
                "-safe",
                "0",
                "-i",
                appended_list.to_str().unwrap(),
                "-c",
                "copy",
            ],
            &appended,
        );
        let appended_duration = crate::metadata::mp4_probe::probe(&appended)
            .unwrap()
            .duration_s;
        assert!(
            verify(
                "ffmpeg",
                &appended,
                &[source.to_string_lossy().into_owned()],
                &[152.0],
                &curve,
                appended_duration,
                &super::super::worker::new_cancel_flag()
            )
            .unwrap()
            .is_none(),
            "matching body frames must not certify an unrelated appended video"
        );
        assert_eq!(std::fs::read(&output).unwrap(), before);
        use std::io::Write;
        std::fs::OpenOptions::new()
            .append(true)
            .open(&output)
            .unwrap()
            .write_all(b"changed")
            .unwrap();
        assert!(!valid(&evidence, &curve, duration, &output).unwrap());
    }

    #[test]
    fn matching_rejects_flat_and_ambiguous_frames() {
        assert!(best_match(&[vec![0; PIXELS]], &[vec![0; PIXELS]], 60).is_none());
        let pattern: Vec<_> = (0..PIXELS).map(|n| ((n * 71) % 256) as u8).collect();
        assert!(best_match(&[pattern.clone()], &vec![pattern.clone(); 10], 60).is_none());
        assert!(best_match(&[pattern.clone()], &[pattern], 60).is_some());
    }
}
