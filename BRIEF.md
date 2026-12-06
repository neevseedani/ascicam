# ascicam brief

Live webcam to terminal ASCII / truecolor, in the same spirit as asciivid.

## Scope
- Capture frames from the default camera (AVFoundation on macOS, V4L2 on Linux via a thin capture crate or ffmpeg pipe).
- Pipeline: scale → luminance / optional Sobel edges → glyph ramp (including braille for higher effective resolution) → ANSI truecolor or mosaic fill.
- Diff renderer: only rewrite changed cells; hold interactive FPS.
- HUD: FPS, cells rewritten/frame, capture backend, glyph mode. Keyboard toggles for ramp, braille, edge mode, fill.
- No network; local camera only. Generated test frames allowed in CI when no camera.
- Benchmarks from real runs: FPS and cells rewritten/frame for naive full-frame vs diffed, plain glyphs vs braille. Machine noted.

## Done when
Runs live from the webcam on this Mac; fake/synthetic frame tests pass in CI (Linux + macOS); README has one-line summary, results table, how to run, layout. No invented numbers.
