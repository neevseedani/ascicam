//! Glyph mapping: brightness ramp, braille dots, Sobel edge overlay.

/// Map one brightness per cell onto a glyph ramp.
pub fn map_ramp(cell_l: &[u8], glyphs: &[char], invert: bool, out: &mut [char]) {
    let n = glyphs.len().max(1);
    for (o, &l) in out.iter_mut().zip(cell_l.iter()) {
        let mut i = ((l as usize) * n) / 256;
        if i >= n {
            i = n - 1;
        }
        if invert {
            i = n - 1 - i;
        }
        *o = glyphs[i];
    }
}

const BRAILLE_BIT: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

/// Braille mapping. `half` is the 2x4-per-cell brightness plane.
pub fn map_braille(half: &[u8], w: usize, h: usize, invert: bool, out: &mut [char]) {
    let hw = w * 2;
    for cy in 0..h {
        for cx in 0..w {
            let mut bits = 0u8;
            for (sy, row) in BRAILLE_BIT.iter().enumerate() {
                for (sx, bit) in row.iter().enumerate() {
                    let v = half[(cy * 4 + sy) * hw + cx * 2 + sx];
                    let on = v >= 128;
                    if on != invert {
                        bits |= bit;
                    }
                }
            }
            out[cy * w + cx] = char::from_u32(0x2800 + bits as u32).unwrap_or(' ');
        }
    }
}

/// Replace cells on strong edges with `| / - \` by gradient direction.
/// Sobel runs on the 2x4-per-cell plane.
pub fn overlay_edges(half: &[u8], w: usize, h: usize, threshold: f32, out: &mut [char]) {
    let (hw, hh) = (w * 2, h * 4);
    let px = |x: isize, y: isize| -> f32 {
        let x = x.clamp(0, hw as isize - 1) as usize;
        let y = y.clamp(0, hh as isize - 1) as usize;
        half[y * hw + x] as f32
    };
    const MAX: f32 = 4.0 * 255.0;
    for cy in 0..h {
        for cx in 0..w {
            let (mut sxx, mut syy, mut sxy) = (0f32, 0f32, 0f32);
            for sy in 0..4 {
                for sx in 0..2 {
                    let x = (cx * 2 + sx) as isize;
                    let y = (cy * 4 + sy) as isize;
                    let gx = px(x + 1, y - 1) + 2.0 * px(x + 1, y) + px(x + 1, y + 1)
                        - px(x - 1, y - 1)
                        - 2.0 * px(x - 1, y)
                        - px(x - 1, y + 1);
                    let gy = px(x - 1, y + 1) + 2.0 * px(x, y + 1) + px(x + 1, y + 1)
                        - px(x - 1, y - 1)
                        - 2.0 * px(x, y - 1)
                        - px(x + 1, y - 1);
                    sxx += gx * gx;
                    syy += gy * gy;
                    sxy += gx * gy;
                }
            }
            let rms = ((sxx + syy) / 8.0).sqrt() / MAX;
            if rms <= threshold {
                continue;
            }
            let deg = (0.5 * (2.0 * sxy).atan2(sxx - syy)).to_degrees();
            out[cy * w + cx] = if deg.abs() < 22.5 {
                '|'
            } else if deg.abs() > 67.5 {
                '-'
            } else if deg > 0.0 {
                '/'
            } else {
                '\\'
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_ends() {
        let glyphs: Vec<char> = " .:-=+*#%@".chars().collect();
        let mut out = vec![' '; 2];
        map_ramp(&[0, 255], &glyphs, false, &mut out);
        assert_eq!(out[0], ' ');
        assert_eq!(out[1], '@');
    }

    #[test]
    fn braille_all_on() {
        let half = vec![255u8; 8];
        let mut out = vec![' '; 1];
        map_braille(&half, 1, 1, false, &mut out);
        assert_eq!(out[0], '\u{28FF}');
    }

    #[test]
    fn braille_all_off() {
        let half = vec![0u8; 8];
        let mut out = vec![' '; 1];
        map_braille(&half, 1, 1, false, &mut out);
        assert_eq!(out[0], '\u{2800}');
    }
}
