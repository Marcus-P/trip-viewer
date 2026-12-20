//! Thin wrapper around `std::process::Command` for the ffmpeg binary.
//!
//! Two entry points:
//! - `probe_ffmpeg(path)` verifies the binary and an available NVENC,
//!   AMF, Windows QSV, VA-API or CPU pipeline. Called by the Test button in the
//!   settings dialog.
//! - `encode_trip_channel(...)` reuses a prepared source and encodes its
//!   windows with a bounded decoder pipeline. Output is staged and replaced
//!   only on success. Cancellation removes partial work, not accepted media.
//!   A real-input preflight checks the chosen processing route; NVDEC rejection
//!   can retain CUDA scaling and NVENC through explicit software-frame upload.
//!
//! Missing sibling channels are no longer plugged with black-frame
//! placeholders — a channel that's off for part of a trip is encoded
//! from its real footage only, and the player holds + black-overlays it
//! across the gaps (see `speed_curve::restrict_curve_to_coverage`).

use std::fs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use crate::error::AppError;
use crate::timelapse::speed_curve::{self, CurveSegment};
use crate::timelapse::types::{Channel, Decoder, FfmpegCapabilities, Tier};
use crate::timelapse::CancelFlag;
use crate::timelapse::progress::{ProgressCallback, Reporter};

pub const FFMPEG_PROBE_REVISION: u32 = 7;

// On Windows, a GUI-subsystem process (the installed build sets
// `windows_subsystem = "windows"`) that spawns a console child via
// `Command::new` gets a fresh console window unless `CREATE_NO_WINDOW`
// is set on the creation flags. Route every ffmpeg invocation in the
// crate through this helper so the installed build runs silently.
#[cfg(windows)]
pub(crate) fn ffmpeg_command<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[cfg(not(windows))]
pub(crate) fn ffmpeg_command<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    Command::new(program)
}

/// macOS only: returns true if the file at `path` has the
/// `com.apple.quarantine` extended attribute. Files downloaded from
/// the internet (Safari, browser, AirDrop) get this attribute set;
/// Gatekeeper then refuses to run unsigned/un-notarized binaries that
/// carry it. `xattr -p` exits 0 when the attribute is present, non-zero
/// when it's not. Any other failure (file missing, xattr binary missing
/// on a stripped system) is treated as "not quarantined" so the caller
/// surfaces the underlying probe error rather than a misleading
/// quarantine prompt.
#[cfg(target_os = "macos")]
pub fn has_quarantine_attr(path: &str) -> bool {
    Command::new("xattr")
        .arg("-p")
        .arg("com.apple.quarantine")
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// macOS only: strips `com.apple.quarantine` from `path`. Treats
/// "already absent" as success so retries are idempotent.
#[cfg(target_os = "macos")]
pub fn clear_quarantine_attr(path: &str) -> Result<(), AppError> {
    let output = Command::new("xattr")
        .arg("-d")
        .arg("com.apple.quarantine")
        .arg(path)
        .output()
        .map_err(|e| AppError::Internal(format!("could not run xattr: {e}")))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.contains("No such xattr") {
        return Ok(());
    }
    Err(AppError::Internal(format!(
        "xattr -d failed: {}",
        stderr.trim()
    )))
}

/// Verify the binary and exercise its GPU pipeline or CPU encoder on short
/// synthetic input, returning runtime-verified capabilities. Returns an error if the binary can't be executed or
/// doesn't produce recognizable ffmpeg output.
pub fn probe_ffmpeg(path: &str) -> Result<FfmpegCapabilities, AppError> {
    let version_out = ffmpeg_command(path)
        .arg("-version")
        .output()
        .map_err(|e| AppError::Internal(format!("could not run ffmpeg at {path}: {e}")))?;
    if !version_out.status.success() {
        return Err(AppError::Internal(format!(
            "ffmpeg -version exited with status {}",
            version_out.status
        )));
    }
    let stdout = String::from_utf8_lossy(&version_out.stdout);
    let version_line = stdout
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if !version_line.starts_with("ffmpeg") {
        return Err(AppError::Internal(format!(
            "expected 'ffmpeg version ...' but got: {version_line}"
        )));
    }

    // `-encoders` lists compiled-in support; runtime verification follows.
    let encoders_out = ffmpeg_command(path)
        .arg("-hide_banner")
        .arg("-encoders")
        .output()
        .map_err(|e| AppError::Internal(format!("could not list ffmpeg encoders: {e}")))?;
    let encoders_text = String::from_utf8_lossy(&encoders_out.stdout);
    if !encoders_out.status.success() {
        return Err(AppError::Internal("ffmpeg could not list its encoders".into()));
    }
    let hw_out = ffmpeg_command(path).args(["-hide_banner", "-hwaccels"]).output()
        .map_err(|e| AppError::Internal(format!("could not list FFmpeg decode APIs: {e}")))?;
    let hw = String::from_utf8_lossy(&hw_out.stdout);
    let nodes = vaapi_render_nodes();
    let mut selected = ProcessingProfile::SOFTWARE;
    let mut decode_device = None;
    let mut caps = verified_gpu_choices(&encoders_text, &nodes, cfg!(target_os = "windows"), |encoder, device| {
        let decoder_node = device.map(str::to_owned).or_else(|| nodes.first().cloned());
        let profiles = processing_profiles(encoder, &hw, cfg!(target_os = "windows"), cfg!(target_os = "linux"), cfg!(target_os = "macos"));
        match probe_encoder_profiles(path, encoder, device, decoder_node.as_deref(), &profiles) {
            Ok(profile) => { selected = profile; decode_device = decoder_node; true }
            Err(error) => { eprintln!("[timelapse] {} pipeline unavailable: {error}", encoder.as_str()); false }
        }
    });
    if !Encoder::pick(&caps).is_hardware() {
        if !encoders_text.split_whitespace().any(|name| name == "libx265") {
            return Err(AppError::Internal("GPU encoding is unavailable and this FFmpeg has no libx265 CPU encoder".into()));
        }
        decode_device = nodes.first().cloned();
        let profiles = processing_profiles(Encoder::LibX265, &hw, cfg!(target_os = "windows"), cfg!(target_os = "linux"), cfg!(target_os = "macos"));
        selected = probe_encoder_profiles(path, Encoder::LibX265, None, decode_device.as_deref(), &profiles)?;
    }
    caps.software_processing = selected.software_scale;
    caps.decoder = selected.decoder;
    caps.decoder_device = decode_device;

    caps.version = version_line;
    Ok(caps)
}

fn verified_gpu_choices(
    encoders: &str, nodes: &[String], allow_qsv: bool,
    mut probe: impl FnMut(Encoder, Option<&str>) -> bool,
) -> FfmpegCapabilities {
    let mut caps = FfmpegCapabilities {
        version: String::new(), nvenc_hevc: false, amf_hevc: false, qsv_hevc: false, vaapi_device: None,
        software_processing: false, decoder: Decoder::Software, decoder_device: None,
    };
    // Preserve NVENC/AMF priority, then Windows QSV and Linux VA-API. Never
    // advertise a compiled-in encoder without running its actual pipeline.
    for encoder in [Encoder::HevcNvenc, Encoder::HevcAmf] {
        if encoders.split_whitespace().any(|name| name == encoder.as_str()) && probe(encoder, None) {
            caps.nvenc_hevc = matches!(encoder, Encoder::HevcNvenc);
            caps.amf_hevc = matches!(encoder, Encoder::HevcAmf);
            return caps;
        }
    }
    // Keep the owner's accepted Linux VA-API route. On Windows explicitly
    // initialize hardware QSV, not a software Media SDK implementation.
    if allow_qsv && encoders.split_whitespace().any(|name| name == "hevc_qsv")
        && probe(Encoder::HevcQsv, None) {
        caps.qsv_hevc = true;
        return caps;
    }
    if encoders.split_whitespace().any(|name| name == "hevc_vaapi") {
        for node in nodes {
            if probe(Encoder::HevcVaapi, Some(node)) {
                caps.vaapi_device = Some(node.clone());
                break;
            }
        }
    }
    caps
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GpuScale { D3d11, Amf, Qsv }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessingProfile {
    pub decoder: Decoder, pub software_scale: bool,
    #[serde(default)] pub gpu_scale: Option<GpuScale>,
}

impl ProcessingProfile {
    pub const SOFTWARE: Self = Self { decoder: Decoder::Software, software_scale: true, gpu_scale: None };
    /// NVENC can retain GPU scaling when this source cannot use NVDEC.
    pub const CUDA_UPLOAD: Self = Self { decoder: Decoder::Software, software_scale: false, gpu_scale: None };
}

pub(crate) fn processing_profiles(encoder: Encoder, hw: &str, windows: bool, linux: bool, mac: bool) -> Vec<ProcessingProfile> {
    let has = |name: &str| hw.split_whitespace().any(|item| item == name);
    let mut profiles = Vec::new();
    if matches!(encoder, Encoder::HevcNvenc) && has("cuda") {
        profiles.push(ProcessingProfile { decoder: Decoder::Cuda, software_scale: false, gpu_scale: None });
        profiles.push(ProcessingProfile::CUDA_UPLOAD);
        profiles.push(ProcessingProfile { decoder: Decoder::Cuda, software_scale: true, gpu_scale: None });
    }
    if matches!(encoder, Encoder::HevcVaapi) && has("vaapi") {
        profiles.push(ProcessingProfile { decoder: Decoder::Vaapi, software_scale: false, gpu_scale: None });
    }
    if windows && has("d3d11va") {
        profiles.push(ProcessingProfile { decoder: Decoder::D3d11, software_scale: true, gpu_scale: None });
    } else if linux && has("vaapi") {
        profiles.push(ProcessingProfile { decoder: Decoder::Vaapi, software_scale: true, gpu_scale: None });
    } else if mac && has("videotoolbox") {
        profiles.push(ProcessingProfile { decoder: Decoder::Videotoolbox, software_scale: true, gpu_scale: None });
    }
    if matches!(encoder, Encoder::HevcVaapi) {
        profiles.push(ProcessingProfile { decoder: Decoder::Software, software_scale: false, gpu_scale: None });
    }
    profiles.push(ProcessingProfile::SOFTWARE);
    profiles
}

pub(crate) fn vaapi_render_nodes() -> Vec<String> {
    if !cfg!(target_os = "linux") { return Vec::new(); }
    render_nodes_in(Path::new("/dev/dri"))
}

fn render_nodes_in(directory: &Path) -> Vec<String> {
    let mut nodes: Vec<_> = fs::read_dir(directory).into_iter().flatten().flatten()
        .filter(|entry| entry.file_name().to_str().is_some_and(|name| {
            name.strip_prefix("renderD").is_some_and(|suffix|
                !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()))
        }))
        .map(|entry| entry.path().to_string_lossy().into_owned()).collect();
    nodes.sort();
    nodes.truncate(8); // Bound total probe time on unusual multi-GPU systems.
    nodes
}

fn run_probe(command: Command) -> Result<(), AppError> {
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    run_ffmpeg_with_deadline(command, &cancel, Some(Duration::from_secs(10)), None)
}

fn probe_encoder_profiles(path: &str, encoder: Encoder, device: Option<&str>, decoder_device: Option<&str>, profiles: &[ProcessingProfile]) -> Result<ProcessingProfile, AppError> {
    struct ProbeFile(PathBuf);
    impl Drop for ProbeFile { fn drop(&mut self) { let _ = fs::remove_file(&self.0); } }
    let source = ProbeFile(std::env::temp_dir().join(format!("tripviewer-gpu-probe-{}.mp4", uuid::Uuid::new_v4())));
    let (encode, _) = hardware_probe_commands(path, encoder, device, decoder_device, ProcessingProfile::SOFTWARE, &source.0)?;
    run_probe(encode)?;
    let mut last = None;
    for profile in profiles {
        let (_, pipeline) = hardware_probe_commands(path, encoder, device, decoder_device, *profile, &source.0)?;
        let mut pipeline = pipeline;
        if profile.decoder.is_hardware() { pipeline.args(["-loglevel", "debug"]); }
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let result = run_ffmpeg_capture(pipeline, &cancel, Some(Duration::from_secs(10)), None).and_then(|log| {
            if profile.decoder.is_hardware() && !decoder_verified(&String::from_utf8_lossy(&log), profile.decoder) {
                Err(AppError::Internal(format!("{} was requested but hardware decoding was not confirmed", profile.decoder.as_str())))
            } else { Ok(()) }
        });
        match result {
            Ok(()) => return Ok(*profile),
            Err(error) => {
                eprintln!("[timelapse] {} decode={} software-scale={} unavailable: {error}", encoder.as_str(), profile.decoder.as_str(), profile.software_scale);
                last = Some(error);
            }
        }
    }
    Err(last.unwrap_or_else(|| AppError::Internal("no usable processing profile".into())))
}

fn decoder_format(log: &str) -> Option<&str> {
    log.lines().filter_map(|line| line.split("Format ").nth(1)
        .and_then(|tail| tail.strip_suffix(" chosen by get_format().")))
        .filter(|value| value.len() <= 64 && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        .last()
}

fn decoder_verified(log: &str, decoder: Decoder) -> bool {
    let expected = match decoder { Decoder::D3d11 => "d3d11", Decoder::Videotoolbox => "videotoolbox_vld", _ => decoder.as_str() };
    decoder_format(log) == Some(expected)
}

fn hardware_probe_commands(
    path: &str, encoder: Encoder, device: Option<&str>, decoder_device: Option<&str>, profile: ProcessingProfile, source: &Path,
) -> Result<(Command, Command), AppError> {
    // One model-independent, finite GPU sample. Drain both stages to EOF;
    // tiny output-frame-limited AMF probes stalled on the owner's GPU.
    let mut encode = ffmpeg_command(path);
    apply_loglevel_flags(&mut encode);
    apply_device_flags(&mut encode, encoder, device)?;
    encode.args(["-f", "lavfi", "-i", "color=size=1920x1080:rate=30:duration=1", "-an", "-vf"]);
    encode.arg(if matches!(encoder, Encoder::HevcVaapi) { "format=nv12,hwupload" } else { "format=nv12" });
    apply_encoder_flags(&mut encode, encoder, Some(1));
    encode.arg(source);

    let pipeline = processing_probe_command(path, encoder, device, decoder_device, profile, source, true)?;
    Ok((encode, pipeline))
}

fn processing_probe_command(
    path: &str, encoder: Encoder, device: Option<&str>, decoder_device: Option<&str>,
    profile: ProcessingProfile, source: &Path, synthetic: bool,
) -> Result<Command, AppError> {
    let mut pipeline = ffmpeg_command(path);
    apply_loglevel_flags(&mut pipeline);
    apply_device_flags(&mut pipeline, encoder, device)?;
    apply_decode_flags(&mut pipeline, encoder, decoder_device.or(device), profile);
    if synthetic {
        // Repeat the finite source eight times, then accelerate 8x. This
        // exercises buffer reuse and encoder draining without regenerating input.
        pipeline.args(["-stream_loop", "7"]);
    } else {
        pipeline.args(["-t", "8"]);
    }
    let filter = if synthetic { speed_curve::compose_probe_filter(encoder.processing_filter(profile)) }
        else { speed_curve::compose_window_filter(encoder.processing_filter(profile), 8) };
    pipeline.arg("-i").arg(source).arg("-filter_complex").arg(filter)
        .args(["-map", "[out]", "-an", "-fps_mode", "cfr"]);
    apply_processing_encoder_flags(&mut pipeline, encoder, Some(1), profile);
    pipeline.args(["-f", "null", "-"]);
    Ok(pipeline)
}

/// Full-HD synthetic input cannot certify real 4K/10-bit driver allocation.
/// Check a bounded, read-only sample before copying/encoding the entire channel.
fn preflight_hardware_input(args: &EncodeArgs<'_>, cancel: &CancelFlag) -> Result<(), AppError> {
    if cancel.load(Ordering::Relaxed) { return Err(AppError::Internal("cancelled".into())); }
    let cuda_upload = args.encoder == Encoder::HevcNvenc && args.processing == ProcessingProfile::CUDA_UPLOAD;
    if args.software_input || (!args.processing.decoder.is_hardware() && !cuda_upload) { return Ok(()); }
    let Some(source) = args.source_paths.first() else { return Ok(()); };
    let mut command = processing_probe_command(args.ffmpeg_path, args.encoder, args.vaapi_device,
        args.decoder_device, args.processing, Path::new(source), false)?;
    command.args(["-loglevel", "debug", "-filter_complex_threads", &args.filter_threads.to_string()]);
    run_ffmpeg_capture(command, cancel, Some(Duration::from_secs(20)), None)
        .and_then(|log| if !args.processing.decoder.is_hardware()
            || decoder_verified(&String::from_utf8_lossy(&log), args.processing.decoder) { Ok(()) }
            else { Err(AppError::Internal("hardware decoding was not confirmed on the real input sample".into())) })
        .map_err(|error| if cancel.load(Ordering::Relaxed) { AppError::Internal("cancelled".into()) }
            else { AppError::Internal(format!("Real-input hardware preflight failed: {error}")) })
}

/// What encoder the caller picked for this invocation. Decided once at
/// job-start time from the cached capabilities so a whole batch uses a
/// consistent codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Encoder {
    HevcNvenc,
    HevcAmf,
    HevcQsv,
    HevcVaapi,
    LibX265,
}

impl Encoder {
    pub fn as_str(&self) -> &'static str {
        match self {
            Encoder::HevcNvenc => "hevc_nvenc",
            Encoder::HevcAmf => "hevc_amf",
            Encoder::HevcQsv => "hevc_qsv",
            Encoder::HevcVaapi => "hevc_vaapi",
            Encoder::LibX265 => "libx265",
        }
    }

    /// The filter name used for scaling in the filter graph. NVENC uses
    /// `scale_cuda` so frames stay on the GPU end-to-end — without this
    /// the filter chain downloads every frame to CPU for `scale`, then
    /// re-uploads to GPU for NVENC, which starves the encoder and pegs
    /// one CPU core instead of using the GPU.
    pub fn scale_filter(&self) -> &'static str {
        match self {
            Encoder::HevcNvenc => "scale_cuda",
            Encoder::HevcVaapi => "scale_vaapi",
            Encoder::HevcAmf | Encoder::HevcQsv | Encoder::LibX265 => "scale",
        }
    }

    pub(crate) fn processing_filter(&self, profile: ProcessingProfile) -> &'static str {
        if !profile.software_scale {
            match profile.gpu_scale {
                Some(GpuScale::D3d11) => return "scale_d3d11_native",
                Some(GpuScale::Amf) => return "vpp_amf_native",
                Some(GpuScale::Qsv) => return "scale_qsv_native",
                None => {},
            }
        }
        match (self, profile.decoder, profile.software_scale) {
            (Encoder::HevcNvenc, Decoder::Cuda, false) => "scale_cuda",
            (Encoder::HevcNvenc, Decoder::Software, false) => "scale_cuda_upload",
            (Encoder::HevcVaapi, Decoder::Vaapi, false) => "scale_vaapi_native",
            (Encoder::HevcVaapi, _, true) => "scale_then_upload",
            (Encoder::HevcVaapi, _, false) => "scale_vaapi",
            _ => "scale",
        }
    }

    pub fn scaler_label(self, profile: ProcessingProfile) -> &'static str {
        match self.processing_filter(profile) {
            "scale_d3d11_native" => "GPU / D3D11", "vpp_amf_native" => "GPU / AMF",
            "scale_qsv_native" => "GPU / QSV", "scale_cuda" | "scale_cuda_upload" => "GPU / CUDA",
            "scale_vaapi" | "scale_vaapi_native" => "GPU / VA-API", _ => "CPU",
        }
    }

    /// Whether this encoder wants `-hwaccel cuda -hwaccel_output_format cuda`
    /// on the input so NVDEC handles decode and frames land in GPU memory
    /// ready for `scale_cuda` → NVENC.
    pub fn needs_cuda_hwaccel(&self) -> bool {
        matches!(self, Encoder::HevcNvenc)
    }

    pub fn is_hardware(&self) -> bool { !matches!(self, Encoder::LibX265) }

    pub fn pick(caps: &FfmpegCapabilities) -> Self {
        if caps.nvenc_hevc {
            Encoder::HevcNvenc
        } else if caps.amf_hevc {
            Encoder::HevcAmf
        } else if caps.qsv_hevc {
            Encoder::HevcQsv
        } else if caps.vaapi_device.is_some() {
            Encoder::HevcVaapi
        } else {
            Encoder::LibX265
        }
    }
}

