//! VU-mètre de l'audio système, mesuré par FFmpeg sur la même entrée que l'enregistrement.

use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::ffmpeg_command::level_meter_args;
use super::ffmpeg_encoder::FfmpegEngine;
use super::ffmpeg_process::LiveProcess;
use crate::application::error::{AppError, AppResult};
use crate::application::ports::LevelMeter;

const RMS_KEY: &str = "lavfi.astats.Overall.RMS_level=";
const FLOOR_DB: f32 = -60.0;

/// Convertit une ligne `astats` (dBFS) en niveau normalisé 0..1.
pub fn parse_level(line: &str) -> Option<f32> {
    let value = line.trim().strip_prefix(RMS_KEY)?;
    let db: f32 = if value.contains("inf") { FLOOR_DB } else { value.parse().ok()? };
    Some(((db - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0))
}

pub struct FfmpegLevelMeter {
    engine: Arc<FfmpegEngine>,
    process: Mutex<Option<LiveProcess>>,
}

impl FfmpegLevelMeter {
    pub fn new(engine: Arc<FfmpegEngine>) -> Self {
        Self { engine, process: Mutex::new(None) }
    }
}

impl LevelMeter for FfmpegLevelMeter {
    fn start(&self, on_level: Box<dyn Fn(f32) + Send>) -> AppResult<()> {
        let mut slot = self.process.lock()?;
        if slot.is_some() {
            return Ok(());
        }
        let input = self
            .engine
            .system_audio_input()
            .ok_or_else(|| AppError::Media("audio système indisponible".into()))?;
        let mut process = LiveProcess::spawn(&level_meter_args(&input), Duration::from_millis(300), true)?;
        if let Some(stdout) = process.take_stdout() {
            thread::spawn(move || {
                BufReader::new(stdout)
                    .lines()
                    .map_while(Result::ok)
                    .filter_map(|line| parse_level(&line))
                    .for_each(on_level);
            });
        }
        *slot = Some(process);
        Ok(())
    }

    fn stop(&self) {
        if let Some(process) = self.process.lock().ok().and_then(|mut slot| slot.take()) {
            process.kill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_level;

    #[test]
    fn normalizes_rms_levels() {
        assert_eq!(parse_level("lavfi.astats.Overall.RMS_level=-60.0"), Some(0.0));
        assert_eq!(parse_level("lavfi.astats.Overall.RMS_level=-inf"), Some(0.0));
        assert_eq!(parse_level("lavfi.astats.Overall.RMS_level=0"), Some(1.0));
        let mid = parse_level("lavfi.astats.Overall.RMS_level=-30").unwrap_or_default();
        assert!((mid - 0.5).abs() < f32::EPSILON);
        assert_eq!(parse_level("frame:12 pts:1"), None);
    }
}
