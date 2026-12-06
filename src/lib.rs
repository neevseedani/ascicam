//! ascicam: live webcam to ASCII / truecolor in the terminal.
//!
//! Pipeline: capture scales to 2x4 pixels per cell, [`pipeline`] maps luminance
//! (optional Sobel edges, braille) into a [`grid::CellGrid`], and [`render`] diffs
//! grids into terminal bytes.

pub mod app;
pub mod capture;
pub mod color;
pub mod config;
pub mod grid;
pub mod map;
pub mod pipeline;
pub mod render;