fn apply_device_flags(cmd: &mut Command, encoder: Encoder, device: Option<&str>) -> Result<(), AppError> {
    if matches!(encoder, Encoder::HevcQsv) {
        // Select Intel on mixed-vendor systems, then derive a hardware-only
        // QSV session from that D3D11 device (FFmpeg uses MFX_IMPL_HARDWARE_ANY).
        cmd.args(["-init_hw_device", "d3d11va=tripviewer_intel:,vendor_id=0x8086",
            "-init_hw_device", "qsv=tripviewer_qsv@tripviewer_intel"]);
    }
    if matches!(encoder, Encoder::HevcVaapi) {
        let device = device.filter(|device| !device.is_empty()).ok_or_else(||
            AppError::Internal("VA-API encoding requires a verified render device".into()))?;
        cmd.args(["-init_hw_device", &format!("vaapi=tripviewer_vaapi:{device}"), "-filter_hw_device", "tripviewer_vaapi"]);
    }
    Ok(())
}

fn apply_decode_flags(cmd: &mut Command, encoder: Encoder, device: Option<&str>, profile: ProcessingProfile) {
    apply_decode_flags_tuned(cmd, encoder, device, profile, 2);
}

fn apply_decode_flags_tuned(cmd: &mut Command, encoder: Encoder, device: Option<&str>, profile: ProcessingProfile, threads: usize) {
    if threads > 0 { cmd.args(["-filter_complex_threads", &threads.clamp(1, 8).to_string()]); }
    if profile.decoder.is_hardware() {
        // Input-only options: keep frame-thread proliferation bounded while
        // reserving finite surfaces for downstream consumers. Do not restrict
        // software decoding or the CPU encoder's separate output thread pool.
        cmd.args(["-threads:v", "1", "-extra_hw_frames", "8"]);
    }
    match profile.decoder {
        Decoder::Software => {},
        Decoder::Cuda => {
            cmd.args(["-hwaccel", "cuda"]);
            if !profile.software_scale { cmd.args(["-hwaccel_output_format", "cuda"]); }
        },
        Decoder::D3d11 => {
            let name = if matches!(encoder, Encoder::HevcQsv) { "tripviewer_intel" } else {
                let vendor = match encoder { Encoder::HevcAmf => Some("0x1002"), Encoder::HevcNvenc => Some("0x10de"), _ => None };
                let spec = vendor.map(|id| format!("d3d11va=tripviewer_decode:,vendor_id={id}")).unwrap_or_else(|| "d3d11va=tripviewer_decode".into());
                cmd.args(["-init_hw_device", &spec]); "tripviewer_decode"
            };
            cmd.args(["-hwaccel", "d3d11va", "-hwaccel_device", name]);
            if profile.gpu_scale.is_some() && !profile.software_scale {
                cmd.args(["-hwaccel_output_format", "d3d11"]);
                if profile.gpu_scale != Some(GpuScale::Qsv) { cmd.args(["-filter_hw_device", name]); }
            }
            // Default output downloads the native software format, including
            // P010 for 10-bit input, instead of forcing an invalid NV12 download.
        },
        Decoder::Vaapi => {
            let name = if matches!(encoder, Encoder::HevcVaapi) { "tripviewer_vaapi" } else {
                let spec = device.map(|node| format!("vaapi=tripviewer_decode:{node}")).unwrap_or_else(|| "vaapi=tripviewer_decode".into());
                cmd.args(["-init_hw_device", &spec]); "tripviewer_decode"
            };
            cmd.args(["-hwaccel", "vaapi", "-hwaccel_device", name]);
            if !profile.software_scale { cmd.args(["-hwaccel_output_format", "vaapi"]); }
        },
        Decoder::Videotoolbox => { cmd.args(["-hwaccel", "videotoolbox"]); },
    }
}

