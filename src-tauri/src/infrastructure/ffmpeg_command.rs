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
        EncoderId::Qsv => (vec![], "format=nv12", vec!["-preset", "veryfast", "-global_quality", "21"]),
        EncoderId::Vaapi => (owned(&["-vaapi_device", "/dev/dri/renderD128"]), "format=nv12,hwupload", vec!["-qp", "21"]),
        EncoderId::VideoToolbox => (vec![], "format=nv12", vec!["-b:v", "12M", "-realtime", "1"]),
        EncoderId::Libx264 => (vec![], "format=yuv420p", vec!["-preset", "veryfast", "-crf", "21"]),
    };
    let mut args = owned(&["-c:v", id.ffmpeg_name()]);
    args.extend(owned(&codec));
    args.extend(["-g".to_owned(), gop]);
    EncoderProfile { global, pixel_filter, codec: args }
}

/// Recadrage dans l'image source : en pixels quand sa taille est connue
/// d'avance, en fractions quand elle n'est connue qu'à la lecture (portail).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Crop {
    #[cfg(target_os = "macos")]
    Pixels(Rect),
    #[cfg(target_os = "linux")]
    Fraction { x: f64, y: f64, width: f64, height: f64 },
}

impl Crop {
    /// Zone relative à l'écran qui la contient, en fractions de celui-ci.
    #[cfg(target_os = "linux")]
    pub fn fraction_of(area: Rect, bounds: Rect) -> Self {
        let (w, h) = (f64::from(bounds.width.max(1)), f64::from(bounds.height.max(1)));
        Crop::Fraction {
            x: f64::from(area.x - bounds.x) / w,
            y: f64::from(area.y - bounds.y) / h,
            width: f64::from(area.width) / w,
            height: f64::from(area.height) / h,
        }
    }

    fn filter(&self) -> String {
        match *self {
            #[cfg(target_os = "macos")]
            Crop::Pixels(c) => format!("crop={}:{}:{}:{}", c.width, c.height, c.x, c.y),
            // Dimensions paires, exigées par les encodeurs H.264.
            #[cfg(target_os = "linux")]
            Crop::Fraction { x, y, width, height } => {
                format!("crop='trunc(iw*{width:.6}/2)*2':'trunc(ih*{height:.6}/2)*2':'iw*{x:.6}':'ih*{y:.6}'")
            }
        }
    }
}

/// Entrée vidéo de la plateforme et recadrage éventuel (relatif à l'image source).
#[derive(Debug, Clone, PartialEq)]
pub struct VideoInput {
    pub args: InputArgs,
    pub crop: Option<Crop>,
    /// Images reçues par un tube : la taille n'est connue qu'à la lecture.
    pub piped: bool,
    /// Source produite par un filtre sur la carte graphique, à la place d'une entrée.
    pub gpu_source: Option<GpuSource>,
}

/// Filtre source (`ddagrab`) exécuté sur la carte graphique `adapter` :
/// ses images, en mémoire Direct3D 11, sont rapatriées avant le filtrage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuSource {
    pub adapter: u32,
    pub filter: String,
}

/// Nom du périphérique Direct3D 11 déclaré pour la source.
const GPU_DEVICE: &str = "kadr";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scale {
    Exact(u32, u32),
    MaxHeight(u32),
}

fn video_filter(input: &VideoInput, scale: Option<Scale>, pixel_filter: &str) -> String {
    let mut chain = Vec::new();
    if let Some(source) = &input.gpu_source {
        chain.push(format!("{},hwdownload,format=bgra", source.filter));
    }
    if let Some(crop) = input.crop {
        chain.push(crop.filter());
    }
    match scale {
        Some(Scale::Exact(w, h)) => chain.push(format!("scale={w}:{h}:flags=lanczos")),
        Some(Scale::MaxHeight(h)) => chain.push(format!("scale=-2:'trunc(min(ih,{h})/2)*2':flags=lanczos,setsar=1")),
        None => {}
    }
    chain.push(pixel_filter.to_owned());
    chain.join(",")
}

