//! Adaptateur `MediaEngine` : capture, encodage matériel et montage via FFmpeg.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use super::audio_devices::{self, AudioDevices};
use super::ffmpeg_command::{
    concat_args, concat_list, encoder_profile, encoder_test_args, preview_args, record_args, thumbnail_args,
    trim_args, video_input,
};
use super::ffmpeg_process::{probe, run, LiveProcess};
use crate::application::error::{AppError, AppResult};
use crate::application::ports::{CapturePlan, MediaEngine, SegmentHandle};
use crate::domain::capture::ResolvedCapture;
use crate::domain::encoder::EncoderId;
use crate::domain::video::TrimRange;

const WARMUP: Duration = Duration::from_millis(600);
const STOP_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct FfmpegEngine {
    encoders: OnceLock<Vec<EncoderId>>,
    audio: OnceLock<AudioDevices>,
}

impl FfmpegEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lance la détection (encodeurs, audio) pour qu'elle soit prête au premier usage.
    pub fn warm_up(&self) {
        self.available_encoders();
        self.audio_devices();
    }

    fn audio_devices(&self) -> &AudioDevices {
        self.audio.get_or_init(audio_devices::detect)
    }

    pub fn system_audio_input(&self) -> Option<Vec<String>> {
        self.audio_devices().system.clone()
    }
}

fn detect_encoders() -> Vec<EncoderId> {
    let listing = probe(&["-hide_banner".to_owned(), "-encoders".to_owned()]);
    let listed = |id: EncoderId| listing.split_whitespace().any(|word| word == id.ffmpeg_name());
    EncoderId::PRIORITY
        .into_iter()
        .filter(|id| listed(*id))
        .filter(|id| !id.is_hardware() || run(&encoder_test_args(&encoder_profile(*id, 30)), "test").is_ok())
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

    fn start_segment(&self, plan: &CapturePlan, output: &Path) -> AppResult<Box<dyn SegmentHandle>> {
        let devices = self.audio_devices();
        let audio: Vec<Vec<String>> = [
            plan.microphone.then(|| devices.microphone.clone()).flatten(),
            plan.system_audio.then(|| devices.system.clone()).flatten(),
        ]
        .into_iter()
        .flatten()
        .collect();
        let video = video_input(&plan.capture, plan.fps);
        let args = record_args(plan, &video, &audio, output);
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
        let jpeg = run(&preview_args(&video_input(capture, 5)), "aperçu")?;
        if jpeg.is_empty() {
            return Err(AppError::Media("aperçu vide".into()));
        }
        Ok(jpeg)
    }
}
