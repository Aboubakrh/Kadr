//! Raccourcis globaux via `tauri-plugin-global-shortcut`.

use std::sync::Arc;

use tauri::{AppHandle, Wry};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::application::error::{AppError, AppResult};
use crate::application::ports::{AppEvent, EventPublisher, ShortcutRegistrar};
use crate::domain::settings::ShortcutAction;

pub struct TauriShortcutRegistrar {
    app: AppHandle<Wry>,
    publisher: Arc<dyn EventPublisher>,
}

impl TauriShortcutRegistrar {
    pub fn new(app: AppHandle<Wry>, publisher: Arc<dyn EventPublisher>) -> Self {
        Self { app, publisher }
    }
}

impl ShortcutRegistrar for TauriShortcutRegistrar {
    fn register(&self, bindings: &[(ShortcutAction, String)]) -> AppResult<()> {
        let manager = self.app.global_shortcut();
        manager.unregister_all().map_err(|e| AppError::Shortcut(e.to_string()))?;
        for (action, accelerator) in bindings {
            let action = *action;
            let publisher = Arc::clone(&self.publisher);
            manager
                .on_shortcut(accelerator.as_str(), move |_, _, event| {
                    if event.state == ShortcutState::Pressed {
                        publisher.publish(AppEvent::Shortcut(action));
                    }
                })
                .map_err(|e| AppError::Shortcut(format!("{accelerator} : {e}")))?;
        }
        Ok(())
    }
}
