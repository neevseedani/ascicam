# ascicam progress

**State:** ready for review

**Blocked on:** nothing

## Plan

1. Scaffold Rust crate (`ascicam` + `ascicam-bench`), MIT license, gitignore, CI (Linux + macOS).
2. Core: `grid`, `color`, `map` (ramp / braille / Sobel), `pipeline`, `render` (full + diff with cells-rewritten).
3. Capture: ffmpeg AVFoundation / V4L2; synthetic for CI / `--synthetic`.
4. Live app: HUD, keyboard toggles; headless `--frames` path for CI.
5. Tests + release bench; README with real Apple M4 numbers.
6. Done-when met → ready for review (no push).

## Done

- Webcam live on this Mac (`avfoundation:0`, MacBook Air Camera).
- Synthetic frame tests and `--synthetic --frames` smoke pass.
- CI workflow for Linux + macOS (fmt, clippy, test, synthetic smoke, bench).
- README: one-line summary, results table (real M4 numbers), how to run, layout.
- Bench: naive vs diffed, ramp vs braille vs edges (see README).

## Next

- Owner review. Do not push until asked.
