//! Écrans (via Tauri) et fenêtres (via l'énumérateur natif) capturables.

use tauri::{AppHandle, Monitor};

use super::window_enumeration;
use crate::application::error::{AppError, AppResult};
use crate::application::ports::CaptureTargets;
use crate::domain::capture::{MonitorInfo, WindowInfo};
use crate::domain::geometry::Rect;

pub struct TauriCaptureTargets {
    app: AppHandle,
}

impl TauriCaptureTargets {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

fn describe(index: usize, monitor: &Monitor) -> MonitorInfo {
    let position = monitor.position();
    let size = monitor.size();
    MonitorInfo {
        id: format!("{}@{},{}", monitor.name().map_or("ecran", String::as_str), position.x, position.y),
        index: u32::try_from(index).unwrap_or(u32::MAX),
        name: format!("Écran {}", index + 1),
        bounds: Rect { x: position.x, y: position.y, width: size.width, height: size.height },
        scale_factor: monitor.scale_factor(),
    }
}

impl CaptureTargets for TauriCaptureTargets {
    fn monitors(&self) -> AppResult<Vec<MonitorInfo>> {
        let monitors = self.app.available_monitors().map_err(|e| AppError::Window(e.to_string()))?;
        Ok(monitors.iter().enumerate().map(|(i, m)| describe(i, m)).collect())
    }

    fn windows(&self) -> AppResult<Vec<WindowInfo>> {
        let own_pid = std::process::id();
        let monitors = self.monitors()?;
        Ok(window_enumeration::list_windows()?
            .into_iter()
            .filter(|w| w.pid != Some(own_pid) && !w.info.title.trim().is_empty())
            .map(|w| to_physical(w.info, &monitors))
            .filter(|w| w.bounds.width >= 64 && w.bounds.height >= 64)
            .collect())
    }
}

/// macOS exprime la géométrie des fenêtres en points : conversion via l'écran hôte.
#[cfg(target_os = "macos")]
fn to_physical(window: WindowInfo, monitors: &[MonitorInfo]) -> WindowInfo {
    let host = monitors.iter().find(|m| {
        let s = m.scale_factor;
        let logical = Rect {
            x: (f64::from(m.bounds.x) / s) as i32,
            y: (f64::from(m.bounds.y) / s) as i32,
            width: (f64::from(m.bounds.width) / s) as u32,
            height: (f64::from(m.bounds.height) / s) as u32,
        };
        logical.contains(crate::domain::geometry::Point { x: window.bounds.x, y: window.bounds.y })
    });
    let scale = host.map_or(1.0, |m| m.scale_factor);
    let px = |v: f64| (v * scale).round();
    WindowInfo {
        bounds: Rect {
            x: px(f64::from(window.bounds.x)) as i32,
            y: px(f64::from(window.bounds.y)) as i32,
            width: px(f64::from(window.bounds.width)) as u32,
            height: px(f64::from(window.bounds.height)) as u32,
        },
        ..window
    }
}

/// X11 et Win32 fournissent déjà des pixels physiques.
#[cfg(not(target_os = "macos"))]
fn to_physical(window: WindowInfo, _monitors: &[MonitorInfo]) -> WindowInfo {
    window
}