/// Arguments for one per-channel encode. `source_paths` are the
/// ordered segment files for this trip+channel. `output_path` is the
/// final .mp4 location; the function overwrites anything already there.
///
/// `windows` + `total_duration_s` feed `speed_curve::compose_filter`
/// to produce the `filter_complex` body. For fixed tiers this is a
/// one-stage passthrough; for variable tiers it's the alternating
/// base/event-rate concat. The three channels of a given trip-tier
/// share identical `(windows, total_duration_s)` so they stay synced.
#[derive(Clone)]
pub struct EncodeArgs<'a> {
    /// Shared completed stream-copy inputs; independent of tier/encoder choice.
    pub prepared_sources: Option<&'a super::prepared_source::PreparedSources>,
    pub ffmpeg_path: &'a str,
    pub vaapi_device: Option<&'a str>,
    pub decoder_device: Option<&'a str>,
    pub processing: ProcessingProfile,
    pub filter_threads: usize,
    pub source_paths: &'a [String],
    pub output_path: &'a Path,
    #[allow(dead_code)] // surfaced via EncodeArgs for future logging/metrics
    pub tier: Tier,
    #[allow(dead_code)] // referenced by future log lines and metrics
    pub channel: Channel,
    pub encoder: Encoder,
    /// Pre-built speed curve. The dispatcher in `encode_trip_channel`
    /// reads `curve.len()` to choose between the single-shot filter
    /// graph (1 segment) and the multi-window pipeline (2+ segments).
    /// Worker builds the curve once per job and reuses it for the
    /// persisted JSON metadata, so we accept it as input rather than
    /// rebuilding from `(windows, tier, total_duration)`.
    pub curve: &'a [CurveSegment],
    /// Per-job scratch directory for temp files. The multi-window
    /// path writes a stream-copied source MP4 and one MP4 per curve
    /// segment here, then deletes them on success or failure. Caller
    /// guarantees the directory exists and sweeps any leftover files
    /// after `encode_trip_channel` returns.
    pub scratch_dir: &'a Path,
    /// Cap on the per-encode CPU thread pool. Honored only by the
    /// `LibX265` path (NVENC's encode threads are GPU-side). Used when
    /// the worker runs N parallel ffmpegs to keep the combined x265
    /// thread count near the host's logical-core count instead of N×
    /// oversubscribing it. `None` = let x265 pick its own pool size.
    pub cpu_pool_threads: Option<usize>,
    pub progress: Option<ProgressCallback>,
    /// Force CPU processing when the verified GPU path cannot decode/scale.
    /// VA-API uploads CPU-scaled NV12 frames; NVENC uses software input.
    /// Hardware encoding stays GPU-side. The caller also sets this
    /// for jobs whose concat source mixes black-placeholder segments
    /// with real Wolf Box footage: NVDEC + the auto-inserted `scale_cuda`
    /// scaler can't reinit when stream parameters shift at the
    /// placeholder→real boundary (SAR, tbn, even sub-bitstream HEVC SPS
    /// differences trip it), surfacing as `auto_scaler reinit -38
    /// ENOSYS`. Software decode tolerates the boundary cleanly. Per-job
    /// flag rather than a global setting so the common (no-pad) case
    /// keeps the fast end-to-end CUDA path.
    pub software_input: bool,
}

/// Encode one (trip, tier, channel) output. Blocks until the encode
/// completes, polling `cancel` every 500ms; if cancelled, kills any
/// in-flight ffmpeg child and deletes partial output before returning.
/// Returns `Ok(output_path)` on success.
///
/// Dispatches between two pipelines based on curve length:
/// - **Single segment** (fixed tiers, or variable tiers with no event
///   windows): one ffmpeg invocation feeding all source segments
///   through a `concat → scale → setpts` graph. Memory bounded by the
///   decoder's own queues (~2 GB).
/// - **Multi segment** (variable tiers with event windows): split into
///   three phases — stream-copy the sources into a temp single MP4,
///   encode each curve segment from that source as its own small
///   ffmpeg, then stream-copy the per-window outputs into the final
///   file. The per-process memory profile is bounded by a single-
///   stream pipeline regardless of how many windows the curve has —
///   the previous `split=N → trim → concat=N` graph buffered frames
///   on inactive concat inputs and pinned 12–36 GB per job.
pub fn encode_trip_channel(
    args: &EncodeArgs<'_>,
    cancel: &CancelFlag,
) -> Result<PathBuf, AppError> {
    if args.source_paths.is_empty() {
        return Err(AppError::Internal("no source segments for trip".into()));
    }

    preflight_hardware_input(args, cancel)?;

    if let Some(parent) = args.output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir_all(args.scratch_dir)
        .map_err(|e| AppError::Internal(format!("scratch dir create failed: {e}")))?;

    // Encode to a temp file inside the per-job scratch dir, then
    // atomically rename onto `output_path` on success. This way a
    // failed re-encode (corrupt source, ffmpeg crash, missing sibling,
    // cancel) never destroys the previous good output — the user
    // keeps the working timelapse until a replacement is ready. Both
    // paths live under `<archive>/Timelapses/` (scratch is the `.tmp/`
    // subtree), so the rename is in-filesystem and atomic.
    let tmp_output = args.scratch_dir.join("__output.mp4");
    if tmp_output.exists() {
        let _ = fs::remove_file(&tmp_output);
    }

    let tmp_args = EncodeArgs {
        prepared_sources: args.prepared_sources,
        ffmpeg_path: args.ffmpeg_path,
        vaapi_device: args.vaapi_device,
        decoder_device: args.decoder_device,
        processing: args.processing,
        filter_threads: args.filter_threads,
        source_paths: args.source_paths,
        output_path: &tmp_output,
        tier: args.tier,
        channel: args.channel,
        encoder: args.encoder,
        curve: args.curve,
        scratch_dir: args.scratch_dir,
        cpu_pool_threads: args.cpu_pool_threads,
        progress: args.progress.clone(),
        software_input: args.software_input,
    };

    let encode_result = if args.curve.len() <= 1 {
        encode_single_shot(&tmp_args, cancel)
    } else {
        encode_multi_window(&tmp_args, cancel)
    };

    match encode_result {
        Ok(_) => match fs::rename(&tmp_output, args.output_path) {
            Ok(()) => Ok(args.output_path.to_path_buf()),
            Err(e) => {
                let _ = fs::remove_file(&tmp_output);
                Err(AppError::Internal(format!(
                    "could not move encoded output into place: {e}"
                )))
            }
        },
        Err(e) => {
            let _ = fs::remove_file(&tmp_output);
            Err(e)
        }
    }
}

#[derive(Default)]
pub struct FallbackState {
    pub encoder_failed: std::sync::atomic::AtomicBool,
    pub processing_failed: std::sync::atomic::AtomicBool,
    hardware_jobs: std::sync::RwLock<()>,
}

fn with_processing_fallback(
    encoder: Encoder,
    preferred: ProcessingProfile,
    cancel: &CancelFlag,
    failed: &std::sync::atomic::AtomicBool,
    mut encode: impl FnMut(ProcessingProfile) -> Result<PathBuf, AppError>,
) -> Result<PathBuf, AppError> {
    // Failures belong to this source. Retain NVENC and GPU scaling before
    // falling back to software scaling when NVDEC rejects its parameters.
    let mut profiles = vec![preferred];
    if encoder == Encoder::HevcNvenc && preferred.decoder == Decoder::Cuda {
        profiles.push(ProcessingProfile::CUDA_UPLOAD);
    }
    if preferred != ProcessingProfile::SOFTWARE {
        profiles.push(ProcessingProfile::SOFTWARE);
    }
    let mut errors = Vec::new();
    for (index, profile) in profiles.iter().copied().enumerate() {
        match encode(profile) {
            Ok(path) => return Ok(path),
            Err(error) => {
                if cancel.load(Ordering::Relaxed) || super::storage::is_space_error(&error) {
                    return Err(error);
                }
                if profile != ProcessingProfile::SOFTWARE {
                    failed.store(true, Ordering::Relaxed);
                }
                let Some(next) = profiles.get(index + 1) else {
                    if errors.is_empty() {
                        return Err(error);
                    }
                    errors.push(error.to_string());
                    return Err(AppError::Internal(format!(
                        "Processing attempts failed: {}",
                        errors.join("; "),
                    )));
                };
                eprintln!(
                    "[timelapse] hardware processing failed; trying decoder={} scale={}: {error}",
                    next.decoder.as_str(),
                    encoder.scaler_label(*next),
                );
                errors.push(error.to_string());
            }
        }
    }
    unreachable!("at least the preferred profile is attempted")
}

/// A GPU may pass the small probe yet fail on real footage or session limits.
/// Retry that job once on CPU. The failure reduces later concurrency, but each
/// new job still gets a fresh hardware attempt with its own FFmpeg process.
pub fn encode_with_cpu_fallback(
    args: &EncodeArgs<'_>, cancel: &CancelFlag,
    state: &FallbackState,
) -> Result<(PathBuf, Encoder), AppError> {
    if let Some(source) = args.source_paths.first() {
        if let Ok(meta) = crate::metadata::mp4_probe::probe(Path::new(source)) {
            eprintln!(
                "[timelapse] input: tier={} channel={} codec={} size={}x{} fps={}/{}",
                args.tier.as_str(), args.channel.as_str(), meta.codec, meta.width, meta.height,
                meta.fps_num, meta.fps_den,
            );
        }
    }
    // After a failure, drain concurrent hardware work before the next attempt.
    let mut shared = Some(state.hardware_jobs.read().map_err(|_| {
        AppError::Internal("hardware job lock poisoned".into())
    })?);
    let backed_off = state.encoder_failed.load(Ordering::Relaxed)
        || state.processing_failed.load(Ordering::Relaxed);
    let _exclusive = if backed_off {
        shared.take();
        Some(state.hardware_jobs.write().map_err(|_| {
            AppError::Internal("hardware job lock poisoned".into())
        })?)
    } else {
        None
    };
    with_cpu_fallback(args.encoder, cancel, &state.encoder_failed, |encoder| {
        let retry_args = EncodeArgs {
            encoder,
            cpu_pool_threads: if args.encoder.is_hardware()
                && matches!(encoder, Encoder::LibX265) { Some(1) } else { args.cpu_pool_threads },
            ..args.clone()
        };
        let preferred = if (matches!(encoder, Encoder::LibX265) && state.encoder_failed.load(Ordering::Relaxed)) || args.software_input {
            ProcessingProfile::SOFTWARE
        } else { args.processing };
        with_processing_fallback(encoder, preferred, cancel, &state.processing_failed, |processing| {
            let attempt = EncodeArgs { processing, ..retry_args.clone() };
            eprintln!("[timelapse] processing: encoder={} decoder={} software-scale={} scaler={} filter-threads={}",
                encoder.as_str(), processing.decoder.as_str(), processing.software_scale, encoder.scaler_label(processing), args.filter_threads);
            encode_trip_channel(&attempt, cancel)
        })
    })
}

