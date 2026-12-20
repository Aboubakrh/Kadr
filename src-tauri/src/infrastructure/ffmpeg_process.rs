//! Lancement et pilotage des processus FFmpeg (binaire sidecar ou `PATH`).

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::application::error::{AppError, AppResult};

const STDERR_TAIL: usize = 12;

/// Le sidecar est copié à côté de l'exécutable par Tauri ; sinon on utilise le `PATH`.
pub fn ffmpeg_binary() -> PathBuf {
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(name)))
        .filter(|candidate| candidate.is_file())
        .unwrap_or_else(|| PathBuf::from(name))
}

pub fn command(args: &[String]) -> Command {
    let mut command = Command::new(ffmpeg_binary());
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn failure(context: &str, stderr: &str) -> AppError {
    let detail = stderr.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("échec");
    AppError::Media(format!("{context} : {}", detail.trim()))
}

/// Exécute FFmpeg jusqu'au bout et renvoie sa sortie standard.
pub fn run(args: &[String], context: &str) -> AppResult<Vec<u8>> {
    let Output { status, stdout, stderr } = command(args).stdin(Stdio::null()).output()?;
    if status.success() {
        Ok(stdout)
    } else {
        Err(failure(context, &String::from_utf8_lossy(&stderr)))
    }
}

/// Sortie combinée (stdout + stderr) d'une commande d'inspection, quel que soit son code retour.
pub fn probe(args: &[String]) -> String {
    command(args)
        .stdin(Stdio::null())
        .output()
        .map(|o| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
        .unwrap_or_default()
}

/// Processus FFmpeg long (capture) arrêté proprement par la commande `q`.
pub struct LiveProcess {
    child: Child,
    stdin: Option<ChildStdin>,
    stderr: Arc<Mutex<VecDeque<String>>>,
}

impl LiveProcess {
    pub fn spawn(args: &[String], warmup: Duration, pipe_stdout: bool) -> AppResult<Self> {
        let stdout = if pipe_stdout { Stdio::piped() } else { Stdio::null() };
        let mut child = command(args).stdin(Stdio::piped()).stdout(stdout).stderr(Stdio::piped()).spawn()?;
        let stdin = child.stdin.take();
        let stderr = Arc::new(Mutex::new(VecDeque::with_capacity(STDERR_TAIL)));
        if let Some(pipe) = child.stderr.take() {
            let sink = Arc::clone(&stderr);
            thread::spawn(move || {
                for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                    if let Ok(mut tail) = sink.lock() {
                        if tail.len() == STDERR_TAIL {
                            tail.pop_front();
                        }
                        tail.push_back(line);
                    }
                }
            });
        }
        let mut process = Self { child, stdin, stderr };
        thread::sleep(warmup);
        if process.child.try_wait()?.is_some() {
            return Err(failure("démarrage de la capture", &process.stderr_tail()));
        }
        Ok(process)
    }

    fn stderr_tail(&self) -> String {
        self.stderr.lock().map(|t| t.iter().cloned().collect::<Vec<_>>().join("\n")).unwrap_or_default()
    }

    pub fn stop(mut self, timeout: Duration) -> AppResult<()> {
        if let Some(mut stdin) = self.stdin.take() {
            // FFmpeg peut déjà être arrêté : l'écriture échoue alors sans conséquence.
            stdin.write_all(b"q\n").ok();
        }
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self.child.try_wait()? {
                return if status.success() { Ok(()) } else { Err(failure("finalisation", &self.stderr_tail())) };
            }
            if Instant::now() >= deadline {
                self.child.kill()?;
                self.child.wait()?;
                return Err(AppError::Media("FFmpeg ne répond plus, arrêt forcé".into()));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn take_stdout(&mut self) -> Option<std::process::ChildStdout> {
        self.child.stdout.take()
    }

    pub fn kill(mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}
