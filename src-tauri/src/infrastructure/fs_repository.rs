//! Persistance locale : réglages JSON et vidéos (`<dossier>/<id>.mp4` + métadonnées `.kadr/`).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::application::error::AppResult;
use crate::application::ports::{SettingsRepository, VideoLayout, VideoRepository};
use crate::domain::error::DomainError;
use crate::domain::settings::Settings;
use crate::domain::video::VideoMetadata;

const META_DIR: &str = ".kadr";

/// Écriture atomique : fichier temporaire puis renommage.
fn write_atomic(path: &Path, contents: &[u8]) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, contents)?;
    fs::rename(&temporary, path)?;
    Ok(())
}

fn remove_if_exists(path: &Path) -> AppResult<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

pub struct JsonSettingsRepository {
    path: PathBuf,
    default_directory: PathBuf,
}

impl JsonSettingsRepository {
    pub fn new(path: PathBuf, default_directory: PathBuf) -> Self {
        Self { path, default_directory }
    }
}

impl SettingsRepository for JsonSettingsRepository {
    fn load(&self) -> AppResult<Option<Settings>> {
        match fs::read(&self.path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).ok()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn save(&self, settings: &Settings) -> AppResult<()> {
        write_atomic(&self.path, &serde_json::to_vec_pretty(settings)?)
    }

    fn default_directory(&self) -> String {
        self.default_directory.to_string_lossy().into_owned()
    }
}

pub struct FsVideoRepository;

impl FsVideoRepository {
    fn metadata_path(directory: &Path, id: &str) -> PathBuf {
        directory.join(META_DIR).join(format!("{id}.json"))
    }
}

impl VideoRepository for FsVideoRepository {
    fn layout(&self, directory: &Path, id: &str) -> VideoLayout {
        VideoLayout {
            video: directory.join(format!("{id}.mp4")),
            thumbnail: directory.join(META_DIR).join(format!("{id}.jpg")),
            segments: directory.join(META_DIR).join("segments").join(id),
        }
    }

    fn list(&self, directory: &Path) -> AppResult<Vec<VideoMetadata>> {
        let entries = match fs::read_dir(directory.join(META_DIR)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };
        let mut videos = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "json") {
                let parsed = fs::read(&path).ok().and_then(|b| serde_json::from_slice::<VideoMetadata>(&b).ok());
                if let Some(mut video) = parsed.filter(|v| Path::new(&v.path).is_file()) {
                    video.size_bytes = self.file_size(Path::new(&video.path))?;
                    videos.push(video);
                }
            }
        }
        Ok(videos)
    }

    fn find(&self, directory: &Path, id: &str) -> AppResult<VideoMetadata> {
        let bytes = fs::read(Self::metadata_path(directory, id))
            .map_err(|_| DomainError::NotFound(format!("vidéo {id}")))?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    fn save(&self, directory: &Path, video: &VideoMetadata) -> AppResult<()> {
        write_atomic(&Self::metadata_path(directory, &video.id), &serde_json::to_vec_pretty(video)?)
    }

    fn delete(&self, directory: &Path, id: &str) -> AppResult<()> {
        let layout = self.layout(directory, id);
        remove_if_exists(&layout.video)?;
        remove_if_exists(&layout.thumbnail)?;
        remove_if_exists(&Self::metadata_path(directory, id))
    }

    fn file_size(&self, path: &Path) -> AppResult<u64> {
        Ok(fs::metadata(path)?.len())
    }

    fn prepare_dir(&self, path: &Path) -> AppResult<()> {
        Ok(fs::create_dir_all(path)?)
    }

    fn remove_dir(&self, path: &Path) -> AppResult<()> {
        match fs::remove_dir_all(path) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }

    fn copy(&self, from: &Path, to: &Path) -> AppResult<()> {
        fs::copy(from, to)?;
        Ok(())
    }

    fn replace(&self, from: &Path, to: &Path) -> AppResult<()> {
        Ok(fs::rename(from, to)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn video(dir: &Path, id: &str) -> VideoMetadata {
        VideoMetadata {
            id: id.into(),
            title: "Démo".into(),
            path: dir.join(format!("{id}.mp4")).to_string_lossy().into_owned(),
            thumbnail_path: None,
            created_at: "2026-01-01T00:00:00Z".into(),
            duration_ms: 1_000,
            width: 1920,
            height: 1080,
            fps: 60,
            size_bytes: 0,
        }
    }

    #[test]
    fn lists_only_videos_whose_file_exists() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let repo = FsVideoRepository;
        fs::write(dir.path().join("a.mp4"), b"12345")?;
        repo.save(dir.path(), &video(dir.path(), "a"))?;
        repo.save(dir.path(), &video(dir.path(), "orphan"))?;
        let listed = repo.list(dir.path())?;
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].size_bytes, 5);
        repo.delete(dir.path(), "a")?;
        assert!(repo.list(dir.path())?.is_empty());
        Ok(())
    }

    #[test]
    fn settings_round_trip() -> AppResult<()> {
        let dir = tempfile::tempdir()?;
        let repo = JsonSettingsRepository::new(dir.path().join("settings.json"), dir.path().join("Kadr"));
        assert!(repo.load()?.is_none());
        let settings = Settings::with_directory(repo.default_directory());
        repo.save(&settings)?;
        assert_eq!(repo.load()?, Some(settings));
        Ok(())
    }
}
