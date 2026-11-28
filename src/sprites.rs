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
        let ord_rgba = decode_png_rgba(ORDINARY_PNG);
        let buk_rgba = decode_png_rgba(EBUC_PNG);
        let azum_rgba = decode_png_rgba(AZUM_PNG);
        let astra_rgba = decode_png_rgba(ASTRA_PNG);
        let santa_rgba = decode_png_rgba(SANTA_PNG);
        let zombie_rgba = decode_png_rgba(ZOMBIE_AZUM_PNG);

        // CodeCracker: half normal cube (left), half inverted buK (right)
        let cc_rgba = build_codecracker_rgba(&ord_rgba, &buk_rgba);
        // EvilCopy: whiter-than-original variant based on ebuc.png with piercing cold eyes
        let evil_rgba = build_evil_copy_rgba(&buk_rgba);
        // IzumNormal: emerald-teal purified cat-cube based on azum.png
        let izum_norm_rgba = build_izum_normal_rgba(&azum_rgba);

        Self {
            ordinary: upload_nearest(ctx, "cb4_ordinary", &ord_rgba),
            buk: upload_nearest(ctx, "cb4_buk", &buk_rgba),
            code_cracker: upload_nearest(ctx, "cb4_codecracker", &cc_rgba),
            azum: upload_nearest(ctx, "cb4_azum", &azum_rgba),
            astra: upload_nearest(ctx, "cb4_astra", &astra_rgba),
            santa: upload_nearest(ctx, "cb4_santa", &santa_rgba),
            evil_copy: upload_nearest(ctx, "cb4_evil_copy", &evil_rgba),
            izum_dark: upload_nearest(ctx, "cb4_izum_dark", &zombie_rgba),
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
        png::ColorType::Indexed => {
            vec![255; w * h * 4]
        }
    };

    RgbaBuf { w, h, data: rgba }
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
            // Subtle indigo divider seam along center x == mid
            if x == mid && out[idx + 3] > 20 {
                out[idx] = 99;
                out[idx + 1] = 102;
                out[idx + 2] = 241;
            }
        }
    }
    RgbaBuf { w, h, data: out }
}

fn build_evil_copy_rgba(buk: &RgbaBuf) -> RgbaBuf {
    let mut out = buk.data.clone();
    for px in out.chunks_exact_mut(4) {
        if px[3] > 20 {
            if px[0] < 80 && px[1] < 80 && px[2] < 80 {
                // Piercing dark-crimson eyes on the pure white copy
                px[0] = 220;
                px[1] = 38;
                px[2] = 38;
            } else {
                // Blinding pure white ("whiter than original")
                px[0] = 255;
                px[1] = 255;
                px[2] = 255;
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
            // Shift blue/slate fur into clean emerald-teal while keeping white eyes bright
            let is_bright_eye = px[0] > 200 && px[1] > 180 && px[2] > 180;
            if !is_bright_eye {
                px[0] = (f32::from(px[0]) * 0.45) as u8;
                px[1] = px[1].saturating_add(75).min(230);
                px[2] = ((f32::from(px[2]) * 0.85) as u8).saturating_add(25).min(210);
            }
        }
    }
    RgbaBuf {
        w: azum.w,
        h: azum.h,
        data: out,
    }
}
