use tauri::State;

use super::blocking;
use crate::application::capture_service::Capabilities;
use crate::application::error::AppResult;
use crate::bootstrap::AppState;
use crate::domain::capture::{CaptureTarget, MonitorInfo, WindowInfo};

#[tauri::command]
pub fn list_monitors(state: State<'_, AppState>) -> AppResult<Vec<MonitorInfo>> {
    state.capture.monitors()
}

#[tauri::command]
pub async fn list_windows(state: State<'_, AppState>) -> AppResult<Vec<WindowInfo>> {
    let service = state.capture.clone();
    blocking(move || service.windows()).await
}

#[tauri::command]
pub async fn get_capabilities(state: State<'_, AppState>) -> AppResult<Capabilities> {
    let service = state.capture.clone();
    blocking(move || Ok(service.capabilities())).await
}

#[tauri::command]
pub async fn capture_preview(state: State<'_, AppState>, target: CaptureTarget) -> AppResult<String> {
    let service = state.capture.clone();
    blocking(move || service.preview(&target)).await
}

#[tauri::command]
pub async fn start_system_audio_meter(state: State<'_, AppState>) -> AppResult<()> {
    let service = state.meter.clone();
    blocking(move || service.start()).await
}

#[tauri::command]
pub fn stop_system_audio_meter(state: State<'_, AppState>) {
    state.meter.stop();
}
