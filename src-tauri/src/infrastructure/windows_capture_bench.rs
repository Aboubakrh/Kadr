//! Banc d'essai Windows, lancé à la main ou par l'intégration continue :
//! enregistre l'écran par les mêmes chemins que Kadr (`ddagrab`, puis
//! `gdigrab`) et mesure la cadence réellement obtenue. Une animation doit
//! tourner à l'écran pour que les images diffèrent les unes des autres.

use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use super::super::desktop_duplication::outputs;
use super::super::ffmpeg_process::probe;
use super::FfmpegEngine;
use crate::application::ports::{CapturePlan, MediaEngine};
use crate::domain::capture::{CaptureMode, MonitorInfo, ResolvedCapture};
use std::sync::atomic::Ordering;

const FPS: u32 = 60;
const SECONDS: u64 = 8;

fn plan(engine: &FfmpegEngine) -> CapturePlan {
    let screens = outputs();
    println!("[bench] écrans DXGI : {screens:?}");
    let bounds = screens.first().expect("aucun écran DXGI").bounds;
    let monitor = MonitorInfo { id: "bench".into(), index: 0, name: "Écran 1".into(), bounds, scale_factor: 1.0 };
    CapturePlan {
        capture: ResolvedCapture { mode: CaptureMode::Screen, monitor, area: bounds.even() },
        fps: FPS,
        max_height: 1080,
        encoder: engine.available_encoders()[0],
        microphone: false,
        system_audio: false,
    }
}

/// Images comptées par FFmpeg ; `distinct` écarte les doublons (écran figé).
fn frames(path: &Path, distinct: bool) -> u64 {
    let mut args: Vec<String> = ["-hide_banner", "-i"].iter().map(|s| (*s).to_owned()).collect();
    args.push(path.to_string_lossy().into_owned());
    if distinct {
        args.extend(["-vf".to_owned(), "mpdecimate=max=0:hi=200:lo=100:frac=0.01".to_owned()]);
    }
    args.extend(["-map", "0:v", "-f", "null", "-"].iter().map(|s| (*s).to_owned()));
    let report = probe(&args);
    report
        .rsplit("frame=")
        .next()
        .and_then(|tail| tail.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// Enregistre un segment et renvoie (images, images distinctes) par seconde.
fn record(engine: &FfmpegEngine, plan: &CapturePlan, name: &str) -> (f64, f64) {
    let dir = std::env::var_os("KADR_BENCH_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let path = dir.join(format!("kadr-bench-{name}.mkv"));
    let started = Instant::now();
    let segment = engine.start_segment(plan, &path).expect("démarrage du segment");
    thread::sleep(Duration::from_secs(SECONDS));
    segment.finish().expect("fin du segment");
    let elapsed = started.elapsed().as_secs_f64();
    let rates = (frames(&path, false) as f64 / elapsed, frames(&path, true) as f64 / elapsed);
    println!("[bench] {name} ({:?}) : {:.1} i/s, dont {:.1} distinctes", plan.encoder, rates.0, rates.1);
    rates
}

/// `KADR_BENCH_NO_GPU` : machine sans carte graphique (intégration continue),
/// où `ddagrab` ne peut pas créer son périphérique Direct3D 11 ; seul le
/// repli sur `gdigrab` est alors vérifié. Sur un vrai PC, `ddagrab` doit
/// tenir la cadence et faire mieux que `gdigrab`.
#[test]
#[ignore = "exige un bureau Windows et FFmpeg"]
fn desktop_duplication_keeps_the_requested_frame_rate() {
    let engine = FfmpegEngine::new();
    println!("[bench] FFmpeg : {}", super::super::ffmpeg_process::ffmpeg_binary().display());
    engine.warm_up();
    assert!(!engine.available_encoders().is_empty(), "aucun encodeur : {}", probe(&["-encoders".to_owned()]).len());
    let plan = plan(&engine);
    println!("[bench] zone {:?}, encodeurs {:?}", plan.capture.area, engine.available_encoders());
    let fast = record(&engine, &plan, "ddagrab");
    let fell_back = engine.duplication_failed.load(Ordering::Relaxed);
    if std::env::var_os("KADR_BENCH_NO_GPU").is_some() {
        assert!(fell_back, "ddagrab inattendu sans carte graphique");
        assert!(fast.1 >= 10.0, "repli gdigrab trop lent : {:.1} i/s", fast.1);
        return;
    }
    assert!(!fell_back, "ddagrab a échoué, repli sur gdigrab");
    engine.duplication_failed.store(true, Ordering::Relaxed);
    let slow = record(&engine, &plan, "gdigrab");
    assert!(fast.0 >= f64::from(FPS) * 0.9, "cadence ddagrab insuffisante : {:.1} i/s", fast.0);
    assert!(fast.1 >= slow.1, "ddagrab ({:.1}) moins fluide que gdigrab ({:.1})", fast.1, slow.1);
}
