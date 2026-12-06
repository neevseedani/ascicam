//! Frame sources: webcam via ffmpeg, or a synthetic RGB24 generator for CI.

use anyhow::{anyhow, bail, Context, Result};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub enum Backend {
    /// Camera index: AVFoundation on macOS, /dev/videoN on Linux.
    Webcam(u32),
    /// Procedural frames (no camera, no ffmpeg).
    Synthetic,
}

impl Backend {
    pub fn name(&self) -> String {
        match self {
            Backend::Webcam(n) => {
                if cfg!(target_os = "macos") {
                    format!("avfoundation:{n}")
                } else {
                    format!("v4l2:/dev/video{n}")
                }
            }
            Backend::Synthetic => "synthetic".into(),
        }
    }
}

pub struct Frame {
    pub rgb: Vec<u8>,
}

/// Streaming capture. Drop to stop.
pub struct Capture {
    pub backend: Backend,
    pub width: usize,
    pub height: usize,
    pub rx: Receiver<Frame>,
    _worker: Worker,
}

enum Worker {
    Ffmpeg(Child),
    Synthetic,
}

impl Drop for Capture {
    fn drop(&mut self) {
        if let Worker::Ffmpeg(child) = &mut self._worker {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn install_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "brew install ffmpeg"
    } else {
        "sudo apt install ffmpeg (or your package manager's ffmpeg)"
    }
}

pub fn require_ffmpeg() -> Result<()> {
    let ok = Command::new("ffmpeg")
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        bail!("ffmpeg not found; install with: {}", install_hint())
    }
}

impl Capture {
    pub fn open(backend: Backend, width: usize, height: usize, fps: f64) -> Result<Self> {
        match backend {
            Backend::Synthetic => Self::open_synthetic(width, height, fps),
            Backend::Webcam(n) => Self::open_webcam(n, width, height, fps),
        }
    }

    fn open_synthetic(width: usize, height: usize, fps: f64) -> Result<Self> {
        let (tx, rx) = sync_channel::<Frame>(2);
        let frame_bytes = width * height * 3;
        thread::spawn(move || {
            let period = Duration::from_secs_f64(1.0 / fps.max(1.0));
            let start = Instant::now();
            let mut n = 0u64;
            loop {
                let t = start.elapsed().as_secs_f64();
                let mut rgb = vec![0u8; frame_bytes];
                fill_synthetic(&mut rgb, width, height, t, n);
                if tx.send(Frame { rgb }).is_err() {
                    break;
                }
                n += 1;
                let target = start + period * (n as u32);
                let now = Instant::now();
                if target > now {
                    thread::sleep(target - now);
                }
            }
        });
        Ok(Capture {
            backend: Backend::Synthetic,
            width,
            height,
            rx,
            _worker: Worker::Synthetic,
        })
    }

    fn open_webcam(index: u32, width: usize, height: usize, fps: f64) -> Result<Self> {
        require_ffmpeg()?;
        let fps_s = format!("{fps:.3}");
        let mut args: Vec<String> = Vec::new();
        if cfg!(target_os = "macos") {
            args.extend(
                [
                    "-f",
                    "avfoundation",
                    "-pixel_format",
                    "nv12",
                    "-framerate",
                    "30",
                    "-video_size",
                    "1280x720",
                    "-i",
                    &format!("{index}:none"),
                ]
                .into_iter()
                .map(str::to_string),
            );
        } else {
            args.extend(
                [
                    "-f",
                    "v4l2",
                    "-framerate",
                    "30",
                    "-video_size",
                    "1280x720",
                    "-i",
                    &format!("/dev/video{index}"),
                ]
                .into_iter()
                .map(str::to_string),
            );
        }
        args.extend(
            [
                "-an",
                "-vf",
                &format!("scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2"),
                "-r",
                &fps_s,
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgb24",
                "-v",
                "error",
                "pipe:1",
            ]
            .into_iter()
            .map(str::to_string),
        );

        let mut child = Command::new("ffmpeg")
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("spawning ffmpeg ({})", install_hint()))?;

