use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::error::AppResult;
use super::ports::{AppEvent, EventPublisher, LevelMeter};

const MIN_INTERVAL: Duration = Duration::from_millis(50);

/// Diffuse le niveau de l'audio système (≈ 20 mesures par seconde au plus).
pub struct MeterService {
    meter: Arc<dyn LevelMeter>,
    publisher: Arc<dyn EventPublisher>,
}

impl MeterService {
    pub fn new(meter: Arc<dyn LevelMeter>, publisher: Arc<dyn EventPublisher>) -> Self {
        Self { meter, publisher }
    }

    pub fn start(&self) -> AppResult<()> {
        let publisher = Arc::clone(&self.publisher);
        let last = Mutex::new(Instant::now().checked_sub(MIN_INTERVAL).unwrap_or_else(Instant::now));
        self.meter.start(Box::new(move |level| {
            if let Ok(mut last) = last.lock() {
                if last.elapsed() >= MIN_INTERVAL {
                    *last = Instant::now();
                    publisher.publish(AppEvent::SystemAudioLevel(level));
                }
            }
        }))
    }

    pub fn stop(&self) {
        self.meter.stop();
    }
}
