use tauri::State;

use super::blocking;
use crate::application::error::AppResult;
use crate::bootstrap::AppState;
use crate::domain::capture::RecordingConfig;
use crate::domain::recording::RecordingState;
use crate::domain::video::VideoMetadata;

#[tauri::command]
pub fn get_recording_state(state: State<'_, AppState>) -> AppResult<RecordingState> {
    state.recording.state()
}

#[tauri::command]
pub async fn start_recording(state: State<'_, AppState>, config: RecordingConfig) -> AppResult<RecordingState> {
    let service = state.recording.clone();
    blocking(move || service.start(&config)).await
}

#[tauri::command]
pub async fn pause_recording(state: State<'_, AppState>) -> AppResult<RecordingState> {
    let service = state.recording.clone();
    blocking(move || service.pause()).await
}

#[tauri::command]
pub async fn resume_recording(state: State<'_, AppState>) -> AppResult<RecordingState> {
    let service = state.recording.clone();
    blocking(move || service.resume()).await
}

#[tauri::command]
pub async fn stop_recording(state: State<'_, AppState>) -> AppResult<VideoMetadata> {
    let service = state.recording.clone();
    blocking(move || service.stop()).await
}

#[tauri::command]
pub fn begin_region_selection(state: State<'_, AppState>, monitor_id: String) -> AppResult<()> {
    state.recording.begin_region_selection(&monitor_id)
}

#[tauri::command]
pub fn cancel_region_selection(state: State<'_, AppState>) -> AppResult<()> {
    state.recording.cancel_region_selection()
}
