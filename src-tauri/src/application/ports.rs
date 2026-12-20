//! Interfaces que l'infrastructure implémente (inversion de dépendance).

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::error::AppResult;
use crate::domain::capture::{CaptureBackend, MonitorInfo, ResolvedCapture, WindowInfo};
use crate::domain::encoder::EncoderId;
use crate::domain::geometry::Point;
use crate::domain::overlay::{AnnotationTool, OverlayPhase, PointerCapture};
use crate::domain::recording::RecordingState;
use crate::domain::settings::{CameraSettings, Settings, ShortcutAction, ShortcutMap};
use crate::domain::video::{TrimRange, VideoMetadata};

pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
    fn now_iso(&self) -> String;
    /// Titre par défaut d'un enregistrement, en heure locale.
    fn recording_title(&self) -> String;
}

/// Paramètres complets d'un segment de capture.
#[derive(Debug, Clone, PartialEq)]
pub struct CapturePlan {
    pub capture: ResolvedCapture,
    pub fps: u32,
    pub max_height: u32,
    pub encoder: EncoderId,
    pub microphone: bool,
    pub system_audio: bool,
}

impl CapturePlan {
    /// Dimensions de sortie : réduction à la hauteur maximale, sans agrandissement.
    pub fn output_size(&self) -> (u32, u32) {
        let area = self.capture.area;
        if area.height <= self.max_height {
            return (area.width, area.height);
        }
        let width = u64::from(area.width) * u64::from(self.max_height) / u64::from(area.height);
        (u32::try_from(width).unwrap_or(area.width) & !1, self.max_height)
    }
}

pub trait SegmentHandle: Send {
    /// Termine proprement le segment (fin de fichier écrite).
    fn finish(self: Box<Self>) -> AppResult<()>;
}

pub trait MediaEngine: Send + Sync {
    fn available_encoders(&self) -> Vec<EncoderId>;
    fn system_audio_available(&self) -> bool;
    fn capture_backend(&self) -> CaptureBackend;
    /// Ouvre l'accès à la source pour toute la durée d'un enregistrement
    /// (sélecteur du système sous Wayland ; sans effet en capture directe).
    fn open_capture(&self, capture: &ResolvedCapture) -> AppResult<()>;
    fn close_capture(&self);
    fn start_segment(&self, plan: &CapturePlan, output: &Path) -> AppResult<Box<dyn SegmentHandle>>;
    fn concat(&self, segments: &[PathBuf], output: &Path) -> AppResult<()>;
    fn trim(&self, input: &Path, output: &Path, range: TrimRange, encoder: EncoderId) -> AppResult<()>;
    fn thumbnail(&self, input: &Path, output: &Path, at_ms: u64) -> AppResult<()>;
    fn preview_jpeg(&self, capture: &ResolvedCapture) -> AppResult<Vec<u8>>;
    /// Dimensions réelles d'une vidéo, lues dans le fichier.
    fn video_size(&self, path: &Path) -> Option<(u32, u32)>;
}

pub trait LevelMeter: Send + Sync {
    fn start(&self, on_level: Box<dyn Fn(f32) + Send>) -> AppResult<()>;
    fn stop(&self);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoLayout {
    pub video: PathBuf,
    pub thumbnail: PathBuf,
    pub segments: PathBuf,
}

pub trait SettingsRepository: Send + Sync {
    fn load(&self) -> AppResult<Option<Settings>>;
    fn save(&self, settings: &Settings) -> AppResult<()>;
    fn default_directory(&self) -> String;
}

pub trait VideoRepository: Send + Sync {
    fn layout(&self, directory: &Path, id: &str) -> VideoLayout;
    fn list(&self, directory: &Path) -> AppResult<Vec<VideoMetadata>>;
    fn find(&self, directory: &Path, id: &str) -> AppResult<VideoMetadata>;
    fn save(&self, directory: &Path, video: &VideoMetadata) -> AppResult<()>;
    fn delete(&self, directory: &Path, id: &str) -> AppResult<()>;
    fn file_size(&self, path: &Path) -> AppResult<u64>;
    fn prepare_dir(&self, path: &Path) -> AppResult<()>;
    fn remove_dir(&self, path: &Path) -> AppResult<()>;
    fn copy(&self, from: &Path, to: &Path) -> AppResult<()>;
    fn replace(&self, from: &Path, to: &Path) -> AppResult<()>;
}

pub trait CaptureTargets: Send + Sync {
    fn monitors(&self) -> AppResult<Vec<MonitorInfo>>;
    fn windows(&self) -> AppResult<Vec<WindowInfo>>;
}

pub trait WindowGateway: Send + Sync {
    fn enter_selection(&self, monitor: &MonitorInfo) -> AppResult<()>;
    fn enter_recording(&self, capture: &ResolvedCapture, camera: &CameraSettings) -> AppResult<()>;
    fn exit_recording(&self) -> AppResult<()>;
    fn apply_camera(&self, camera: &CameraSettings) -> AppResult<()>;
    /// Vrai si le système applique lui-même des zones de saisie au calque ;
    /// sinon le service suit le curseur et bascule tout le calque.
    fn supports_input_regions(&self) -> bool;
    fn set_overlay_input(&self, capture: &PointerCapture) -> AppResult<()>;
    fn cursor_position(&self) -> Option<Point>;
    fn allow_media_directory(&self, directory: &Path) -> AppResult<()>;
}

pub trait ShortcutRegistrar: Send + Sync {
    fn register(&self, bindings: &[(ShortcutAction, String)]) -> AppResult<()>;
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayState {
    pub phase: OverlayPhase,
    pub tool: AnnotationTool,
    pub monitor: Option<MonitorInfo>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AppEvent {
    Recording(RecordingState),
    Settings(Box<Settings>),
    Library { selected: Option<String> },
    Overlay(OverlayState),
    Shortcut(ShortcutAction),
    SystemAudioLevel(f32),
    Failure(String),
}

pub trait EventPublisher: Send + Sync {
    fn publish(&self, event: AppEvent);
}

pub trait SettingsObserver: Send + Sync {
    fn settings_changed(&self, previous: &Settings, next: &Settings) -> AppResult<()>;
}

/// Raccourcis à enregistrer selon l'état : les outils d'annotation ne sont
/// captés globalement que pendant l'enregistrement.
pub fn active_bindings(shortcuts: &ShortcutMap, recording: bool) -> Vec<(ShortcutAction, String)> {
    shortcuts
        .entries()
        .into_iter()
        .filter(|(action, _)| recording || *action == ShortcutAction::ToggleRecording)
        .map(|(action, key)| (action, key.to_owned()))
        .collect()
}
