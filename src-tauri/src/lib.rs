//! Kadr — enregistreur d'écran minimaliste (Tauri v2).
//!
//! Dépendances orientées vers l'intérieur :
//! `commands` → `application` → `domain` ; `infrastructure` implémente les ports d'`application`.

mod application;
mod bootstrap;
mod commands;
mod domain;
mod infrastructure;

use tauri::{Manager, WindowEvent};

use infrastructure::window_manager::labels;

pub fn run() {
    infrastructure::platform::prefer_xwayland();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let state = bootstrap::build(app.handle())?;
            app.manage(state);
            Ok(())
        })
        .on_window_event(|window, event| {
            // Fermer le Studio quitte l'application (calque et bulle sont des fenêtres auxiliaires).
            if window.label() == labels::MAIN && matches!(event, WindowEvent::CloseRequested { .. }) {
                window.app_handle().exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::recording::get_recording_state,
            commands::recording::start_recording,
            commands::recording::pause_recording,
            commands::recording::resume_recording,
            commands::recording::stop_recording,
            commands::recording::begin_region_selection,
            commands::recording::cancel_region_selection,
            commands::overlay::get_overlay_state,
            commands::overlay::set_overlay_interactive_regions,
            commands::library::list_videos,
            commands::library::rename_video,
            commands::library::delete_video,
            commands::library::trim_video,
            commands::library::export_video,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::capture::list_monitors,
            commands::capture::list_windows,
            commands::capture::get_capabilities,
            commands::capture::capture_preview,
            commands::capture::start_system_audio_meter,
            commands::capture::stop_system_audio_meter,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|error| panic!("échec du lancement de Kadr : {error}"));
}
