use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::error::{AppError, AppResult};
use super::overlay_service::OverlayService;
use super::ports::{
    AppEvent, CapturePlan, CaptureTargets, Clock, EventPublisher, MediaEngine, SegmentHandle,
    VideoLayout, VideoRepository, WindowGateway,
};
use super::settings_service::SettingsService;
use super::shortcut_coordinator::ShortcutCoordinator;
use super::capture_service::resolve_capture;
use crate::domain::capture::RecordingConfig;
use crate::domain::encoder::select_encoder;
use crate::domain::error::DomainError;
use crate::domain::overlay::OverlayPhase;
use crate::domain::recording::{RecordingEvent, RecordingEventKind, RecordingState};
use crate::domain::settings::CameraSettings;
use crate::domain::video::VideoMetadata;

pub struct RecordingDeps {
    pub settings: Arc<SettingsService>,
    pub media: Arc<dyn MediaEngine>,
    pub videos: Arc<dyn VideoRepository>,
    pub targets: Arc<dyn CaptureTargets>,
    pub windows: Arc<dyn WindowGateway>,
    pub overlay: Arc<OverlayService>,
    pub shortcuts: Arc<ShortcutCoordinator>,
    pub publisher: Arc<dyn EventPublisher>,
    pub clock: Arc<dyn Clock>,
}

struct Session {
    id: String,
    directory: PathBuf,
    layout: VideoLayout,
    plan: CapturePlan,
    segments: Vec<PathBuf>,
    running: Option<Box<dyn SegmentHandle>>,
}

struct Inner {
    state: RecordingState,
    session: Option<Session>,
}

/// Orchestration d'un enregistrement : un pipeline FFmpeg par segment,
/// un segment par période active, concaténés à l'arrêt.
pub struct RecordingService {
    deps: RecordingDeps,
    inner: Mutex<Inner>,
}

impl RecordingService {
    pub fn new(deps: RecordingDeps) -> Self {
        Self { deps, inner: Mutex::new(Inner { state: RecordingState::default(), session: None }) }
    }

    pub fn state(&self) -> AppResult<RecordingState> {
        Ok(self.inner.lock()?.state)
    }

    pub fn begin_region_selection(&self, monitor_id: &str) -> AppResult<()> {
        if self.inner.lock()?.state.is_active() {
            return Err(AppError::Busy);
        }
        let monitor = self
            .deps
            .targets
            .monitors()?
            .into_iter()
            .find(|m| m.id == monitor_id)
            .ok_or_else(|| DomainError::NotFound(format!("écran {monitor_id}")))?;
        self.deps.overlay.set_phase(OverlayPhase::Selecting, Some(monitor.clone()))?;
        self.deps.windows.enter_selection(&monitor)
    }

    pub fn cancel_region_selection(&self) -> AppResult<()> {
        self.deps.overlay.set_phase(OverlayPhase::Hidden, None)?;
        self.deps.windows.exit_recording()
    }

    pub fn start(&self, config: &RecordingConfig) -> AppResult<RecordingState> {
        let mut inner = self.inner.lock()?;
        if !inner.state.can(RecordingEventKind::Start) {
            return Err(AppError::Busy);
        }
        let settings = self.deps.settings.get()?;
        let capture = resolve_capture(self.deps.targets.as_ref(), &config.target)?;
        let plan = CapturePlan {
            capture,
            fps: settings.video.frame_rate,
            max_height: settings.video.resolution.height(),
            encoder: select_encoder(settings.video.encoder, &self.deps.media.available_encoders()),
            microphone: config.microphone,
            system_audio: config.system_audio && self.deps.media.system_audio_available(),
        };
        self.deps.media.open_capture(&plan.capture)?;
        let mut session = match self.open_session(plan, &settings.storage.directory) {
            Ok(session) => session,
            Err(error) => {
                self.deps.media.close_capture();
                return Err(error);
            }
        };
        if let Err(error) = self.activate_ui(&session, &settings.camera) {
            self.rollback(&mut session);
            return Err(error);
        }
        let next = inner.state.apply(self.event(RecordingEventKind::Start))?;
        inner.session = Some(session);
        Ok(self.commit(&mut inner, next))
    }