fn with_cpu_fallback(
    preferred: Encoder, cancel: &CancelFlag,
    gpu_failed: &std::sync::atomic::AtomicBool,
    mut encode: impl FnMut(Encoder) -> Result<PathBuf, AppError>,
) -> Result<(PathBuf, Encoder), AppError> {
    let encoder = preferred;
    match encode(encoder) {
        Ok(path) => Ok((path, encoder)),
        Err(error) if encoder.is_hardware() && !cancel.load(Ordering::Relaxed)
            && !super::storage::is_space_error(&error) => {
            gpu_failed.store(true, Ordering::Relaxed);
            eprintln!("[timelapse] GPU job failed; retrying once with CPU encoding: {error}");
            encode(Encoder::LibX265).map(|path| (path, Encoder::LibX265)).map_err(|cpu| {
                if cancel.load(Ordering::Relaxed) { cpu } else {
                    AppError::Internal(format!("GPU encoding failed: {error}; CPU retry failed: {cpu}"))
                }
            })
        }
        Err(error) => Err(error),
    }
}

/// Two-phase pipeline for single-segment curves: stream-copy the
/// input segments into a single MP4 via the concat demuxer, then
/// encode that single source with a one-input filter graph. This
/// replaces the older "N `-i` inputs through a `concat` filter"
/// approach, which allocated a separate NVDEC context per input —
/// observed ~200 MB of host RAM per `-hwaccel cuda` input, scaling
/// linearly with segment count and pushing a 200-segment trip to
/// 40 GB resident.
///
/// With one prepared source there's exactly one decoder context
/// regardless of how many segments the trip has. Stream-copy concat
/// also means phase 1 doesn't decode at all, so memory there is
/// trivial.
fn reporter(args: &EncodeArgs<'_>, phase: &'static str, total: f64) -> Option<Reporter> {
    args.progress.as_ref().map(|callback|
        Reporter::new(callback.clone(), phase, args.encoder.as_str(), total)
            .decoder(if phase == "encoding" && !args.software_input { args.processing.decoder.as_str() } else { "software" })
            .processing(args.encoder.scaler_label(if args.software_input { ProcessingProfile::SOFTWARE } else { args.processing }), args.filter_threads))
}

fn output_seconds(args: &EncodeArgs<'_>) -> f64 {
    args.curve.iter().map(|seg| (seg.concat_end - seg.concat_start).max(0.0) / seg.rate.max(1) as f64).sum()
}

fn source_seconds(args: &EncodeArgs<'_>) -> f64 {
    args.curve.last().map(|seg| seg.concat_end).unwrap_or(0.0)
}

fn encode_single_shot(args: &EncodeArgs<'_>, cancel: &CancelFlag) -> Result<PathBuf, AppError> {
    fs::create_dir_all(args.scratch_dir)
        .map_err(|e| AppError::Internal(format!("scratch dir create failed: {e}")))?;

    // Phase 1: source prep. Concat-demuxer + `-c copy` produces a
    // single MP4 holding every input segment back-to-back, with no
    // re-encode. Wolf Box recordings + matched-parameter black
    // placeholders share codec/resolution/fps/pix_fmt by construction,
    // so the demuxer accepts them without normalization.
    let source = prepared_input(args, cancel, "__single_source.mp4")?;
    let source_path = &source.path;

    // Phase 2: one ffmpeg, one input, one decoder context. Filter
    // is the same simple `scale + setpts` shape used for per-window
    // encodes in the multi-window path; the single-segment curve's
    // rate determines the speed factor.
    let rate = args.curve.first().map(|s| s.rate).unwrap_or(1);
    let profile = if args.software_input { ProcessingProfile::SOFTWARE } else { args.processing };
    let scale_filter = args.encoder.processing_filter(profile);
    let filter = speed_curve::compose_window_filter(scale_filter, rate);

    let mut cmd = ffmpeg_command(args.ffmpeg_path);
    apply_loglevel_flags(&mut cmd);
    apply_device_flags(&mut cmd, args.encoder, args.vaapi_device)?;

    apply_decode_flags_tuned(&mut cmd, args.encoder, args.decoder_device.or(args.vaapi_device), profile, args.filter_threads);

    cmd.arg("-i")
        .arg(&source_path)
        .arg("-filter_complex")
        .arg(&filter)
        .arg("-map")
        .arg("[out]")
        .arg("-an");

    apply_processing_encoder_flags(&mut cmd, args.encoder, args.cpu_pool_threads, profile);

    cmd.arg(args.output_path);

    let result = run_ffmpeg_with_cancel(cmd, cancel, reporter(args, "encoding", output_seconds(args)));

    match result {
        Ok(()) => Ok(args.output_path.to_path_buf()),
        Err(e) => {
            if args.output_path.exists() {
                let _ = fs::remove_file(args.output_path);
            }
            Err(e)
        }
    }
}

/// Three-phase pipeline that fans the per-window encodes out into
/// independent ffmpeg invocations instead of a single big filter
/// graph. Trades a few extra spawns for a per-process memory profile
/// that's bounded by a single decoder pipeline (~1–2 GB) instead of
/// the `split=N` fan-out's `~N × frame_buffer` cost.
fn encode_multi_window(args: &EncodeArgs<'_>, cancel: &CancelFlag) -> Result<PathBuf, AppError> {
    fs::create_dir_all(args.scratch_dir).map_err(|e| {
        AppError::Internal(format!("scratch dir create failed: {e}"))
    })?;

    let source = prepared_input(args, cancel, "__multi_source.mp4")?;
    let source_path = &source.path;

    // Probe the prepared source's real duration. The curve is derived
    // from front-segment durations; if a channel's real footage is even
    // slightly shorter (clock skew, or a stub sibling that slipped past
    // the coverage check), a tail window could seek at/after EOF, decode
    // zero frames, and the CUDA filter never inits → NVENC fails to open
    // ("hw_frames_ctx must be set" / -22). Clamp every window's seek+len
    // to the real source so that can never happen. Probe failure → no
    // clamp (treat as unbounded; preserves prior behavior).
    let source_dur = crate::metadata::mp4_probe::probe(&source_path)
        .map(|m| m.duration_s)
        .unwrap_or(f64::INFINITY);

    // Phase 2: per-window encode. Each ffmpeg consumes the prepared
    // source with a fast input seek, scales, applies the segment's
    // rate, and writes a small MP4. Sequential within the job so we
    // don't undo the memory savings by running them in parallel.
    let mut window_paths: Vec<PathBuf> = Vec::with_capacity(args.curve.len());
    let mut window_err: Option<AppError> = None;
    let report = reporter(args, "encoding", output_seconds(args));
    let mut output_offset = 0.0;
    for (i, seg) in args.curve.iter().enumerate() {
        let mut duration = (seg.concat_end - seg.concat_start).max(0.0);
        // Skip a window that starts at/after the real source end, and
        // truncate one that straddles it — either way no zero-frame seek.
        if seg.concat_start >= source_dur {
            eprintln!(
                "[timelapse] skipping window {i} at {:.3}s — past source end {:.3}s",
                seg.concat_start, source_dur
            );
            continue;
        }
        if seg.concat_start + duration > source_dur {
            duration = source_dur - seg.concat_start;
        }
        if duration <= 0.0 {
            // build_curve drops zero-width segments today, but if a
            // future change leaks one through, skipping it here keeps
            // the pipeline robust rather than failing the whole job.
            continue;
        }
        let window_path = args.scratch_dir.join(format!("__multi_window_{i}.mp4"));
        match encode_window(
            &source_path,
            seg.concat_start,
            duration,
            seg.rate,
            args.encoder,
            args.software_input,
            &window_path,
            args.ffmpeg_path,
            args.vaapi_device,
            args.decoder_device,
            args.processing,
            args.filter_threads,
            args.cpu_pool_threads,
            cancel,
            report.as_ref().map(|report| report.offset(output_offset)),
        ) {
            Ok(()) => {
                window_paths.push(window_path);
                output_offset += duration / seg.rate.max(1) as f64;
            }
            Err(e) => {
                window_err = Some(e);
                break;
            }
        }
    }

    // A shared source remains available to other tiers until the trip ends.

    if let Some(e) = window_err {
        for w in &window_paths {
            let _ = fs::remove_file(w);
        }
        return Err(e);
    }

    if window_paths.is_empty() {
        return Err(AppError::Internal(
            "multi-window encode produced no segments — curve had no usable spans".into(),
        ));
    }

    // Phase 3: stream-copy concat the per-window outputs into the
    // final file. No re-encode, no decode — purely muxing.
    let result = concat_window_outputs(
        &window_paths,
        args.output_path,
        args.ffmpeg_path,
        cancel,
        reporter(args, "finalizing", output_offset),
    );
    for w in &window_paths {
        let _ = fs::remove_file(w);
    }
    match result {
        Ok(()) => Ok(args.output_path.to_path_buf()),
        Err(e) => {
            if args.output_path.exists() {
                let _ = fs::remove_file(args.output_path);
            }
            Err(e)
        }
    }
}

fn prepared_input(
    args: &EncodeArgs<'_>, cancel: &CancelFlag, name: &str,
) -> Result<super::prepared_source::PrivateSource, AppError> {
    let prepare = |path: &Path| prepare_concat_source(
        args.source_paths, path, args.ffmpeg_path, cancel,
        reporter(args, "preparing", source_seconds(args)),
    );
    if let Some(cache) = args.prepared_sources {
        return Ok(super::prepared_source::PrivateSource {
            path: cache.acquire(args.source_paths, cancel, prepare)?, remove: false,
        });
    }
    let source = super::prepared_source::PrivateSource {
        path: args.scratch_dir.join(name), remove: true,
    };
    prepare(&source.path)?;
    Ok(source)
}

/// Phase 1 of the multi-window pipeline: stream-copy the input
/// segments into a single MP4 via the concat demuxer. No re-encode
/// — ffmpeg runs in pure mux mode so memory and CPU are trivial.
/// Output is the same total bitrate as the inputs combined.
pub(super) fn prepare_concat_source(
    sources: &[String],
    output: &Path,
    ffmpeg_path: &str,
    cancel: &CancelFlag,
    progress: Option<Reporter>,
) -> Result<(), AppError> {
    output.parent().ok_or_else(|| {
        AppError::Internal("multi-window source output has no parent dir".into())
    })?;
    let list_path = output.with_extension("concat.txt");
    write_concat_list(sources, &list_path)?;

    let mut cmd = ffmpeg_command(ffmpeg_path);
    apply_loglevel_flags(&mut cmd);
    cmd.arg("-f")
        .arg("concat")
        .arg("-safe")
        .arg("0")
        .arg("-i")
        .arg(&list_path)
        .arg("-c")
        .arg("copy")
        .arg("-an")
        .arg(output);

    let result = run_ffmpeg_with_cancel(cmd, cancel, progress);
    let _ = fs::remove_file(&list_path);
    result
}

