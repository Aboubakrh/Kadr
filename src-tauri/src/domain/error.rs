use thiserror::Error;

use super::recording::{RecordingEventKind, RecordingStatus};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("transition « {event:?} » impossible depuis l'état « {from:?} »")]
    InvalidTransition {
        from: RecordingStatus,
        event: RecordingEventKind,
    },
    #[error("zone de capture trop petite ({width}×{height})")]
    RegionTooSmall { width: u32, height: u32 },
    #[error("réglage invalide : {0}")]
    InvalidSetting(String),
    #[error("introuvable : {0}")]
    NotFound(String),
    #[error("plage de découpe invalide")]
    InvalidTrimRange,
}
