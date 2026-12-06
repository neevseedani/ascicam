//! Throughput bench: naive full-frame vs diffed; plain glyphs vs braille.
//!
//! Usage:
//!   cargo run --release --bin ascicam-bench
//!
//! Uses synthetic RGB24 frames (no camera, no ffmpeg).

use ascicam::capture::synthetic_frames;
use ascicam::config::{GlyphMode, Settings};
use ascicam::pipeline::{Pipeline, SUB_H, SUB_W};
use ascicam::render::Renderer;
use std::time::Instant;

const COLS: usize = 160;
const ROWS: usize = 45;
const FRAMES: usize = 120;

fn main() {
    let (pw, ph) = (COLS * SUB_W, ROWS * SUB_H);
    let frames = synthetic_frames(pw, ph, FRAMES);
    let machine = machine_label();
    println!("ascicam-bench: {FRAMES} synthetic frames at {COLS}x{ROWS} cells");
    println!("machine: {machine}");
    println!();
    println!("| mode | path | fps | avg cells rewritten | avg bytes/frame |");
    println!("| --- | --- | ---: | ---: | ---: |");

    for (label, settings) in [
        (
            "ramp",
            Settings {
                glyph: GlyphMode::Ramp,
                truecolor: true,
                ..Settings::default()
            },
        ),
        (
            "braille",
            Settings {
                glyph: GlyphMode::Braille,
                truecolor: true,
                ..Settings::default()
            },
        ),
        (
            "ramp+edges",
            Settings {
                glyph: GlyphMode::Ramp,
                edges: true,
                truecolor: true,
                ..Settings::default()
            },
        ),
    ] {
        let (fps, cells, bytes) = measure(&frames, &settings, false);
        println!("| {label} | naive | {fps:.1} | {cells:.0} | {bytes:.0} |");
        let (fps, cells, bytes) = measure(&frames, &settings, true);
        println!("| {label} | diffed | {fps:.1} | {cells:.0} | {bytes:.0} |");
    }
}

fn measure(frames: &[Vec<u8>], settings: &Settings, diff: bool) -> (f64, f64, f64) {
    let mut pipeline = Pipeline::new(COLS, ROWS);
    let mut renderer = Renderer::new();
    let warm = pipeline.process(&frames[0], settings);
    let _ = if diff {
        renderer.render_diff(warm)
    } else {
        renderer.render_full(warm)
    };

    let mut total_bytes = 0usize;
    let mut total_cells = 0usize;
    let start = Instant::now();
    for rgb in frames {
        let grid = pipeline.process(rgb, settings);
        let out = if diff {
            renderer.render_diff(grid)
        } else {
            renderer.render_full(grid)
        };
        total_bytes += out.len();
        total_cells += renderer.last_stats().cells_rewritten;
    }
    let elapsed = start.elapsed().as_secs_f64().max(1e-9);
    let n = frames.len() as f64;
    (n / elapsed, total_cells as f64 / n, total_bytes as f64 / n)
}

fn machine_label() -> String {
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("sysctl")
            .args(["-n", "machdep.cpu.brand_string"])
            .output()
            .ok();
        if let Some(o) = out {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if !s.is_empty() {
                return format!("{s} (arm64)");
            }
        }
    }
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}
