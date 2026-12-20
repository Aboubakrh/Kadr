use std::sync::{Arc, RwLock};

use super::error::AppResult;
use super::ports::{AppEvent, EventPublisher, SettingsObserver, SettingsRepository};
use crate::domain::settings::Settings;

pub struct SettingsService {
    repository: Arc<dyn SettingsRepository>,
    publisher: Arc<dyn EventPublisher>,
    current: RwLock<Settings>,
    observers: RwLock<Vec<Arc<dyn SettingsObserver>>>,
}

impl SettingsService {
    /// Charge les réglages persistés ; des réglages absents ou invalides sont remplacés par les défauts.
    pub fn new(repository: Arc<dyn SettingsRepository>, publisher: Arc<dyn EventPublisher>) -> AppResult<Self> {
        let loaded = repository.load()?.filter(|s| s.validate().is_ok());
        let settings = loaded.unwrap_or_else(|| Settings::with_directory(repository.default_directory()));
        Ok(Self {
            repository,
            publisher,
            current: RwLock::new(settings),
            observers: RwLock::new(Vec::new()),
        })
    }

    pub fn add_observer(&self, observer: Arc<dyn SettingsObserver>) -> AppResult<()> {
        let current = self.get()?;
        observer.settings_changed(&current, &current)?;
        self.observers.write()?.push(observer);
        Ok(())
    }

    pub fn get(&self) -> AppResult<Settings> {
        Ok(self.current.read()?.clone())
    }

    pub fn update(&self, next: Settings) -> AppResult<Settings> {
        next.validate()?;
        let previous = self.get()?;
        if previous == next {
            return Ok(next);
        }
        let observers = self.observers.read()?.clone();
        for observer in &observers {
            observer.settings_changed(&previous, &next)?;
        }
        self.repository.save(&next)?;
        *self.current.write()? = next.clone();
        self.publisher.publish(AppEvent::Settings(Box::new(next.clone())));
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::test_support::{MemorySettings, RecordingPublisher};

    fn service() -> (SettingsService, Arc<MemorySettings>, Arc<RecordingPublisher>) {
        let repo = Arc::new(MemorySettings::default());
        let publisher = Arc::new(RecordingPublisher::default());
        let service = SettingsService::new(repo.clone(), publisher.clone()).expect("service");
        (service, repo, publisher)
    }

    #[test]
    fn falls_back_to_defaults_with_repository_directory() {
        let (service, _, _) = service();
        assert_eq!(service.get().expect("get").storage.directory, "/videos/Kadr");
    }

    #[test]
    fn persists_and_publishes_valid_updates() {
        let (service, repo, publisher) = service();
        let mut next = service.get().expect("get");
        next.video.frame_rate = 30;
        service.update(next.clone()).expect("update");
        assert_eq!(repo.saved().map(|s| s.video.frame_rate), Some(30));
        assert_eq!(publisher.events().len(), 1);
    }

    #[test]
    fn rejects_invalid_updates_without_saving() {
        let (service, repo, _) = service();
        let mut next = service.get().expect("get");
        next.annotation.brush_width = 99;
        assert!(service.update(next).is_err());
        assert!(repo.saved().is_none());
    }
}
