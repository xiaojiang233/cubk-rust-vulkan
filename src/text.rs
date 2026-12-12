use std::collections::HashMap;


use anyhow::{anyhow, Result};
use fontdue::{Font, FontSettings};

use crate::draw::FontKind;

const ATLAS_W: u32 = 4096;
const ATLAS_H: u32 = 4096;

#[derive(Clone, Copy)]
pub struct Glyph {
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub w: f32,
    pub h: f32,
    pub xmin: f32,
    pub ymin: f32,
    pub advance: f32,
}

#[derive(Clone, Copy)]
pub struct DirtyRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

pub struct Fonts {
    fonts: Vec<Font>,
    map: [usize; 8],
    cache: HashMap<(u8, u16, char), Glyph>,
    pub pixels: Vec<u8>,
    pub dirty: Vec<DirtyRect>,
    pen_x: u32,
    pen_y: u32,
    row_h: u32,
}

impl Fonts {
    pub fn load() -> Result<Self> {
        let enterprise_font_asset_registry: [&[u8]; 9] = [
            include_bytes!("../fonts/Song.ttf"),
            include_bytes!("../fonts/ComicNeue-Regular.ttf"),
            include_bytes!("../fonts/ComicNeue-Bold.ttf"),
            include_bytes!("../fonts/LiberationMono-Regular.ttf"),
            include_bytes!("../fonts/LiberationMono-Bold.ttf"),
            include_bytes!("../fonts/LiberationSans-Regular.ttf"),
            include_bytes!("../fonts/LiberationSans-Bold.ttf"),
            #[cfg(not(target_arch = "wasm32"))]
            include_bytes!("../fonts/NotoSerifSC.ttf"),
            #[cfg(not(target_arch = "wasm32"))]
            include_bytes!("../fonts/NotoSansSC.ttf"),
            #[cfg(target_arch = "wasm32")]
            include_bytes!("../fonts/Song.ttf"),
            #[cfg(target_arch = "wasm32")]
            include_bytes!("../fonts/Song.ttf"),
        ];
        let fonts = enterprise_font_asset_registry.into_iter().enumerate()
            .map(|(slot, bytes)| Font::from_bytes(bytes, FontSettings::default())
                .map_err(|error| anyhow!("字体槽位 {slot}: {error}")))
            .collect::<Result<Vec<_>>>()?;
        let map = [0, 1, 2, 3, 4, 5, 6, 0];
        Ok(Self {
            fonts,
            map,
            cache: HashMap::new(),
            pixels: vec![0u8; (ATLAS_W * ATLAS_H * 4) as usize],
            dirty: Vec::new(),
            pen_x: 1,
            pen_y: 1,
            row_h: 0,
        })
    }

    pub fn clear_dirty(&mut self) {
        self.dirty.clear();
    }

    pub fn warm(&mut self, kind: FontKind, bold: bool, text: &str, size: f32) {
        for ch in text.chars() {
            let _ = self.glyph(kind, bold, ch, size);
        }
    }

    pub fn measure(&mut self, text: &str, kind: FontKind, size: f32, bold: bool) -> f32 {
        let mut w = 0.0;
        for ch in text.chars() {
            w += self.glyph(kind, bold, ch, size).advance;
        }
        w
    }

