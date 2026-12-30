// Included by the external benchmark into disposable source snapshots.
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Instant;

#[test]
fn metadata_acceptance_scan() {
    let path = std::env::var("TRIPVIEWER_BENCH_VIEW").unwrap();
    let root = Path::new(&path);
    let repetitions = std::env::var("TRIPVIEWER_BENCH_REPETITIONS").unwrap().parse().unwrap();
    for _ in 0..repetitions {
        crate::metadata::BENCH_PROBES.store(0, Ordering::Relaxed);
        crate::metadata::BENCH_HITS.store(0, Ordering::Relaxed);
        crate::metadata::BENCH_MISSES.store(0, Ordering::Relaxed);
        let start = Instant::now();
        let scan = super::scan_folder_sync(root, root).unwrap();
        let milliseconds = start.elapsed().as_secs_f64() * 1000.0;
        // Compare duration, channel layout and media metadata as a sorted
        // multiset. The digest contains no file paths, timestamps or GPS.
        let mut segments: Vec<_> = scan.trips.iter().flat_map(|trip| &trip.segments).map(|s| {
            let metadata: Vec<_> = s.channels.iter().map(|c| (
                &c.label, c.width, c.height, c.fps_num, c.fps_den, &c.codec, c.has_gpmd_track,
            )).collect();
            serde_json::to_string(&(s.duration_s, s.size_bytes, metadata)).unwrap()
        }).collect();
        segments.sort();
        let mut hasher = DefaultHasher::new();
        segments.hash(&mut hasher);
        let mut row = serde_json::json!({
            "duration_ms": milliseconds,
            "metadata_reads": crate::metadata::BENCH_PROBES.load(Ordering::Relaxed),
            "cache_hits": crate::metadata::BENCH_HITS.load(Ordering::Relaxed),
            "cache_misses": crate::metadata::BENCH_MISSES.load(Ordering::Relaxed),
            "trips": scan.trips.len(),
            "segments": segments.len(),
            "errors": scan.errors.len(),
            "metadata_digest": format!("{:016x}", hasher.finish()),
            "cache_bytes": std::fs::metadata(root.join(".tripviewer/metadata_cache.db"))
                .map_or(0, |m| m.len()),
        });
        if std::env::var("TRIPVIEWER_BENCH_COMPARE_FULL").as_deref() == Ok("1") {
            // Compare all groups, ordered segments, channels and errors. Ignore
            // only top-level collection order. The runner keeps this digest local.
            let mut digest = DefaultHasher::new();
            for collection in [serde_json::to_value(&scan.trips).unwrap(),
                               serde_json::to_value(&scan.errors).unwrap()] {
                let mut entries = collection.as_array().unwrap().iter()
                    .map(serde_json::Value::to_string).collect::<Vec<_>>();
                entries.sort_unstable();
                entries.hash(&mut digest);
            }
            row["result_digest"] = serde_json::json!(format!("{:016x}", digest.finish()));
        }
        println!("METADATA-BENCH {row}");
    }
}

#[test]
fn metadata_acceptance_replacement() {
    fn write_clip(path: &Path, width: u16) {
        let config = mp4::Mp4Config {
            major_brand: "isom".parse().unwrap(),
            minor_version: 0,
            compatible_brands: vec![],
            timescale: 1000,
        };
        let mut writer =
            mp4::Mp4Writer::write_start(std::fs::File::create(path).unwrap(), &config).unwrap();
        writer.add_track(&mp4::TrackConfig {
            track_type: mp4::TrackType::Video,
            timescale: 1000,
            language: "und".into(),
            media_conf: mp4::MediaConfig::AvcConfig(mp4::AvcConfig {
                width,
                height: 360,
                seq_param_set: vec![0x67, 0x64, 0, 0x1f],
                pic_param_set: vec![0x68],
            }),
        }).unwrap();
        writer.write_end().unwrap();
    }
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    std::fs::create_dir(root.join(".tripviewer")).unwrap();
    let path = root.join("2026_0831_065229_000646F.MP4");
    let width = || {
        let scan = super::scan_folder_sync(root, root).unwrap();
        assert!(scan.errors.is_empty());
        scan.trips[0].segments[0].channels[0].width
    };
    write_clip(&path, 640);
    assert_eq!(width(), Some(640));
    let replacement = root.join("replacement");
    write_clip(&replacement, 1280);
    std::fs::rename(replacement, path).unwrap();
    assert_eq!(width(), Some(1280));
}
