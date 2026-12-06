//! Full and diff terminal renderers. Diff path reports cells rewritten.

use crate::color::push_sgr;
use crate::grid::{Cell, CellGrid, Color};
use std::io::Write;

const MAX_REWRITE_GAP: usize = 3;

#[derive(Default)]
pub struct RenderStats {
    pub cells_rewritten: usize,
    pub bytes: usize,
}

#[derive(Default)]
pub struct Renderer {
    prev: Option<CellGrid>,
    buf: Vec<u8>,
    ox: usize,
    oy: usize,
    pen: (Option<Color>, Option<Color>),
    last_stats: RenderStats,
}

impl Renderer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_origin(&mut self, ox: usize, oy: usize) {
        if (ox, oy) != (self.ox, self.oy) {
            self.ox = ox;
            self.oy = oy;
            self.invalidate();
        }
    }

    pub fn invalidate(&mut self) {
        self.prev = None;
        self.pen = (None, None);
    }

    pub fn forget_pen(&mut self) {
        self.pen = (None, None);
    }

    pub fn last_stats(&self) -> &RenderStats {
        &self.last_stats
    }

    fn move_to(&mut self, x: usize, y: usize) {
        let _ = write!(self.buf, "\x1b[{};{}H", self.oy + y + 1, self.ox + x + 1);
    }

    fn put(&mut self, c: &Cell) {
        let fg = (c.ch != ' ' && self.pen.0 != Some(c.fg)).then_some(c.fg);
        let bg = (self.pen.1 != Some(c.bg)).then_some(c.bg);
        push_sgr(&mut self.buf, fg, bg);
        if fg.is_some() {
            self.pen.0 = fg;
        }
        if bg.is_some() {
            self.pen.1 = bg;
        }
        let mut tmp = [0u8; 4];
        self.buf
            .extend_from_slice(c.ch.encode_utf8(&mut tmp).as_bytes());
    }

    fn cheap(&self, c: &Cell) -> bool {
        c.ch.is_ascii() && self.pen.1 == Some(c.bg) && (c.ch == ' ' || self.pen.0 == Some(c.fg))
    }

    fn store(&mut self, g: &CellGrid) {
        match &mut self.prev {
            Some(p) if p.w == g.w && p.h == g.h => p.cells.clone_from(&g.cells),
            _ => self.prev = Some(g.clone()),
        }
    }

    pub fn render_full(&mut self, g: &CellGrid) -> &[u8] {
        self.buf.clear();
        self.buf.extend_from_slice(b"\x1b[0m");
        self.pen = (Some(Color::Default), Some(Color::Default));
        let mut rewritten = 0usize;
        for y in 0..g.h {
            self.move_to(0, y);
            for c in g.row(y) {
                self.put(c);
                rewritten += 1;
            }
        }
        self.store(g);
        self.last_stats = RenderStats {
            cells_rewritten: rewritten,
            bytes: self.buf.len(),
        };
        &self.buf
    }

    pub fn render_diff(&mut self, g: &CellGrid) -> &[u8] {
        let prev = match self.prev.take() {
            Some(p) if p.w == g.w && p.h == g.h => p,
            _ => return self.render_full(g),
        };
        self.buf.clear();
        let mut rewritten = 0usize;
        let mut cur: Option<(usize, usize)> = None;
        for y in 0..g.h {
            for x in 0..g.w {
                let c = g.get(x, y);
                if c.looks_like(prev.get(x, y)) {
                    continue;
                }
                match cur {
                    Some((cx, cy)) if cy == y && cx == x => {}
                    Some((cx, cy)) if cy == y && cx < x => {
                        let gap = x - cx;
                        if gap <= MAX_REWRITE_GAP && (cx..x).all(|i| self.cheap(g.get(i, y))) {
                            for i in cx..x {
                                self.put(g.get(i, y));
                                rewritten += 1;
                            }
                        } else {
                            let _ = write!(self.buf, "\x1b[{gap}C");
                        }
                    }
                    _ => self.move_to(x, y),
                }
                self.put(c);
                rewritten += 1;
                cur = Some((x + 1, y));
            }
        }
        self.prev = Some(prev);
        self.store(g);
        self.last_stats = RenderStats {
            cells_rewritten: rewritten,
            bytes: self.buf.len(),
        };
        &self.buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(ch: char) -> Cell {
        Cell {
            ch,
            fg: Color::Default,
            bg: Color::Default,
        }
    }

    #[test]
    fn identical_frames_rewrite_nothing() {
        let mut g = CellGrid::new(4, 2);
        for c in &mut g.cells {
            *c = cell('a');
        }
        let mut r = Renderer::new();
        assert!(!r.render_diff(&g).is_empty());
        assert_eq!(r.last_stats().cells_rewritten, 8);
        assert!(r.render_diff(&g).is_empty());
        assert_eq!(r.last_stats().cells_rewritten, 0);
    }

    #[test]
    fn one_changed_cell() {
        let mut g = CellGrid::new(3, 1);
        g.cells = vec![cell('a'), cell('b'), cell('c')];
        let mut r = Renderer::new();
        r.render_diff(&g);
        g.cells[1] = cell('x');
        let out = String::from_utf8_lossy(r.render_diff(&g)).into_owned();
        assert!(out.contains('x'));
        assert_eq!(r.last_stats().cells_rewritten, 1);
    }
}
