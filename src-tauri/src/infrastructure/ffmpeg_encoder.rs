//! Adaptateur `MediaEngine` : capture, encodage matériel et montage via FFmpeg.

use std::fs;
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "linux")]
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::Duration;

use super::audio_devices::{self, AudioDevices};
use super::ffmpeg_command::{
    concat_args, concat_list, encoder_profile, encoder_test_args, input_queue_test_args, inspect_args,
    parse_video_size, preview_args, record_args, thumbnail_args, trim_args, video_input,
};
#[cfg(target_os = "windows")]
use super::ffmpeg_command::desktop_duplication_input;
use super::ffmpeg_process::{probe, run, succeeds, LiveProcess};
use super::platform::is_wayland_session;
use crate::application::error::{AppError, AppResult};
use crate::application::ports::{CapturePlan, MediaEngine, SegmentHandle};
use crate::domain::capture::{CaptureBackend, ResolvedCapture};
use crate::domain::encoder::EncoderId;
use crate::domain::video::TrimRange;

const WARMUP: Duration = Duration::from_millis(600);
const STOP_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct FfmpegEngine {
    encoders: OnceLock<Vec<EncoderId>>,
    audio: OnceLock<AudioDevices>,
    input_queue: OnceLock<bool>,
    /// Session du portail (Wayland), ouverte pour tout un enregistrement.
    #[cfg(target_os = "linux")]
    portal: Mutex<Option<super::portal::ScreencastSession>>,
    /// Windows : FFmpeg propose la duplication du bureau (`ddagrab`).
    #[cfg(target_os = "windows")]
    duplication: OnceLock<bool>,
    /// Windows : la duplication a échoué une fois, `gdigrab` prend le relais.
    #[cfg(target_os = "windows")]
    duplication_failed: AtomicBool,
}

