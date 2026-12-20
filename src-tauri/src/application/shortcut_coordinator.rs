use std::sync::{Arc, Mutex};

use super::error::AppResult;
use super::ports::{active_bindings, SettingsObserver, ShortcutRegistrar};
use crate::domain::settings::{Settings, ShortcutMap};

/// Maintient l'enregistrement des raccourcis globaux en phase avec
/// les réglages et l'état d'enregistrement.
pub struct ShortcutCoordinator {
    registrar: Arc<dyn ShortcutRegistrar>,
    state: Mutex<(Option<ShortcutMap>, bool)>,
}

impl ShortcutCoordinator {
    pub fn new(registrar: Arc<dyn ShortcutRegistrar>) -> Self {
        Self {
            registrar,
            state: Mutex::new((None, false)),
        }
    }

    pub fn recording_changed(&self, recording: bool) -> AppResult<()> {
        let mut state = self.state.lock()?;
        if let Some(map) = &state.0 {
            self.registrar.register(&active_bindings(map, recording))?;
        }
        state.1 = recording;
        Ok(())
    }
}

impl SettingsObserver for ShortcutCoordinator {
    fn settings_changed(&self, _previous: &Settings, next: &Settings) -> AppResult<()> {
        let mut state = self.state.lock()?;
        if state.0.as_ref() == Some(&next.shortcuts) {
            return Ok(());
        }
        self.registrar.register(&active_bindings(&next.shortcuts, state.1))?;
        state.0 = Some(next.shortcuts.clone());
        Ok(())
    }
}
