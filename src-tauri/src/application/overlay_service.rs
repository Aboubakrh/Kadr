use std::sync::{Arc, Mutex};

use super::error::AppResult;
use super::ports::{AppEvent, EventPublisher, OverlayState, SettingsObserver, WindowGateway};
use crate::domain::capture::MonitorInfo;
use crate::domain::geometry::Rect;
use crate::domain::overlay::{pointer_capture, should_pass_through, AnnotationTool, OverlayPhase, PointerCapture};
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
    /// Zones cliquables relatives au calque (px logiques) et en absolu physique.
    local: Vec<Rect>,
    interactive: Vec<Rect>,
    applied: Option<PointerCapture>,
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
                local: Vec::new(),
                interactive: Vec::new(),
                applied: None,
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
            inner.local.clear();
            inner.interactive.clear();
            inner.applied = None;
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
            inner.local = regions.iter().map(to_local).collect();
            inner.interactive = regions.iter().map(|r| to_physical(r, &monitor)).collect();
        }
        self.refresh()
    }

    /// Réévalue le click-through : zones de saisie natives si le système les
    /// prend en charge, sinon position du curseur (appelé en boucle).
    pub fn refresh(&self) -> AppResult<()> {
        let mut inner = self.inner.lock()?;
        let OverlayState { phase, tool, .. } = inner.state;
        if phase == OverlayPhase::Hidden {
            return Ok(());
        }
        let capture = if self.windows.supports_input_regions() {
            pointer_capture(phase, tool, &inner.local)
        } else {
            let cursor = if tool == AnnotationTool::Cursor { self.windows.cursor_position() } else { None };
            if should_pass_through(phase, tool, cursor, &inner.interactive) {
                PointerCapture::Only(Vec::new())
            } else {
                PointerCapture::Everywhere
            }
        };
        if inner.applied.as_ref() != Some(&capture) {
            self.windows.set_overlay_input(&capture)?;
            inner.applied = Some(capture);
        }
        Ok(())
    }

    /// Le suivi du curseur n'est utile que sans zones de saisie natives.
    pub fn needs_cursor_tracking(&self) -> bool {
        !self.windows.supports_input_regions()
    }
}

/// Arrondi vers l'extérieur : la zone cliquable couvre tout l'élément.
fn to_local(rect: &LogicalRect) -> Rect {
    let (x, y) = (rect.x.floor(), rect.y.floor());
    Rect {
        x: x as i32,
        y: y as i32,
        width: (rect.x + rect.width - x).ceil().max(0.0) as u32,
        height: (rect.y + rect.height - y).ceil().max(0.0) as u32,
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
        service_with(FakeWindows::default())
    }

    fn service_with(windows: FakeWindows) -> (OverlayService, Arc<FakeWindows>) {
        let windows = Arc::new(windows);
        (OverlayService::new(windows.clone(), Arc::new(RecordingPublisher::default())), windows)
    }

    #[test]
    fn cursor_mode_is_click_through_except_over_dock() {
        let (service, windows) = service();
        service.set_phase(OverlayPhase::Recording, Some(monitor())).expect("phase");
        assert_eq!(windows.input(), Some(PointerCapture::Only(vec![])));
        service
            .set_interactive_regions(&[LogicalRect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 }])
            .expect("régions");
        windows.move_cursor(50, 50);
        service.refresh().expect("refresh");
        assert_eq!(windows.input(), Some(PointerCapture::Everywhere));
    }

    #[test]
    fn native_input_regions_need_no_cursor() {
        let (service, windows) = service_with(FakeWindows::with_input_regions());
        assert!(!service.needs_cursor_tracking());
        service.set_phase(OverlayPhase::Recording, Some(monitor())).expect("phase");
        service
            .set_interactive_regions(&[LogicalRect { x: 10.4, y: 20.0, width: 99.2, height: 52.0 }])
            .expect("régions");
        let dock = Rect { x: 10, y: 20, width: 100, height: 52 };
        assert_eq!(windows.input(), Some(PointerCapture::Only(vec![dock])));
    }

    #[test]
    fn region_selection_captures_pointer() {
        let (service, windows) = service();
        service.set_phase(OverlayPhase::Selecting, Some(monitor())).expect("phase");
        assert_eq!(windows.input(), Some(PointerCapture::Everywhere));
    }
}