        let mut stdout = child
            .stdout
            .take()
            .ok_or_else(|| anyhow!("ffmpeg stdout missing"))?;
        let stderr = child.stderr.take();
        let (tx, rx) = sync_channel::<Frame>(2);
        let frame_bytes = width * height * 3;
        thread::spawn(move || {
            let mut buf = vec![0u8; frame_bytes];
            loop {
                if let Err(e) = stdout.read_exact(&mut buf) {
                    let _ = e;
                    break;
                }
                if tx.send(Frame { rgb: buf.clone() }).is_err() {
                    break;
                }
            }
            if let Some(mut err) = stderr {
                let mut msg = String::new();
                let _ = err.read_to_string(&mut msg);
                if !msg.trim().is_empty() {
                    eprintln!("ffmpeg: {}", msg.trim());
                }
            }
        });

        // Give ffmpeg a moment; if it exits immediately, surface the error.
        thread::sleep(Duration::from_millis(200));
        if let Ok(Some(status)) = child.try_wait() {
            bail!("ffmpeg exited early ({status}); check camera permissions and device index");
        }

        Ok(Capture {
            backend: Backend::Webcam(index),
            width,
            height,
            rx,
            _worker: Worker::Ffmpeg(child),
        })
    }
}

/// Moving color bars + a bouncing square, used for CI and `--synthetic`.
pub fn fill_synthetic(rgb: &mut [u8], w: usize, h: usize, t: f64, n: u64) {
    let phase = ((t * 40.0) as i32).rem_euclid(256) as u8;
    let bx = ((t * 60.0).sin() * 0.4 + 0.5) * (w.saturating_sub(1) as f64);
    let by = ((t * 47.0).cos() * 0.4 + 0.5) * (h.saturating_sub(1) as f64);
    let bx = bx as usize;
    let by = by as usize;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 3;
            let band = ((x * 6) / w.max(1)) as u8;
            let (mut r, mut g, mut b): (u8, u8, u8) = match band {
                0 => (255, 0, 0),
                1 => (255, 255, 0),
                2 => (0, 255, 0),
                3 => (0, 255, 255),
                4 => (0, 0, 255),
                _ => (255, 0, 255),
            };
            // Soft vertical gradient + phase so consecutive frames differ.
            let shade = ((y * 255) / h.max(1)) as u8;
            r = r.saturating_add(shade / 8).wrapping_add(phase / 16);
            g = g.saturating_sub(shade / 10).wrapping_add((n as u8) / 32);
            b = b.wrapping_add(phase / 12);
            // Bouncing square.
            if x.abs_diff(bx) < w / 12 && y.abs_diff(by) < h / 8 {
                r = 255;
                g = 255;
                b = 255;
            }
            rgb[i] = r;
            rgb[i + 1] = g;
            rgb[i + 2] = b;
        }
    }
}

/// Generate `count` synthetic frames without sleeping (for benches / tests).
pub fn synthetic_frames(width: usize, height: usize, count: usize) -> Vec<Vec<u8>> {
    let mut frames = Vec::with_capacity(count);
    for n in 0..count {
        let t = n as f64 / 30.0;
        let mut rgb = vec![0u8; width * height * 3];
        fill_synthetic(&mut rgb, width, height, t, n as u64);
        frames.push(rgb);
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_produces_frames() {
        let cap = Capture::open(Backend::Synthetic, 32, 16, 60.0).unwrap();
        let f = cap.rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(f.rgb.len(), 32 * 16 * 3);
    }

    #[test]
    fn synthetic_frames_change() {
        let frames = synthetic_frames(16, 8, 4);
        assert_ne!(frames[0], frames[1]);
        assert_ne!(frames[1], frames[2]);
    }
}
