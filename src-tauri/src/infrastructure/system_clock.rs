use std::time::{SystemTime, UNIX_EPOCH};

use crate::application::ports::Clock;

pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
    }

    fn now_iso(&self) -> String {
        chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    }

    fn recording_title(&self) -> String {
        chrono::Local::now().format("Enregistrement du %d/%m/%Y à %H:%M").to_string()
    }
}
