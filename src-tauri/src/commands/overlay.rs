use tauri::State;

use crate::application::error::AppResult;
use crate::application::overlay_service::LogicalRect;
use crate::application::ports::OverlayState;
use crate::bootstrap::AppState;

#[tauri::command]
pub fn get_overlay_state(state: State<'_, AppState>) -> AppResult<OverlayState> {
    state.overlay.state()
}

#[tauri::command]
pub fn set_overlay_interactive_regions(state: State<'_, AppState>, regions: Vec<LogicalRect>) -> AppResult<()> {
    state.overlay.set_interactive_regions(&regions)
}
