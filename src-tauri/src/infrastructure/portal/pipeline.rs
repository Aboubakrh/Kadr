use std::io::ErrorKind;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

use crate::application::error::{AppError, AppResult};

const GST_LAUNCH: &str = "gst-launch-1.0";
const GST_INSPECT: &str = "gst-inspect-1.0";
const MISSING: &str =
    "GStreamer et son greffon PipeWire sont requis sous Wayland (paquets gstreamer1.0-tools et gstreamer1.0-pipewire)";

/// Vérifie, avant d'ouvrir le sélecteur du système, que le flux pourra être lu.
pub fn ensure_gstreamer() -> AppResult<()> {
    let status = Command::new(GST_INSPECT).arg("pipewiresrc").stdout(Stdio::null()).stderr(Stdio::null()).status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err(AppError::Capture(MISSING.into())),
        Err(error) if error.kind() == ErrorKind::NotFound => Err(AppError::Capture(MISSING.into())),
        Err(error) => Err(error.into()),
    }
}

/// Lecture du flux partagé : cadence constante (le compositeur n'envoie une
/// image qu'à chaque changement), YUV 4:2:0 en YUV4MPEG sur la sortie standard,
/// dont l'en-tête donne la taille réelle à FFmpeg.
pub fn gstreamer_args(fd: i32, node_id: u32, fps: u32) -> Vec<String> {
    let pipeline = format!(
        "pipewiresrc fd={fd} path={node_id} do-timestamp=true keepalive-time=1000 always-copy=true \
         ! videoconvert ! videorate ! video/x-raw,format=I420,framerate={fps}/1 ! y4menc ! fdsink fd=1"
    );
    std::iter::once("-q".to_owned()).chain(pipeline.split_whitespace().map(str::to_owned)).collect()
}

/// `gst-launch-1.0` hérite de la connexion PipeWire ouverte par le portail.
pub fn gstreamer_command(remote: &OwnedFd, node_id: u32, fps: u32) -> Command {
    let fd = remote.as_raw_fd();
    let mut command = Command::new(GST_LAUNCH);
    command.args(gstreamer_args(fd, node_id, fps)).stdin(Stdio::null()).stdout(Stdio::piped());
    // SAFETY: `fcntl` est sûr entre `fork` et `exec` (async-signal-safe) ; il
    // retire seulement le drapeau « fermé à l'exec » du descripteur, dans
    // l'enfant, pour qu'il le reçoive sous le même numéro.
    unsafe {
        command.pre_exec(move || {
            if libc::fcntl(fd, libc::F_SETFD, 0) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_reads_the_portal_stream_at_constant_rate() {
        let args = gstreamer_args(7, 42, 30);
        assert_eq!(args[0], "-q");
        assert_eq!(args[1..4], ["pipewiresrc", "fd=7", "path=42"]);
        assert!(args.iter().any(|a| a == "video/x-raw,format=I420,framerate=30/1"));
        assert_eq!(args[args.len() - 4..], ["y4menc", "!", "fdsink", "fd=1"]);
    }
}
