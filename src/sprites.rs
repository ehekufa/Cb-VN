use std::io::Cursor;

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};

use crate::model::CharacterId;

const ORDINARY_PNG: &[u8] = include_bytes!("../ordinary.png");
const EBUC_PNG: &[u8] = include_bytes!("../ebuc.png");
const AZUM_PNG: &[u8] = include_bytes!("../azum.png");
const ASTRA_PNG: &[u8] = include_bytes!("../astra.png");
const SANTA_PNG: &[u8] = include_bytes!("../santa.png");
const ZOMBIE_AZUM_PNG: &[u8] = include_bytes!("../zombie_azum.png");

pub struct SpriteAtlas {
    ordinary: TextureHandle,
    buk: TextureHandle,
    code_cracker: TextureHandle,
    azum: TextureHandle,
    astra: TextureHandle,
    santa: TextureHandle,
    evil_copy: TextureHandle,
    izum_dark: TextureHandle,
    izum_normal: TextureHandle,
}

impl SpriteAtlas {
    pub fn load(ctx: &Context) -> Self {
        let ord_raw = decode_png_rgba(ORDINARY_PNG);
        let buk_raw = decode_png_rgba(EBUC_PNG);
        let azum_raw = decode_png_rgba(AZUM_PNG);
        let astra_raw = decode_png_rgba(ASTRA_PNG);
        let santa_raw = decode_png_rgba(SANTA_PNG);
        let zombie_raw = decode_png_rgba(ZOMBIE_AZUM_PNG);

        // Give pure-black and pure-white cubes subtle pixel edge rim so they never disappear into dark/light backgrounds
        let ord_rgba = apply_subtle_edge_rim(&ord_raw, [58, 68, 92], true);
        let buk_rgba = apply_subtle_edge_rim(&buk_raw, [196, 206, 224], false);

        // CodeCracker: left half ordinary, right half buK + glowing cyan glitch seam
        let cc_rgba = build_codecracker_rgba(&ord_rgba, &buk_rgba);
        // EvilCopy: blinding white copy with cold metallic edge + crimson eyes & menacing shadow
        let evil_rgba = build_evil_copy_rgba(&buk_raw);
        // IzumNormal: clean emerald cat-cube with bright turquoise-emerald eyes/runes
        let izum_norm_rgba = build_izum_normal_rgba(&azum_raw);

        Self {
            ordinary: upload_nearest(ctx, "cb4_ordinary", &ord_rgba),
            buk: upload_nearest(ctx, "cb4_buk", &buk_rgba),
            code_cracker: upload_nearest(ctx, "cb4_codecracker", &cc_rgba),
            azum: upload_nearest(ctx, "cb4_azum", &azum_raw),
            astra: upload_nearest(ctx, "cb4_astra", &astra_raw),
            santa: upload_nearest(ctx, "cb4_santa", &santa_raw),
            evil_copy: upload_nearest(ctx, "cb4_evil_copy", &evil_rgba),
            izum_dark: upload_nearest(ctx, "cb4_izum_dark", &zombie_raw),
            izum_normal: upload_nearest(ctx, "cb4_izum_normal", &izum_norm_rgba),
        }
    }

    pub fn texture_for(&self, ch: CharacterId) -> Option<&TextureHandle> {
        match ch {
            CharacterId::Narrator => None,
            CharacterId::NormalCube => Some(&self.ordinary),
            CharacterId::BuK => Some(&self.buk),
            CharacterId::CodeCracker => Some(&self.code_cracker),
            CharacterId::Azum => Some(&self.azum),
            CharacterId::Astra => Some(&self.astra),
            CharacterId::Santa => Some(&self.santa),
            CharacterId::EvilCopy => Some(&self.evil_copy),
            CharacterId::IzumDark => Some(&self.izum_dark),
            CharacterId::IzumNormal => Some(&self.izum_normal),
        }
    }
}

