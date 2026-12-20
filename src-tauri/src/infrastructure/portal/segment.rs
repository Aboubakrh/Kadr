use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use super::pipeline::gstreamer_command;
use super::screencast::ScreencastSession;
use crate::application::error::{AppError, AppResult};
use crate::application::ports::{CapturePlan, SegmentHandle};
use crate::infrastructure::audio_devices::InputArgs;
use crate::infrastructure::ffmpeg_command::{portal_video_input, record_args, PORTAL_VIDEO_FD};
use crate::infrastructure::ffmpeg_process::{command, LiveProcess};

/// Délai laissé au compositeur pour livrer la première image.
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(10);
const WARMUP: Duration = Duration::from_millis(600);
const STOP_TIMEOUT: Duration = Duration::from_secs(10);

/// Un segment Wayland : GStreamer lit le flux PipeWire et l'écrit dans un tube
/// que FFmpeg lit directement ; FFmpeg garde son entrée pour la commande `q`.
struct PortalSegment {
    ffmpeg: LiveProcess,
    gstreamer: LiveProcess,
    /// Connexion PipeWire du portail, gardée ouverte pendant tout le segment.
    _remote: Option<OwnedFd>,
}

impl SegmentHandle for PortalSegment {
    fn finish(self: Box<Self>) -> AppResult<()> {
        let PortalSegment { ffmpeg, gstreamer, .. } = *self;
        let finished = ffmpeg.stop(STOP_TIMEOUT);
        gstreamer.kill();
        finished
    }
}

/// Attend une image sans la consommer ; faux si GStreamer s'est arrêté avant.
fn wait_first_frame(video: &OwnedFd) -> bool {
    let mut poll = libc::pollfd { fd: video.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    let timeout = i32::try_from(FIRST_FRAME_TIMEOUT.as_millis()).unwrap_or(i32::MAX);
    // SAFETY: `poll` reçoit un unique `pollfd` valide pendant tout l'appel.
    let ready = unsafe { libc::poll(&mut poll, 1, timeout) };
    ready == 1 && poll.revents & libc::POLLIN != 0
}

/// FFmpeg reçoit le tube sous le descripteur [`PORTAL_VIDEO_FD`].
fn inherit_as_video_fd(command: &mut Command, video: &OwnedFd) {
    let fd = video.as_raw_fd();
    // SAFETY: `dup2` et `fcntl` sont sûrs entre `fork` et `exec` ; `dup2` crée
    // une copie héritée, `fcntl` couvre le cas où le tube porte déjà ce numéro.
    unsafe {
        command.pre_exec(move || {
            let result = if fd == PORTAL_VIDEO_FD {
                libc::fcntl(fd, libc::F_SETFD, 0)
            } else {
                libc::dup2(fd, PORTAL_VIDEO_FD)
            };
            if result == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

fn gstreamer_failure(gstreamer: &LiveProcess) -> AppError {
    AppError::Capture(format!("lecture du flux par GStreamer : {}", gstreamer.last_error()))
}

pub fn start_portal_segment(
    session: &ScreencastSession,
    plan: &CapturePlan,
    audio: &[InputArgs],
    output: &Path,
    input_queue: bool,
) -> AppResult<Box<dyn SegmentHandle>> {
    let remote = session.remote()?;
    let mut source = gstreamer_command(&remote, session.node_id(), plan.fps);
    let mut segment = start_piped(&mut source, plan, audio, output, input_queue)?;
    segment._remote = Some(remote);
    Ok(Box::new(segment))
}

/// Lance la source d'images (sortie YUV4MPEG) puis FFmpeg qui l'encode.
fn start_piped(
    source: &mut Command,
    plan: &CapturePlan,
    audio: &[InputArgs],
    output: &Path,
    input_queue: bool,
) -> AppResult<PortalSegment> {
    let mut gstreamer = LiveProcess::launch(source)?;
    let Some(video) = gstreamer.take_stdout().map(OwnedFd::from) else {
        gstreamer.kill();
        return Err(AppError::Capture("flux d'image indisponible".into()));
    };
    // FFmpeg n'est lancé qu'à l'arrivée de la première image : le son, capté
    // dès son démarrage, reste ainsi synchrone avec l'image.
    if !wait_first_frame(&video) {
        let error = gstreamer_failure(&gstreamer);
        gstreamer.kill();
        return Err(error);
    }
    let args = record_args(plan, &portal_video_input(&plan.capture), audio, output, input_queue);
    let mut ffmpeg_command = command(&args);
    ffmpeg_command.stdin(Stdio::piped()).stdout(Stdio::null());
    inherit_as_video_fd(&mut ffmpeg_command, &video);
    let launched = LiveProcess::launch(&mut ffmpeg_command);
    drop(video);
    let mut ffmpeg = match launched {
        Ok(ffmpeg) => ffmpeg,
        Err(error) => {
            gstreamer.kill();
            return Err(error);
        }
    };
    thread::sleep(WARMUP);
    let healthy = ffmpeg
        .ensure_running("démarrage de la capture")
        .and_then(|()| gstreamer.ensure_running("").map_err(|_| gstreamer_failure(&gstreamer)));
    if let Err(error) = healthy {
        ffmpeg.kill();
        gstreamer.kill();
        return Err(error);
    }
    Ok(PortalSegment { ffmpeg, gstreamer, _remote: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ports::SegmentHandle;
    use crate::domain::capture::{CaptureMode, MonitorInfo, ResolvedCapture};
    use crate::domain::encoder::EncoderId;
    use crate::domain::geometry::Rect;
    use crate::infrastructure::ffmpeg_command::{input_queue_test_args, inspect_args, parse_video_size};
    use crate::infrastructure::ffmpeg_process::probe;

    /// Chaîne réelle avec une mire GStreamer à la place de PipeWire et un son
    /// continu : demande `gst-launch-1.0` et `ffmpeg` (`cargo test -- --ignored`).
    #[test]
    #[ignore = "demande GStreamer et FFmpeg installés"]
    fn records_a_piped_stream_and_stops_cleanly() {
        let monitor = MonitorInfo { id: "m".into(), index: 0, name: "Écran".into(), bounds: Rect { x: 0, y: 0, width: 1366, height: 768 }, scale_factor: 1.0 };
        let area = Rect { x: 0, y: 0, width: 684, height: 384 };
        let plan = CapturePlan {
            capture: ResolvedCapture { mode: CaptureMode::Region, monitor, area },
            fps: 30,
            max_height: 1080,
            encoder: EncoderId::Libx264,
            microphone: true,
            system_audio: false,
        };
        let pipeline = "-q videotestsrc is-live=true ! video/x-raw,width=1367,height=769,framerate=60/1 \
                        ! videoconvert ! videorate ! video/x-raw,format=I420,framerate=30/1 ! y4menc ! fdsink fd=1";
        let mut source = Command::new("gst-launch-1.0");
        source.args(pipeline.split_whitespace()).stdin(Stdio::null()).stdout(Stdio::piped());
        let audio = vec!["-re", "-f", "lavfi", "-i", "sine=frequency=440"].into_iter().map(String::from).collect::<Vec<_>>();
        let dir = tempfile::tempdir().expect("dossier");
        let output = dir.path().join("segment.mkv");
        let input_queue = crate::infrastructure::ffmpeg_process::succeeds(&input_queue_test_args());
        let segment = start_piped(&mut source, &plan, &[audio], &output, input_queue).expect("démarrage");
        thread::sleep(Duration::from_secs(2));
        Box::new(segment).finish().expect("arrêt propre par q");
        assert_eq!(parse_video_size(&probe(&inspect_args(&output))), Some((684, 384)));
    }
}
