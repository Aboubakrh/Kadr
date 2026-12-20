//! Doublures en mémoire des ports, pour tester les services sans système.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::error::{AppError, AppResult};
use super::library_service::LibraryService;
use super::overlay_service::OverlayService;
use super::ports::*;
use super::recording_service::{RecordingDeps, RecordingService};
use super::settings_service::SettingsService;
use super::shortcut_coordinator::ShortcutCoordinator;
use crate::domain::capture::{CaptureBackend, MonitorInfo, ResolvedCapture, WindowInfo};
use crate::domain::encoder::EncoderId;
use crate::domain::error::DomainError;
use crate::domain::geometry::{Point, Rect};
use crate::domain::overlay::PointerCapture;
use crate::domain::settings::{CameraSettings, Settings, ShortcutAction};
use crate::domain::video::{TrimRange, VideoMetadata};

pub fn monitor() -> MonitorInfo {
    MonitorInfo { id: "m1".into(), index: 0, name: "Écran 1".into(), bounds: Rect { x: 0, y: 0, width: 1920, height: 1080 }, scale_factor: 1.0 }
}

fn monitor_4k() -> MonitorInfo {
    MonitorInfo { id: "m2".into(), index: 1, name: "Écran 2".into(), bounds: Rect { x: 1920, y: 0, width: 3840, height: 2160 }, scale_factor: 2.0 }
}

#[derive(Default)]
pub struct MemorySettings(Mutex<Option<Settings>>);

impl MemorySettings {
    pub fn saved(&self) -> Option<Settings> {
        self.0.lock().ok().and_then(|s| s.clone())
    }
}

impl SettingsRepository for MemorySettings {
    fn load(&self) -> AppResult<Option<Settings>> {
        Ok(self.saved())
    }
    fn save(&self, settings: &Settings) -> AppResult<()> {
        *self.0.lock()? = Some(settings.clone());
        Ok(())
    }
    fn default_directory(&self) -> String {
        "/videos/Kadr".into()
    }
}

#[derive(Default)]
pub struct RecordingPublisher(Mutex<Vec<AppEvent>>);

impl RecordingPublisher {
    pub fn events(&self) -> Vec<AppEvent> {
        self.0.lock().map(|e| e.clone()).unwrap_or_default()
    }
}

impl EventPublisher for RecordingPublisher {
    fn publish(&self, event: AppEvent) {
        if let Ok(mut events) = self.0.lock() {
            events.push(event);
        }
    }
}

#[derive(Default)]
pub struct FakeWindows {
    input: Mutex<Option<PointerCapture>>,
    input_regions: bool,
    cursor: Mutex<Option<Point>>,
    fail_enter: AtomicBool,
}

impl FakeWindows {
    pub fn with_input_regions() -> Self {
        Self { input_regions: true, ..Self::default() }
    }
    pub fn input(&self) -> Option<PointerCapture> {
        self.input.lock().ok().and_then(|p| p.clone())
    }
    pub fn move_cursor(&self, x: i32, y: i32) {
        if let Ok(mut cursor) = self.cursor.lock() {
            *cursor = Some(Point { x, y });
        }
    }
    pub fn fail_next_enter(&self) {
        self.fail_enter.store(true, Ordering::SeqCst);
    }
}

