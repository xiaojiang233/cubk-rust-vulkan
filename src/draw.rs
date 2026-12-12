use crate::text::Fonts;

pub const MAX_VERTS: usize = 120_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontKind {
    Song,
    Comic,
    Mono,
    Arial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    pub tex: f32,
}

#[derive(Clone, Copy)]
pub struct DrawCall {
    pub first: u32,
    pub count: u32,
    pub shake: [f32; 2],
    pub clip_mode: f32,
    pub clip_e: f32,
}

#[derive(Default)]
pub struct FrameGeom {
    pub verts: Vec<Vert>,
    pub calls: Vec<DrawCall>,
}

#[derive(Clone)]
pub struct Txt {
    pub size: f32,
    pub kind: FontKind,
    pub align: Align,
    pub fill: Option<[f32; 4]>,
    pub stroke: Option<([f32; 4], f32)>,
    pub rot: f32,
    pub sx: f32,
    pub sy: f32,
    pub bold: bool,
    pub gradient: bool,
    pub alpha: f32,
    pub pivot: Option<[f32; 2]>,
    pub xform: Option<[f32; 6]>,
}

impl Txt {
    pub fn new(size: f32) -> Self {
        Self {
            size,
            kind: FontKind::Comic,
            align: Align::Left,
            fill: Some([0.0, 1.0, 0.0, 1.0]),
            stroke: None,
            rot: 0.0,
            sx: 1.0,
            sy: 1.0,
            bold: true,
            gradient: false,
            alpha: 1.0,
            pivot: None,
            xform: None,
        }
    }
}

pub struct Canvas<'a> {
    geom: &'a mut FrameGeom,
    fonts: &'a mut Fonts,
    white: (f32, f32),
    shake: [f32; 2],
    clip_mode: f32,
    clip_e: f32,
    overflow: bool,
}

impl<'a> Canvas<'a> {
    pub fn new(geom: &'a mut FrameGeom, fonts: &'a mut Fonts, white: (f32, f32)) -> Self {
        Self {
            geom,
            fonts,
            white,
            shake: [0.0, 0.0],
            clip_mode: 0.0,
            clip_e: 0.0,
            overflow: false,
        }
    }

    pub fn set_shake(&mut self, shake: [f32; 2]) {
        self.shake = shake;
    }

    pub fn set_clip(&mut self, mode: f32, e: f32) {
        self.clip_mode = mode;
        self.clip_e = e;
    }

    pub fn measure(&mut self, text: &str, style: &Txt) -> f32 {
        self.fonts.measure(text, style.kind, style.size, style.bold)
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        self.sprite_uv(self.white, x, y, w, h, 0.0, 0.0, 0.0, 1.0, 1.0, color, 0.0);
    }

    pub fn sprite(
        &mut self,
        spr: crate::atlas::Spr,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        ox: f32,
        oy: f32,
        rot: f32,
        sx: f32,
        sy: f32,
        color: [f32; 4],
    ) {
        self.sprite_uv((spr.u0, spr.v0, spr.u1, spr.v1), x, y, w, h, ox, oy, rot, sx, sy, color, 0.0);
    }

