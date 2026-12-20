use serde::{Deserialize, Serialize};

use super::error::DomainError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoMetadata {
    pub id: String,
    pub title: String,
    pub path: String,
    pub thumbnail_path: Option<String>,
    pub created_at: String,
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub size_bytes: u64,
}

/// Plage de découpe en millisecondes, validée contre la durée de la vidéo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrimRange {
    pub start_ms: u64,
    pub end_ms: u64,
}

pub const MIN_TRIM_MS: u64 = 500;

impl TrimRange {
    pub fn validate(&self, duration_ms: u64) -> Result<(), DomainError> {
        let ordered = self.end_ms > self.start_ms && self.end_ms - self.start_ms >= MIN_TRIM_MS;
        let inside = self.end_ms <= duration_ms;
        let changes = self.start_ms > 0 || self.end_ms < duration_ms;
        if ordered && inside && changes {
            Ok(())
        } else {
            Err(DomainError::InvalidTrimRange)
        }
    }

    pub fn duration_ms(&self) -> u64 {
        self.end_ms - self.start_ms
    }
}

pub fn normalize_title(title: &str) -> Result<String, DomainError> {
    let clean = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() {
        Err(DomainError::InvalidSetting("titre vide".into()))
    } else {
        Ok(clean.chars().take(120).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_trim_ranges() {
        assert!(TrimRange { start_ms: 1_000, end_ms: 5_000 }.validate(10_000).is_ok());
        assert!(TrimRange { start_ms: 0, end_ms: 10_000 }.validate(10_000).is_err());
        assert!(TrimRange { start_ms: 5_000, end_ms: 5_200 }.validate(10_000).is_err());
        assert!(TrimRange { start_ms: 1_000, end_ms: 12_000 }.validate(10_000).is_err());
    }

    #[test]
    fn normalizes_titles() {
        assert_eq!(normalize_title("  Démo   Architecture ").ok(), Some("Démo Architecture".into()));
        assert!(normalize_title("   ").is_err());
    }
}
