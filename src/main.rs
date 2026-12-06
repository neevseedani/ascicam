//! Live webcam (or synthetic) ASCII viewer.

use anyhow::Result;
use ascicam::app::{self, RunOpts};
use ascicam::capture::Backend;
use ascicam::config::Settings;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "ascicam",
    about = "Live webcam to ASCII / truecolor in the terminal"
)]
struct Cli {
    /// Camera index (AVFoundation on macOS, /dev/videoN on Linux).
    #[arg(short = 'd', long, default_value_t = 0)]
    device: u32,

    /// Use synthetic frames instead of a camera (for CI / no-camera machines).
    #[arg(long)]
    synthetic: bool,

    /// Target capture / display FPS.
    #[arg(long, default_value_t = 30.0)]
    fps: f64,

    /// Columns (default: terminal width).
    #[arg(short = 'W', long)]
    cols: Option<usize>,

    /// Rows excluding HUD (default: terminal height - 1).
    #[arg(short = 'H', long)]
    rows: Option<usize>,

    /// Start in braille glyph mode.
    #[arg(long)]
    braille: bool,

    /// Overlay Sobel edges.
    #[arg(long)]
    edges: bool,

    /// Mosaic fill (colored cell backgrounds).
    #[arg(long)]
    fill: bool,

    /// Disable truecolor (glyphs only, default terminal colors).
    #[arg(long)]
    mono: bool,

    /// Exit after N frames (smoke / CI).
    #[arg(long)]
    frames: Option<u64>,
}

fn main() {
    if let Err(e) = real_main() {
        app::restore_terminal();
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<()> {
    let cli = Cli::parse();
    let mut settings = Settings::default();
    if cli.braille {
        settings.glyph = ascicam::config::GlyphMode::Braille;
    }
    settings.edges = cli.edges;
    settings.fill = cli.fill;
    settings.truecolor = !cli.mono;

    let backend = if cli.synthetic {
        Backend::Synthetic
    } else {
        Backend::Webcam(cli.device)
    };

    app::run(RunOpts {
        backend,
        cols: cli.cols,
        rows: cli.rows,
        fps: cli.fps,
        settings,
        max_frames: cli.frames,
    })
}
