//! Construction pure des lignes de commande FFmpeg (testable sans binaire).

use std::path::Path;

use super::audio_devices::InputArgs;
use crate::application::ports::CapturePlan;
use crate::domain::encoder::EncoderId;
use crate::domain::capture::ResolvedCapture;
use crate::domain::geometry::Rect;
use crate::domain::video::TrimRange;

fn owned(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| (*p).to_owned()).collect()
}

fn path(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn seconds(ms: u64) -> String {
    format!("{}.{:03}", ms / 1000, ms % 1000)
}

/// Réglages propres à un encodeur : périphérique matériel, format de pixels, qualité.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncoderProfile {
    pub global: Vec<String>,
    pub pixel_filter: &'static str,
    pub codec: Vec<String>,
}

pub fn encoder_profile(id: EncoderId, fps: u32) -> EncoderProfile {
    let gop = (fps * 2).to_string();
    let (global, pixel_filter, codec): (Vec<String>, &'static str, Vec<&str>) = match id {
        EncoderId::Nvenc => (vec![], "format=yuv420p", vec!["-preset", "p4", "-rc", "vbr", "-cq", "21", "-b:v", "0"]),
        EncoderId::Qsv => (vec![], "format=nv12", vec!["-global_quality", "21"]),
        EncoderId::Vaapi => (owned(&["-vaapi_device", "/dev/dri/renderD128"]), "format=nv12,hwupload", vec!["-qp", "21"]),
        EncoderId::VideoToolbox => (vec![], "format=nv12", vec!["-b:v", "12M", "-realtime", "1"]),
        EncoderId::Libx264 => (vec![], "format=yuv420p", vec!["-preset", "veryfast", "-crf", "21"]),
    };
    let mut args = owned(&["-c:v", id.ffmpeg_name()]);
    args.extend(owned(&codec));
    args.extend(["-g".to_owned(), gop]);
    EncoderProfile { global, pixel_filter, codec: args }
}

/// Entrée vidéo de la plateforme et recadrage éventuel (relatif à l'image source).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoInput {
    pub args: InputArgs,
    pub crop: Option<Rect>,
}

fn video_filter(input: &VideoInput, scale: Option<(u32, u32)>, pixel_filter: &str) -> String {
    let mut chain = Vec::new();
    if let Some(c) = input.crop {
        chain.push(format!("crop={}:{}:{}:{}", c.width, c.height, c.x, c.y));
    }
    if let Some((w, h)) = scale {
        chain.push(format!("scale={w}:{h}:flags=lanczos"));
    }
    chain.push(pixel_filter.to_owned());
    chain.join(",")
}

fn audio_graph(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some("[1:a]aresample=async=1[a]".to_owned()),
        n => {
            let labels: String = (1..=n).map(|i| format!("[{i}:a]")).collect();
            Some(format!("{labels}amix=inputs={n}:duration=longest:dropout_transition=0,aresample=async=1[a]"))
        }
    }
}

/// Pipeline unique : écran + micro + audio système mixés dans le même processus.
pub fn record_args(plan: &CapturePlan, video: &VideoInput, audio: &[InputArgs], output: &Path) -> Vec<String> {
    let profile = encoder_profile(plan.encoder, plan.fps);
    let area = plan.capture.area;
    let size = plan.output_size();
    let scale = (size != (area.width, area.height)).then_some(size);
    let mut args = owned(&["-y", "-hide_banner", "-loglevel", "error"]);
    args.extend(profile.global.iter().cloned());
    for input in std::iter::once(&video.args).chain(audio) {
        args.extend(owned(&["-thread_queue_size", "1024"]));
        args.extend(input.iter().cloned());
    }
    let mut graph = format!("[0:v]{}[v]", video_filter(video, scale, profile.pixel_filter));
    let audio_graph = audio_graph(audio.len());
    if let Some(a) = &audio_graph {
        graph = format!("{graph};{a}");
    }
    args.extend(["-filter_complex".to_owned(), graph, "-map".to_owned(), "[v]".to_owned()]);
    if audio_graph.is_some() {
        args.extend(owned(&["-map", "[a]", "-c:a", "aac", "-b:a", "160k"]));
    }
    args.extend(profile.codec);
    args.extend(owned(&["-f", "matroska"]));
    args.push(path(output));
    args
}

