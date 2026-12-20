//! Cas d'usage : orchestrent le domaine à travers des ports abstraits.

pub mod camera_sync;
pub mod capture_service;
pub mod error;
pub mod library_service;
pub mod meter_service;
pub mod overlay_service;
pub mod ports;
pub mod recording_service;
pub mod settings_service;
pub mod shortcut_coordinator;

#[cfg(test)]
pub mod test_support;
