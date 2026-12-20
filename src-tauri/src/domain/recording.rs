use serde::{Deserialize, Serialize};

use super::error::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum RecordingStatus {
    #[default]
    Idle,
    Recording,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingEventKind {
    Start,
    Pause,
    Resume,
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordingEvent {
    pub kind: RecordingEventKind,
    pub at_ms: u64,
}

/// Instantané diffusé à toutes les fenêtres (miroir de `RecordingState` côté TS).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RecordingState {
    pub status: RecordingStatus,
    pub accumulated_ms: u64,
    pub segment_started_at: Option<u64>,
}

impl RecordingState {
    pub fn can(&self, kind: RecordingEventKind) -> bool {
        use RecordingEventKind as E;
        use RecordingStatus as S;
        matches!(
            (self.status, kind),
            (S::Idle, E::Start)
                | (S::Recording, E::Pause | E::Stop)
                | (S::Paused, E::Resume | E::Stop)
        )
    }

    pub fn apply(&self, event: RecordingEvent) -> Result<RecordingState, DomainError> {
        if !self.can(event.kind) {
            return Err(DomainError::InvalidTransition {
                from: self.status,
                event: event.kind,
            });
        }
        Ok(match event.kind {
            RecordingEventKind::Start => RecordingState {
                status: RecordingStatus::Recording,
                accumulated_ms: 0,
                segment_started_at: Some(event.at_ms),
            },
            RecordingEventKind::Pause => RecordingState {
                status: RecordingStatus::Paused,
                accumulated_ms: self.elapsed_ms(event.at_ms),
                segment_started_at: None,
            },
            RecordingEventKind::Resume => RecordingState {
                status: RecordingStatus::Recording,
                accumulated_ms: self.accumulated_ms,
                segment_started_at: Some(event.at_ms),
            },
            RecordingEventKind::Stop => RecordingState::default(),
        })
    }

    pub fn elapsed_ms(&self, now_ms: u64) -> u64 {
        self.accumulated_ms
            + self
                .segment_started_at
                .map_or(0, |start| now_ms.saturating_sub(start))
    }

    pub fn is_active(&self) -> bool {
        self.status != RecordingStatus::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(kind: RecordingEventKind, at_ms: u64) -> RecordingEvent {
        RecordingEvent { kind, at_ms }
    }

    #[test]
    fn accumulates_time_across_pauses() {
        let s = RecordingState::default()
            .apply(ev(RecordingEventKind::Start, 0))
            .and_then(|s| s.apply(ev(RecordingEventKind::Pause, 4_000)))
            .and_then(|s| s.apply(ev(RecordingEventKind::Resume, 9_000)))
            .expect("transitions valides");
        assert_eq!(s.status, RecordingStatus::Recording);
        assert_eq!(s.elapsed_ms(10_500), 5_500);
    }

    #[test]
    fn stop_returns_to_idle() {
        let s = RecordingState::default()
            .apply(ev(RecordingEventKind::Start, 0))
            .and_then(|s| s.apply(ev(RecordingEventKind::Stop, 10)))
            .expect("transitions valides");
        assert_eq!(s, RecordingState::default());
    }

    #[test]
    fn rejects_invalid_transitions() {
        let idle = RecordingState::default();
        assert_eq!(
            idle.apply(ev(RecordingEventKind::Pause, 0)),
            Err(DomainError::InvalidTransition {
                from: RecordingStatus::Idle,
                event: RecordingEventKind::Pause
            })
        );
        let rec = idle.apply(ev(RecordingEventKind::Start, 0)).expect("start");
        assert!(rec.apply(ev(RecordingEventKind::Resume, 1)).is_err());
        assert!(rec.apply(ev(RecordingEventKind::Start, 1)).is_err());
    }
}
