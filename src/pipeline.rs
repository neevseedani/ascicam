//! Frame pipeline: RGB24 at 2x4 pixels per cell in, cell grid out.

use crate::config::{GlyphMode, Settings};
use crate::grid::{Cell, CellGrid, Color};
use crate::map::{map_braille, map_ramp, overlay_edges};

/// Pixels per cell. 2x4 keeps braille dots square for a typical 1:2 cell aspect.
pub const SUB_W: usize = 2;
pub const SUB_H: usize = 4;

pub struct Pipeline {
    pub cols: usize,
    pub rows: usize,
    half: Vec<u8>,
    cell_l: Vec<u8>,
    cell_rgb: Vec<u8>,
    glyphs: Vec<char>,
    grid: CellGrid,
}

impl Pipeline {
    pub fn new(cols: usize, rows: usize) -> Self {
        let n = cols * rows;
        Pipeline {
            cols,
            rows,
            half: vec![0; n * SUB_W * SUB_H],
            cell_l: vec![0; n],
            cell_rgb: vec![0; n * 3],
            glyphs: vec![' '; n],
            grid: CellGrid::new(cols, rows),
        }
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        if cols == self.cols && rows == self.rows {
            return;
        }
        *self = Pipeline::new(cols, rows);
    }

    /// Size in pixels of the RGB24 frames `process` expects.
    pub fn frame_size(&self) -> (usize, usize) {
        (self.cols * SUB_W, self.rows * SUB_H)
    }

    pub fn process(&mut self, rgb: &[u8], s: &Settings) -> &CellGrid {
        let (w, h) = self.frame_size();
        let (cols, rows) = (self.cols, self.rows);
        assert!(
            rgb.len() >= w * h * 3,
            "frame is {} bytes, expected {}",
            rgb.len(),
            w * h * 3
        );

        // Luma at 2x4 per cell, then average to one sample per cell and RGB average.
        for cy in 0..rows {
            for cx in 0..cols {
                let mut sum_l = 0u32;
                let mut sum_r = 0u32;
                let mut sum_g = 0u32;
                let mut sum_b = 0u32;
                for sy in 0..SUB_H {
                    for sx in 0..SUB_W {
                        let px = (cy * SUB_H + sy) * w + cx * SUB_W + sx;
                        let i = px * 3;
                        let (r, g, b) = (rgb[i], rgb[i + 1], rgb[i + 2]);
                        // Rec. 601 luma.
                        let l = ((77u32 * r as u32 + 150 * g as u32 + 29 * b as u32) >> 8) as u8;
                        self.half[(cy * SUB_H + sy) * (cols * SUB_W) + cx * SUB_W + sx] = l;
                        sum_l += l as u32;
                        sum_r += r as u32;
                        sum_g += g as u32;
                        sum_b += b as u32;
                    }
                }
                let n = (SUB_W * SUB_H) as u32;
                let idx = cy * cols + cx;
                self.cell_l[idx] = (sum_l / n) as u8;
                self.cell_rgb[idx * 3] = (sum_r / n) as u8;
                self.cell_rgb[idx * 3 + 1] = (sum_g / n) as u8;
                self.cell_rgb[idx * 3 + 2] = (sum_b / n) as u8;
            }
        }

        match s.glyph {
            GlyphMode::Braille => {
                map_braille(&self.half, cols, rows, s.invert, &mut self.glyphs);
            }
            GlyphMode::Ramp => {
                let ramp: Vec<char> = s.ramp.chars().chars().collect();
                map_ramp(&self.cell_l, &ramp, s.invert, &mut self.glyphs);
            }
        }
        if s.edges {
            overlay_edges(&self.half, cols, rows, s.edge_threshold, &mut self.glyphs);
        }

        for i in 0..cols * rows {
            let ch = self.glyphs[i];
            let (r, g, b) = (
                self.cell_rgb[i * 3],
                self.cell_rgb[i * 3 + 1],
                self.cell_rgb[i * 3 + 2],
            );
            let rgb_c = Color::Rgb(r, g, b);
            let gray = Color::Rgb(self.cell_l[i], self.cell_l[i], self.cell_l[i]);
            let (fg, bg) = if s.fill {
                if s.truecolor {
                    (Color::Default, rgb_c)
                } else {
                    (Color::Default, gray)
                }
            } else if s.truecolor {
                (rgb_c, Color::Default)
            } else {
                (Color::Default, Color::Default)
            };
            self.grid.cells[i] = Cell { ch, fg, bg };
        }
        &self.grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Settings;

    #[test]
    fn solid_frame_maps_to_dark_or_light() {
        let mut p = Pipeline::new(4, 2);
        let (w, h) = p.frame_size();
        let black = vec![0u8; w * h * 3];
        let white = vec![255u8; w * h * 3];
        let s = Settings {
            truecolor: false,
            ..Settings::default()
        };
        let g = p.process(&black, &s);
        assert!(g.cells.iter().all(|c| c.ch == ' ' || c.ch == '.'));
        let g = p.process(&white, &s);
        assert!(g.cells.iter().any(|c| c.ch == '@' || c.ch == '%'));
    }
}
