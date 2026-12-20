use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::error::AppResult;
use super::ports::{AppEvent, EventPublisher, MediaEngine, SettingsObserver, VideoRepository, WindowGateway};
use super::settings_service::SettingsService;
use crate::domain::encoder::select_encoder;
use crate::domain::settings::Settings;
use crate::domain::video::{normalize_title, TrimRange, VideoMetadata};

/// Vidéos locales : consultation, renommage, découpe, suppression, export.
pub struct LibraryService {
    settings: Arc<SettingsService>,
    videos: Arc<dyn VideoRepository>,
    media: Arc<dyn MediaEngine>,
    windows: Arc<dyn WindowGateway>,
    publisher: Arc<dyn EventPublisher>,
}

impl LibraryService {
    pub fn new(
        settings: Arc<SettingsService>,
        videos: Arc<dyn VideoRepository>,
        media: Arc<dyn MediaEngine>,
        windows: Arc<dyn WindowGateway>,
        publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self { settings, videos, media, windows, publisher }
    }

    fn directory(&self) -> AppResult<PathBuf> {
        Ok(PathBuf::from(self.settings.get()?.storage.directory))
    }

    pub fn list(&self) -> AppResult<Vec<VideoMetadata>> {
        let mut videos = self.videos.list(&self.directory()?)?;
        videos.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(videos)
    }

    pub fn rename(&self, id: &str, title: &str) -> AppResult<VideoMetadata> {
        let directory = self.directory()?;
        let mut video = self.videos.find(&directory, id)?;
        video.title = normalize_title(title)?;
        self.videos.save(&directory, &video)?;
        self.changed(Some(id));
        Ok(video)
    }

    pub fn delete(&self, id: &str) -> AppResult<()> {
        self.videos.delete(&self.directory()?, id)?;
        self.changed(None);
        Ok(())
    }

    /// Ré-encode la plage conservée (découpe précise à l'image) puis remplace l'original.
    pub fn trim(&self, id: &str, range: TrimRange) -> AppResult<VideoMetadata> {
        let directory = self.directory()?;
        let mut video = self.videos.find(&directory, id)?;
        range.validate(video.duration_ms)?;
        let settings = self.settings.get()?;
        let encoder = select_encoder(settings.video.encoder, &self.media.available_encoders());
        let source = PathBuf::from(&video.path);
        let layout = self.videos.layout(&directory, id);
        let temporary = source.with_extension("trim.mp4");
        self.media.trim(&source, &temporary, range, encoder)?;
        self.videos.replace(&temporary, &source)?;
        video.duration_ms = range.duration_ms();
        video.size_bytes = self.videos.file_size(&source)?;
        let at = (video.duration_ms / 10).min(1_000);
        video.thumbnail_path = self
            .media
            .thumbnail(&source, &layout.thumbnail, at)
            .ok()
            .map(|()| layout.thumbnail.to_string_lossy().into_owned());
        self.videos.save(&directory, &video)?;
        self.changed(Some(id));
        Ok(video)
    }

    pub fn export(&self, id: &str, destination: &Path) -> AppResult<()> {
        let video = self.videos.find(&self.directory()?, id)?;
        self.videos.copy(Path::new(&video.path), destination)
    }

    fn changed(&self, selected: Option<&str>) {
        self.publisher.publish(AppEvent::Library { selected: selected.map(str::to_owned) });
    }
}

/// Le dossier de stockage doit rester lisible par le lecteur (protocole asset).
impl SettingsObserver for LibraryService {
    fn settings_changed(&self, previous: &Settings, next: &Settings) -> AppResult<()> {
        let directory = Path::new(&next.storage.directory);
        self.videos.prepare_dir(directory)?;
        self.windows.allow_media_directory(directory)?;
        if previous.storage.directory != next.storage.directory {
            self.changed(None);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::application::test_support::{harness, Harness};
    use crate::domain::capture::{CaptureTarget, RecordingConfig};
    use crate::domain::video::TrimRange;

    fn recorded(h: &Harness) -> String {
        let target = CaptureTarget::Screen { monitor_id: "m1".into() };
        h.recording.start(&RecordingConfig { target, microphone: true, system_audio: false }).expect("start");
        h.clock.advance(10_000);
        h.recording.stop().expect("stop").id
    }

    #[test]
    fn renames_and_trims_videos() {
        let h = harness();
        let id = recorded(&h);
        let renamed = h.library.rename(&id, "  Revue   Prototype ").expect("rename");
        assert_eq!(renamed.title, "Revue Prototype");
        let trimmed = h.library.trim(&id, TrimRange { start_ms: 1_000, end_ms: 4_000 }).expect("trim");
        assert_eq!(trimmed.duration_ms, 3_000);
        assert_eq!(h.library.list().expect("list")[0].duration_ms, 3_000);
    }

    #[test]
    fn deletes_videos() {
        let h = harness();
        let id = recorded(&h);
        h.library.delete(&id).expect("delete");
        assert!(h.library.list().expect("list").is_empty());
    }
}
