use std::sync::Arc;

use super::error::AppResult;
use super::ports::{SettingsObserver, WindowGateway};
use crate::domain::settings::Settings;

/// Répercute en direct les réglages de caméra (forme, taille) sur la bulle.
pub struct CameraSync {
    windows: Arc<dyn WindowGateway>,
}

impl CameraSync {
    pub fn new(windows: Arc<dyn WindowGateway>) -> Self {
        Self { windows }
    }
}

impl SettingsObserver for CameraSync {
    fn settings_changed(&self, previous: &Settings, next: &Settings) -> AppResult<()> {
        let size_or_visibility = (previous.camera.size, previous.camera.enabled) != (next.camera.size, next.camera.enabled);
        if size_or_visibility {
            self.windows.apply_camera(&next.camera)?;
        }
        Ok(())
    }
}