/// Phase 2 of the multi-window pipeline: encode one curve segment as
/// its own MP4. Single input (the prepared source), single-stream
/// filter graph (`scale + setpts`), one ffmpeg per call. Uses keyframe-
/// aligned input seek (`-ss` before `-i`) for speed; HEVC GOP boundary
/// alignment of ~1 s at the segment start is acceptable because the
/// player uses the persisted curve metadata for time mapping, not
/// frame-accurate window edges.
#[allow(clippy::too_many_arguments)]
fn encode_window(
    source: &Path,
    window_start_s: f64,
    window_duration_s: f64,
    rate: u32,
    encoder: Encoder,
    software_input: bool,
    output: &Path,
    ffmpeg_path: &str,
    vaapi_device: Option<&str>,
    decoder_device: Option<&str>,
    processing: ProcessingProfile,
    filter_threads: usize,
    cpu_pool_threads: Option<usize>,
    cancel: &CancelFlag,
    progress: Option<Reporter>,
) -> Result<(), AppError> {
    if output.exists() {
        let _ = fs::remove_file(output);
    }

    let profile = if software_input { ProcessingProfile::SOFTWARE } else { processing };
    let scale_filter = encoder.processing_filter(profile);
    let filter = speed_curve::compose_window_filter(scale_filter, rate);

    let mut cmd = ffmpeg_command(ffmpeg_path);
    apply_loglevel_flags(&mut cmd);
    apply_device_flags(&mut cmd, encoder, vaapi_device)?;

    apply_decode_flags_tuned(&mut cmd, encoder, decoder_device.or(vaapi_device), profile, filter_threads);

    cmd.arg("-ss")
        .arg(format!("{window_start_s:.3}"))
        .arg("-t")
        .arg(format!("{window_duration_s:.3}"))
        .arg("-i")
        .arg(source)
        .arg("-filter_complex")
        .arg(&filter)
        .arg("-map")
        .arg("[out]")
        .arg("-an");

    apply_processing_encoder_flags(&mut cmd, encoder, cpu_pool_threads, profile);

    cmd.arg(output);

    match run_ffmpeg_with_cancel(cmd, cancel, progress) {
        Ok(()) => Ok(()),
        Err(e) => {
            if output.exists() {
                let _ = fs::remove_file(output);
            }
            Err(e)
        }
    }
}

/// Phase 3 of the multi-window pipeline: stream-copy concat the
/// per-window outputs into the final MP4. No re-encode — purely a
/// muxer pass. The concat-demuxer issue noted in the module-level
/// docs (it can't survive parameter changes mid-stream when feeding
/// NVDEC) doesn't apply here: stream copy bypasses the decoder
/// entirely, and all per-window outputs were produced by the same
/// encoder with identical parameters one moment apart.
fn concat_window_outputs(
    windows: &[PathBuf],
    output: &Path,
    ffmpeg_path: &str,
    cancel: &CancelFlag,
    progress: Option<Reporter>,
) -> Result<(), AppError> {
    let parent = output.parent().ok_or_else(|| {
        AppError::Internal("multi-window concat output has no parent dir".into())
    })?;
    let list_path = parent.join("__multi_windows_list.txt");
    let strs: Vec<String> = windows
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    write_concat_list(&strs, &list_path)?;

    let mut cmd = ffmpeg_command(ffmpeg_path);
    apply_loglevel_flags(&mut cmd);
    cmd.arg("-f")
        .arg("concat")
        .arg("-safe")
        .arg("0")
        .arg("-i")
        .arg(&list_path)
        .arg("-c")
        .arg("copy")
        .arg("-an")
        .arg(output);

    let result = run_ffmpeg_with_cancel(cmd, cancel, progress);
    let _ = fs::remove_file(&list_path);
    result
}

/// Write a concat-demuxer list file. Paths are wrapped in single
/// quotes; embedded apostrophes are escaped per the demuxer's rules
/// (close quote, backslash-quote, reopen). Backslashes are left as
/// path separators on Windows — the demuxer treats them literally,
/// not as escape characters.
fn write_concat_list(paths: &[String], list_path: &Path) -> Result<(), AppError> {
    let mut content = String::new();
    for p in paths {
        content.push_str("file '");
        content.push_str(&p.replace('\'', "'\\''"));
        content.push_str("'\n");
    }
    fs::write(list_path, content)
        .map_err(|e| AppError::Internal(format!("failed to write concat list: {e}")))
}

/// Apply the universal ffmpeg quiet-mode flags to a Command. Used by
/// every spawn site so we don't emit progress noise that the worker's
/// stderr drain would just have to throw away.
fn apply_loglevel_flags(cmd: &mut Command) {
    cmd.arg("-y")
        .arg("-hide_banner")
        .arg("-nostats")
        .arg("-loglevel")
        .arg("error");
}

fn apply_processing_encoder_flags(cmd: &mut Command, encoder: Encoder, cpu_threads: Option<usize>, profile: ProcessingProfile) {
    apply_encoder_flags(cmd, encoder, cpu_threads);
    if !profile.software_scale {
        if let Some(scale) = profile.gpu_scale {
            cmd.args(["-pix_fmt", match scale { GpuScale::D3d11 => "d3d11", GpuScale::Amf => "amf", GpuScale::Qsv => "qsv" }]);
        }
    }
}

/// Apply the encoder-specific output args (codec, preset, quality).
/// Shared across the single-shot and per-window paths so the two
/// produce byte-identical encodes when fed equivalent input.
///
/// `-tag:v hvc1` is force-set on every HEVC output regardless of
/// encoder. ffmpeg's mp4 muxer defaults to writing `hev1` for libx265
/// output, but Safari / WKWebView (macOS) and parts of WebView2's
/// media path reject `hev1`-tagged HEVC and play only `hvc1`. The two
/// tags describe identical bitstreams (the parameter sets just live
/// inline vs. in the sample description); forcing `hvc1` costs
/// nothing and unlocks playback on the OS-level decoders the app
/// relies on.
fn apply_encoder_flags(cmd: &mut Command, encoder: Encoder, cpu_pool_threads: Option<usize>) {
    match encoder {
        Encoder::HevcNvenc => {
            cmd.arg("-c:v")
                .arg("hevc_nvenc")
                .arg("-preset")
                .arg("p5")
                .arg("-cq")
                .arg("26");
        }
        Encoder::HevcAmf => {
            cmd.args(["-c:v", "hevc_amf", "-usage", "transcoding", "-quality", "balanced",
                "-rc", "cqp", "-qp_i", "26", "-qp_p", "26", "-pix_fmt", "nv12"]);
        }
        Encoder::HevcVaapi => {
            cmd.args(["-c:v", "hevc_vaapi", "-qp", "26", "-async_depth", "1"]);
        }
        Encoder::HevcQsv => {
            // Software decode/scale is intentional for this first Windows
            // route; the encoder requires NV12 instead of planar yuv420p.
            cmd.args(["-c:v", "hevc_qsv", "-preset", "medium",
                "-global_quality", "26", "-pix_fmt", "nv12"]);
        }
        Encoder::LibX265 => {
            // x265's `pools=N` sizes the encoder's internal worker
            // pool. Without it, every ffmpeg spawns x265 with all-cores;
            // when the supervisor runs N parallel encodes the combined
            // thread count is N× the host's core count and the OS
            // scheduler thrashes. `pools=N` keeps each encode's slice
            // proportional. `cpu_pool_threads = None` (single-job
            // runs) lets x265 pick its own pool size unchanged.
            let mut x265_params = String::from("log-level=error");
            if let Some(threads) = cpu_pool_threads {
                if threads >= 1 {
                    x265_params.push_str(&format!(":pools={threads}"));
                }
            }
            cmd.arg("-c:v")
                .arg("libx265")
                .arg("-crf")
                .arg("26")
                .arg("-preset")
                .arg("medium")
                .arg("-x265-params")
                .arg(&x265_params);
        }
    }
    cmd.arg("-tag:v").arg("hvc1");
}

/// Spawn `cmd`, drain its stderr to a bounded tail, and poll `cancel`
/// every 500 ms until the child exits or the user aborts. On clean
/// exit returns `Ok(())`. On cancel returns
/// `Err(AppError::Internal("cancelled"))` — the literal string is
/// matched by the worker to distinguish cancel from a real failure.
/// On non-zero exit returns bounded stderr context and its tail.
///
/// The child's stdout is wired to /dev/null and stderr is piped into
/// a `drain_to_tail` reader thread; this caps captured stderr at
/// 64 KB regardless of how chatty the child gets, which is the fix
/// for the parent-process OOM that hit when CUDA exhaustion made
/// ffmpeg emit one error line per frame.
fn run_ffmpeg_with_cancel(cmd: Command, cancel: &CancelFlag, progress: Option<Reporter>) -> Result<(), AppError> {
    run_ffmpeg_with_deadline(cmd, cancel, None, progress)
}

fn run_ffmpeg_with_deadline(cmd: Command, cancel: &CancelFlag, timeout: Option<Duration>, progress: Option<Reporter>) -> Result<(), AppError> {
    run_ffmpeg_capture(cmd, cancel, timeout, progress).map(|_| ())
}

fn run_ffmpeg_capture(
    cmd: Command, cancel: &CancelFlag, timeout: Option<Duration>, progress: Option<Reporter>,
) -> Result<Vec<u8>, AppError> {
    run_ffmpeg_capture_poll(cmd, cancel, timeout, progress, Duration::from_millis(500))
}

fn run_ffmpeg_capture_poll(
    mut cmd: Command, cancel: &CancelFlag, timeout: Option<Duration>, progress: Option<Reporter>, poll: Duration,
) -> Result<Vec<u8>, AppError> {
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    if progress.is_some() {
        cmd.args(["-progress", "pipe:1"]);
        cmd.stdout(Stdio::piped());
    }
    let started = Instant::now();

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Internal(format!("failed to spawn ffmpeg: {e}")))?;

    const STDERR_TAIL_BYTES: usize = 64 * 1024;
    let stderr_handle = child
        .stderr
        .take()
        .map(|s| thread::spawn(move || drain_to_tail(s, STDERR_TAIL_BYTES)));
    let progress_handle = progress.and_then(|report| child.stdout.take()
        .map(|stdout| thread::spawn(move || report.read(stdout))));

    // Poll for exit or cancel. 500ms is a compromise between cancel
    // responsiveness and CPU wakeups — the worker-level progress
    // events already throttle at 250ms, so sub-second cancel is
    // plenty responsive for the user.
    let (cancelled, timed_out) = loop {
        let timed_out = timeout.is_some_and(|limit| started.elapsed() >= limit);
        if cancel.load(Ordering::Relaxed) || timed_out {
            let _ = child.kill();
            let _ = child.wait();
            break (true, timed_out);
        }
        match child.try_wait() {
            Ok(Some(_status)) => break (false, false),
            Ok(None) => thread::sleep(poll),
            Err(e) => {
                return Err(AppError::Internal(format!(
                    "error waiting on ffmpeg: {e}"
                )));
            }
        }
    };

    let exit_status = child
        .wait()
        .map_err(|e| AppError::Internal(format!("ffmpeg wait failed: {e}")))?;

    let stderr_tail = stderr_handle
        .map(|h| h.join().unwrap_or_default())
        .unwrap_or_default();
    if let Some(handle) = progress_handle { let _ = handle.join(); }

    if timed_out {
        return Err(AppError::Internal(format!("FFmpeg capability test timed out after {} seconds", timeout.map(|limit| limit.as_secs()).unwrap_or(0))));
    }

    if cancelled {
        return Err(AppError::Internal("cancelled".into()));
    }

    if !exit_status.success() {
        let stderr = String::from_utf8_lossy(&stderr_tail);
        let tail = summarize_ffmpeg_error(&stderr);
        return Err(AppError::Internal(format!(
            "ffmpeg exited with {exit_status}: {tail}"
        )));
    }

    Ok(stderr_tail)
}

