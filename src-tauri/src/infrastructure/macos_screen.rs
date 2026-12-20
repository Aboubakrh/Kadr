//! Correspondance rang d'écran → index de périphérique `avfoundation`.

use super::audio_devices::parse_avfoundation;
use super::ffmpeg_process::probe;

pub fn device_index(screen: u32) -> String {
    let args: Vec<String> = ["-hide_banner", "-f", "avfoundation", "-list_devices", "true", "-i", ""]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    let wanted = format!("Capture screen {screen}");
    parse_avfoundation(&probe(&args), "video devices:")
        .into_iter()
        .find(|(_, name)| *name == wanted)
        .map_or_else(|| screen.to_string(), |(index, _)| index)
}