impl FfmpegEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lance la détection (encodeurs, audio) pour qu'elle soit prête au premier usage.
    pub fn warm_up(&self) {
        self.available_encoders();
        self.audio_devices();
        self.input_queue();
        #[cfg(target_os = "windows")]
        self.duplication_listed();
    }

    #[cfg(target_os = "windows")]
    fn duplication_listed(&self) -> bool {
        *self.duplication.get_or_init(|| {
            probe(&["-hide_banner".to_owned(), "-filters".to_owned()]).split_whitespace().any(|w| w == "ddagrab")
        })
    }

    /// Windows : segment par duplication du bureau, si FFmpeg la propose et
    /// que l'écran dépend de l'adaptateur par défaut. `None` : passer à `gdigrab`.
    #[cfg(target_os = "windows")]
    fn start_duplication(&self, plan: &CapturePlan, audio: &[Vec<String>], output: &Path) -> Option<FfmpegSegment> {
        if self.duplication_failed.load(Ordering::Relaxed) || !self.duplication_listed() {
            return None;
        }
        let (screen, area) = super::desktop_duplication::locate(plan.capture.area)?;
        let video = desktop_duplication_input(screen.adapter, screen.output, area, plan.fps);
        match LiveProcess::spawn(&record_args(plan, &video, audio, output, self.input_queue()), WARMUP, false) {
            Ok(process) => Some(FfmpegSegment(process)),
            Err(error) => {
                eprintln!("[kadr] duplication du bureau indisponible, repli sur gdigrab : {error}");
                self.duplication_failed.store(true, Ordering::Relaxed);
                None
            }
        }
    }

    fn input_queue(&self) -> bool {
        *self.input_queue.get_or_init(|| succeeds(&input_queue_test_args()))
    }

    fn audio_devices(&self) -> &AudioDevices {
        self.audio.get_or_init(audio_devices::detect)
    }

    pub fn system_audio_input(&self) -> Option<Vec<String>> {
        self.audio_devices().system.clone()
    }

    fn audio_inputs(&self, plan: &CapturePlan) -> Vec<Vec<String>> {
        let devices = self.audio_devices();
        [
            plan.microphone.then(|| devices.microphone.clone()).flatten(),
            plan.system_audio.then(|| devices.system.clone()).flatten(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// Encodeurs matériels pertinents sur ce système (les autres échoueraient).
fn native_to_platform(id: EncoderId) -> bool {
    match id {
        EncoderId::Vaapi => cfg!(target_os = "linux"),
        EncoderId::VideoToolbox => cfg!(target_os = "macos"),
        EncoderId::Nvenc | EncoderId::Qsv => cfg!(any(target_os = "linux", target_os = "windows")),
        EncoderId::Libx264 => true,
    }
}

fn detect_encoders() -> Vec<EncoderId> {
    let listing = probe(&["-hide_banner".to_owned(), "-encoders".to_owned()]);
    let listed = |id: EncoderId| listing.split_whitespace().any(|word| word == id.ffmpeg_name());
    EncoderId::PRIORITY
        .into_iter()
        .filter(|id| listed(*id) && native_to_platform(*id))
        .filter(|id| !id.is_hardware() || succeeds(&encoder_test_args(&encoder_profile(*id, 30))))
        .collect()
}

struct FfmpegSegment(LiveProcess);

impl SegmentHandle for FfmpegSegment {
    fn finish(self: Box<Self>) -> AppResult<()> {
        self.0.stop(STOP_TIMEOUT)
    }
}

impl MediaEngine for FfmpegEngine {
    fn available_encoders(&self) -> Vec<EncoderId> {
        self.encoders.get_or_init(detect_encoders).clone()
    }

    fn system_audio_available(&self) -> bool {
        self.audio_devices().system.is_some()
    }

    fn capture_backend(&self) -> CaptureBackend {
        if is_wayland_session() {
            CaptureBackend::Portal
        } else {
            CaptureBackend::Direct
        }
    }

    fn open_capture(&self, capture: &ResolvedCapture) -> AppResult<()> {
        if self.capture_backend() == CaptureBackend::Direct {
            return Ok(());
        }
        #[cfg(target_os = "linux")]
        {
            super::portal::ensure_gstreamer()?;
            let session = super::portal::ScreencastSession::open(capture.mode)?;
            if let Some(previous) = self.portal.lock()?.replace(session) {
                previous.close();
            }
            Ok(())
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = capture;
            Err(AppError::Capture("portail réservé à Linux".into()))
        }
    }

    fn close_capture(&self) {
        #[cfg(target_os = "linux")]
        if let Some(session) = self.portal.lock().ok().and_then(|mut portal| portal.take()) {
            session.close();
        }
    }

    fn start_segment(&self, plan: &CapturePlan, output: &Path) -> AppResult<Box<dyn SegmentHandle>> {
        let audio = self.audio_inputs(plan);
        #[cfg(target_os = "linux")]
        if let Some(session) = self.portal.lock()?.as_ref() {
            return super::portal::start_portal_segment(session, plan, &audio, output, self.input_queue());
        }
        #[cfg(target_os = "windows")]
        if let Some(segment) = self.start_duplication(plan, &audio, output) {
            return Ok(Box::new(segment));
        }
        let video = video_input(&plan.capture, plan.fps);
        let args = record_args(plan, &video, &audio, output, self.input_queue());
        Ok(Box::new(FfmpegSegment(LiveProcess::spawn(&args, WARMUP, false)?)))
    }

    fn concat(&self, segments: &[PathBuf], output: &Path) -> AppResult<()> {
        let list = output.with_extension("concat.txt");
        fs::write(&list, concat_list(segments))?;
        let result = run(&concat_args(&list, output), "assemblage des segments");
        fs::remove_file(&list)?;
        result.map(|_| ())
    }

    fn trim(&self, input: &Path, output: &Path, range: TrimRange, encoder: EncoderId) -> AppResult<()> {
        let profile = encoder_profile(encoder, 30);
        run(&trim_args(input, output, range, &profile), "découpe").map(|_| ())
    }

    fn thumbnail(&self, input: &Path, output: &Path, at_ms: u64) -> AppResult<()> {
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)?;
        }
        run(&thumbnail_args(input, output, at_ms), "vignette").map(|_| ())
    }

    fn preview_jpeg(&self, capture: &ResolvedCapture) -> AppResult<Vec<u8>> {
        if self.capture_backend() == CaptureBackend::Portal {
            return Err(AppError::Capture("aperçu indisponible, la source est choisie au démarrage".into()));
        }
        let jpeg = run(&preview_args(&video_input(capture, 5)), "aperçu")?;
        if jpeg.is_empty() {
            return Err(AppError::Media("aperçu vide".into()));
        }
        Ok(jpeg)
    }

    fn video_size(&self, path: &Path) -> Option<(u32, u32)> {
        parse_video_size(&probe(&inspect_args(path)))
    }
}

#[cfg(all(test, target_os = "windows"))]
#[path = "windows_capture_bench.rs"]
mod windows_capture_bench;