/// Read a child's stderr to EOF while keeping only the last
/// `max_bytes` of output in memory. Reads in 4 KB chunks; whenever the
/// buffer grows past 2× the cap, it drains the front half. The
/// amortized cost is O(total bytes read) and the steady-state memory
/// footprint is `2 * max_bytes` regardless of how chatty the child is.
fn drain_to_tail<R: std::io::Read>(mut reader: R, max_bytes: usize) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::with_capacity(max_bytes.saturating_mul(2));
    let high_water = max_bytes.saturating_mul(2).max(8192);
    let mut chunk = [0u8; 4096];
    let mut fragment = Vec::new();
    let mut last_format = None;
    loop {
        match reader.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                // Preserve decoder-selection evidence independently of verbose
                // per-frame logs; retain only the last short format token.
                fragment.extend_from_slice(&chunk[..n]);
                if let Some(format) = decoder_format(&String::from_utf8_lossy(&fragment)) {
                    last_format = Some(format.to_owned());
                }
                if fragment.len() > 256 { fragment.drain(..fragment.len() - 256); }
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > high_water {
                    let drop = buf.len() - max_bytes;
                    buf.drain(..drop);
                }
            }
        }
    }
    if buf.len() > max_bytes {
        let drop = buf.len() - max_bytes;
        buf.drain(..drop);
    }
    if let Some(format) = last_format {
        let mut header = format!("Format {format} chosen by get_format().\n").into_bytes();
        if header.len() <= max_bytes {
            let budget = max_bytes - header.len();
            if buf.len() > budget { buf.drain(..buf.len() - budget); }
            header.extend(buf);
            return header;
        }
    }
    buf
}

fn summarize_ffmpeg_error(log: &str) -> String {
    let tail = tail_lines(log, 32);
    let context = log
        .lines()
        .filter(|line| {
            line.contains("CUDA_ERROR")
                || line.contains("Failed setup for format")
                || (line.contains("Stream #") && line.contains("Video:"))
        })
        .filter(|line| !tail.contains(*line))
        .take(8)
        .collect::<Vec<_>>()
        .join(" | ");
    if context.is_empty() {
        tail
    } else {
        format!("{context} | {tail}")
    }
}

