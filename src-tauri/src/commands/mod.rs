//! Handlers IPC ultra-fins : désérialisation puis délégation aux services.

pub mod capture;
pub mod library;
pub mod overlay;
pub mod recording;
pub mod settings;

use crate::application::error::{AppError, AppResult};

/// Exécute un cas d'usage bloquant (FFmpeg, disque) hors du thread d'interface.
pub async fn blocking<T, F>(task: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|e| AppError::Media(e.to_string()))?
}
