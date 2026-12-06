//! Live camera loop: capture → pipeline → diff render → HUD + keys.

use crate::capture::{Backend, Capture};
use crate::config::{GlyphMode, Settings};
use crate::pipeline::{Pipeline, SUB_H, SUB_W};
use crate::render::Renderer;
use anyhow::{bail, Result};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::{cursor, execute, terminal};
use std::io::{IsTerminal, Write};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

struct TermGuard;

impl TermGuard {
    fn enter() -> Result<Self> {
        terminal::enable_raw_mode()?;
        let guard = TermGuard;
        execute!(
            std::io::stdout(),
            terminal::EnterAlternateScreen,
            cursor::Hide,
            terminal::Clear(terminal::ClearType::All)
        )?;
        Ok(guard)
    }
}

impl Drop for TermGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

pub fn restore_terminal() {
    let mut out = std::io::stdout();
    let _ = out.write_all(b"\x1b[0m");
    let _ = execute!(out, cursor::Show, terminal::LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
}

pub struct RunOpts {
    pub backend: Backend,
    pub cols: Option<usize>,
    pub rows: Option<usize>,
    pub fps: f64,
    pub settings: Settings,
    /// Exit after this many frames (for smoke tests). None = run until quit.
    pub max_frames: Option<u64>,
}

pub fn run(opts: RunOpts) -> Result<()> {
    let interactive = std::io::stdout().is_terminal();
    let _guard = if interactive {
        Some(TermGuard::enter()?)
    } else {
        None
    };
    if interactive {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_terminal();
            hook(info);
        }));
    }

    let (cols, rows) = if interactive {
        let (term_w, term_h) = terminal::size().unwrap_or((80, 24));
        let cols = opts
            .cols
            .unwrap_or(term_w as usize)
            .clamp(8, term_w as usize);
        let rows = opts
            .rows
            .unwrap_or(term_h.saturating_sub(1) as usize)
            .clamp(4, term_h.saturating_sub(1).max(4) as usize);
        (cols, rows)
    } else {
        (
            opts.cols.unwrap_or(80).max(8),
            opts.rows.unwrap_or(24).max(4),
        )
    };

    let mut pipeline = Pipeline::new(cols, rows);
    let (pw, ph) = pipeline.frame_size();
    let capture = Capture::open(opts.backend.clone(), pw, ph, opts.fps)?;
    let backend_name = capture.backend.name();

    let mut renderer = Renderer::new();
    renderer.set_origin(0, 0);
    let mut settings = opts.settings;
    let mut out = std::io::stdout();
    let mut frame_times: Vec<Instant> = Vec::with_capacity(64);
    let mut frames_done = 0u64;
    let mut last_cells;
    let mut last_hud = Instant::now() - Duration::from_secs(1);
    let mut help = false;

    loop {
        if interactive {
            while event::poll(Duration::from_millis(0))? {
                match event::read()? {
                    Event::Key(k) => {
                        if k.kind == KeyEventKind::Release {
                            continue;
                        }
                        if handle_key(k, &mut settings, &mut help) {
                            return Ok(());
                        }
                        renderer.invalidate();
                    }
                    Event::Resize(_, _) => {
                        renderer.invalidate();
                    }
                    _ => {}
                }
            }
        }

        let frame = match capture.rx.recv_timeout(Duration::from_millis(100)) {
            Ok(f) => f,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => {
                bail!("capture ended; camera may have disconnected or ffmpeg exited")
            }
        };

        let expected = pipeline.cols * SUB_W * pipeline.rows * SUB_H * 3;
        if frame.rgb.len() < expected {
            continue;
        }
        let grid = pipeline.process(&frame.rgb, &settings);
        let bytes = renderer.render_diff(grid);
        if interactive {
            out.write_all(bytes)?;
        }
        last_cells = renderer.last_stats().cells_rewritten;
        frames_done += 1;
        frame_times.push(Instant::now());
        frame_times.retain(|t| t.elapsed() < Duration::from_secs(1));

        if interactive && (last_hud.elapsed() >= Duration::from_millis(200) || frames_done == 1) {
            let fps = frame_times.len() as f64;
            draw_hud(
                &mut out,
                pipeline.rows,
                fps,
                last_cells,
                &backend_name,
                &settings,
                help,
            )?;
            renderer.forget_pen();
            last_hud = Instant::now();
            out.flush()?;
        }

        if let Some(max) = opts.max_frames {
            if frames_done >= max {
                if !interactive {
                    eprintln!(
                        "smoke ok: {frames_done} frames  last rewrite {last_cells}  {backend_name}  {}",
                        settings.glyph_label()
                    );
                }
                return Ok(());
            }
        } else if !interactive {
            bail!("refusing to run interactively without a TTY; pass --frames N or use a terminal");
        }
    }
}

fn handle_key(k: KeyEvent, s: &mut Settings, help: &mut bool) -> bool {
    match k.code {
        KeyCode::Char('q') | KeyCode::Esc => return true,
        KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => return true,
        KeyCode::Char('r') => s.ramp = s.ramp.next(),
        KeyCode::Char('b') => {
            s.glyph = match s.glyph {
                GlyphMode::Ramp => GlyphMode::Braille,
                GlyphMode::Braille => GlyphMode::Ramp,
            };
        }
        KeyCode::Char('e') => s.edges = !s.edges,
        KeyCode::Char('f') => s.fill = !s.fill,
        KeyCode::Char('t') => s.truecolor = !s.truecolor,
        KeyCode::Char('i') => s.invert = !s.invert,
        KeyCode::Char('?') | KeyCode::Char('h') => *help = !*help,
        _ => {}
    }
    false
}

fn draw_hud(
    out: &mut impl Write,
    rows: usize,
    fps: f64,
    cells: usize,
    backend: &str,
    s: &Settings,
    help: bool,
) -> Result<()> {
    let y = rows + 1;
    let edges = if s.edges { "on" } else { "off" };
    let fill = if s.fill { "on" } else { "off" };
    let color = if s.truecolor { "truecolor" } else { "mono" };
    let line = if help {
        format!(
            "\x1b[{y};1H\x1b[0m\x1b[2K keys: q quit  r ramp  b braille  e edges  f fill  t color  i invert"
        )
    } else {
        format!(
            "\x1b[{y};1H\x1b[0m\x1b[2K FPS {fps:5.1}  rewrite {cells:5}  {backend}  {}  edges:{edges}  fill:{fill}  {color}  (? help)",
            s.glyph_label()
        )
    };
    out.write_all(line.as_bytes())?;
    Ok(())
}