fn tail_lines(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_full_does_not_retry_the_same_write_with_other_hardware() {
        let cancel = super::super::worker::new_cancel_flag();
        let failed = std::sync::atomic::AtomicBool::new(false);
        let mut attempts = 0;
        let result = with_cpu_fallback(Encoder::HevcNvenc, &cancel, &failed, |_| {
            attempts += 1;
            Err(AppError::StorageFull("synthetic capacity failure".into()))
        });
        assert!(result.is_err());
        assert_eq!(attempts, 1);
        assert!(!failed.load(Ordering::Relaxed));
    }

    #[test]
    fn native_windows_scaling_keeps_device_frames_and_overrides_encoder_format() {
        for (scale, encoder, format, filter) in [
            (GpuScale::D3d11, Encoder::HevcAmf, "d3d11", "scale_d3d11=width=1920"),
            (GpuScale::Amf, Encoder::HevcAmf, "amf", "vpp_amf=w=1920"),
            (GpuScale::Qsv, Encoder::HevcQsv, "qsv", "scale_qsv=w=1920"),
        ] {
            let profile = ProcessingProfile { decoder: Decoder::D3d11, software_scale: false, gpu_scale: Some(scale) };
            let command = processing_probe_command("ffmpeg", encoder, None, None, profile, Path::new("source.mp4"), false).unwrap();
            let args: Vec<_> = command.get_args().map(|a|a.to_string_lossy().into_owned()).collect();
            assert!(args.windows(2).any(|p|p==["-hwaccel_output_format","d3d11"]));
            let pixel_formats: Vec<_> = args.windows(2).filter(|p|p[0]=="-pix_fmt").map(|p|p[1].as_str()).collect();
            assert_eq!(pixel_formats.last().copied(), Some(format));
            let graph = &args[args.iter().position(|a|a=="-filter_complex").unwrap()+1];
            assert!(graph.contains(filter));assert!(!graph.contains("hwdownload"));
        }
    }

    #[test]
    fn probe_exercises_resize_timelapse_and_finite_surface_reuse() {
        let profile = ProcessingProfile { decoder: Decoder::Vaapi, software_scale: false, gpu_scale: None };
        let (_, pipeline) = hardware_probe_commands("ffmpeg", Encoder::HevcVaapi,
            Some("/dev/dri/renderD128"), None, profile, Path::new("probe.mp4")).unwrap();
        let args = pipeline.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert!(args.windows(2).any(|p| p == ["-stream_loop", "7"]));
        assert!(args.windows(2).any(|p| p == ["-fps_mode", "cfr"]));
        let filter = args.windows(2).find(|p| p[0] == "-filter_complex").unwrap()[1].clone();
        assert!(filter.contains("scale_vaapi=1280:-2"));
        assert!(filter.contains("extra_hw_frames=16") && filter.contains("setpts=PTS/8"));
        assert!(args.windows(2).any(|p| p == ["-async_depth", "1"]));
        let input = args.iter().position(|p| p == "-i").unwrap();
        assert!(args[..input].windows(2).any(|p| p == ["-threads:v", "1"]));
        assert!(args[..input].windows(2).any(|p| p == ["-extra_hw_frames", "8"]));
    }

    #[test]
    fn real_input_preflight_is_bounded_and_uses_production_scale() {
        let command = processing_probe_command("ffmpeg", Encoder::HevcAmf, None, None,
            ProcessingProfile { decoder: Decoder::D3d11, software_scale: true, gpu_scale: None }, Path::new("real source.mp4"), false).unwrap();
        let args = command.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert!(args.windows(2).any(|p| p == ["-t", "8"]));
        assert!(args.windows(2).any(|p| p == ["-i", "real source.mp4"]));
        assert!(!args.iter().any(|p| p == "-stream_loop"));
        assert!(args.iter().any(|p| p.contains("scale=1920:-2")));
        assert_eq!(&args[args.len()-3..], &["-f", "null", "-"]);
    }

    #[test]
    fn failed_preflight_preserves_existing_output_and_does_not_prepare_source() {
        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("existing.mp4");
        fs::write(&output, b"accepted output").unwrap();
        let missing = dir.path().join("missing-ffmpeg");
        let sources = vec![dir.path().join("source.mp4").to_string_lossy().into_owned()];
        let scratch = dir.path().join("scratch");
        let args = EncodeArgs { prepared_sources: None, ffmpeg_path: missing.to_str().unwrap(), vaapi_device: Some("/dev/dri/renderD128"),
            decoder_device: None, filter_threads: 2, processing: ProcessingProfile { decoder: Decoder::Vaapi, software_scale: false, gpu_scale: None },
            source_paths: &sources, output_path: &output, tier: Tier::Tier8x, channel: Channel::Front,
            encoder: Encoder::HevcVaapi, curve: &[], scratch_dir: &scratch, cpu_pool_threads: Some(1),
            progress: None, software_input: false };
        let error = encode_trip_channel(&args, &crate::timelapse::worker::new_cancel_flag()).unwrap_err();
        assert!(error.to_string().contains("Real-input hardware preflight failed"));
        assert_eq!(fs::read(&output).unwrap(), b"accepted output");
        assert!(!scratch.exists());
        let upload = EncodeArgs {
            encoder: Encoder::HevcNvenc, processing: ProcessingProfile::CUDA_UPLOAD,
            vaapi_device: None, ..args.clone()
        };
        let error = encode_trip_channel(&upload, &crate::timelapse::worker::new_cancel_flag()).unwrap_err();
        assert!(error.to_string().contains("Real-input hardware preflight failed"));
        assert_eq!(fs::read(&output).unwrap(), b"accepted output");
        assert!(!scratch.exists());
        let cancelled = crate::timelapse::worker::new_cancel_flag();
        cancelled.store(true, Ordering::Relaxed);
        let error = encode_trip_channel(&args, &cancelled).unwrap_err();
        assert!(matches!(error, AppError::Internal(ref message) if message == "cancelled"));
        assert_eq!(fs::read(&output).unwrap(), b"accepted output");
    }

    #[test]
    fn bounded_logs_retain_last_decoder_evidence_even_after_verbose_frame_output() {
        let mut log = "x".repeat(4090);
        log.push_str("\nFormat vaapi chosen by get_format().\n");
        log.push_str(&"frame debug detail\n".repeat(10000));
        let captured = drain_to_tail(log.as_bytes(), 65536);
        assert!(captured.len() <= 65536);
        assert!(decoder_verified(&String::from_utf8_lossy(&captured), Decoder::Vaapi));
        log.push_str("Format yuv420p chosen by get_format().\n");
        log.push_str(&"more details\n".repeat(10000));
        let captured = drain_to_tail(log.as_bytes(), 65536);
        assert!(captured.len() <= 65536);
        assert!(!decoder_verified(&String::from_utf8_lossy(&captured), Decoder::Vaapi));
    }

    #[test]
    fn all_gpu_probes_use_finite_full_hd_input_and_drain_to_eof() {
        for (encoder, device) in [(Encoder::HevcAmf, None), (Encoder::HevcNvenc, None),
            (Encoder::HevcQsv, None), (Encoder::HevcVaapi, Some("/dev/dri/renderD129"))] {
            let (encode, pipeline) = hardware_probe_commands("ffmpeg", encoder, device, device, ProcessingProfile::SOFTWARE, Path::new("probe.mp4")).unwrap();
            let args = |command: &Command| command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect::<Vec<_>>();
            let source = args(&encode);
            assert!(source.windows(2).any(|pair| pair == ["-i", "color=size=1920x1080:rate=30:duration=1"]));
            assert_eq!(source.last().unwrap(), "probe.mp4");
            let process = args(&pipeline);
            assert!(process.windows(2).any(|pair| pair == ["-i", "probe.mp4"]));
            for command in [&source, &process] {
                assert!(!command.iter().any(|arg| arg == "-frames:v"));
                assert!(command.windows(2).any(|pair| pair == ["-c:v", encoder.as_str()]));
                if matches!(encoder, Encoder::HevcVaapi) {
                    assert!(command.windows(2).any(|pair| pair == ["-init_hw_device", "vaapi=tripviewer_vaapi:/dev/dri/renderD129"]));
                }
            }
            assert!(source.iter().any(|arg| arg.starts_with("format=nv12")));
            assert_eq!(&process[process.len()-3..], &["-f", "null", "-"]);
        }
        let mut production = ffmpeg_command("ffmpeg");
        apply_encoder_flags(&mut production, Encoder::HevcAmf, None);
        let args = production.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert!(args.windows(2).any(|pair| pair == ["-pix_fmt", "nv12"]));
    }

    #[test]
    fn processing_failure_does_not_disable_next_jobs_hardware() {
        let cancel = crate::timelapse::worker::new_cancel_flag();
        let failed = std::sync::atomic::AtomicBool::new(false);
        let preferred = ProcessingProfile { decoder: Decoder::Vaapi, software_scale: false, gpu_scale: None };
        let mut calls = Vec::new();
        let result = with_processing_fallback(Encoder::HevcVaapi, preferred, &cancel, &failed, |profile| {
            calls.push(profile);
            if profile == preferred { Err(AppError::Internal("unsupported source profile".into())) }
            else { Ok(PathBuf::from("output.mp4")) }
        });
        assert!(result.is_ok());
        assert_eq!(calls, vec![preferred, ProcessingProfile::SOFTWARE]);
        let later = with_processing_fallback(Encoder::HevcVaapi, preferred, &cancel, &failed, |profile| {
            assert_eq!(profile, preferred);
            Ok(PathBuf::from("later.mp4"))
        });
        assert!(later.is_ok());
    }

    #[test]
    fn processing_cancellation_does_not_retry_and_failures_preserve_diagnostics() {
        let cancel = crate::timelapse::worker::new_cancel_flag();
        let failed = std::sync::atomic::AtomicBool::new(false);
        let profile = ProcessingProfile { decoder: Decoder::D3d11, software_scale: true, gpu_scale: None };
        let mut calls = 0;
        let result = with_processing_fallback(Encoder::HevcAmf, profile, &cancel, &failed, |_| {
            calls += 1;
            cancel.store(true, Ordering::Relaxed);
            Err(AppError::Internal("cancelled".into()))
        });
        assert!(result.is_err());
        assert_eq!(calls, 1);
        assert!(!failed.load(Ordering::Relaxed));
        cancel.store(false, Ordering::Relaxed);
        let result = with_processing_fallback(Encoder::HevcAmf, profile, &cancel, &failed, |p| {
            Err(AppError::Internal(if p == profile { "decoder failed" } else { "encoder failed" }.into()))
        });
        let message = result.unwrap_err().to_string();
        assert!(message.contains("decoder failed") && message.contains("encoder failed"));
    }

    #[test]
    fn processing_profiles_follow_available_apis_not_models() {
        let linux = processing_profiles(Encoder::HevcVaapi, "vaapi", false, true, false);
        assert_eq!(linux[0], ProcessingProfile { decoder: Decoder::Vaapi, software_scale: false, gpu_scale: None });
        assert_eq!(*linux.last().unwrap(), ProcessingProfile::SOFTWARE);
        let windows = processing_profiles(Encoder::HevcAmf, "d3d11va", true, false, false);
        assert_eq!(windows[0], ProcessingProfile { decoder: Decoder::D3d11, software_scale: true, gpu_scale: None });
        assert_eq!(processing_profiles(Encoder::LibX265, "", true, false, false), vec![ProcessingProfile::SOFTWARE]);
    }

    #[test]
    fn decoder_verification_rejects_silent_software_fallback() {
        assert!(decoder_verified("[hevc] Format vaapi chosen by get_format().", Decoder::Vaapi));
        assert!(decoder_verified("[hevc] Format d3d11 chosen by get_format().", Decoder::D3d11));
        assert!(!decoder_verified("[hevc] Format vaapi chosen by get_format().\n[hevc] Format yuv420p chosen by get_format().", Decoder::Vaapi));
        assert!(!decoder_verified("VAAPI compiled in", Decoder::Vaapi));
    }

    #[test]
    fn host_processing_keeps_native_hardware_download_format() {
        for (encoder, decoder, device) in [(Encoder::HevcAmf, Decoder::D3d11, None),
            (Encoder::HevcVaapi, Decoder::Vaapi, Some("/dev/dri/renderD128"))] {
            let (_, command) = hardware_probe_commands("ffmpeg", encoder, device, device,
                ProcessingProfile { decoder, software_scale: true, gpu_scale: None }, Path::new("probe.mp4")).unwrap();
            let args = command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect::<Vec<_>>();
            assert!(args.iter().any(|arg| arg == "-hwaccel"));
            assert!(!args.iter().any(|arg| arg == "-hwaccel_output_format" || arg.contains("hwdownload")));
        }
    }

    #[test]
    fn processing_fallback_commands_keep_gpu_encode_and_use_host_processing() {
        for (encoder, device) in [(Encoder::HevcNvenc, None),
            (Encoder::HevcVaapi, Some("/dev/dri/renderD129"))] {
            let (_, pipeline) = hardware_probe_commands("ffmpeg", encoder, device, device, ProcessingProfile::SOFTWARE, Path::new("probe.mp4")).unwrap();
            let args = pipeline.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect::<Vec<_>>();
            assert!(!args.iter().any(|arg| arg.contains("cuda") || arg.contains("scale_vaapi") || arg == "libx265"));
            assert!(args.windows(2).any(|pair| pair == ["-c:v", encoder.as_str()]));
            assert!(args.iter().any(|arg| arg.contains("scale=1280:-2")));
            if matches!(encoder, Encoder::HevcVaapi) {
                assert!(args.iter().any(|arg| arg.contains("format=nv12,hwupload")));
            }
        }
    }

    #[test]
    fn windows_selects_verified_qsv_after_nvenc_and_amf_fail() {
        let mut calls = Vec::new();
        let caps = verified_gpu_choices("hevc_nvenc hevc_amf hevc_qsv hevc_vaapi", &[], true, |encoder, _| {
            calls.push(encoder.as_str());
            matches!(encoder, Encoder::HevcQsv)
        });
        assert_eq!(calls, vec!["hevc_nvenc", "hevc_amf", "hevc_qsv"]);
        assert!(caps.qsv_hevc);
        assert!(matches!(Encoder::pick(&caps), Encoder::HevcQsv));
        let failed = verified_gpu_choices("hevc_qsv", &[], true, |_, _| false);
        assert!(matches!(Encoder::pick(&failed), Encoder::LibX265));
        let amf = verified_gpu_choices("hevc_amf hevc_qsv", &[], true, |encoder, _| {
            assert!(matches!(encoder, Encoder::HevcAmf)); true
        });
        assert!(matches!(Encoder::pick(&amf), Encoder::HevcAmf));
    }

    #[test]
    fn linux_retains_the_accepted_vaapi_route_without_trying_windows_qsv() {
        let nodes = vec!["/dev/dri/renderD128".into()];
        let caps = verified_gpu_choices("hevc_qsv hevc_vaapi", &nodes, false, |encoder, device| {
            assert!(matches!(encoder, Encoder::HevcVaapi));
            assert_eq!(device, Some("/dev/dri/renderD128")); true
        });
        assert!(!caps.qsv_hevc);
        assert!(matches!(Encoder::pick(&caps), Encoder::HevcVaapi));
    }

    #[test]
    fn qsv_uses_a_hardware_intel_device_and_nv12_without_cuda_or_cpu_codec_flags() {
        let mut command = ffmpeg_command("ffmpeg");
        apply_device_flags(&mut command, Encoder::HevcQsv, None).unwrap();
        apply_encoder_flags(&mut command, Encoder::HevcQsv, Some(1));
        let args: Vec<_> = command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
        assert_eq!(&args[..4], &["-init_hw_device", "d3d11va=tripviewer_intel:,vendor_id=0x8086",
            "-init_hw_device", "qsv=tripviewer_qsv@tripviewer_intel"]);
        assert!(args.windows(2).any(|pair| pair == ["-pix_fmt", "nv12"]));
        assert!(args.windows(2).any(|pair| pair == ["-global_quality", "26"]));
        assert!(!args.iter().any(|arg| arg.contains("cuda") || arg.contains("x265") || arg.contains("vaapi")));
        assert_eq!(Encoder::HevcQsv.scale_filter(), "scale");
        assert!(!Encoder::HevcQsv.needs_cuda_hwaccel());
    }

    #[test]
    fn amf_is_selected_only_after_a_successful_runtime_probe() {
        let mut calls = Vec::new();
        let caps = verified_gpu_choices("hevc_nvenc hevc_amf hevc_vaapi", &[], false, |encoder, _| {
            calls.push(encoder.as_str());
            matches!(encoder, Encoder::HevcAmf)
        });
        assert_eq!(calls, vec!["hevc_nvenc", "hevc_amf"]);
        assert!(matches!(Encoder::pick(&caps), Encoder::HevcAmf));
        assert!(!caps.nvenc_hevc);
        let mut calls = 0;
        let caps = verified_gpu_choices("hevc_nvenc hevc_amf", &[], true, |_, _| { calls += 1; true });
        assert!(matches!(Encoder::pick(&caps), Encoder::HevcNvenc));
        assert_eq!(calls, 1, "do not initialize unused GPU backends after NVENC succeeds");
    }

    #[test]
    fn vaapi_probes_multiple_devices_and_keeps_the_verified_device() {
        let nodes = vec!["/dev/dri/renderD128".into(), "/dev/dri/renderD129".into()];
        let mut tried = Vec::new();
        let caps = verified_gpu_choices("hevc_amf hevc_vaapi", &nodes, false, |encoder, device| {
            tried.push((encoder.as_str(), device.map(str::to_owned)));
            device == Some("/dev/dri/renderD129")
        });
        assert!(matches!(Encoder::pick(&caps), Encoder::HevcVaapi));
        assert_eq!(caps.vaapi_device.as_deref(), Some("/dev/dri/renderD129"));
        assert_eq!(tried.len(), 3);
    }

    #[test]
    fn compiled_encoder_names_without_working_hardware_never_advertise_gpu_support() {
        let caps = verified_gpu_choices("hevc_nvenc hevc_amf hevc_vaapi", &["/dev/dri/renderD128".into()], false, |_, _| false);
        assert!(matches!(Encoder::pick(&caps), Encoder::LibX265));
        let caps = verified_gpu_choices("not_hevc_amf", &[], true, |_, _| panic!("unlisted encoder probed"));
        assert!(matches!(Encoder::pick(&caps), Encoder::LibX265));
    }

    #[test]
    fn render_node_discovery_is_stable_bounded_and_ignores_unrelated_names() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["card0", "renderDX", "renderD", "renderD129", "renderD128"] {
            fs::write(dir.path().join(name), b"").unwrap();
        }
        let nodes = render_nodes_in(dir.path());
        assert_eq!(nodes.len(), 2);
        assert!(nodes[0].ends_with("renderD128"));
        assert!(nodes[1].ends_with("renderD129"));
        for i in 130..145 { fs::write(dir.path().join(format!("renderD{i}")), b"").unwrap(); }
        assert_eq!(render_nodes_in(dir.path()).len(), 8);
    }

    #[test]
    fn amd_commands_do_not_inherit_cuda_or_x265_options_and_vaapi_requires_a_device() {
        for encoder in [Encoder::HevcAmf, Encoder::HevcVaapi] {
            assert!(!encoder.needs_cuda_hwaccel());
            let mut command = ffmpeg_command("ffmpeg");
            apply_encoder_flags(&mut command, encoder, Some(1));
            let args: Vec<_> = command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect();
            assert!(args.iter().any(|arg| arg == encoder.as_str()));
            assert!(!args.iter().any(|arg| arg.contains("cuda") || arg == "-x265-params" || arg == "-preset"));
        }
        let mut command = ffmpeg_command("ffmpeg");
        assert!(apply_device_flags(&mut command, Encoder::HevcVaapi, None).is_err());
        apply_device_flags(&mut command, Encoder::HevcVaapi, Some("/dev/dri/renderD129")).unwrap();
        assert_eq!(command.get_args().last().unwrap(), "tripviewer_vaapi");
    }

    #[test]
    fn hardware_failures_retry_cpu_once_and_retry_hardware_on_next_job() {
        for preferred in [Encoder::HevcAmf, Encoder::HevcQsv, Encoder::HevcVaapi] {
            let cancel = crate::timelapse::worker::new_cancel_flag();
            let failed = std::sync::atomic::AtomicBool::new(false);
            let mut calls = Vec::new();
            let result = with_cpu_fallback(preferred, &cancel, &failed, |encoder| {
                calls.push(encoder.as_str());
                if encoder.is_hardware() { Err(AppError::Internal("device lost".into())) }
                else { Ok(PathBuf::from("output.mp4")) }
            }).unwrap();
            assert_eq!(calls, vec![preferred.as_str(), "libx265"]);
            assert!(matches!(result.1, Encoder::LibX265));
            with_cpu_fallback(preferred, &cancel, &failed, |encoder| {
                assert_eq!(encoder.as_str(), preferred.as_str()); Ok(PathBuf::from("next.mp4"))
            }).unwrap();
        }
    }

    #[test]
    fn encoder_picks_nvenc_when_available() {
        let caps = FfmpegCapabilities {
            version: "ffmpeg version 7.0".into(),
            nvenc_hevc: true, amf_hevc: false, qsv_hevc: false, vaapi_device: None, software_processing: false, decoder: Decoder::Software, decoder_device: None,
        };
        assert!(matches!(Encoder::pick(&caps), Encoder::HevcNvenc));
        let caps = FfmpegCapabilities {
            version: "ffmpeg version 7.0".into(),
            nvenc_hevc: false, amf_hevc: false, qsv_hevc: false, vaapi_device: None, software_processing: false, decoder: Decoder::Software, decoder_device: None,
        };
        assert!(matches!(Encoder::pick(&caps), Encoder::LibX265));
    }

    #[test]
    fn gpu_failure_retries_cpu_once_and_next_job_retries_gpu() {
        let cancel = crate::timelapse::worker::new_cancel_flag();
        let failed = std::sync::atomic::AtomicBool::new(false);
        let mut encoders = Vec::new();
        let result = with_cpu_fallback(Encoder::HevcNvenc, &cancel, &failed, |encoder| {
            encoders.push(encoder.as_str());
            if matches!(encoder, Encoder::HevcNvenc) { Err(AppError::Internal("NVENC session unavailable".into())) }
            else { Ok(PathBuf::from("output.mp4")) }
        }).unwrap();
        assert_eq!(encoders, vec!["hevc_nvenc", "libx265"]);
        assert!(matches!(result.1, Encoder::LibX265));
        with_cpu_fallback(Encoder::HevcNvenc, &cancel, &failed, |encoder| {
            assert!(matches!(encoder, Encoder::HevcNvenc));
            Ok(PathBuf::from("next.mp4"))
        }).unwrap();
    }

    #[test]
    fn cancellation_never_starts_cpu_retry() {
        for preferred in [Encoder::HevcNvenc, Encoder::HevcAmf, Encoder::HevcQsv, Encoder::HevcVaapi] {
        let cancel = crate::timelapse::worker::new_cancel_flag();
        let failed = std::sync::atomic::AtomicBool::new(false);
        let mut calls = 0;
        let result = with_cpu_fallback(preferred, &cancel, &failed, |_| {
            calls += 1;
            cancel.store(true, Ordering::Relaxed);
            Err(AppError::Internal("cancelled".into()))
        });
        assert!(result.unwrap_err().to_string().contains("cancelled"));
        assert_eq!(calls, 1);
        assert!(!failed.load(Ordering::Relaxed));
        }
    }

    #[test]
    fn failed_cpu_retry_keeps_both_diagnostics_and_stops() {
        let cancel = crate::timelapse::worker::new_cancel_flag();
        let failed = std::sync::atomic::AtomicBool::new(false);
        let mut calls = 0;
        let error = with_cpu_fallback(Encoder::HevcNvenc, &cancel, &failed, |encoder| {
            calls += 1;
            Err(AppError::Internal(encoder.as_str().into()))
        }).unwrap_err().to_string();
        assert_eq!(calls, 2);
        assert!(error.contains("hevc_nvenc") && error.contains("libx265"));
    }

    #[cfg(unix)]
    #[test]
    fn capability_probe_timeout_terminates_child() {
        let mut command = ffmpeg_command("sh");
        command.args(["-c", "exec sleep 5"]);
        let cancel = crate::timelapse::worker::new_cancel_flag();
        let started = Instant::now();
        let result = run_ffmpeg_with_deadline(command, &cancel, Some(Duration::from_millis(20)), None);
        assert!(result.unwrap_err().to_string().contains("timed out"));
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn nvdec_failure_keeps_cuda_scaling_and_nvenc_without_cpu_encode() {
        let cancel = crate::timelapse::worker::new_cancel_flag();
        let encoder_failed = std::sync::atomic::AtomicBool::new(false);
        let processing_failed = std::sync::atomic::AtomicBool::new(false);
        let preferred = ProcessingProfile {
            decoder: Decoder::Cuda,
            software_scale: false,
            gpu_scale: None,
        };
        let mut profiles = Vec::new();
        let mut encoders = Vec::new();
        let result = with_cpu_fallback(Encoder::HevcNvenc, &cancel, &encoder_failed, |encoder| {
            encoders.push(encoder);
            with_processing_fallback(encoder, preferred, &cancel, &processing_failed, |profile| {
                profiles.push(profile);
                if profile == preferred {
                    Err(AppError::Internal(
                        "cuvidCreateDecoder failed: CUDA_ERROR_INVALID_VALUE".into(),
                    ))
                } else {
                    assert_eq!(profile, ProcessingProfile::CUDA_UPLOAD);
                    Ok(PathBuf::from("output.mp4"))
                }
            })
        })
        .unwrap();
        assert_eq!(encoders, vec![Encoder::HevcNvenc]);
        assert_eq!(profiles, vec![preferred, ProcessingProfile::CUDA_UPLOAD]);
        assert_eq!(result.1, Encoder::HevcNvenc);
        assert!(processing_failed.load(Ordering::Relaxed));
        assert!(!encoder_failed.load(Ordering::Relaxed));
        with_processing_fallback(
            Encoder::HevcNvenc,
            preferred,
            &cancel,
            &processing_failed,
            |profile| {
                assert_eq!(
                    profile, preferred,
                    "a different channel may still support NVDEC"
                );
                Ok(PathBuf::from("next-channel.mp4"))
            },
        )
        .unwrap();
    }

    #[test]
    fn cuda_upload_failure_has_one_software_scale_retry_and_honors_cancel_and_space() {
        let preferred = ProcessingProfile {
            decoder: Decoder::Cuda,
            software_scale: false,
            gpu_scale: None,
        };
        for stop in ["none", "cancel", "space"] {
            let cancel = crate::timelapse::worker::new_cancel_flag();
            let failed = std::sync::atomic::AtomicBool::new(false);
            let mut profiles = Vec::new();
            let result = with_processing_fallback(
                Encoder::HevcNvenc,
                preferred,
                &cancel,
                &failed,
                |profile| {
                    profiles.push(profile);
                    if profile == preferred {
                        return Err(AppError::Internal("NVDEC rejected source".into()));
                    }
                    if profile == ProcessingProfile::CUDA_UPLOAD {
                        if stop == "cancel" {
                            cancel.store(true, Ordering::Relaxed);
                        }
                        return Err(AppError::Internal(
                            if stop == "space" {
                                "No space left on device"
                            } else {
                                "CUDA upload failed"
                            }
                            .into(),
                        ));
                    }
                    Ok(PathBuf::from("software-scale.mp4"))
                },
            );
            if stop == "none" {
                assert!(result.is_ok());
                assert_eq!(
                    profiles,
                    vec![
                        preferred,
                        ProcessingProfile::CUDA_UPLOAD,
                        ProcessingProfile::SOFTWARE
                    ]
                );
            } else {
                assert!(result.is_err());
                assert_eq!(profiles, vec![preferred, ProcessingProfile::CUDA_UPLOAD]);
            }
        }
    }

    #[test]
    fn cuda_upload_probe_requires_gpu_filters_but_no_hardware_decoder() {
        let profile = ProcessingProfile::CUDA_UPLOAD;
        let command = processing_probe_command(
            "ffmpeg",
            Encoder::HevcNvenc,
            None,
            None,
            profile,
            Path::new("real source.mp4"),
            false,
        )
        .unwrap();
        let args = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert!(!args
            .iter()
            .any(|arg| arg == "-hwaccel" || arg == "-hwaccel_output_format"));
        assert!(args.windows(2).any(|pair| pair == ["-c:v", "hevc_nvenc"]));
        assert!(args.iter().any(|arg| arg == "[0:v]format=nv12,hwupload_cuda,scale_cuda=1920:-2:format=yuv420p,setpts=PTS/8[out]"));
        assert_eq!(Encoder::HevcNvenc.scaler_label(profile), "GPU / CUDA");
        assert_eq!(profile.decoder, Decoder::Software);
        let profiles = processing_profiles(Encoder::HevcNvenc, "cuda", false, true, false);
        assert_eq!(profiles[1], profile);
        let log = "[h264] Format yuvj420p chosen by get_format().\n[h264] Format cuda chosen by get_format().\n[h264] Format yuvj420p chosen by get_format().";
        assert!(!decoder_verified(log, Decoder::Cuda));
    }

    #[test]
    fn cuda_error_context_survives_verbose_filter_dump() {
        let mut log = String::from("Stream #0:0: Video: h264 (High), yuvj420p, 2560x1440\n[h264] cuvidCreateDecoder failed -> CUDA_ERROR_INVALID_VALUE\n");
        log.push_str(&"Filter format negotiation details\n".repeat(60));
        log.push_str("Conversion failed!");
        let error = summarize_ffmpeg_error(&log);
        assert!(error.contains("CUDA_ERROR_INVALID_VALUE"));
        assert!(error.contains("Video: h264"));
        assert!(error.contains("Conversion failed!"));
    }
}