impl WindowGateway for FakeWindows {
    fn enter_selection(&self, _: &MonitorInfo) -> AppResult<()> {
        Ok(())
    }
    fn enter_recording(&self, _: &ResolvedCapture, _: &CameraSettings) -> AppResult<()> {
        if self.fail_enter.swap(false, Ordering::SeqCst) {
            return Err(AppError::Window("échec simulé".into()));
        }
        Ok(())
    }
    fn exit_recording(&self) -> AppResult<()> {
        Ok(())
    }
    fn apply_camera(&self, _: &CameraSettings) -> AppResult<()> {
        Ok(())
    }
    fn supports_input_regions(&self) -> bool {
        self.input_regions
    }
    fn set_overlay_input(&self, capture: &PointerCapture) -> AppResult<()> {
        *self.input.lock()? = Some(capture.clone());
        Ok(())
    }
    fn cursor_position(&self) -> Option<Point> {
        self.cursor.lock().ok().and_then(|c| *c)
    }
    fn allow_media_directory(&self, _: &Path) -> AppResult<()> {
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeMedia {
    probed: Mutex<Option<(u32, u32)>>,
    open_captures: AtomicUsize,
    segments: AtomicUsize,
    running: Arc<AtomicUsize>,
    concatenated: AtomicUsize,
}

impl FakeMedia {
    pub fn segment_count(&self) -> usize {
        self.segments.load(Ordering::SeqCst)
    }
    pub fn running(&self) -> usize {
        self.running.load(Ordering::SeqCst)
    }
    pub fn concatenated(&self) -> usize {
        self.concatenated.load(Ordering::SeqCst)
    }
    /// Taille « lue dans le fichier », distincte de l'estimation du plan.
    pub fn set_probed_size(&self, size: (u32, u32)) {
        if let Ok(mut probed) = self.probed.lock() {
            *probed = Some(size);
        }
    }
    pub fn open_captures(&self) -> usize {
        self.open_captures.load(Ordering::SeqCst)
    }
}

struct FakeSegment(Arc<AtomicUsize>);

impl SegmentHandle for FakeSegment {
    fn finish(self: Box<Self>) -> AppResult<()> {
        self.0.fetch_sub(1, Ordering::SeqCst);
        Ok(())
    }
}

impl MediaEngine for FakeMedia {
    fn available_encoders(&self) -> Vec<EncoderId> {
        vec![EncoderId::Libx264]
    }
    fn system_audio_available(&self) -> bool {
        true
    }
    fn capture_backend(&self) -> CaptureBackend {
        CaptureBackend::Direct
    }
    fn open_capture(&self, _: &ResolvedCapture) -> AppResult<()> {
        self.open_captures.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    fn close_capture(&self) {
        self.open_captures.fetch_sub(1, Ordering::SeqCst);
    }
    fn start_segment(&self, _: &CapturePlan, _: &Path) -> AppResult<Box<dyn SegmentHandle>> {
        self.segments.fetch_add(1, Ordering::SeqCst);
        self.running.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(FakeSegment(self.running.clone())))
    }
    fn concat(&self, segments: &[PathBuf], _: &Path) -> AppResult<()> {
        self.concatenated.store(segments.len(), Ordering::SeqCst);
        Ok(())
    }
    fn trim(&self, _: &Path, _: &Path, _: TrimRange, _: EncoderId) -> AppResult<()> {
        Ok(())
    }
    fn thumbnail(&self, _: &Path, _: &Path, _: u64) -> AppResult<()> {
        Ok(())
    }
    fn preview_jpeg(&self, _: &ResolvedCapture) -> AppResult<Vec<u8>> {
        Ok(vec![0xFF, 0xD8])
    }
    fn video_size(&self, _: &Path) -> Option<(u32, u32)> {
        self.probed.lock().ok().and_then(|p| *p)
    }
}

#[derive(Default)]
pub struct MemoryVideos(Mutex<BTreeMap<String, VideoMetadata>>);

impl MemoryVideos {
    pub fn saved_ids(&self) -> Vec<String> {
        self.0.lock().map(|m| m.keys().cloned().collect()).unwrap_or_default()
    }
}

impl VideoRepository for MemoryVideos {
    fn layout(&self, directory: &Path, id: &str) -> VideoLayout {
        VideoLayout {
            video: directory.join(format!("{id}.mp4")),
            thumbnail: directory.join(format!("{id}.jpg")),
            segments: directory.join(id),
        }
    }
    fn list(&self, _: &Path) -> AppResult<Vec<VideoMetadata>> {
        Ok(self.0.lock()?.values().cloned().collect())
    }
    fn find(&self, _: &Path, id: &str) -> AppResult<VideoMetadata> {
        self.0.lock()?.get(id).cloned().ok_or_else(|| DomainError::NotFound(id.into()).into())
    }
    fn save(&self, _: &Path, video: &VideoMetadata) -> AppResult<()> {
        self.0.lock()?.insert(video.id.clone(), video.clone());
        Ok(())
    }
    fn delete(&self, _: &Path, id: &str) -> AppResult<()> {
        self.0.lock()?.remove(id);
        Ok(())
    }
    fn file_size(&self, _: &Path) -> AppResult<u64> {
        Ok(1024)
    }
    fn prepare_dir(&self, _: &Path) -> AppResult<()> {
        Ok(())
    }
    fn remove_dir(&self, _: &Path) -> AppResult<()> {
        Ok(())
    }
    fn copy(&self, _: &Path, _: &Path) -> AppResult<()> {
        Ok(())
    }
    fn replace(&self, _: &Path, _: &Path) -> AppResult<()> {
        Ok(())
    }
}

#[derive(Default)]
pub struct ManualClock(AtomicU64);

impl ManualClock {
    pub fn advance(&self, ms: u64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
    fn now_iso(&self) -> String {
        format!("2026-01-01T00:00:{:02}Z", self.now_ms() / 1000 % 60)
    }
    fn recording_title(&self) -> String {
        "Enregistrement".into()
    }
}

struct FakeTargets;

impl CaptureTargets for FakeTargets {
    fn monitors(&self) -> AppResult<Vec<MonitorInfo>> {
        Ok(vec![monitor(), monitor_4k()])
    }
    fn windows(&self) -> AppResult<Vec<WindowInfo>> {
        Ok(Vec::new())
    }
}

struct NoopRegistrar;

impl ShortcutRegistrar for NoopRegistrar {
    fn register(&self, _: &[(ShortcutAction, String)]) -> AppResult<()> {
        Ok(())
    }
}

pub struct Harness {
    pub recording: RecordingService,
    pub library: LibraryService,
    pub settings: Arc<SettingsService>,
    pub media: Arc<FakeMedia>,
    pub videos: Arc<MemoryVideos>,
    pub windows: Arc<FakeWindows>,
    pub clock: Arc<ManualClock>,
}

pub fn harness() -> Harness {
    let publisher = Arc::new(RecordingPublisher::default());
    let settings = Arc::new(SettingsService::new(Arc::new(MemorySettings::default()), publisher.clone()).expect("réglages"));
    let media = Arc::new(FakeMedia::default());
    let videos = Arc::new(MemoryVideos::default());
    let windows = Arc::new(FakeWindows::default());
    let clock = Arc::new(ManualClock::default());
    let overlay = Arc::new(OverlayService::new(windows.clone(), publisher.clone()));
    let recording = RecordingService::new(RecordingDeps {
        settings: settings.clone(),
        media: media.clone(),
        videos: videos.clone(),
        targets: Arc::new(FakeTargets),
        windows: windows.clone(),
        overlay,
        shortcuts: Arc::new(ShortcutCoordinator::new(Arc::new(NoopRegistrar))),
        publisher: publisher.clone(),
        clock: clock.clone(),
    });
    let library = LibraryService::new(settings.clone(), videos.clone(), media.clone(), windows.clone(), publisher);
    Harness { recording, library, settings, media, videos, windows, clock }
}
