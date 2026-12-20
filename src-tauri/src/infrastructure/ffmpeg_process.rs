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

/// Résumés génériques que FFmpeg imprime après la vraie cause d'un échec.
const SUMMARIES: [&str; 4] = ["Error opening input", "Error opening output", "Conversion failed", "Exiting normally"];

/// Ligne d'erreur la plus parlante : la dernière qui n'est pas un résumé.
fn last_line(stderr: &str) -> &str {
    let lines = || stderr.lines().rev().map(str::trim).filter(|l| !l.is_empty());
    lines()
        .find(|line| !SUMMARIES.iter().any(|summary| line.contains(summary)))
        .or_else(|| lines().next())
        .unwrap_or("échec")
}

/// Le détail complet reste dans le terminal ; l'interface reçoit la cause.
fn failure(context: &str, stderr: &str) -> AppError {
    eprintln!("[kadr] {context} : échec de FFmpeg\n{}", stderr.trim_end());
    AppError::Media(format!("{context} : {}", last_line(stderr)))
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

/// Essai silencieux : détection d'une capacité, dont l'échec est attendu.
pub fn succeeds(args: &[String]) -> bool {
    command(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

/// Sortie combinée (stdout + stderr) d'une commande d'inspection, quel que soit son code retour.
pub fn probe(args: &[String]) -> String {
    command(args)
        .stdin(Stdio::null())
        .output()
        .map(|o| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
        .unwrap_or_default()
}

/// Processus long (capture) arrêté proprement par la commande `q`.
pub struct LiveProcess {
    child: Child,
    stdin: Option<ChildStdin>,
    stderr: Arc<Mutex<VecDeque<String>>>,
}

impl LiveProcess {
    pub fn spawn(args: &[String], warmup: Duration, pipe_stdout: bool) -> AppResult<Self> {
        let stdout = if pipe_stdout { Stdio::piped() } else { Stdio::null() };
        let mut process = Self::launch(command(args).stdin(Stdio::piped()).stdout(stdout))?;
        thread::sleep(warmup);
        process.ensure_running("démarrage de la capture")?;
        Ok(process)
    }

    /// Démarre une commande dont l'appelant a réglé l'entrée et la sortie ;
    /// la fin de la sortie d'erreur est conservée pour les messages d'échec.
    pub fn launch(command: &mut Command) -> AppResult<Self> {
        let mut child = command.stderr(Stdio::piped()).spawn()?;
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
        Ok(Self { child, stdin, stderr })
    }

    /// Erreur si le processus s'est déjà terminé, avec sa dernière ligne d'erreur.
    pub fn ensure_running(&mut self, context: &str) -> AppResult<()> {
        match self.child.try_wait()? {
            Some(_) => Err(self.error(context)),
            None => Ok(()),
        }
    }

    pub fn error(&self, context: &str) -> AppError {
        failure(context, &self.stderr_tail())
    }

    /// Dernière ligne d'erreur, pour un message propre à l'appelant.
    #[cfg(target_os = "linux")]
    pub fn last_error(&self) -> String {
        last_line(&self.stderr_tail()).to_owned()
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
                return if status.success() { Ok(()) } else { Err(self.error("finalisation")) };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_cause_rather_than_the_summary() {
        let stderr = "[x11grab @ 0x1] Capture area 2880x1800 at position 0.0 outside the screen size 1440x900\n\
                      [in#0 @ 0x2] Error opening input: Invalid argument\n\
                      Error opening input file :0+0,0.\n\
                      Error opening input files: Invalid argument\n";
        assert_eq!(
            last_line(stderr),
            "[x11grab @ 0x1] Capture area 2880x1800 at position 0.0 outside the screen size 1440x900"
        );
        let only_summary = "Error opening input files: Invalid argument";
        assert_eq!(last_line(only_summary), only_summary);
    }
}