/// `first` : index de la première entrée audio (après la vidéo, s'il y en a une).
fn audio_graph(count: usize, first: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some(format!("[{first}:a]aresample=async=1[a]")),
        n => {
            let labels: String = (first..first + n).map(|i| format!("[{i}:a]")).collect();
            Some(format!("{labels}amix=inputs={n}:duration=longest:dropout_transition=0,aresample=async=1[a]"))
        }
    }
}

/// File d'attente par entrée : évite les pertes d'images quand le son et
/// l'image arrivent à des rythmes différents. FFmpeg 7 et suivants gèrent
/// eux-mêmes ces files et refusent l'option en entrée.
pub const INPUT_QUEUE_SIZE: u32 = 1024;

/// Vérifie qu'une entrée accepte `-thread_queue_size` (FFmpeg 6 et antérieurs).
pub fn input_queue_test_args() -> Vec<String> {
    let mut args = owned(&["-hide_banner", "-loglevel", "error", "-thread_queue_size"]);
    args.push(INPUT_QUEUE_SIZE.to_string());
    args.extend(owned(&["-f", "lavfi", "-i", "nullsrc=s=16x16:d=0.1", "-f", "null", "-"]));
    args
}

/// Pipeline unique : écran + micro + audio système mixés dans le même processus.
/// `input_queue` : l'option `-thread_queue_size` est acceptée en entrée.
pub fn record_args(
    plan: &CapturePlan,
    video: &VideoInput,
    audio: &[InputArgs],
    output: &Path,
    input_queue: bool,
) -> Vec<String> {
    let profile = encoder_profile(plan.encoder, plan.fps);
    let area = plan.capture.area;
    let size = plan.output_size();
    let scale = if video.piped {
        Some(Scale::MaxHeight(plan.max_height))
    } else {
        (size != (area.width, area.height)).then_some(Scale::Exact(size.0, size.1))
    };
    let mut args = owned(&["-y", "-hide_banner", "-loglevel", "error"]);
    args.extend(profile.global.iter().cloned());
    if let Some(source) = &video.gpu_source {
        args.extend(["-init_hw_device".to_owned(), format!("d3d11va={GPU_DEVICE}:{}", source.adapter)]);
        args.extend(["-filter_hw_device".to_owned(), GPU_DEVICE.to_owned()]);
    }
    let video_args = (video.gpu_source.is_none()).then_some(&video.args);
    for input in video_args.into_iter().chain(audio) {
        if input_queue {
            args.extend(["-thread_queue_size".to_owned(), INPUT_QUEUE_SIZE.to_string()]);
        }
        args.extend(input.iter().cloned());
    }
    let label = if video_args.is_some() { "[0:v]" } else { "" };
    let mut graph = format!("{label}{}[v]", video_filter(video, scale, profile.pixel_filter));
    let audio_graph = audio_graph(audio.len(), usize::from(video_args.is_some()));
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

/// Inspection d'un fichier : FFmpeg décrit ses flux sur la sortie d'erreur.
pub fn inspect_args(input: &Path) -> Vec<String> {
    vec!["-hide_banner".to_owned(), "-i".to_owned(), path(input)]
}

/// Dimensions du premier flux vidéo, lues dans la description de FFmpeg
/// (« Stream #0:0: Video: h264 (High), yuv420p, 1920x1080 [SAR 1:1 ...] »).
pub fn parse_video_size(description: &str) -> Option<(u32, u32)> {
    let line = description.lines().find(|l| l.contains("Stream #") && l.contains("Video:"))?;
    line.split_whitespace().find_map(|token| {
        let (w, h) = token.trim_end_matches([',', ')']).split_once('x')?;
        let size = (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?);
        (size.0 > 0 && size.1 > 0).then_some(size)
    })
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
        piped: false,
        gpu_source: None,
    }
}

