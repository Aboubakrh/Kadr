use serde::{Deserialize, Serialize};

use super::error::DomainError;
use super::geometry::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum CaptureMode {
    #[default]
    Screen,
    Window,
    Region,
}

/// Accès à l'image de l'écran : direct (X11, Windows, macOS) ou par le
/// portail du système (Wayland), qui fait choisir la source à l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CaptureBackend {
    Direct,
    Portal,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: String,
    /// Rang de l'écran dans l'ordre du système (utilisé par `avfoundation`).
    pub index: u32,
    pub name: String,
    pub bounds: Rect,
    pub scale_factor: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowInfo {
    pub id: String,
    pub title: String,
    pub bounds: Rect,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CaptureTarget {
    Screen { monitor_id: String },
    /// `None` : fenêtre choisie dans le sélecteur du système (portail).
    Window { window_id: Option<String> },
    Region { monitor_id: String, area: Rect },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingConfig {
    pub target: CaptureTarget,
    pub microphone: bool,
    pub system_audio: bool,
}

/// Zone effectivement capturée : l'écran qui la contient et le rectangle absolu.
/// Pour une fenêtre choisie par le système, la zone est l'écran entier
/// (simple estimation : la taille réelle est lue dans la vidéo produite).
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedCapture {
    pub mode: CaptureMode,
    pub monitor: MonitorInfo,
    pub area: Rect,
}

pub const MIN_REGION_SIZE: u32 = 64;

/// Résout une cible en zone absolue bornée à son écran, aux dimensions paires.
pub fn resolve_target(
    target: &CaptureTarget,
    monitors: &[MonitorInfo],
    windows: &[WindowInfo],
) -> Result<ResolvedCapture, DomainError> {
    let find_monitor = |id: &str| {
        monitors
            .iter()
            .find(|m| m.id == id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("écran {id}")))
    };
    let (mode, monitor, wanted) = match target {
        CaptureTarget::Screen { monitor_id } => {
            let m = find_monitor(monitor_id)?;
            let bounds = m.bounds;
            (CaptureMode::Screen, m, bounds)
        }
        CaptureTarget::Region { monitor_id, area } => (CaptureMode::Region, find_monitor(monitor_id)?, *area),
        CaptureTarget::Window { window_id: None } => {
            let m = monitors.first().cloned().ok_or_else(|| DomainError::NotFound("écran".into()))?;
            let bounds = m.bounds;
            (CaptureMode::Window, m, bounds)
        }
        CaptureTarget::Window { window_id: Some(window_id) } => {
            let window = windows
                .iter()
                .find(|w| &w.id == window_id)
                .ok_or_else(|| DomainError::NotFound(format!("fenêtre {window_id}")))?;
            let centre = super::geometry::Point {
                x: window.bounds.x + (window.bounds.width / 2) as i32,
                y: window.bounds.y + (window.bounds.height / 2) as i32,
            };
            let m = monitors
                .iter()
                .find(|m| m.bounds.contains(centre))
                .or_else(|| monitors.first())
                .cloned()
                .ok_or_else(|| DomainError::NotFound("écran".into()))?;
            (CaptureMode::Window, m, window.bounds)
        }
    };
    let area = wanted
        .clamp_to(&monitor.bounds)
        .map(|r| r.even())
        .filter(|r| r.width >= MIN_REGION_SIZE && r.height >= MIN_REGION_SIZE)
        .ok_or(DomainError::RegionTooSmall {
            width: wanted.width,
            height: wanted.height,
        })?;
    Ok(ResolvedCapture { mode, monitor, area })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitors() -> Vec<MonitorInfo> {
        vec![
            MonitorInfo { id: "a".into(), index: 0, name: "Écran 1".into(), bounds: Rect { x: 0, y: 0, width: 1920, height: 1080 }, scale_factor: 1.0 },
            MonitorInfo { id: "b".into(), index: 1, name: "Écran 2".into(), bounds: Rect { x: 1920, y: 0, width: 2560, height: 1440 }, scale_factor: 1.0 },
        ]
    }

    #[test]
    fn resolves_full_screen() {
        let r = resolve_target(&CaptureTarget::Screen { monitor_id: "b".into() }, &monitors(), &[]).expect("écran");
        assert_eq!(r.area, Rect { x: 1920, y: 0, width: 2560, height: 1440 });
    }

    #[test]
    fn window_is_clamped_to_its_monitor() {
        let w = WindowInfo { id: "w".into(), title: "Éditeur".into(), bounds: Rect { x: 1800, y: 100, width: 401, height: 301 } };
        let r = resolve_target(&CaptureTarget::Window { window_id: Some("w".into()) }, &monitors(), &[w]).expect("fenêtre");
        assert_eq!(r.monitor.id, "b");
        assert_eq!(r.area, Rect { x: 1920, y: 100, width: 280, height: 300 });
    }

    #[test]
    fn system_picked_window_spans_first_monitor() {
        let r = resolve_target(&CaptureTarget::Window { window_id: None }, &monitors(), &[]).expect("fenêtre");
        assert_eq!((r.mode, r.monitor.id.as_str()), (CaptureMode::Window, "a"));
        assert_eq!(r.area, monitors()[0].bounds);
    }

    /// Le front envoie `windowId: null` pour une fenêtre choisie par le portail.
    #[test]
    fn window_target_accepts_null_id() {
        let target: CaptureTarget = serde_json::from_str(r#"{"kind":"window","windowId":null}"#).expect("json");
        assert_eq!(target, CaptureTarget::Window { window_id: None });
    }

    #[test]
    fn rejects_tiny_regions() {
        let target = CaptureTarget::Region { monitor_id: "a".into(), area: Rect { x: 0, y: 0, width: 20, height: 20 } };
        assert!(matches!(resolve_target(&target, &monitors(), &[]), Err(DomainError::RegionTooSmall { .. })));
    }
}
