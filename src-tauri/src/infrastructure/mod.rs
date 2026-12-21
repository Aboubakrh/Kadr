//! Adaptateurs système : FFmpeg, fenêtres Tauri, raccourcis, fichiers.

pub mod audio_devices;
pub mod audio_meter;
pub mod capture_targets;
#[cfg(target_os = "windows")]
pub mod desktop_duplication;
pub mod ffmpeg_command;
pub mod ffmpeg_encoder;
pub mod ffmpeg_process;
pub mod fs_repository;
#[cfg(target_os = "linux")]
pub mod input_shape;
#[cfg(target_os = "macos")]
pub mod macos_screen;
pub mod platform;
#[cfg(target_os = "linux")]
pub mod portal;
pub mod shortcut_adapter;
pub mod system_clock;
pub mod tauri_events;
pub mod window_enumeration;
pub mod window_manager;
