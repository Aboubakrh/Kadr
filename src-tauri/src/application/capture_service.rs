use std::sync::Arc;

use base64::Engine;
use serde::Serialize;

use super::error::AppResult;
use super::ports::{CaptureTargets, MediaEngine};
use crate::domain::capture::{resolve_target, CaptureTarget, MonitorInfo, WindowInfo};
use crate::domain::encoder::EncoderId;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub encoders: Vec<EncoderId>,
    pub system_audio: bool,
}

/// Sources capturables, capacités matérielles et aperçu en direct.
pub struct CaptureService {
    targets: Arc<dyn CaptureTargets>,
    media: Arc<dyn MediaEngine>,
}

impl CaptureService {
    pub fn new(targets: Arc<dyn CaptureTargets>, media: Arc<dyn MediaEngine>) -> Self {
        Self { targets, media }
    }

    pub fn monitors(&self) -> AppResult<Vec<MonitorInfo>> {
        self.targets.monitors()
    }

    pub fn windows(&self) -> AppResult<Vec<WindowInfo>> {
        self.targets.windows()
    }

    pub fn capabilities(&self) -> Capabilities {
        Capabilities {
            encoders: self.media.available_encoders(),
            system_audio: self.media.system_audio_available(),
        }
    }

    /// Image JPEG de la cible, encodée en URL de données pour l'aperçu du Studio.
    pub fn preview(&self, target: &CaptureTarget) -> AppResult<String> {
        let capture = resolve_target(target, &self.targets.monitors()?, &self.targets.windows()?)?;
        let jpeg = self.media.preview_jpeg(&capture)?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(jpeg);
        Ok(format!("data:image/jpeg;base64,{encoded}"))
    }
}
