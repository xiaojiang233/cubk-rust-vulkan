use std::collections::HashMap;

use anyhow::{Context, Result};
use image::RgbaImage;

pub const ATLAS_W: u32 = 8192;
const ATLAS_MAX_H: u32 = 8192;

#[derive(Clone, Copy)]
pub struct Spr {
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub w: f32,
    pub h: f32,
}

pub struct Atlas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub sprites: HashMap<String, Spr>,
    pub white: (f32, f32),
}

pub fn load_embedded() -> Result<Atlas> {
    let mut images = Vec::new();
    for path in crate::assets::Images::iter() {
        let path = path.as_ref();
        let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        if ext != "png" && ext != "jpg" && ext != "jpeg" {
            continue;
        }
        let file_name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        let name = file_name.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(file_name);
        let file = crate::assets::Images::get(path).with_context(|| format!("缺少图片 {path}"))?;
        let image = image::load_from_memory(&file.data)
            .with_context(|| format!("decode {path}"))?
            .to_rgba8();
        images.push((name.to_string(), image));
    }
    if images.is_empty() {
        anyhow::bail!("可执行文件里没有图片");
    }
    Ok(pack(images))
}

fn pack(mut images: Vec<(String, RgbaImage)>) -> Atlas {
    images.sort_by(|a, b| b.1.height().cmp(&a.1.height()).then(a.0.cmp(&b.0)));
    let mut x = 8u32;
    let mut y = 1u32;
    let mut row_h = 4u32;
    let mut placed: Vec<(u32, u32)> = Vec::with_capacity(images.len());
    for (_, img) in &images {
        let w = img.width();
        let h = img.height();
        if x + w + 2 > ATLAS_W {
            x = 1;
            y += row_h + 2;
            row_h = 0;
        }
        if y + h + 2 > ATLAS_MAX_H {
            panic!("sprite atlas is too small for {}x{}", w, h);
        }
        placed.push((x, y));
        row_h = row_h.max(h);
        x += w + 2;
    }
    let height = (y + row_h + 2).max(8);
    let mut pixels = vec![0u8; (ATLAS_W * height) as usize * 4];
    for py in 1..5 {
        for px in 1..5 {
            let i = ((py * ATLAS_W + px) * 4) as usize;
            pixels[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
        }
    }
    let mut sprites = HashMap::new();
    for ((name, img), (px, py)) in images.iter().zip(placed.iter().copied()) {
        let w = img.width();
        let h = img.height();
        let raw = img.as_raw();
        for row in 0..h {
            let src = (row * w * 4) as usize;
            let dst = (((py + row) * ATLAS_W + px) * 4) as usize;
            let n = (w * 4) as usize;
            pixels[dst..dst + n].copy_from_slice(&raw[src..src + n]);
        }
        let (u0, v0, u1, v1) = uv_inset(px, py, w, h, ATLAS_W, height);
        sprites.insert(
            name.clone(),
            Spr {
                u0,
                v0,
                u1,
                v1,
                w: w as f32,
                h: h as f32,
            },
        );
    }
    Atlas {
        width: ATLAS_W,
        height,
        pixels,
        sprites,
        white: (2.5 / ATLAS_W as f32, 2.5 / height as f32),
    }
}

fn uv_inset(x: u32, y: u32, w: u32, h: u32, atlas_w: u32, atlas_h: u32) -> (f32, f32, f32, f32) {
    let aw = atlas_w as f32;
    let ah = atlas_h as f32;
    if w <= 1 || h <= 1 {
        return (
            x as f32 / aw,
            y as f32 / ah,
            (x + w) as f32 / aw,
            (y + h) as f32 / ah,
        );
    }
    (
        (x as f32 + 0.5) / aw,
        (y as f32 + 0.5) / ah,
        (x as f32 + w as f32 - 0.5) / aw,
        (y as f32 + h as f32 - 0.5) / ah,
    )
}

