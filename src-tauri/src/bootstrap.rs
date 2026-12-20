//! Racine de composition : instancie les adaptateurs et câble les services.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::application::camera_sync::CameraSync;
use crate::application::capture_service::CaptureService;
use crate::application::error::{AppError, AppResult};
use crate::application::library_service::LibraryService;
use crate::application::meter_service::MeterService;
use crate::application::overlay_service::OverlayService;
use crate::application::ports::{EventPublisher, WindowGateway};
use crate::application::recording_service::{RecordingDeps, RecordingService};
use crate::application::settings_service::SettingsService;
use crate::application::shortcut_coordinator::ShortcutCoordinator;
use crate::infrastructure::audio_meter::FfmpegLevelMeter;
use crate::infrastructure::capture_targets::TauriCaptureTargets;
use crate::infrastructure::ffmpeg_encoder::FfmpegEngine;
use crate::infrastructure::fs_repository::{FsVideoRepository, JsonSettingsRepository};
use crate::infrastructure::shortcut_adapter::TauriShortcutRegistrar;
use crate::infrastructure::system_clock::SystemClock;
use crate::infrastructure::tauri_events::TauriEventPublisher;
use crate::infrastructure::window_manager::TauriWindowManager;

/// Fréquence du suivi du curseur pour le click-through du calque (~30 Hz).
const CURSOR_POLL: Duration = Duration::from_millis(33);

pub struct AppState {
    pub settings: Arc<SettingsService>,
    pub recording: Arc<RecordingService>,
    pub overlay: Arc<OverlayService>,
    pub library: Arc<LibraryService>,
    pub capture: Arc<CaptureService>,
    pub meter: Arc<MeterService>,
}

fn paths(app: &AppHandle) -> AppResult<(PathBuf, PathBuf)> {
    let resolver = app.path();
    let config = resolver.app_config_dir().map_err(|e| AppError::Window(e.to_string()))?;
    let videos = resolver
        .video_dir()
        .or_else(|_| resolver.home_dir().map(|home| home.join("Videos")))
        .map_err(|e| AppError::Window(e.to_string()))?;
    Ok((config.join("settings.json"), videos.join("Kadr")))
}

pub fn build(app: &AppHandle) -> AppResult<AppState> {
    let (settings_path, default_videos) = paths(app)?;
    let publisher: Arc<dyn EventPublisher> = Arc::new(TauriEventPublisher::new(app.clone()));
    let windows: Arc<dyn WindowGateway> = Arc::new(TauriWindowManager::new(app.clone()));
    let engine = Arc::new(FfmpegEngine::new());
    let videos = Arc::new(FsVideoRepository);
    let targets = Arc::new(TauriCaptureTargets::new(app.clone()));

    let settings = Arc::new(SettingsService::new(
        Arc::new(JsonSettingsRepository::new(settings_path, default_videos)),
        publisher.clone(),
    )?);
    let overlay = Arc::new(OverlayService::new(windows.clone(), publisher.clone()));
    let shortcuts = Arc::new(ShortcutCoordinator::new(Arc::new(TauriShortcutRegistrar::new(app.clone(), publisher.clone()))));
    let library = Arc::new(LibraryService::new(settings.clone(), videos.clone(), engine.clone(), windows.clone(), publisher.clone()));
    settings.add_observer(shortcuts.clone())?;
    settings.add_observer(overlay.clone())?;
    settings.add_observer(library.clone())?;
    settings.add_observer(Arc::new(CameraSync::new(windows.clone())))?;

    let recording = Arc::new(RecordingService::new(RecordingDeps {
        settings: settings.clone(),
        media: engine.clone(),
        videos,
        targets: targets.clone(),
        windows,
        overlay: overlay.clone(),
        shortcuts,
        publisher: publisher.clone(),
        clock: Arc::new(SystemClock),
    }));
    let capture = Arc::new(CaptureService::new(targets, engine.clone()));
    let meter = Arc::new(MeterService::new(Arc::new(FfmpegLevelMeter::new(engine.clone())), publisher));

    thread::spawn(move || engine.warm_up());
    if overlay.needs_cursor_tracking() {
        spawn_cursor_tracking(overlay.clone());
    }
    Ok(AppState { settings, recording, overlay, library, capture, meter })
}

fn spawn_cursor_tracking(overlay: Arc<OverlayService>) {
    thread::spawn(move || loop {
        if let Err(error) = overlay.refresh() {
            eprintln!("[kadr] suivi du curseur : {error}");
        }
        thread::sleep(CURSOR_POLL);
    });
}