    fn open_session(&self, plan: CapturePlan, directory: &str) -> AppResult<Session> {
        let id = uuid::Uuid::new_v4().to_string();
        let directory = PathBuf::from(directory);
        let layout = self.deps.videos.layout(&directory, &id);
        self.deps.videos.prepare_dir(&layout.segments)?;
        let mut session = Session { id, directory, layout, plan, segments: Vec::new(), running: None };
        if let Err(error) = self.open_segment(&mut session) {
            self.deps.videos.remove_dir(&session.layout.segments).ok();
            return Err(error);
        }
        Ok(session)
    }

    pub fn pause(&self) -> AppResult<RecordingState> {
        let mut inner = self.inner.lock()?;
        let next = inner.state.apply(self.event(RecordingEventKind::Pause))?;
        let session = inner.session.as_mut().ok_or(AppError::Poisoned)?;
        if let Some(running) = session.running.take() {
            running.finish()?;
        }
        Ok(self.commit(&mut inner, next))
    }

    pub fn resume(&self) -> AppResult<RecordingState> {
        let mut inner = self.inner.lock()?;
        let next = inner.state.apply(self.event(RecordingEventKind::Resume))?;
        let session = inner.session.as_mut().ok_or(AppError::Poisoned)?;
        self.open_segment(session)?;
        Ok(self.commit(&mut inner, next))
    }

    pub fn stop(&self) -> AppResult<VideoMetadata> {
        let mut inner = self.inner.lock()?;
        let stop = self.event(RecordingEventKind::Stop);
        let duration_ms = inner.state.elapsed_ms(stop.at_ms);
        let next = inner.state.apply(stop)?;
        let mut session = inner.session.take().ok_or(AppError::Poisoned)?;
        self.commit(&mut inner, next);
        drop(inner);

        let running = session.running.take();
        let finished = running.map_or(Ok(()), |r| r.finish());
        self.deps.media.close_capture();
        self.deps.overlay.set_phase(OverlayPhase::Hidden, None)?;
        self.deps.shortcuts.recording_changed(false)?;
        self.deps.windows.exit_recording()?;
        finished?;
        let video = self.finalize(&session, duration_ms)?;
        self.deps.publisher.publish(AppEvent::Library { selected: Some(video.id.clone()) });
        Ok(video)
    }

    fn activate_ui(&self, session: &Session, camera: &CameraSettings) -> AppResult<()> {
        let monitor = session.plan.capture.monitor.clone();
        self.deps.overlay.set_phase(OverlayPhase::Recording, Some(monitor))?;
        self.deps.windows.enter_recording(&session.plan.capture, camera)?;
        self.deps.shortcuts.recording_changed(true)
    }

    /// Démarrage avorté : on arrête FFmpeg et on restaure l'interface, au mieux.
    fn rollback(&self, session: &mut Session) {
        let finished = session.running.take().map_or(Ok(()), |r| r.finish());
        self.deps.media.close_capture();
        let restored = self
            .deps
            .overlay
            .set_phase(OverlayPhase::Hidden, None)
            .and_then(|()| self.deps.windows.exit_recording())
            .and_then(|()| self.deps.videos.remove_dir(&session.layout.segments));
        for error in [finished.err(), restored.err()].into_iter().flatten() {
            self.deps.publisher.publish(AppEvent::Failure(error.to_string()));
        }
    }

    fn open_segment(&self, session: &mut Session) -> AppResult<()> {
        let path = session.layout.segments.join(format!("segment-{:03}.mkv", session.segments.len()));
        let handle = self.deps.media.start_segment(&session.plan, &path)?;
        session.segments.push(path);
        session.running = Some(handle);
        Ok(())
    }

