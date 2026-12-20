//! Les trois fenêtres Kadr : `main` (Studio), `overlay` (calque) et `webcam` (bulle).

use std::path::Path;
use std::sync::Mutex;

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::application::error::{AppError, AppResult};
use crate::application::ports::WindowGateway;
use crate::domain::capture::{MonitorInfo, ResolvedCapture};
use crate::domain::geometry::{Point, Rect};
use crate::domain::overlay::PointerCapture;
use crate::domain::settings::CameraSettings;

pub mod labels {
    pub const MAIN: &str = "main";
    pub const OVERLAY: &str = "overlay";
    pub const WEBCAM: &str = "webcam";
}

/// Marge entre la bulle et le bord de la zone capturée (px logiques, cf. prototype).
const CAMERA_MARGIN: f64 = 32.0;

fn window_error(error: tauri::Error) -> AppError {
    AppError::Window(error.to_string())
}

pub struct TauriWindowManager {
    app: AppHandle,
    capture: Mutex<Option<ResolvedCapture>>,
}

impl TauriWindowManager {
    pub fn new(app: AppHandle) -> Self {
        Self { app, capture: Mutex::new(None) }
    }

    fn window(&self, label: &str) -> AppResult<WebviewWindow> {
        self.app
            .get_webview_window(label)
            .ok_or_else(|| AppError::Window(format!("fenêtre « {label} » absente")))
    }

    fn cover(&self, window: &WebviewWindow, bounds: Rect) -> AppResult<()> {
        window.set_position(PhysicalPosition::new(bounds.x, bounds.y)).map_err(window_error)?;
        window.set_size(PhysicalSize::new(bounds.width, bounds.height)).map_err(window_error)
    }

    fn show_overlay(&self, monitor: &MonitorInfo) -> AppResult<()> {
        let overlay = self.window(labels::OVERLAY)?;
        self.cover(&overlay, monitor.bounds)?;
        overlay.set_always_on_top(true).map_err(window_error)?;
        overlay.show().map_err(window_error)?;
        self.window(labels::MAIN)?.hide().map_err(window_error)
    }

    /// Bulle placée selon l'ancre normalisée, à l'intérieur des marges de la zone.
    fn place_camera(&self, capture: &ResolvedCapture, camera: &CameraSettings) -> AppResult<()> {
        let webcam = self.window(labels::WEBCAM)?;
        if !camera.enabled {
            return webcam.hide().map_err(window_error);
        }
        let scale = capture.monitor.scale_factor;
        let size = (f64::from(camera.size.logical_px()) * scale).round();
        let margin = CAMERA_MARGIN * scale;
        let area = capture.area;
        let span = |extent: u32| (f64::from(extent) - size - 2.0 * margin).max(0.0);
        let x = f64::from(area.x) + margin + camera.anchor.x * span(area.width);
        let y = f64::from(area.y) + margin + camera.anchor.y * span(area.height);
        webcam.set_size(PhysicalSize::new(size as u32, size as u32)).map_err(window_error)?;
        webcam.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32)).map_err(window_error)?;
        webcam.set_always_on_top(true).map_err(window_error)?;
        webcam.show().map_err(window_error)
    }
}

impl WindowGateway for TauriWindowManager {
    fn enter_selection(&self, monitor: &MonitorInfo) -> AppResult<()> {
        self.show_overlay(monitor)?;
        self.window(labels::OVERLAY)?.set_focus().map_err(window_error)
    }

    fn enter_recording(&self, capture: &ResolvedCapture, camera: &CameraSettings) -> AppResult<()> {
        self.show_overlay(&capture.monitor)?;
        self.place_camera(capture, camera)?;
        *self.capture.lock()? = Some(capture.clone());
        Ok(())
    }

    fn exit_recording(&self) -> AppResult<()> {
        *self.capture.lock()? = None;
        self.window(labels::WEBCAM)?.hide().map_err(window_error)?;
        self.window(labels::OVERLAY)?.hide().map_err(window_error)?;
        let main = self.window(labels::MAIN)?;
        main.show().map_err(window_error)?;
        main.unminimize().map_err(window_error)?;
        main.set_focus().map_err(window_error)
    }

    fn apply_camera(&self, camera: &CameraSettings) -> AppResult<()> {
        let capture = self.capture.lock()?.clone();
        match capture {
            Some(capture) => self.place_camera(&capture, camera),
            None => Ok(()),
        }
    }

    fn supports_input_regions(&self) -> bool {
        cfg!(target_os = "linux")
    }

    fn set_overlay_input(&self, capture: &PointerCapture) -> AppResult<()> {
        let overlay = self.window(labels::OVERLAY)?;
        #[cfg(target_os = "linux")]
        let applied = super::input_shape::apply(&overlay, capture);
        // Sans zones natives, le service bascule tout le calque selon le curseur.
        #[cfg(not(target_os = "linux"))]
        let applied = overlay.set_ignore_cursor_events(matches!(capture, PointerCapture::Only(_)));
        applied.map_err(window_error)
    }

    fn cursor_position(&self) -> Option<Point> {
        let position = self.app.cursor_position().ok()?;
        Some(Point { x: position.x.round() as i32, y: position.y.round() as i32 })
    }

    fn allow_media_directory(&self, directory: &Path) -> AppResult<()> {
        self.app
            .asset_protocol_scope()
            .allow_directory(directory, true)
            .map_err(|e| AppError::Window(e.to_string()))
    }
}
