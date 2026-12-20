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
    Window { window_id: String },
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
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedCapture {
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
    let (monitor, wanted) = match target {
        CaptureTarget::Screen { monitor_id } => {
            let m = find_monitor(monitor_id)?;
            let bounds = m.bounds;
            (m, bounds)
        }
        CaptureTarget::Region { monitor_id, area } => (find_monitor(monitor_id)?, *area),
        CaptureTarget::Window { window_id } => {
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
            (m, window.bounds)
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
    Ok(ResolvedCapture { monitor, area })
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
        let r = resolve_target(&CaptureTarget::Window { window_id: "w".into() }, &monitors(), &[w]).expect("fenêtre");
        assert_eq!(r.monitor.id, "b");
        assert_eq!(r.area, Rect { x: 1920, y: 100, width: 280, height: 300 });
    }

    #[test]
    fn rejects_tiny_regions() {
        let target = CaptureTarget::Region { monitor_id: "a".into(), area: Rect { x: 0, y: 0, width: 20, height: 20 } };
        assert!(matches!(resolve_target(&target, &monitors(), &[]), Err(DomainError::RegionTooSmall { .. })));
    }
}
