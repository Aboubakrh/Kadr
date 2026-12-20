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
    let source = env::var_os("KADR_FFMPEG")
        .map(PathBuf::from)
        .or_else(|| find_in_path(&executable_name("ffmpeg")))
        .unwrap_or_else(|| {
            panic!(
                "FFmpeg introuvable : installez-le, définissez KADR_FFMPEG ou placez {}",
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