struct RgbaBuf {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

fn upload_nearest(ctx: &Context, name: &str, buf: &RgbaBuf) -> TextureHandle {
    let img = ColorImage::from_rgba_unmultiplied([buf.w, buf.h], &buf.data);
    ctx.load_texture(name, img, TextureOptions::NEAREST)
}

fn decode_png_rgba(bytes: &[u8]) -> RgbaBuf {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().expect("valid embedded PNG");
    let mut raw = vec![0u8; reader.output_buffer_size().unwrap_or(50 * 50 * 4)];
    let info = reader.next_frame(&mut raw).expect("valid PNG frame");
    let w = info.width as usize;
    let h = info.height as usize;

    let rgba = match info.color_type {
        png::ColorType::Rgba => raw[..w * h * 4].to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(w * h * 4);
            for chunk in raw[..w * h * 3].chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity(w * h * 4);
            for chunk in raw[..w * h * 2].chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity(w * h * 4);
            for &g in &raw[..w * h] {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        png::ColorType::Indexed => vec![255; w * h * 4],
    };

    RgbaBuf { w, h, data: rgba }
}

fn is_opaque(buf: &RgbaBuf, x: isize, y: isize) -> bool {
    if x < 0 || y < 0 || x >= buf.w as isize || y >= buf.h as isize {
        return false;
    }
    let idx = (y as usize * buf.w + x as usize) * 4;
    buf.data[idx + 3] > 20
}

fn apply_subtle_edge_rim(src: &RgbaBuf, rim_rgb: [u8; 3], dark_body: bool) -> RgbaBuf {
    let mut out = src.data.clone();
    for y in 0..src.h {
        for x in 0..src.w {
            let idx = (y * src.w + x) * 4;
            if src.data[idx + 3] <= 20 {
                continue;
            }
            let ix = x as isize;
            let iy = y as isize;
            let on_edge = !is_opaque(src, ix - 1, iy)
                || !is_opaque(src, ix + 1, iy)
                || !is_opaque(src, ix, iy - 1)
                || !is_opaque(src, ix, iy + 1);
            if on_edge {
                let lum = u16::from(src.data[idx])
                    + u16::from(src.data[idx + 1])
                    + u16::from(src.data[idx + 2]);
                if (dark_body && lum < 90) || (!dark_body && lum > 660) {
                    out[idx] = rim_rgb[0];
                    out[idx + 1] = rim_rgb[1];
                    out[idx + 2] = rim_rgb[2];
                }
            }
        }
    }
    RgbaBuf {
        w: src.w,
        h: src.h,
        data: out,
    }
}

fn build_codecracker_rgba(ord: &RgbaBuf, buk: &RgbaBuf) -> RgbaBuf {
    let w = ord.w.min(buk.w);
    let h = ord.h.min(buk.h);
    let mut out = vec![0u8; w * h * 4];
    let mid = w / 2;
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            let src = if x < mid { &ord.data } else { &buk.data };
            out[idx..idx + 4].copy_from_slice(&src[idx..idx + 4]);
            if out[idx + 3] > 20 {
                if x == mid {
                    out[idx] = 56;
                    out[idx + 1] = 189;
                    out[idx + 2] = 248;
                } else if (x + 1 == mid || x == mid + 1) && y % 5 == 0 {
                    out[idx] = 99;
                    out[idx + 1] = 102;
                    out[idx + 2] = 241;
                }
            }
        }
    }
    RgbaBuf { w, h, data: out }
}

fn build_evil_copy_rgba(buk: &RgbaBuf) -> RgbaBuf {
    let mut out = buk.data.clone();
    for y in 0..buk.h {
        for x in 0..buk.w {
            let idx = (y * buk.w + x) * 4;
            if buk.data[idx + 3] <= 20 {
                continue;
            }
            let r = buk.data[idx];
            let g = buk.data[idx + 1];
            let b = buk.data[idx + 2];

            if r < 80 && g < 80 && b < 80 {
                // Piercing glowing crimson eyes
                out[idx] = 239;
                out[idx + 1] = 35;
                out[idx + 2] = 60;
            } else {
                let ix = x as isize;
                let iy = y as isize;
                let on_edge = !is_opaque(buk, ix - 1, iy)
                    || !is_opaque(buk, ix + 1, iy)
                    || !is_opaque(buk, ix, iy - 1)
                    || !is_opaque(buk, ix, iy + 1);

                // Menacing jagged shadow cracks & cold pale-white sheen
                let is_scar = (x + y == 36 || (x == 16 && (12..=22).contains(&y)) || (x == 33 && (14..=24).contains(&y)))
                    && (10..=36).contains(&x)
                    && (10..=38).contains(&y);

                if on_edge {
                    out[idx] = 210;
                    out[idx + 1] = 180;
                    out[idx + 2] = 195;
                } else if is_scar {
                    out[idx] = 228;
                    out[idx + 1] = 212;
                    out[idx + 2] = 224;
                } else {
                    out[idx] = 255;
                    out[idx + 1] = 252;
                    out[idx + 2] = 255;
                }
            }
        }
    }
    RgbaBuf {
        w: buk.w,
        h: buk.h,
        data: out,
    }
}

fn build_izum_normal_rgba(azum: &RgbaBuf) -> RgbaBuf {
    let mut out = azum.data.clone();
    for px in out.chunks_exact_mut(4) {
        if px[3] > 20 {
            let is_white_eye = px[0] > 235 && px[1] > 235 && px[2] > 235;
            let is_pink_rune = px[0] > 160 && px[2] > 150 && px[1] < 160;
            if is_white_eye {
                px[0] = 235;
                px[1] = 255;
                px[2] = 248;
            } else if is_pink_rune {
                // Bright emerald-cyan runes instead of Azum's pink markings
                px[0] = 74;
                px[1] = 242;
                px[2] = 192;
            } else {
                // Clean deep emerald fur
                px[0] = (f32::from(px[0]) * 0.35) as u8;
                px[1] = px[1].saturating_add(85).min(210);
                px[2] = (f32::from(px[2]) * 0.85).min(165.0) as u8;
            }
        }
    }
    RgbaBuf {
        w: azum.w,
        h: azum.h,
        data: out,
    }
}