/// Descripteur par lequel FFmpeg reçoit le flux du portail. Lu comme un
/// fichier (`/dev/fd/3`) : FFmpeg garde ainsi son entrée standard pour `q`,
/// ce qu'il désactive pour une entrée `pipe:`.
#[cfg(target_os = "linux")]
pub const PORTAL_VIDEO_FD: i32 = 3;

/// Wayland : images du portail en YUV4MPEG, dont l'en-tête donne la taille.
/// Une zone est recadrée en fractions de l'écran partagé.
#[cfg(target_os = "linux")]
pub fn portal_video_input(capture: &ResolvedCapture) -> VideoInput {
    let crop = match capture.mode {
        crate::domain::capture::CaptureMode::Region => Crop::fraction_of(capture.area, capture.monitor.bounds),
        _ => Crop::Fraction { x: 0.0, y: 0.0, width: 1.0, height: 1.0 },
    };
    let input = format!("/dev/fd/{PORTAL_VIDEO_FD}");
    VideoInput { args: owned(&["-f", "yuv4mpegpipe", "-i", &input]), crop: Some(crop), piped: true, gpu_source: None }
}

/// Windows : duplication du bureau (`ddagrab`). L'image est copiée par la
/// carte graphique, ce qui tient 60 i/s sans saccade. `output` : sortie DXGI
/// de l'écran capturé ; `area` : zone relative à cette sortie.
#[cfg(any(target_os = "windows", test))]
pub fn desktop_duplication_input(adapter: u32, output: u32, area: Rect, fps: u32) -> VideoInput {
    let filter = format!(
        "ddagrab=output_idx={output}:framerate={fps}:draw_mouse=1:offset_x={}:offset_y={}:video_size={}x{}",
        area.x, area.y, area.width, area.height
    );
    VideoInput { args: Vec::new(), crop: None, piped: false, gpu_source: Some(GpuSource { adapter, filter }) }
}

