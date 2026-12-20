//! Diffusion des évènements applicatifs vers toutes les fenêtres.

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::application::ports::{AppEvent, EventPublisher};

pub mod names {
    pub const RECORDING: &str = "kadr://recording";
    pub const SETTINGS: &str = "kadr://settings";
    pub const LIBRARY: &str = "kadr://library";
    pub const OVERLAY: &str = "kadr://overlay";
    pub const SHORTCUT: &str = "kadr://shortcut";
    pub const SYSTEM_AUDIO_LEVEL: &str = "kadr://system-audio-level";
    pub const FAILURE: &str = "kadr://failure";
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LibraryPayload<'a> {
    selected: Option<&'a str>,
}

pub struct TauriEventPublisher {
    app: AppHandle,
}

impl TauriEventPublisher {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    fn emit<T: Serialize + Clone>(&self, name: &str, payload: T) {
        if let Err(error) = self.app.emit(name, payload) {
            eprintln!("[kadr] émission de {name} impossible : {error}");
        }
    }
}

impl EventPublisher for TauriEventPublisher {
    fn publish(&self, event: AppEvent) {
        match event {
            AppEvent::Recording(state) => self.emit(names::RECORDING, state),
            AppEvent::Settings(settings) => self.emit(names::SETTINGS, *settings),
            AppEvent::Library { selected } => self.emit(names::LIBRARY, LibraryPayload { selected: selected.as_deref() }),
            AppEvent::Overlay(state) => self.emit(names::OVERLAY, state),
            AppEvent::Shortcut(action) => self.emit(names::SHORTCUT, action),
            AppEvent::SystemAudioLevel(level) => self.emit(names::SYSTEM_AUDIO_LEVEL, level),
            AppEvent::Failure(message) => self.emit(names::FAILURE, message),
        }
    }
}