pub fn preview_args(video: &VideoInput) -> Vec<String> {
    let mut args = owned(&["-hide_banner", "-loglevel", "error"]);
    args.extend(video.args.iter().cloned());
    let filter = video_filter(video, None, "scale=960:-2");
    args.extend(owned(&["-frames:v", "1", "-vf", &filter, "-f", "image2pipe", "-c:v", "mjpeg", "-q:v", "5", "-"]));
    args
}

/// Liste du démultiplexeur `concat` ; les apostrophes sont échappées.
pub fn concat_list(segments: &[std::path::PathBuf]) -> String {
    segments
        .iter()
        .map(|s| format!("file '{}'\n", path(s).replace('\'', "'\\''")))
        .collect()
}

pub fn concat_args(list: &Path, output: &Path) -> Vec<String> {
    let mut args = owned(&["-y", "-hide_banner", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i"]);
    args.push(path(list));
    args.extend(owned(&["-c", "copy", "-movflags", "+faststart"]));
    args.push(path(output));
    args
}

pub fn trim_args(input: &Path, output: &Path, range: TrimRange, profile: &EncoderProfile) -> Vec<String> {
    let mut args = owned(&["-y", "-hide_banner", "-loglevel", "error"]);
    args.extend(profile.global.iter().cloned());
    args.extend(["-ss".to_owned(), seconds(range.start_ms), "-i".to_owned(), path(input)]);
    args.extend(["-t".to_owned(), seconds(range.duration_ms())]);
    args.extend(["-vf".to_owned(), profile.pixel_filter.to_owned()]);
    args.extend(profile.codec.iter().cloned());
    args.extend(owned(&["-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart"]));
    args.push(path(output));
    args
}

pub fn thumbnail_args(input: &Path, output: &Path, at_ms: u64) -> Vec<String> {
    let mut args = owned(&["-y", "-hide_banner", "-loglevel", "error", "-ss"]);
    args.extend([seconds(at_ms), "-i".to_owned(), path(input)]);
    args.extend(owned(&["-frames:v", "1", "-vf", "scale=480:-2", "-q:v", "3"]));
    args.push(path(output));
    args
}

/// Encodage éclair d'une image noire : valide que l'encodeur fonctionne vraiment.
pub fn encoder_test_args(profile: &EncoderProfile) -> Vec<String> {
    let mut args = owned(&["-hide_banner", "-loglevel", "error"]);
    args.extend(profile.global.iter().cloned());
    args.extend(owned(&["-f", "lavfi", "-i", "color=black:s=256x256:r=30", "-frames:v", "5", "-vf", profile.pixel_filter]));
    args.extend(profile.codec.iter().cloned());
    args.extend(owned(&["-f", "null", "-"]));
    args
}

pub fn level_meter_args(input: &InputArgs) -> Vec<String> {
    let mut args = owned(&["-hide_banner", "-loglevel", "error"]);
    args.extend(input.iter().cloned());
    args.extend(owned(&[
        "-af",
        "astats=metadata=1:reset=4,ametadata=print:key=lavfi.astats.Overall.RMS_level:file=-",
        "-f",
        "null",
        "-",
    ]));
    args
}

/// Linux (X11) : `x11grab` capture directement la zone absolue.
#[cfg(target_os = "linux")]
pub fn video_input(capture: &ResolvedCapture, fps: u32) -> VideoInput {
    let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0".to_owned());
    let a = capture.area;
    VideoInput {
        args: vec![
            "-f".into(), "x11grab".into(), "-draw_mouse".into(), "1".into(),
            "-framerate".into(), fps.to_string(),
            "-video_size".into(), format!("{}x{}", a.width, a.height),
            "-i".into(), format!("{display}+{},{}", a.x, a.y),
        ],
        crop: None,
    }
}

/// Windows : `gdigrab` sur le bureau avec décalage.
#[cfg(target_os = "windows")]
pub fn video_input(capture: &ResolvedCapture, fps: u32) -> VideoInput {
    let a = capture.area;
    VideoInput {
        args: vec![
            "-f".into(), "gdigrab".into(), "-draw_mouse".into(), "1".into(),
            "-framerate".into(), fps.to_string(),
            "-offset_x".into(), a.x.to_string(), "-offset_y".into(), a.y.to_string(),
            "-video_size".into(), format!("{}x{}", a.width, a.height),
            "-i".into(), "desktop".into(),
        ],
        crop: None,
    }
}

/// macOS : `avfoundation` capture l'écran entier, la zone est recadrée ensuite.
#[cfg(target_os = "macos")]
pub fn video_input(capture: &ResolvedCapture, fps: u32) -> VideoInput {
    let relative = capture.area.relative_to(&capture.monitor.bounds);
    let full = relative.width == capture.monitor.bounds.width && relative.height == capture.monitor.bounds.height;
    VideoInput {
        args: vec![
            "-f".into(), "avfoundation".into(), "-capture_cursor".into(), "1".into(),
            "-framerate".into(), fps.to_string(),
            "-i".into(), format!("{}:none", super::macos_screen::device_index(capture.monitor.index)),
        ],
        crop: (!full).then_some(relative),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::capture::MonitorInfo;

    fn plan(encoder: EncoderId, height: u32) -> CapturePlan {
        let monitor = MonitorInfo { id: "m".into(), index: 0, name: "Écran 1".into(), bounds: Rect { x: 0, y: 0, width: 3840, height: 2160 }, scale_factor: 2.0 };
        CapturePlan {
            capture: ResolvedCapture { monitor, area: Rect { x: 0, y: 0, width: 3840, height: 2160 } },
            fps: 60,
            max_height: height,
            encoder,
            microphone: true,
            system_audio: true,
        }
    }

    fn video() -> VideoInput {
        VideoInput { args: owned(&["-f", "x11grab", "-i", ":0+0,0"]), crop: None }
    }

    #[test]
    fn mixes_microphone_and_system_audio_in_one_pipeline() {
        let audio = vec![owned(&["-f", "pulse", "-i", "default"]), owned(&["-f", "pulse", "-i", "@DEFAULT_MONITOR@"])];
        let args = record_args(&plan(EncoderId::Libx264, 1080), &video(), &audio, Path::new("/tmp/s.mkv"));
        let graph = args.iter().skip_while(|a| *a != "-filter_complex").nth(1).cloned().unwrap_or_default();
        assert_eq!(
            graph,
            "[0:v]scale=1920:1080:flags=lanczos,format=yuv420p[v];[1:a][2:a]amix=inputs=2:duration=longest:dropout_transition=0,aresample=async=1[a]"
        );
        assert_eq!(args.iter().filter(|a| *a == "-thread_queue_size").count(), 3);
        assert!(args.windows(2).any(|w| w[0] == "-c:v" && w[1] == "libx264"));
        assert_eq!(args.last().map(String::as_str), Some("/tmp/s.mkv"));
    }

    #[test]
    fn vaapi_uploads_frames_and_declares_device_first() {
        let args = record_args(&plan(EncoderId::Vaapi, 2160), &video(), &[], Path::new("/tmp/s.mkv"));
        assert_eq!(args[4], "-vaapi_device");
        assert!(args.iter().any(|a| a == "[0:v]format=nv12,hwupload[v]"));
        assert!(!args.iter().any(|a| a == "[a]"));
    }

    #[test]
    fn escapes_concat_list() {
        let list = concat_list(&["/v/l'été.mkv".into()]);
        assert_eq!(list, "file '/v/l'\\''été.mkv'\n");
    }

    #[test]
    fn trims_with_duration() {
        let profile = encoder_profile(EncoderId::Libx264, 30);
        let args = trim_args(Path::new("/a.mp4"), Path::new("/b.mp4"), TrimRange { start_ms: 1_500, end_ms: 4_000 }, &profile);
        assert!(args.windows(2).any(|w| w[0] == "-ss" && w[1] == "1.500"));
        assert!(args.windows(2).any(|w| w[0] == "-t" && w[1] == "2.500"));
    }
}