/// Bounded read-only inventory/metadata command. Both pipes are drained to avoid
/// deadlocks; output is capped and cancellation kills/reaps the child.
pub(crate) fn tuning_query(mut cmd: Command, cancel: &CancelFlag, timeout: Duration) -> Result<String, AppError> {
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| AppError::Internal(e.to_string()))?;
    let stdout = child.stdout.take().map(|p| thread::spawn(move || drain_to_tail(p, 128 * 1024)));
    let stderr = child.stderr.take().map(|p| thread::spawn(move || drain_to_tail(p, 128 * 1024)));
    let start = Instant::now();
    let status = loop {
        if cancel.load(Ordering::Relaxed) || start.elapsed() >= timeout {
            let _ = child.kill(); let _ = child.wait(); break None;
        }
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(_) => { let _ = child.kill(); let _ = child.wait(); break None; }
        }
    };
    let out = stdout.map(|h| h.join().unwrap_or_default()).unwrap_or_default();
    let err = stderr.map(|h| h.join().unwrap_or_default()).unwrap_or_default();
    if !status.is_some_and(|s| s.success()) { return Err(AppError::Internal("calibration query cancelled, failed or timed out".into())); }
    Ok(format!("{}\n{}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err)))
}

/// Same finite real-source workload for every candidate, including frame
/// transfers and encoder drain. Null output never touches archive outputs.
pub(crate) fn benchmark(
    path: &str, source: &Path, encoder: Encoder, profile: ProcessingProfile,
    device: Option<&str>, decoder_device: Option<&str>, threads: usize,
    cpu_threads: usize, cancel: &CancelFlag, timeout: Duration,
) -> Result<Duration, AppError> {
    use std::sync::{Arc, atomic::AtomicBool};
    let mut cmd = ffmpeg_command(path);
    apply_loglevel_flags(&mut cmd);
    apply_device_flags(&mut cmd, encoder, device)?;
    apply_decode_flags_tuned(&mut cmd, encoder, decoder_device.or(device), profile, threads);
    cmd.args(["-loglevel", "debug", "-t", "4", "-i"]).arg(source)
        .arg("-filter_complex").arg(speed_curve::compose_window_filter(encoder.processing_filter(profile), 8))
        .args(["-map", "[out]", "-an", "-fps_mode", "cfr"]);
    apply_processing_encoder_flags(&mut cmd, encoder, Some(cpu_threads), profile);
    cmd.args(["-f", "null", "-"]);
    let produced = Arc::new(AtomicBool::new(false));
    let flag = produced.clone();
    let reporter = Reporter::new(Arc::new(move |p| {
        if p.processed_seconds > 0.0 { flag.store(true, Ordering::Relaxed); }
    }), "calibrating", encoder.as_str(), 10.0);
    let started = Instant::now();
    let log = run_ffmpeg_capture_poll(cmd, cancel, Some(timeout), Some(reporter), Duration::from_millis(20))?;
    if !produced.load(Ordering::Relaxed) || (profile.decoder.is_hardware() && !decoder_verified(&String::from_utf8_lossy(&log), profile.decoder)) {
        return Err(AppError::Internal("calibration produced no timed output or hardware decoding was not confirmed".into()));
    }
    Ok(started.elapsed())
}
