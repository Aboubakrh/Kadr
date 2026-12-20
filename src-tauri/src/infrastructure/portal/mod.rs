//! Capture sous Wayland : session du portail `ScreenCast`, flux PipeWire lu
//! par GStreamer puis relayé à FFmpeg, qui encode comme en capture directe.

mod pipeline;
mod screencast;
mod segment;

pub use pipeline::ensure_gstreamer;
pub use screencast::ScreencastSession;
pub use segment::start_portal_segment;
