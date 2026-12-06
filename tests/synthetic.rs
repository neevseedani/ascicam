//! End-to-end checks on synthetic frames (no camera).

use ascicam::capture::synthetic_frames;
use ascicam::config::{GlyphMode, Settings};
use ascicam::pipeline::{Pipeline, SUB_H, SUB_W};
use ascicam::render::Renderer;

#[test]
fn pipeline_and_diff_over_synthetic() {
    let cols = 40;
    let rows = 12;
    let frames = synthetic_frames(cols * SUB_W, rows * SUB_H, 16);
    let mut pipeline = Pipeline::new(cols, rows);
    let mut renderer = Renderer::new();
    let settings = Settings::default();

    let mut total_rewrite = 0usize;
    for (i, rgb) in frames.iter().enumerate() {
        let grid = pipeline.process(rgb, &settings);
        assert_eq!(grid.w, cols);
        assert_eq!(grid.h, rows);
        assert!(grid.cells.iter().any(|c| c.ch != ' ' || i == 0));
        let _ = renderer.render_diff(grid);
        total_rewrite += renderer.last_stats().cells_rewritten;
    }
    // First frame is a full redraw; later frames should rewrite fewer cells on average.
    assert!(total_rewrite > 0);
    assert!(renderer.last_stats().cells_rewritten < cols * rows);
}

#[test]
fn braille_and_edges_modes() {
    let cols = 20;
    let rows = 8;
    let frames = synthetic_frames(cols * SUB_W, rows * SUB_H, 4);
    let mut pipeline = Pipeline::new(cols, rows);

    for glyph in [GlyphMode::Ramp, GlyphMode::Braille] {
        for edges in [false, true] {
            for fill in [false, true] {
                let settings = Settings {
                    glyph,
                    edges,
                    fill,
                    truecolor: true,
                    ..Settings::default()
                };
                let grid = pipeline.process(&frames[0], &settings);
                assert_eq!(grid.cells.len(), cols * rows);
                if glyph == GlyphMode::Braille && !edges {
                    assert!(grid
                        .cells
                        .iter()
                        .any(|c| ('\u{2800}'..='\u{28FF}').contains(&c.ch)));
                }
            }
        }
    }
}

#[test]
fn naive_rewrites_every_cell() {
    let cols = 16;
    let rows = 8;
    let frames = synthetic_frames(cols * SUB_W, rows * SUB_H, 2);
    let mut pipeline = Pipeline::new(cols, rows);
    let mut renderer = Renderer::new();
    let settings = Settings::default();
    let g = pipeline.process(&frames[0], &settings);
    let _ = renderer.render_full(g);
    assert_eq!(renderer.last_stats().cells_rewritten, cols * rows);
}
