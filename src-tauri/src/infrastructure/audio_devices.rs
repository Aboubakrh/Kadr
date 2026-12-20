//! Détection des entrées audio FFmpeg propres à chaque plateforme.

use super::ffmpeg_process::probe;

/// Arguments FFmpeg décrivant une entrée (format + périphérique).
pub type InputArgs = Vec<String>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioDevices {
    pub microphone: Option<InputArgs>,
    pub system: Option<InputArgs>,
}

fn strings(parts: &[&str]) -> InputArgs {
    parts.iter().map(|p| (*p).to_owned()).collect()
}

#[cfg(any(target_os = "windows", target_os = "macos", test))]
const LOOPBACK_HINTS: [&str; 6] = ["stereo mix", "mixage stéréo", "virtual-audio-capturer", "blackhole", "loopback", "soundflower"];

#[cfg(any(target_os = "windows", target_os = "macos", test))]
fn is_loopback(name: &str) -> bool {
    let lower = name.to_lowercase();
    LOOPBACK_HINTS.iter().any(|hint| lower.contains(hint))
}

/// Extrait les noms de périphériques audio d'une liste `dshow` (Windows).
#[cfg(any(target_os = "windows", test))]
pub fn parse_dshow_audio(listing: &str) -> Vec<String> {
    listing
        .lines()
        .filter(|line| line.contains("(audio)"))
        .filter_map(|line| line.split('"').nth(1).map(str::to_owned))
        .collect()
}

/// Extrait `(index, nom)` d'une section de liste `avfoundation` (macOS).
#[cfg(any(target_os = "macos", test))]
pub fn parse_avfoundation(listing: &str, section: &str) -> Vec<(String, String)> {
    listing
        .lines()
        .skip_while(|line| !line.contains(section))
        .skip(1)
        .take_while(|line| !line.contains("AVFoundation") || !line.contains("devices:"))
        .filter_map(|line| {
            let open = line.rfind('[')?;
            let close = open + line[open..].find(']')?;
            let index = &line[open + 1..close];
            index.chars().all(|c| c.is_ascii_digit()).then(|| (index.to_owned(), line[close + 1..].trim().to_owned()))
        })
        .collect()
}

#[cfg(any(target_os = "windows", target_os = "macos", test))]
pub fn pick_devices<T: Clone>(devices: &[(T, String)]) -> (Option<T>, Option<T>) {
    let microphone = devices.iter().find(|(_, n)| !is_loopback(n)).map(|(id, _)| id.clone());
    let system = devices.iter().find(|(_, n)| is_loopback(n)).map(|(id, _)| id.clone());
    (microphone, system)
}

/// Une source n'est retenue que si elle s'ouvre vraiment : sans serveur son
/// joignable, l'enregistrement se fait sans elle plutôt que d'échouer.
#[cfg(target_os = "linux")]
fn opens(input: &InputArgs) -> bool {
    let mut args = strings(&["-hide_banner", "-loglevel", "error"]);
    args.extend(input.iter().cloned());
    args.extend(strings(&["-t", "0.05", "-f", "null", "-"]));
    super::ffmpeg_process::run(&args, "audio").is_ok()
}

#[cfg(target_os = "linux")]
pub fn detect() -> AudioDevices {
    let devices = probe(&strings(&["-hide_banner", "-devices"]));
    if !devices.lines().any(|l| l.split_whitespace().nth(1) == Some("pulse")) {
        return AudioDevices::default();
    }
    let available = |device: &str| Some(strings(&["-f", "pulse", "-i", device])).filter(opens);
    AudioDevices { microphone: available("default"), system: available("@DEFAULT_MONITOR@") }
}

#[cfg(target_os = "windows")]
pub fn detect() -> AudioDevices {
    let listing = probe(&strings(&["-hide_banner", "-list_devices", "true", "-f", "dshow", "-i", "dummy"]));
    let devices: Vec<(String, String)> = parse_dshow_audio(&listing).into_iter().map(|n| (n.clone(), n)).collect();
    let (microphone, system) = pick_devices(&devices);
    let input = |name: String| strings(&["-f", "dshow", "-i", &format!("audio={name}")]);
    AudioDevices { microphone: microphone.map(input), system: system.map(input) }
}

#[cfg(target_os = "macos")]
pub fn detect() -> AudioDevices {
    let listing = probe(&strings(&["-hide_banner", "-f", "avfoundation", "-list_devices", "true", "-i", ""]));
    let devices = parse_avfoundation(&listing, "audio devices:");
    let (microphone, system) = pick_devices(&devices);
    let input = |index: String| strings(&["-f", "avfoundation", "-i", &format!(":{index}")]);
    AudioDevices { microphone: microphone.map(input), system: system.map(input) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dshow_listing() {
        let listing = "[dshow @ 0] \"Integrated Camera\" (video)\n[dshow @ 0] \"Microphone (USB)\" (audio)\n[dshow @ 0] \"Stereo Mix (Realtek)\" (audio)";
        let names = parse_dshow_audio(listing);
        assert_eq!(names, vec!["Microphone (USB)", "Stereo Mix (Realtek)"]);
        let devices: Vec<(String, String)> = names.into_iter().map(|n| (n.clone(), n)).collect();
        let (mic, system) = pick_devices(&devices);
        assert_eq!(mic.as_deref(), Some("Microphone (USB)"));
        assert_eq!(system.as_deref(), Some("Stereo Mix (Realtek)"));
    }

    #[test]
    fn parses_avfoundation_sections() {
        let listing = "[AVFoundation indev @ 0] AVFoundation video devices:\n[AVFoundation indev @ 0] [0] FaceTime HD Camera\n[AVFoundation indev @ 0] [1] Capture screen 0\n[AVFoundation indev @ 0] AVFoundation audio devices:\n[AVFoundation indev @ 0] [0] BlackHole 2ch\n[AVFoundation indev @ 0] [1] MacBook Pro Microphone";
        let video = parse_avfoundation(listing, "video devices:");
        assert_eq!(video[1], ("1".to_owned(), "Capture screen 0".to_owned()));
        let audio = parse_avfoundation(listing, "audio devices:");
        assert_eq!(pick_devices(&audio), (Some("1".to_owned()), Some("0".to_owned())));
    }
}
