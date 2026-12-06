//! SGR escape emission for truecolor cells.

use crate::grid::Color;
use std::io::Write;

pub fn push_sgr(buf: &mut Vec<u8>, fg: Option<Color>, bg: Option<Color>) {
    if fg.is_none() && bg.is_none() {
        return;
    }
    buf.extend_from_slice(b"\x1b[");
    let mut first = true;
    if let Some(c) = fg {
        write_fg(buf, c, &mut first);
    }
    if let Some(c) = bg {
        write_bg(buf, c, &mut first);
    }
    buf.push(b'm');
}

fn write_fg(buf: &mut Vec<u8>, c: Color, first: &mut bool) {
    match c {
        Color::Default => {
            if !*first {
                buf.push(b';');
            }
            buf.extend_from_slice(b"39");
            *first = false;
        }
        Color::Rgb(r, g, b) => {
            if !*first {
                buf.push(b';');
            }
            let _ = write!(buf, "38;2;{r};{g};{b}");
            *first = false;
        }
    }
}

fn write_bg(buf: &mut Vec<u8>, c: Color, first: &mut bool) {
    match c {
        Color::Default => {
            if !*first {
                buf.push(b';');
            }
            buf.extend_from_slice(b"49");
            *first = false;
        }
        Color::Rgb(r, g, b) => {
            if !*first {
                buf.push(b';');
            }
            let _ = write!(buf, "48;2;{r};{g};{b}");
            *first = false;
        }
    }
}
