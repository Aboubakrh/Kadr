//! Prépare le sidecar FFmpeg attendu par `bundle.externalBin` avant `tauri_build`.
//!
//! Tauri exige `binaries/ffmpeg-<triple>` : s'il est absent, on y copie le
//! binaire FFmpeg trouvé dans le `PATH` (ou désigné par `KADR_FFMPEG`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn executable_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_owned()
    }
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    env::split_paths(&paths)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// Emplacements des gestionnaires de paquets Windows, utiles quand le terminal
/// a été ouvert avant l'installation (son `PATH` n'est alors pas à jour).
fn windows_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(local) = env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        let winget = local.join("Microsoft").join("WinGet");
        candidates.push(winget.join("Links").join("ffmpeg.exe"));
        // winget install Gyan.FFmpeg : Packages\Gyan.FFmpeg_*\ffmpeg-*\bin\ffmpeg.exe
        let packages = fs::read_dir(winget.join("Packages")).into_iter().flatten().flatten();
        for package in packages.filter(|p| p.file_name().to_string_lossy().contains("FFmpeg")) {
            for build in fs::read_dir(package.path()).into_iter().flatten().flatten() {
                candidates.push(build.path().join("bin").join("ffmpeg.exe"));
            }
        }
    }
    if let Some(home) = env::var_os("USERPROFILE").map(PathBuf::from) {
        candidates.push(home.join("scoop").join("shims").join("ffmpeg.exe"));
    }
    candidates.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin\ffmpeg.exe"));
    candidates.push(PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe"));
    candidates
}

fn find_ffmpeg() -> Option<PathBuf> {
    if let Some(explicit) = env::var_os("KADR_FFMPEG") {
        return Some(PathBuf::from(explicit));
    }
    find_in_path(&executable_name("ffmpeg"))
        .or_else(|| cfg!(windows).then(windows_candidates)?.into_iter().find(|c| c.is_file()))
}

fn ensure_sidecar(manifest_dir: &Path, target: &str) {
    let extension = if target.contains("windows") { ".exe" } else { "" };
    let sidecar = manifest_dir
        .join("binaries")
        .join(format!("ffmpeg-{target}{extension}"));
    println!("cargo:rerun-if-changed={}", sidecar.display());
    println!("cargo:rerun-if-env-changed=KADR_FFMPEG");
    if sidecar.is_file() {
        return;
    }
    let source = find_ffmpeg().unwrap_or_else(|| {
        panic!(
            "FFmpeg introuvable. Installez-le (Windows : winget install Gyan.FFmpeg, puis ouvrez un \
             nouveau terminal), définissez KADR_FFMPEG avec le chemin de ffmpeg, ou placez le binaire ici : {}",
            sidecar.display()
        )
    });
    fs::create_dir_all(sidecar.parent().unwrap_or(manifest_dir))
        .expect("création du dossier binaries");
    fs::copy(&source, &sidecar).expect("copie du sidecar FFmpeg");
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let target = env::var("TARGET").expect("TARGET");
    ensure_sidecar(&manifest_dir, &target);
    tauri_build::build();
}
