use std::sync::{Arc, Mutex};

use super::error::AppResult;
use super::ports::{AppEvent, EventPublisher, OverlayState, SettingsObserver, WindowGateway};
use crate::domain::capture::MonitorInfo;
use crate::domain::geometry::Rect;
use crate::domain::overlay::{should_pass_through, AnnotationTool, OverlayPhase};
use crate::domain::settings::Settings;

/// Rectangle logique (px CSS) relatif à la fenêtre de calque.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

struct Inner {
    state: OverlayState,
    interactive: Vec<Rect>,
    pass_through: Option<bool>,
}

/// Pilote le calque : phase, outil actif et click-through dynamique.
pub struct OverlayService {
    windows: Arc<dyn WindowGateway>,
    publisher: Arc<dyn EventPublisher>,
    inner: Mutex<Inner>,
}

impl OverlayService {
    pub fn new(windows: Arc<dyn WindowGateway>, publisher: Arc<dyn EventPublisher>) -> Self {
        Self {
            windows,
            publisher,
            inner: Mutex::new(Inner {
                state: OverlayState { phase: OverlayPhase::Hidden, tool: AnnotationTool::Cursor, monitor: None },
                interactive: Vec::new(),
                pass_through: None,
            }),
        }
    }

    pub fn state(&self) -> AppResult<OverlayState> {
        Ok(self.inner.lock()?.state.clone())
    }

    pub fn set_phase(&self, phase: OverlayPhase, monitor: Option<MonitorInfo>) -> AppResult<()> {
        let snapshot = {
            let mut inner = self.inner.lock()?;
            inner.state.phase = phase;
            inner.state.monitor = monitor;
            inner.interactive.clear();
            inner.pass_through = None;
            inner.state.clone()
        };
        self.publisher.publish(AppEvent::Overlay(snapshot));
        self.refresh()
    }

    /// Zones cliquables (dock, popover) transmises par le calque en px CSS.
    pub fn set_interactive_regions(&self, regions: &[LogicalRect]) -> AppResult<()> {
        {
            let mut inner = self.inner.lock()?;
            let Some(monitor) = inner.state.monitor.clone() else { return Ok(()) };
            inner.interactive = regions.iter().map(|r| to_physical(r, &monitor)).collect();
        }
        self.refresh()
    }

    /// Réévalue le click-through selon la position du curseur ; appelé en boucle.
    pub fn refresh(&self) -> AppResult<()> {
        let mut inner = self.inner.lock()?;
        if inner.state.phase == OverlayPhase::Hidden {
            return Ok(());
        }
        let cursor = if inner.state.tool == AnnotationTool::Cursor { self.windows.cursor_position() } else { None };
        let pass = should_pass_through(inner.state.phase, inner.state.tool, cursor, &inner.interactive);
        if inner.pass_through != Some(pass) {
            self.windows.set_overlay_pass_through(pass)?;
            inner.pass_through = Some(pass);
        }
        Ok(())
    }
}

fn to_physical(rect: &LogicalRect, monitor: &MonitorInfo) -> Rect {
    let scale = monitor.scale_factor;
    let px = |v: f64| (v * scale).round();
    Rect {
        x: monitor.bounds.x + px(rect.x) as i32,
        y: monitor.bounds.y + px(rect.y) as i32,
        width: px(rect.width).max(0.0) as u32,
        height: px(rect.height).max(0.0) as u32,
    }
}

impl SettingsObserver for OverlayService {
    fn settings_changed(&self, _previous: &Settings, next: &Settings) -> AppResult<()> {
        let changed = {
            let mut inner = self.inner.lock()?;
            let changed = inner.state.tool != next.annotation.tool;
            inner.state.tool = next.annotation.tool;
            changed
        };
        if changed {
            self.refresh()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::test_support::{monitor, FakeWindows, RecordingPublisher};

    fn service() -> (OverlayService, Arc<FakeWindows>) {
        let windows = Arc::new(FakeWindows::default());
        (OverlayService::new(windows.clone(), Arc::new(RecordingPublisher::default())), windows)
    }

    #[test]
    fn cursor_mode_is_click_through_except_over_dock() {
        let (service, windows) = service();
        service.set_phase(OverlayPhase::Recording, Some(monitor())).expect("phase");
        assert_eq!(windows.pass_through(), Some(true));
        service
            .set_interactive_regions(&[LogicalRect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 }])
            .expect("régions");
        windows.move_cursor(50, 50);
        service.refresh().expect("refresh");
        assert_eq!(windows.pass_through(), Some(false));
    }

    #[test]
    fn region_selection_captures_pointer() {
        let (service, windows) = service();
        service.set_phase(OverlayPhase::Selecting, Some(monitor())).expect("phase");
        assert_eq!(windows.pass_through(), Some(false));
    }
}