    fn sprite_uv(
        &mut self,
        uv: impl Uv,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        ox: f32,
        oy: f32,
        rot: f32,
        sx: f32,
        sy: f32,
        color: [f32; 4],
        tex: f32,
    ) {
        let (u0, v0, u1, v1) = uv.corners();
        let c = rot.cos();
        let s = rot.sin();
        let locals = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let uvs = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
        let mut pos = [[0.0; 2]; 4];
        for i in 0..4 {
            let lx = (locals[i].0 - ox) * w * sx;
            let ly = (locals[i].1 - oy) * h * sy;
            pos[i] = [x + lx * c - ly * s, y + lx * s + ly * c];
        }
        self.quad(pos, uvs, [color; 4], tex);
    }

    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, color: [f32; 4]) {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.001 {
            return;
        }
        let nx = -dy / len * width * 0.5;
        let ny = dx / len * width * 0.5;
        let p0 = [a[0] + nx, a[1] + ny];
        let p1 = [a[0] - nx, a[1] - ny];
        let p2 = [b[0] - nx, b[1] - ny];
        let p3 = [b[0] + nx, b[1] + ny];
        self.tri(p0, p1, p2, color);
        self.tri(p0, p2, p3, color);
    }

    pub fn curve(&mut self, p0: [f32; 2], p1: [f32; 2], p2: [f32; 2], width: f32, color: [f32; 4]) {
        let n = 12;
        let mut prev = p0;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let p = [
                u * u * p0[0] + 2.0 * u * t * p1[0] + t * t * p2[0],
                u * u * p0[1] + 2.0 * u * t * p1[1] + t * t * p2[1],
            ];
            self.line(prev, p, width, color);
            prev = p;
        }
    }

    pub fn tri(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], color: [f32; 4]) {
        let uv = self.white;
        self.push(a, uv, color, 0.0);
        self.push(b, uv, color, 0.0);
        self.push(c, uv, color, 0.0);
    }

    pub fn circle(&mut self, x: f32, y: f32, r: f32, color: [f32; 4]) {
        let n = 20;
        let mut prev = [x + r, y];
        for i in 1..=n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let p = [x + a.cos() * r, y + a.sin() * r];
            self.tri([x, y], prev, p, color);
            prev = p;
        }
    }

    pub fn circle_stroke(&mut self, x: f32, y: f32, r: f32, width: f32, color: [f32; 4]) {
        let n = 28;
        let mut prev = [x + r, y];
        for i in 1..=n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let p = [x + a.cos() * r, y + a.sin() * r];
            self.line(prev, p, width, color);
            prev = p;
        }
    }

    pub fn star(&mut self, x: f32, y: f32, size: f32, rot: f32, alpha: f32) {
        let t = size;
        let n = t * 0.28;
        let locals = [
            [0.0, -t],
            [n, -n],
            [t, 0.0],
            [n, n],
            [0.0, t],
            [-n, n],
            [-t, 0.0],
            [-n, -n],
        ];
        let c = rot.cos();
        let s = rot.sin();
        let mut pts = [[0.0; 2]; 8];
        for i in 0..8 {
            let lx = locals[i][0];
            let ly = locals[i][1];
            pts[i] = [x + lx * c - ly * s, y + lx * s + ly * c];
        }
        let col = [0x1b as f32 / 255.0, 0x22 as f32 / 255.0, 0x33 as f32 / 255.0, alpha];
        for i in 0..8 {
            self.tri([x, y], pts[i], pts[(i + 1) % 8], col);
        }
    }

    pub fn text(&mut self, text: &str, x: f32, y: f32, style: &Txt) {
        if style.stroke.is_none() && style.fill.is_none() && !style.gradient {
            return;
        }
        let width = self.fonts.measure(text, style.kind, style.size, style.bold);
        let origin = match style.align {
            Align::Left => 0.0,
            Align::Center => -width * 0.5,
            Align::Right => -width,
        };
        let mut glyphs = Vec::new();
        let mut pen = origin;
        for ch in text.chars() {
            let g = self.fonts.glyph(style.kind, style.bold, ch, style.size);
            glyphs.push((pen, g));
            pen += g.advance;
        }
        let smear = if style.bold && matches!(style.kind, FontKind::Song) {
            style.size * 0.045
        } else {
            0.0
        };
        if let Some((color, lw)) = style.stroke {
            let radius = lw * 0.5;
            let n = ((radius * 2.4).ceil() as i32).clamp(8, 24);
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let ox = a.cos() * radius;
                let oy = a.sin() * radius;
                self.emit_glyphs(&glyphs, x, y, style, ox, oy, FillMode::Solid(color));
                if smear > 0.0 {
                    self.emit_glyphs(&glyphs, x, y, style, ox + smear, oy, FillMode::Solid(color));
                }
            }
        }
        let fill_mode = if style.gradient {
            FillMode::Rainbow
        } else if let Some(color) = style.fill {
            FillMode::Solid(color)
        } else {
            return;
        };
        self.emit_glyphs(&glyphs, x, y, style, 0.0, 0.0, fill_mode);
        if smear > 0.0 && style.fill.is_some() || style.gradient && smear > 0.0 {
            self.emit_glyphs(&glyphs, x, y, style, smear, 0.0, fill_mode);
        }
    }

    fn emit_glyphs(
        &mut self,
        glyphs: &[(f32, crate::text::Glyph)],
        x: f32,
        y: f32,
        style: &Txt,
        ox: f32,
        oy: f32,
        fill: FillMode,
    ) {
        let pivot = style.pivot.unwrap_or([x, y]);
        let c = style.rot.cos();
        let s = style.rot.sin();
        for &(pen, g) in glyphs {
            if g.w <= 0.0 || g.h <= 0.0 {
                continue;
            }
            let left = pen + ox + g.xmin;
            let top = oy - (g.ymin + g.h);
            let locals = [
                [left, top],
                [left + g.w, top],
                [left + g.w, top + g.h],
                [left, top + g.h],
            ];
            let uvs = [
                [g.u0, g.v0],
                [g.u1, g.v0],
                [g.u1, g.v1],
                [g.u0, g.v1],
            ];
            let mut pos = [[0.0; 2]; 4];
            let mut cols = [[0.0; 4]; 4];
            for i in 0..4 {
                let lx = locals[i][0] * style.sx;
                let ly = locals[i][1] * style.sy;
                let wx = x + lx;
                let wy = y + ly;
                pos[i] = if let Some(m) = style.xform {
                    [m[0] * wx + m[2] * wy + m[4], m[1] * wx + m[3] * wy + m[5]]
                } else {
                    let dx = wx - pivot[0];
                    let dy = wy - pivot[1];
                    [pivot[0] + dx * c - dy * s, pivot[1] + dx * s + dy * c]
                };
                let rgb = match fill {
                    FillMode::Solid(col) => col,
                    FillMode::Rainbow => {
                        let [r, g, b] = rainbow(pos[i][1]);
                        [r, g, b, 1.0]
                    }
                };
                cols[i] = [rgb[0], rgb[1], rgb[2], rgb[3] * style.alpha];
            }
            self.quad_uv(pos, uvs, cols, 1.0);
        }
    }

    fn quad(&mut self, pos: [[f32; 2]; 4], uv: [(f32, f32); 4], color: [[f32; 4]; 4], tex: f32) {
        let uvs = [
            [uv[0].0, uv[0].1],
            [uv[1].0, uv[1].1],
            [uv[2].0, uv[2].1],
            [uv[3].0, uv[3].1],
        ];
        self.quad_uv(pos, uvs, color, tex);
    }

    fn quad_uv(&mut self, pos: [[f32; 2]; 4], uv: [[f32; 2]; 4], color: [[f32; 4]; 4], tex: f32) {
        let idx = [0, 1, 2, 0, 2, 3];
        for i in idx {
            self.push(pos[i], (uv[i][0], uv[i][1]), color[i], tex);
        }
    }

    fn push(&mut self, pos: [f32; 2], uv: (f32, f32), color: [f32; 4], tex: f32) {
        if self.geom.verts.len() >= MAX_VERTS {
            self.overflow = true;
            return;
        }
        self.ensure_call();
        self.geom.verts.push(Vert {
            pos,
            uv: [uv.0, uv.1],
            color,
            tex,
        });
        if let Some(call) = self.geom.calls.last_mut() {
            call.count += 1;
        }
    }

    fn ensure_call(&mut self) {
        let reuse = self.geom.calls.last().is_some_and(|c| {
            c.shake == self.shake && c.clip_mode == self.clip_mode && c.clip_e == self.clip_e
        });
        if !reuse {
            self.geom.calls.push(DrawCall {
                first: self.geom.verts.len() as u32,
                count: 0,
                shake: self.shake,
                clip_mode: self.clip_mode,
                clip_e: self.clip_e,
            });
        }
    }
}

#[derive(Clone, Copy)]
enum FillMode {
    Solid([f32; 4]),
    Rainbow,
}

trait Uv {
    fn corners(self) -> (f32, f32, f32, f32);
}

impl Uv for (f32, f32) {
    fn corners(self) -> (f32, f32, f32, f32) {
        (self.0, self.1, self.0, self.1)
    }
}

impl Uv for (f32, f32, f32, f32) {
    fn corners(self) -> (f32, f32, f32, f32) {
        self
    }
}

fn rainbow(y: f32) -> [f32; 3] {
    let t = ((y - 180.0) / 180.0).clamp(0.0, 1.0);
    let stops = [
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 1.0],
        [1.0, 0.0, 1.0],
    ];
    let x = t * 4.0;
    let i = (x.floor() as usize).min(3);
    let f = x - i as f32;
    let a = stops[i];
    let b = stops[i + 1];
    [
        a[0] * (1.0 - f) + b[0] * f,
        a[1] * (1.0 - f) + b[1] * f,
        a[2] * (1.0 - f) + b[2] * f,
    ]
}
