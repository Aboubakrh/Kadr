use serde::{Deserialize, Serialize};

use super::capture::CaptureMode;
use super::encoder::EncoderPreference;
use super::error::DomainError;
use super::overlay::AnnotationTool;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutMap {
    pub toggle_recording: String,
    pub brush: String,
    pub laser: String,
    pub cursor: String,
    pub clear: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShortcutAction {
    ToggleRecording,
    Brush,
    Laser,
    Cursor,
    Clear,
}

impl ShortcutMap {
    pub fn entries(&self) -> [(ShortcutAction, &str); 5] {
        [
            (ShortcutAction::ToggleRecording, self.toggle_recording.as_str()),
            (ShortcutAction::Brush, self.brush.as_str()),
            (ShortcutAction::Laser, self.laser.as_str()),
            (ShortcutAction::Cursor, self.cursor.as_str()),
            (ShortcutAction::Clear, self.clear.as_str()),
        ]
    }
}

impl Default for ShortcutMap {
    fn default() -> Self {
        Self {
            toggle_recording: "CommandOrControl+Shift+R".into(),
            brush: "CommandOrControl+Shift+D".into(),
            laser: "CommandOrControl+Shift+L".into(),
            cursor: "Escape".into(),
            clear: "CommandOrControl+Shift+C".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Resolution {
    #[default]
    #[serde(rename = "1080p")]
    Hd,
    #[serde(rename = "1440p")]
    Qhd,
    #[serde(rename = "2160p")]
    Uhd,
}

impl Resolution {
    pub fn height(self) -> u32 {
        match self {
            Resolution::Hd => 1080,
            Resolution::Qhd => 1440,
            Resolution::Uhd => 2160,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettings {
    pub resolution: Resolution,
    pub frame_rate: u32,
    pub encoder: EncoderPreference,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageSettings {
    pub directory: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CaptureSettings {
    pub mode: CaptureMode,
    pub monitor_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSettings {
    pub microphone: bool,
    pub system_audio: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum CameraShape {
    #[default]
    Circle,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum CameraSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl CameraSize {
    pub fn logical_px(self) -> u32 {
        match self {
            CameraSize::Small => 120,
            CameraSize::Medium => 160,
            CameraSize::Large => 200,
        }
    }
}

/// Position normalisée (0..1) de la bulle dans la zone capturée.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraSettings {
    pub enabled: bool,
    pub shape: CameraShape,
    pub size: CameraSize,
    pub anchor: Anchor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationSettings {
    pub tool: AnnotationTool,
    pub color: String,
    pub brush_width: u32,
    pub laser_lifetime_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub shortcuts: ShortcutMap,
    pub video: VideoSettings,
    pub storage: StorageSettings,
    pub capture: CaptureSettings,
    pub audio: AudioSettings,
    pub camera: CameraSettings,
    pub annotation: AnnotationSettings,
}

pub const FRAME_RATES: [u32; 2] = [30, 60];
pub const LASER_LIFETIMES_MS: [u32; 3] = [300, 500, 1000];
pub const BRUSH_WIDTH_RANGE: std::ops::RangeInclusive<u32> = 2..=12;
pub const ANNOTATION_COLORS: [&str; 4] = ["black", "red", "blue", "green"];

impl Settings {
    pub fn with_directory(directory: String) -> Self {
        Self {
            shortcuts: ShortcutMap::default(),
            video: VideoSettings { resolution: Resolution::Hd, frame_rate: 60, encoder: EncoderPreference::Auto },
            storage: StorageSettings { directory },
            capture: CaptureSettings::default(),
            audio: AudioSettings { microphone: true, system_audio: true },
            camera: CameraSettings {
                enabled: true,
                shape: CameraShape::Circle,
                size: CameraSize::Medium,
                anchor: Anchor { x: 0.0, y: 1.0 },
            },
            annotation: AnnotationSettings {
                tool: AnnotationTool::Cursor,
                color: "blue".into(),
                brush_width: 4,
                laser_lifetime_ms: 500,
            },
        }
    }

    pub fn validate(&self) -> Result<(), DomainError> {
        let invalid = |msg: &str| Err(DomainError::InvalidSetting(msg.into()));
        if !FRAME_RATES.contains(&self.video.frame_rate) {
            return invalid("cadence");
        }
        if !LASER_LIFETIMES_MS.contains(&self.annotation.laser_lifetime_ms) {
            return invalid("durée du laser");
        }
        if !BRUSH_WIDTH_RANGE.contains(&self.annotation.brush_width) {
            return invalid("épaisseur du pinceau");
        }
        if !ANNOTATION_COLORS.contains(&self.annotation.color.as_str()) {
            return invalid("couleur");
        }
        if self.storage.directory.trim().is_empty() {
            return invalid("dossier");
        }
        let anchor = self.camera.anchor;
        if !(0.0..=1.0).contains(&anchor.x) || !(0.0..=1.0).contains(&anchor.y) {
            return invalid("position de la caméra");
        }
        let keys: Vec<&str> = self.shortcuts.entries().iter().map(|(_, k)| *k).collect();
        if keys.iter().any(|k| k.trim().is_empty()) {
            return invalid("raccourci vide");
        }
        let unique: std::collections::HashSet<&&str> = keys.iter().collect();
        if unique.len() != keys.len() {
            return invalid("raccourci en double");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Settings {
        Settings::with_directory("/videos/Kadr".into())
    }

    #[test]
    fn defaults_are_valid() {
        assert_eq!(defaults().validate(), Ok(()));
    }

    #[test]
    fn rejects_duplicate_shortcuts() {
        let mut s = defaults();
        s.shortcuts.brush = s.shortcuts.laser.clone();
        assert!(s.validate().is_err());
    }

    #[test]
    fn rejects_out_of_range_values() {
        let mut s = defaults();
        s.annotation.laser_lifetime_ms = 750;
        assert!(s.validate().is_err());
        let mut s = defaults();
        s.video.frame_rate = 24;
        assert!(s.validate().is_err());
    }

    #[test]
    fn round_trips_through_camel_case_json() {
        let json = serde_json::to_string(&defaults()).expect("json");
        assert!(json.contains("\"toggleRecording\""));
        assert!(json.contains("\"1080p\""));
        let back: Settings = serde_json::from_str(&json).expect("parse");
        assert_eq!(back, defaults());
    }
}
