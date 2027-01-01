// Adapted from Marcus-P/trip-viewer scripts/f05/fixture.rs (5d67322)
// and upstream worker::tests. Compiled in a disposable source tree only.
use super::*;

#[test]
fn lab_intel_encode() {
    let path = std::env::var("LAB_FFMPEG").unwrap();
    let clip = std::env::var("LAB_CLIP").unwrap();
    let dir = Path::new(&clip).parent().unwrap();
    let encoder = Encoder::pick(&ffmpeg::probe_ffmpeg(&path).unwrap());
    println!("LAB_PICK {}", encoder.as_str());
    let Encoder::HevcVaapi { node } = encoder else { return };
    println!("LAB_NODE {node}");
    let curve = crate::timelapse::speed_curve::build_curve(&[], Tier::Tier8x, 16.0);
    let args = EncodeArgs {
        ffmpeg_path: &path,
        source_paths: std::slice::from_ref(&clip),
        output_path: &dir.join("result.mp4"),
        tier: Tier::Tier8x,
        channel: Channel::Front,
        encoder,
        curve: &curve,
        scratch_dir: &dir.join("scratch"),
        cpu_pool_threads: None,
        software_input: false,
        gpu_gate: &GpuGate::new(|_| {}),
        progress: &|_| {},
    };
    let (used, result) = encode_with_cpu_retry(&args, &new_cancel_flag());
    println!("LAB_USED {}", used.as_str());
    result.unwrap();
}
