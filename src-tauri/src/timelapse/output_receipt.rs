//! Portable completion records beside rendered media. These retain the playback
//! curve when an archive database is rebuilt; they never replace the shared schema.

use super::speed_curve::{self, CurveSegment};
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceStamp {
    path: String,
    bytes: u64,
    modified_ms: u128,
}

#[derive(Serialize, Deserialize)]
pub struct OutputReceipt {
    version: u32,
    pub trip_id: String,
    pub tier: String,
    pub channel: String,
    output_bytes: u64,
    sources: Vec<SourceStamp>,
    pub curve: Vec<CurveSegment>,
    pub missing_count: i64,
    pub encoder: String,
    pub ffmpeg_version: String,
    #[serde(default)]
    pub timing_origin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_evidence: Option<super::frame_evidence::FrameEvidence>,
}

pub fn stamp_sources(root: &Path, sources: &[String]) -> Result<Vec<SourceStamp>, AppError> {
    sources
        .iter()
        .map(|source| {
            let path = Path::new(source);
            let meta = fs::metadata(path)?;
            let modified_ms = meta
                .modified()?
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| AppError::Internal("source modification time precedes epoch".into()))?
                .as_millis();
            Ok(SourceStamp {
                path: crate::paths::to_archive_relative(path, root)?,
                bytes: meta.len(),
                modified_ms,
            })
        })
        .collect()
}

fn receipt_path(output: &Path) -> PathBuf {
    output.with_extension("mp4.tripviewer.json")
}

pub fn valid_duration(curve: &[CurveSegment], duration: f64) -> bool {
    let mut previous_end = 0.0;
    let mut expected = 0.0;
    for segment in curve {
        if !segment.concat_start.is_finite()
            || !segment.concat_end.is_finite()
            || segment.concat_start < previous_end
            || segment.concat_end <= segment.concat_start
            || segment.rate == 0
        {
            return false;
        }
        previous_end = segment.concat_end;
        expected += (segment.concat_end - segment.concat_start) / segment.rate as f64;
    }
    !curve.is_empty()
        && duration.is_finite()
        && duration > 0.0
        && (expected - duration).abs() <= 0.15 + curve.len() as f64 / 30.0
}

impl OutputReceipt {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        root: &Path,
        output: &Path,
        trip_id: &str,
        tier: &str,
        channel: &str,
        sources: &[String],
        curve: Vec<CurveSegment>,
        missing_count: i64,
        encoder: &str,
        ffmpeg_version: &str,
    ) -> Result<Self, AppError> {
        let meta = fs::symlink_metadata(output)?;
        if !meta.is_file() || meta.len() == 0 {
            return Err(AppError::Internal(
                "completed output is not a regular nonempty file".into(),
            ));
        }
        Ok(Self {
            version: 1,
            trip_id: trip_id.into(),
            tier: tier.into(),
            channel: channel.into(),
            output_bytes: meta.len(),
            sources: stamp_sources(root, sources)?,
            curve,
            missing_count,
            encoder: encoder.into(),
            ffmpeg_version: ffmpeg_version.into(),
            timing_origin: Some("encoded".into()),
            frame_evidence: None,
        })
    }

    pub fn playback_curve_json(&self) -> String {
        let json = speed_curve::serialize_curve(&self.curve);
        let Some(evidence) = &self.frame_evidence else {
            return json;
        };
        let mut envelope: serde_json::Value = serde_json::from_str(&json).unwrap();
        envelope["fileDurations"] = serde_json::json!(evidence.file_durations);
        envelope["fileStarts"] = serde_json::json!(evidence.file_starts);
        envelope.to_string()
    }

    pub fn save(&self, output: &Path) -> Result<(), AppError> {
        let path = receipt_path(output);
        let temp = output.with_extension(format!("receipt-{}.tmp", uuid::Uuid::new_v4()));
        let contents = serde_json::to_vec(self)
            .map_err(|e| AppError::Internal(format!("serialize output receipt: {e}")))?;
        let result = (|| {
            use std::io::Write;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)?;
            file.write_all(&contents)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result.map_err(AppError::from)
    }

    pub fn load(output: &Path, sources: Vec<SourceStamp>) -> Result<Option<Self>, AppError> {
        let path = receipt_path(output);
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        if !meta.is_file() || meta.len() > 1024 * 1024 {
            return Err(AppError::Internal(
                "output receipt is not a bounded regular file".into(),
            ));
        }
        let receipt: Self = serde_json::from_slice(&fs::read(path)?)
            .map_err(|e| AppError::Internal(format!("invalid output receipt: {e}")))?;
        let output_meta = fs::symlink_metadata(output)?;
        let media = crate::metadata::mp4_probe::probe(output)?;
        if receipt.version != 1
            || receipt.sources != sources
            || !output_meta.is_file()
            || output_meta.len() != receipt.output_bytes
            || !(match &receipt.frame_evidence {
                Some(evidence) => super::frame_evidence::valid(
                    evidence,
                    &receipt.curve,
                    media.duration_s,
                    output,
                )?,
                None => valid_duration(&receipt.curve, media.duration_s),
            })
            || speed_curve::deserialize_curve(&speed_curve::serialize_curve(&receipt.curve))
                .is_none()
        {
            return Err(AppError::Internal(
                "output receipt does not match media or original recordings".into(),
            ));
        }
        Ok(Some(receipt))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_validation_rejects_truncation_and_invalid_or_overlapping_curves() {
        let mut curve = vec![CurveSegment {
            concat_start: 0.0,
            concat_end: 80.0,
            rate: 8,
        }];
        assert!(valid_duration(&curve, 10.02));
        assert!(!valid_duration(&curve, 4.0));
        curve.push(CurveSegment {
            concat_start: 79.0,
            concat_end: 90.0,
            rate: 8,
        });
        assert!(!valid_duration(&curve, 11.0));
        curve[0].rate = 0;
        assert!(!valid_duration(&curve, 10.0));
    }

    #[test]
    fn receipt_replacement_and_source_identity_are_portable() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.mp4");
        let output = root.path().join("render.mp4");
        fs::write(&source, b"unchanged source").unwrap();
        fs::write(&output, b"completed video").unwrap();
        let sources = vec![source.to_string_lossy().into_owned()];
        let curve = vec![CurveSegment {
            concat_start: 0.0,
            concat_end: 8.0,
            rate: 8,
        }];
        let mut receipt = OutputReceipt::new(
            root.path(),
            &output,
            "trip",
            "8x",
            "F",
            &sources,
            curve,
            0,
            "hevc_nvenc",
            "test",
        )
        .unwrap();
        receipt.save(&output).unwrap();
        receipt.encoder = "libx265".into();
        receipt.save(&output).unwrap();
        let saved: OutputReceipt =
            serde_json::from_slice(&fs::read(receipt_path(&output)).unwrap()).unwrap();
        assert_eq!(saved.encoder, "libx265");
        let mut legacy = serde_json::to_value(&saved).unwrap();
        legacy.as_object_mut().unwrap().remove("timing_origin");
        let legacy: OutputReceipt = serde_json::from_value(legacy).unwrap();
        assert_eq!(legacy.timing_origin, None);
        assert_eq!(saved.sources[0].path, "source.mp4");
        assert_eq!(fs::read(output).unwrap(), b"completed video");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 3);
    }
}