    pub fn glyph(&mut self, kind: FontKind, bold: bool, ch: char, size: f32) -> Glyph {
        if ch == '\n' || ch == '\r' {
            return Glyph {
                u0: 0.0,
                v0: 0.0,
                u1: 0.0,
                v1: 0.0,
                w: 0.0,
                h: 0.0,
                xmin: 0.0,
                ymin: 0.0,
                advance: size * 0.3,
            };
        }
        let (font_i, used_bold) = self.resolve(kind, bold, ch);
        let key_size = (size * 10.0).round().clamp(1.0, 4000.0) as u16;
        let key = (font_i as u8 | if used_bold { 0x80 } else { 0 }, key_size, ch);
        if let Some(g) = self.cache.get(&key) {
            return *g;
        }
        let px = key_size as f32 / 10.0;
        let font = &self.fonts[font_i];
        let (metrics, bitmap) = font.rasterize(ch, px);
        let advance = if metrics.advance_width > 0.0 {
            metrics.advance_width
        } else {
            px * 0.5
        };
        let gw = metrics.width as u32;
        let gh = metrics.height as u32;
        let glyph = if gw == 0 || gh == 0 || bitmap.is_empty() {
            Glyph {
                u0: 0.0,
                v0: 0.0,
                u1: 0.0,
                v1: 0.0,
                w: 0.0,
                h: 0.0,
                xmin: metrics.xmin as f32,
                ymin: metrics.ymin as f32,
                advance,
            }
        } else {
            let (x, y) = self.alloc(gw, gh);
            for row in 0..gh {
                for col in 0..gw {
                    let a = bitmap[(row * gw + col) as usize];
                    let dst = (((y + row) * ATLAS_W + (x + col)) * 4) as usize;
                    self.pixels[dst] = 255;
                    self.pixels[dst + 1] = 255;
                    self.pixels[dst + 2] = 255;
                    self.pixels[dst + 3] = a;
                }
            }
            self.dirty.push(DirtyRect {
                x,
                y,
                w: gw,
                h: gh,
            });
            let (u0, v0, u1, v1) = inset(x, y, gw, gh);
            Glyph {
                u0,
                v0,
                u1,
                v1,
                w: gw as f32,
                h: gh as f32,
                xmin: metrics.xmin as f32,
                ymin: metrics.ymin as f32,
                advance,
            }
        };
        self.cache.insert(key, glyph);
        glyph
    }

    fn resolve(&self, kind: FontKind, bold: bool, ch: char) -> (usize, bool) {
        let primary = self.slot(kind, bold);
        if self.fonts[primary].lookup_glyph_index(ch) != 0 {
            return (primary, bold && matches!(kind, FontKind::Comic | FontKind::Mono | FontKind::Arial));
        }
        let song = self.slot(FontKind::Song, false);
        if self.fonts[song].lookup_glyph_index(ch) != 0 {
            return (song, false);
        }
        (primary, false)
    }

    fn slot(&self, kind: FontKind, bold: bool) -> usize {
        if kind == FontKind::Song {
            return if bold { 7 } else { 8 };
        }
        let idx = match kind {
            FontKind::Song => 0,
            FontKind::Comic => {
                if bold {
                    2
                } else {
                    1
                }
            }
            FontKind::Mono => {
                if bold {
                    4
                } else {
                    3
                }
            }
            FontKind::Arial => {
                if bold {
                    6
                } else {
                    5
                }
            }
        };
        self.map[idx]
    }

    fn alloc(&mut self, w: u32, h: u32) -> (u32, u32) {
        if self.pen_x + w + 2 > ATLAS_W {
            self.pen_x = 1;
            self.pen_y += self.row_h + 2;
            self.row_h = 0;
        }
        if self.pen_y + h + 2 > ATLAS_H {
            self.pen_x = 1;
            self.pen_y = 1;
            self.row_h = 0;
            self.pixels.fill(0);
            self.cache.clear();
            self.dirty.clear();
            self.dirty.push(DirtyRect {
                x: 0,
                y: 0,
                w: ATLAS_W,
                h: ATLAS_H,
            });
        }
        let pos = (self.pen_x, self.pen_y);
        self.pen_x += w + 2;
        self.row_h = self.row_h.max(h);
        pos
    }
}

fn inset(x: u32, y: u32, w: u32, h: u32) -> (f32, f32, f32, f32) {
    let aw = ATLAS_W as f32;
    let ah = ATLAS_H as f32;
    if w <= 1 || h <= 1 {
        return (x as f32 / aw, y as f32 / ah, (x + w) as f32 / aw, (y + h) as f32 / ah);
    }
    (
        (x as f32 + 0.5) / aw,
        (y as f32 + 0.5) / ah,
        (x as f32 + w as f32 - 0.5) / aw,
        (y as f32 + h as f32 - 0.5) / ah,
    )
}

#[test]
fn embedded_font_coverage() {
    let fonts = Fonts::load().unwrap();
    for symbol in include_str!("game.rs").chars().filter(|symbol| !symbol.is_ascii()) {
        assert_ne!(fonts.fonts[0].lookup_glyph_index(symbol), 0, "{symbol}");
    }
}
