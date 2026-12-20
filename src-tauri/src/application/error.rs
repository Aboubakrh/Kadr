use serde::{Serialize, Serializer};
use thiserror::Error;

use crate::domain::error::DomainError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("fichier : {0}")]
    Io(#[from] std::io::Error),
    #[error("données : {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("FFmpeg : {0}")]
    Media(String),
    /// Accès à l'image de l'écran (portail du système, flux PipeWire).
    #[error("partage de l'écran : {0}")]
    Capture(String),
    #[error("fenêtre : {0}")]
    Window(String),
    #[error("raccourci : {0}")]
    Shortcut(String),
    #[error("un enregistrement est déjà en cours")]
    Busy,
    #[error("état interne indisponible")]
    Poisoned,
}

impl<T> From<std::sync::PoisonError<T>> for AppError {
    fn from(_: std::sync::PoisonError<T>) -> Self {
        AppError::Poisoned
    }
}

/// Les erreurs traversent l'IPC sous forme de message lisible.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
