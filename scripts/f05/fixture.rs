// Compiled only into a disposable Cargo test build, inside timelapse::worker.
use super::*;

#[derive(serde::Serialize, serde::Deserialize)]
struct Job {
    channel: String,
    tier: String,
    sources: Vec<String>,
    curve: Vec<super::super::speed_curve::CurveSegment>,
}

fn selections(tier: &str, channel: &str) -> (Tier, Channel) {
    (Tier::from_str(tier).expect("known tier"),
     serde_json::from_value(serde_json::Value::String(channel.into())).expect("known channel"))
}

#[test]
#[ignore = "acceptance fixture reads only the archive explicitly supplied by the runner"]
fn run_f05_fixture() {
    let env = |name| std::env::var(name).unwrap();
    let path = PathBuf::from(env("TV_F05_PLAN"));
    let stage = env("TV_F05_MODE");
    let ffmpeg_path = env("TV_F05_FFMPEG");
    if stage == "probe" {
        let caps = ffmpeg::probe_ffmpeg(&ffmpeg_path).unwrap();
        let encoder = if caps.nvenc_hevc {
            let listing = ffmpeg::ffmpeg_command(&ffmpeg_path).args(["-hide_banner", "-encoders"])
                .output().unwrap();
            ffmpeg::probe_additional_encoder(&ffmpeg_path, &String::from_utf8_lossy(&listing.stdout))
                .unwrap_or_else(|| Encoder::pick(&caps))
        } else {
            Encoder::pick(&caps)
        };
        let node = match encoder {
            Encoder::HevcVaapi { node } => Some(node),
            _ => None,
        };
        println!("F05 {}", serde_json::json!({"encoder": encoder.as_str(), "node": node, "version": caps.version}));
        return;
    }
    if stage == "plan" {
        let root = PathBuf::from(env("TV_F05_ORIGINALS"));
        let db_path = PathBuf::from(env("TV_F05_DB"));
        let out = PathBuf::from(env("TV_F05_OUTPUT"));
        let db = crate::db::open_at_path(&db_path, &root).unwrap();
        let trip_id: String = db.lock().unwrap().query_row(
            "SELECT trips.id FROM trips JOIN segments ON segments.trip_id = trips.id
             WHERE is_tombstone = 0 GROUP BY trips.id HAVING COUNT(*) = 4
             ORDER BY EXISTS (SELECT 1 FROM manual_trip_merges WHERE primary_trip_id = trips.id) DESC,
                      MIN(segments.start_time_ms), trips.id LIMIT 1", [], |row| row.get(0),
        ).expect("a four-clip trip is needed");
        let ctx = build_trip_context(&db, &trip_id).unwrap();
        let mut jobs = Vec::new();
        // Full workloads: one tier per camera plus an extra Front/16x to
        // exercise shared 8x+16x with the exact same Front sources.
        for (tier, channel) in [("8x", "F"), ("16x", "I"), ("60x", "R"), ("16x", "F")] {
            let (tier, channel) = selections(tier, channel);
            let item = WorkItem { trip_id: trip_id.clone(), tier, channel };
            let prepared = prepare_item(&db, &item, &ctx, &out)
                .unwrap_or_else(|_| panic!("missing camera footage"));
            assert!(prepared.sources.iter().all(|source| {
                Path::new(source).canonicalize().is_ok_and(|source| source.starts_with(&root))
            }), "all footage must resolve inside the read-only original archive");
            jobs.push(Job {
                channel: channel.as_str().into(),
                tier: tier.as_str().into(),
                sources: prepared.sources,
                curve: prepared.curve,
            });
        }
        std::fs::write(path, serde_json::to_vec(&jobs).unwrap()).unwrap();
        return;
    }
    let jobs: Vec<Job> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let output = PathBuf::from(env("TV_F05_OUTPUT"));
    let outputs: Vec<_> = jobs.iter().map(|j| output.join(format!("{}-{}.mp4", j.tier, j.channel))).collect();
    let scratch: Vec<_> = outputs.iter().map(|path| path.with_extension("tmp")).collect();
    let gate = GpuGate::new(|_| {});
    let cancel = new_cancel_flag();
    let encoder = match env("TV_F05_ENCODER").as_str() {
        "libx265" => Encoder::LibX265,
        "hevc_vaapi" => Encoder::HevcVaapi { node: env("TV_F05_NODE").parse().unwrap() },
        _ => panic!("this benchmark uses software or Linux VA-API"),
    };
    let args: Vec<_> = jobs.iter().zip(&outputs).zip(&scratch).map(|((job, output_path), scratch_dir)| {
        let (tier, channel) = selections(&job.tier, &job.channel);
        EncodeArgs {
            ffmpeg_path: &ffmpeg_path,
            source_paths: &job.sources,
            output_path,
            tier,
            channel,
            encoder,
            curve: &job.curve,
            scratch_dir,
            cpu_pool_threads: None,
            software_input: false,
            gpu_gate: &gate,
            progress: &|_| {},
        }
    }).collect();
    let started = Instant::now();
    let result = if stage == "shared" {
        ffmpeg::encode_shared(&args, &cancel, &|_| {})
    } else {
        args.iter().try_for_each(|args| ffmpeg::encode_trip_channel(args, &cancel).map(|_| ()))
    };
    println!("F05-ENCODE-MS {}", started.elapsed().as_millis());
    for dir in &scratch {
        sweep_scratch_dir(dir);
    }
    result.expect("requested processing profile failed; no alternate profile was substituted");
}