    fn finalize(&self, session: &Session, duration_ms: u64) -> AppResult<VideoMetadata> {
        let layout = &session.layout;
        self.deps.media.concat(&session.segments, &layout.video)?;
        let thumbnail = self.thumbnail(&layout.video, &layout.thumbnail, duration_ms);
        let (width, height) = self.deps.media.video_size(&layout.video).unwrap_or_else(|| session.plan.output_size());
        let video = VideoMetadata {
            id: session.id.clone(),
            title: self.deps.clock.recording_title(),
            path: layout.video.to_string_lossy().into_owned(),
            thumbnail_path: thumbnail,
            created_at: self.deps.clock.now_iso(),
            duration_ms,
            width,
            height,
            fps: session.plan.fps,
            size_bytes: self.deps.videos.file_size(&layout.video)?,
        };
        self.deps.videos.save(&session.directory, &video)?;
        self.deps.videos.remove_dir(&layout.segments)?;
        Ok(video)
    }

    /// La vignette est facultative : son échec ne compromet pas la vidéo.
    fn thumbnail(&self, video: &Path, output: &Path, duration_ms: u64) -> Option<String> {
        let at = (duration_ms / 10).min(1_000);
        self.deps.media.thumbnail(video, output, at).ok().map(|()| output.to_string_lossy().into_owned())
    }

    fn event(&self, kind: RecordingEventKind) -> RecordingEvent {
        RecordingEvent { kind, at_ms: self.deps.clock.now_ms() }
    }

    fn commit(&self, inner: &mut Inner, next: RecordingState) -> RecordingState {
        inner.state = next;
        self.deps.publisher.publish(AppEvent::Recording(next));
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::test_support::{harness, Harness};
    use crate::domain::capture::CaptureTarget;
    use crate::domain::recording::RecordingStatus;

    fn config() -> RecordingConfig {
        RecordingConfig { target: CaptureTarget::Screen { monitor_id: "m1".into() }, microphone: true, system_audio: true }
    }

    #[test]
    fn records_one_segment_per_active_period() {
        let Harness { recording, media, videos, clock, .. } = harness();
        recording.start(&config()).expect("start");
        clock.advance(3_000);
        assert_eq!(recording.pause().expect("pause").status, RecordingStatus::Paused);
        clock.advance(10_000);
        recording.resume().expect("resume");
        clock.advance(2_000);
        let video = recording.stop().expect("stop");
        assert_eq!(media.segment_count(), 2);
        assert_eq!(media.concatenated(), 2);
        assert_eq!(video.duration_ms, 5_000);
        assert_eq!((video.width, video.height), (1920, 1080));
        assert_eq!(videos.saved_ids(), vec![video.id]);
        assert_eq!(media.open_captures(), 0);
        assert_eq!(recording.state().expect("state"), RecordingState::default());
    }

    #[test]
    fn refuses_to_start_twice() {
        let Harness { recording, .. } = harness();
        recording.start(&config()).expect("start");
        assert!(matches!(recording.start(&config()), Err(AppError::Busy)));
    }

    #[test]
    fn rolls_back_when_windows_fail() {
        let Harness { recording, media, windows, .. } = harness();
        windows.fail_next_enter();
        assert!(recording.start(&config()).is_err());
        assert_eq!(media.running(), 0);
        assert_eq!(media.open_captures(), 0);
        assert_eq!(recording.state().expect("state").status, RecordingStatus::Idle);
    }

    #[test]
    fn scales_output_to_configured_height() {
        let Harness { recording, settings, .. } = harness();
        let mut next = settings.get().expect("settings");
        next.video.resolution = crate::domain::settings::Resolution::Hd;
        settings.update(next).expect("update");
        let target = CaptureTarget::Screen { monitor_id: "m2".into() };
        recording.start(&RecordingConfig { target, microphone: false, system_audio: false }).expect("start");
        let video = recording.stop().expect("stop");
        assert_eq!((video.width, video.height), (1920, 1080));
    }

    /// Fenêtre choisie par le système : la taille réelle vient du fichier produit.
    #[test]
    fn metadata_uses_the_size_read_from_the_video() {
        let Harness { recording, media, .. } = harness();
        media.set_probed_size((1280, 718));
        let target = CaptureTarget::Window { window_id: None };
        recording.start(&RecordingConfig { target, microphone: false, system_audio: false }).expect("start");
        assert_eq!(media.open_captures(), 1);
        let video = recording.stop().expect("stop");
        assert_eq!((video.width, video.height), (1280, 718));
    }
}
