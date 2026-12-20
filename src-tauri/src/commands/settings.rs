use tauri::State;

use crate::application::error::AppResult;
use crate::bootstrap::AppState;
use crate::domain::settings::Settings;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<Settings> {
    state.settings.get()
}

#[tauri::command]
pub fn update_settings(state: State<'_, AppState>, settings: Settings) -> AppResult<Settings> {
    state.settings.update(settings)
}
