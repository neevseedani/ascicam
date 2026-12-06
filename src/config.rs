//! Runtime settings and glyph ramps.

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum GlyphMode {
    #[default]
    Ramp,
    Braille,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum RampKind {
    #[default]
    Standard,
    Dense,
    Blocks,
}

impl RampKind {
    pub fn next(self) -> Self {
        match self {
            RampKind::Standard => RampKind::Dense,
            RampKind::Dense => RampKind::Blocks,
            RampKind::Blocks => RampKind::Standard,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            RampKind::Standard => "standard",
            RampKind::Dense => "dense",
            RampKind::Blocks => "blocks",
        }
    }

    pub fn chars(self) -> &'static str {
        match self {
            RampKind::Standard => " .:-=+*#%@",
            RampKind::Dense => {
                " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$"
            }
            RampKind::Blocks => " ░▒▓█",
        }
    }
}

impl GlyphMode {
    pub fn name(self) -> &'static str {
        match self {
            GlyphMode::Ramp => "ramp",
            GlyphMode::Braille => "braille",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub glyph: GlyphMode,
    pub ramp: RampKind,
    pub edges: bool,
    pub fill: bool,
    pub truecolor: bool,
    pub invert: bool,
    pub edge_threshold: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            glyph: GlyphMode::Ramp,
            ramp: RampKind::Standard,
            edges: false,
            fill: false,
            truecolor: true,
            invert: false,
            edge_threshold: 0.12,
        }
    }
}

impl Settings {
    pub fn glyph_label(&self) -> String {
        match self.glyph {
            GlyphMode::Braille => "braille".into(),
            GlyphMode::Ramp => format!("ramp:{}", self.ramp.name()),
        }
    }
}
