use std::path::PathBuf;

use tauri::State;

use super::blocking;
use crate::application::error::AppResult;
use crate::bootstrap::AppState;
use crate::domain::video::{TrimRange, VideoMetadata};

#[tauri::command]
pub async fn list_videos(state: State<'_, AppState>) -> AppResult<Vec<VideoMetadata>> {
    let service = state.library.clone();
    blocking(move || service.list()).await
}

#[tauri::command]
pub fn rename_video(state: State<'_, AppState>, id: String, title: String) -> AppResult<VideoMetadata> {
    state.library.rename(&id, &title)
}

#[tauri::command]
pub async fn delete_video(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let service = state.library.clone();
    blocking(move || service.delete(&id)).await
}

#[tauri::command]
pub async fn trim_video(state: State<'_, AppState>, id: String, range: TrimRange) -> AppResult<VideoMetadata> {
    let service = state.library.clone();
    blocking(move || service.trim(&id, range)).await
}

#[tauri::command]
pub async fn export_video(state: State<'_, AppState>, id: String, destination: PathBuf) -> AppResult<()> {
    let service = state.library.clone();
    blocking(move || service.export(&id, &destination)).await
}
