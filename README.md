# ascicam

Live webcam to ASCII / truecolor in the terminal. Capture scales frames; a pixel
pipeline maps luminance (optional Sobel edges, braille) to glyphs; a diff
renderer rewrites only changed cells.

## Results

Measured on Apple M4 (arm64) with `cargo run --release --bin ascicam-bench`
(120 synthetic frames at 160x45 cells; pipeline + render only, no terminal I/O):

| mode | path | fps | avg cells rewritten | avg bytes/frame |
| --- | --- | ---: | ---: | ---: |
| ramp | naive | 3753.3 | 7200 | 10902 |
| ramp | diffed | 4730.2 | 1179 | 2481 |
| braille | naive | 3317.1 | 7200 | 27566 |
| braille | diffed | 3145.4 | 1734 | 7069 |
| ramp+edges | naive | 1217.3 | 7200 | 11962 |
| ramp+edges | diffed | 2472.2 | 1237 | 2965 |

Live smoke on the same machine: `ascicam --frames 8 -W 40 -H 12` produced 8
frames from `avfoundation:0` (MacBook Air Camera).

## How to run

Requires [ffmpeg](https://ffmpeg.org/) on `PATH`. On macOS, grant Terminal (or
your IDE) Camera access in System Settings → Privacy & Security → Camera.

```bash
brew install ffmpeg   # or: sudo apt install ffmpeg
cargo install --path .
ascicam               # default camera
ascicam -d 1          # camera index
ascicam --braille --fill
ascicam --synthetic --frames 30 -W 80 -H 24   # no camera (CI)
```

Keys while running: `q` quit, `r` cycle ramp, `b` braille, `e` edges, `f` fill,
`t` truecolor, `i` invert, `?` help.

Bench (synthetic frames, no camera):

```bash
cargo run --release --bin ascicam-bench
```

## Layout

| path | role |
| --- | --- |
| `src/capture.rs` | webcam (AVFoundation / V4L2 via ffmpeg) and synthetic frames |
| `src/pipeline.rs` | scale → luma → glyphs / braille / edges → cell grid |
| `src/map.rs` | ramp, braille, Sobel overlay |
| `src/render.rs` | full and diff ANSI renderers |
| `src/app.rs` | live loop, HUD, keyboard |
| `src/bin/bench.rs` | naive vs diffed / ramp vs braille throughput |
| `tests/synthetic.rs` | CI tests without a camera |