/// Windows, repli : `gdigrab` sur le bureau avec décalage. Lent (copie GDI
/// par le processeur), il ne sert que si la duplication du bureau échoue.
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
        piped: false,
        gpu_source: None,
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
        crop: (!full).then_some(Crop::Pixels(relative)),
        piped: false,
        gpu_source: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::capture::{CaptureMode, MonitorInfo};
    use crate::domain::geometry::Rect;

    fn plan(encoder: EncoderId, height: u32) -> CapturePlan {
        let monitor = MonitorInfo { id: "m".into(), index: 0, name: "Écran 1".into(), bounds: Rect { x: 0, y: 0, width: 3840, height: 2160 }, scale_factor: 2.0 };
        CapturePlan {
            capture: ResolvedCapture { mode: CaptureMode::Screen, monitor, area: Rect { x: 0, y: 0, width: 3840, height: 2160 } },
            fps: 60,
            max_height: height,
            encoder,
            microphone: true,
            system_audio: true,
        }
    }

    fn video() -> VideoInput {
        VideoInput { args: owned(&["-f", "x11grab", "-i", ":0+0,0"]), crop: None, piped: false, gpu_source: None }
    }

    fn graph(args: &[String]) -> String {
        args.iter().skip_while(|a| *a != "-filter_complex").nth(1).cloned().unwrap_or_default()
    }

    #[test]
    fn mixes_microphone_and_system_audio_in_one_pipeline() {
        let audio = vec![owned(&["-f", "pulse", "-i", "default"]), owned(&["-f", "pulse", "-i", "@DEFAULT_MONITOR@"])];
        let args = record_args(&plan(EncoderId::Libx264, 1080), &video(), &audio, Path::new("/tmp/s.mkv"), true);
        assert!(!args.iter().any(|a| a == "-shortest"));
        assert_eq!(
            graph(&args),
            "[0:v]scale=1920:1080:flags=lanczos,format=yuv420p[v];[1:a][2:a]amix=inputs=2:duration=longest:dropout_transition=0,aresample=async=1[a]"
        );
        assert_eq!(args.iter().filter(|a| *a == "-thread_queue_size").count(), 3);
        assert!(args.windows(2).any(|w| w[0] == "-c:v" && w[1] == "libx264"));
        assert_eq!(args.last().map(String::as_str), Some("/tmp/s.mkv"));
    }

    #[test]
    fn vaapi_uploads_frames_and_declares_device_first() {
        let args = record_args(&plan(EncoderId::Vaapi, 2160), &video(), &[], Path::new("/tmp/s.mkv"), true);
        assert_eq!(args[4], "-vaapi_device");
        assert!(args.iter().any(|a| a == "[0:v]format=nv12,hwupload[v]"));
        assert!(!args.iter().any(|a| a == "[a]"));
    }

    /// FFmpeg 7+ refuse `-thread_queue_size` en entrée : il n'apparaît alors pas.
    #[test]
    fn omits_input_queue_when_unsupported() {
        let audio = vec![owned(&["-f", "dshow", "-i", "audio=Micro"])];
        let args = record_args(&plan(EncoderId::Libx264, 1080), &video(), &audio, Path::new("/tmp/s.mkv"), false);
        assert!(!args.iter().any(|a| a == "-thread_queue_size"));
        assert!(args.windows(2).any(|w| w == ["-i", "audio=Micro"]));
    }

    /// Windows : la zone est découpée par `ddagrab`, l'image rapatriée de la carte graphique.
    #[test]
    fn desktop_duplication_downloads_gpu_frames() {
        let input = desktop_duplication_input(2, 1, Rect { x: 100, y: 50, width: 1280, height: 720 }, 60);
        let audio = vec![owned(&["-f", "dshow", "-i", "audio=Micro"])];
        let args = record_args(&plan(EncoderId::Qsv, 1080), &input, &audio, Path::new("/tmp/s.mkv"), false);
        assert!(args.windows(4).any(|w| w == ["-init_hw_device", "d3d11va=kadr:2", "-filter_hw_device", "kadr"]));
        assert_eq!(args.iter().filter(|a| *a == "-i").count(), 1);
        assert_eq!(
            graph(&args),
            "ddagrab=output_idx=1:framerate=60:draw_mouse=1:offset_x=100:offset_y=50:video_size=1280x720,\
             hwdownload,format=bgra,scale=1920:1080:flags=lanczos,format=nv12[v];[0:a]aresample=async=1[a]"
        );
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

    /// Wayland : taille inconnue d'avance, zone en fractions de l'écran partagé.
    #[cfg(target_os = "linux")]
    #[test]
    fn portal_region_is_cropped_in_fractions() {
        let mut plan = plan(EncoderId::Libx264, 1080);
        plan.capture.mode = CaptureMode::Region;
        plan.capture.area = Rect { x: 960, y: 540, width: 1920, height: 1080 };
        let input = portal_video_input(&plan.capture);
        let args = record_args(&plan, &input, &[], Path::new("/tmp/s.mkv"), true);
        assert!(args.windows(4).any(|w| w == ["-f", "yuv4mpegpipe", "-i", "/dev/fd/3"]));
        assert_eq!(
            graph(&args),
            "[0:v]crop='trunc(iw*0.500000/2)*2':'trunc(ih*0.500000/2)*2':'iw*0.250000':'ih*0.250000',\
             scale=-2:'trunc(min(ih,1080)/2)*2':flags=lanczos,setsar=1,format=yuv420p[v]"
        );
    }

    #[test]
    fn reads_video_size_from_ffmpeg_description() {
        let description = "Input #0, matroska,webm, from 'a.mkv':\n  Stream #0:0: Video: h264 (High) (avc1 / 0x31637661), yuv420p(progressive), 1366x768 [SAR 1:1 DAR 683:384], 30 fps\n  Stream #0:1: Audio: aac";
        assert_eq!(parse_video_size(description), Some((1366, 768)));
        assert_eq!(parse_video_size("Stream #0:0: Audio: aac, 48000 Hz"), None);
    }
}
