use eframe::egui::{
    self, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, Vec2, epaint::PathStroke,
};

use crate::model::{
    BackgroundId, CharacterForm, CharacterId, SpritePlacement, SpriteSlot, WeatherFx,
};
use crate::sprites::SpriteAtlas;
use crate::theme;

#[allow(clippy::too_many_arguments)]
pub fn draw_stage(
    painter: &Painter,
    rect: Rect,
    bg: BackgroundId,
    fx: WeatherFx,
    sprites: &[SpritePlacement],
    atlas: &SpriteAtlas,
    time: f64,
    talk_bounce: f32,
) {
    let t = time as f32;
    let shake = if fx == WeatherFx::ScreenShake {
        Vec2::new((t * 42.0).sin() * 5.0, (t * 34.0).cos() * 4.0)
    } else {
        Vec2::ZERO
    };
    let stage = rect.translate(shake);

    painter.rect_filled(rect, CornerRadius::same(12), Color32::from_rgb(10, 13, 22));
    let clipped = painter.with_clip_rect(rect);

    draw_background(&clipped, stage, bg, time);

    let mut ordered = sprites.to_vec();
    ordered.sort_by_key(|s| match s.slot {
        SpriteSlot::Left => 0,
        SpriteSlot::Right => 1,
        SpriteSlot::Center => 2,
    });

    for sp in &ordered {
        draw_character(&clipped, stage, sp, atlas, time, talk_bounce);
    }

    draw_weather(&clipped, stage, fx, time);

    // Subtle cinematic top vignette
    let top_vig = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.min.y + 16.0));
    clipped.rect_filled(
        top_vig,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(6, 8, 14, 72),
    );

    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.5, theme::BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
}

pub fn draw_background(painter: &Painter, rect: Rect, bg: BackgroundId, time: f64) {
    let t = time as f32;
    let w = rect.width();
    let h = rect.height();
    let horizon = rect.min.y + h * 0.68;

    match bg {
        BackgroundId::CubeCityDay => {
            draw_sky_gradient(
                painter,
                rect,
                horizon,
                Color32::from_rgb(20, 46, 88),
                Color32::from_rgb(56, 108, 168),
                Color32::from_rgb(122, 174, 224),
            );
            // Warm sun halo
            let sun = Pos2::new(rect.min.x + w * 0.80, rect.min.y + h * 0.21);
            draw_moon(painter, sun, 21.0, Color32::from_rgb(255, 245, 200));
            // Drifting soft clouds
            draw_clouds(painter, rect, horizon, t);
            draw_mountain_ridge(
                painter,
                rect,
                horizon,
                22.0,
                0.0,
                Color32::from_rgb(44, 72, 114),
                6,
            );
            draw_skyline(
                painter,
                rect,
                horizon,
                7,
                Color32::from_rgb(28, 44, 72),
                Color32::from_rgb(147, 215, 255),
                0.70,
                false,
            );
            draw_ground(
                painter,
                rect,
                horizon,
                Color32::from_rgb(42, 54, 78),
                Color32::from_rgb(24, 34, 52),
                Color32::from_rgb(76, 102, 142),
            );
        }
        BackgroundId::CubeCityDusk => {
            draw_sky_gradient(
                painter,
                rect,
                horizon,
                Color32::from_rgb(22, 14, 42),
                Color32::from_rgb(92, 34, 62),
                Color32::from_rgb(204, 92, 58),
            );
            draw_stars(painter, rect, horizon, t, 24, 150);
            draw_mountain_ridge(
                painter,
                rect,
                horizon,
                24.0,
                1.1,
                Color32::from_rgb(44, 22, 46),
                6,
            );
            draw_skyline(
                painter,
                rect,
                horizon,
                7,
                Color32::from_rgb(24, 16, 36),
                Color32::from_rgb(251, 191, 96),
                0.82,
                false,
            );
            draw_ground(
                painter,
                rect,
                horizon,
                Color32::from_rgb(36, 22, 40),
                Color32::from_rgb(18, 12, 26),
                Color32::from_rgb(122, 60, 74),
            );
        }
        BackgroundId::Battlefield => {
            draw_sky_gradient(
                painter,
                rect,
                horizon,
                Color32::from_rgb(20, 9, 14),
                Color32::from_rgb(68, 18, 24),
                Color32::from_rgb(132, 42, 34),
            );
            // Distant battle glow on the horizon
            let glow_c = Pos2::new(rect.center().x, horizon);
            for g in (1..=4).rev() {
                painter.circle_filled(
                    glow_c,
                    w * 0.14 * g as f32,
                    Color32::from_rgba_unmultiplied(239, 68, 68, 16),
                );
            }
            draw_mountain_ridge(
                painter,
                rect,
                horizon,
                26.0,
                2.2,
                Color32::from_rgb(42, 16, 20),
                6,
            );
            draw_skyline(
                painter,
                rect,
                horizon,
                7,
                Color32::from_rgb(28, 13, 16),
                Color32::from_rgb(249, 115, 22),
                0.38,
                true,
            );
            draw_ground(
                painter,
                rect,
                horizon,
                Color32::from_rgb(36, 18, 20),
                Color32::from_rgb(18, 10, 12),
                Color32::from_rgb(104, 42, 38),
            );
        }
        BackgroundId::SnowStorm => {
            draw_sky_gradient(
                painter,
                rect,
                horizon,
                Color32::from_rgb(12, 24, 48),
                Color32::from_rgb(28, 56, 94),
                Color32::from_rgb(76, 120, 162),
            );
            draw_stars(painter, rect, horizon, t, 32, 200);
            draw_moon(
                painter,
                Pos2::new(rect.min.x + w * 0.78, rect.min.y + h * 0.20),
                20.0,
                Color32::from_rgb(235, 246, 255),
            );
            draw_mountain_ridge(
                painter,
                rect,
                horizon,
                28.0,
                0.6,
                Color32::from_rgb(26, 48, 78),
                5,
            );
            draw_pine_forest(
                painter,
                rect,
                horizon,
                14,
                Color32::from_rgb(18, 38, 56),
                Color32::from_rgb(214, 232, 248),
            );
            draw_snow_ground(painter, rect, horizon);
        }
        BackgroundId::DarkVoid => {
            draw_sky_gradient(
                painter,
                rect,
                horizon,
                Color32::from_rgb(6, 12, 14),
                Color32::from_rgb(12, 30, 24),
                Color32::from_rgb(22, 58, 42),
            );
            // Glowing emerald rift portal in background
            let rift_c = Pos2::new(rect.center().x, rect.min.y + h * 0.36);
            for ring in (0..5).rev() {
                let r = h * 0.12 + ring as f32 * 10.0 + (t * 2.0 + ring as f32).sin() * 2.0;
                painter.circle_filled(
                    rift_c,
                    r,
                    Color32::from_rgba_unmultiplied(16, 185, 129, 26),
                );
                painter.circle_stroke(
                    rift_c,
                    r,
                    Stroke::new(1.5, Color32::from_rgba_unmultiplied(74, 222, 128, 95)),
                );
            }
            // Emerald nexus pillars
            for i in 0..6 {
                let px = rect.min.x + w * (0.07 + i as f32 * 0.17);
                let pw = 22.0 + (i % 2) as f32 * 8.0;
                let pillar = Rect::from_min_max(
                    Pos2::new(px, rect.min.y + 12.0),
                    Pos2::new(px + pw, horizon),
                );
                painter.rect_filled(pillar, CornerRadius::same(2), Color32::from_rgb(12, 22, 18));
                painter.line_segment(
                    [
                        Pos2::new(px + pw * 0.5, rect.min.y + 22.0),
                        Pos2::new(px + pw * 0.5, horizon - 6.0),
                    ],
                    Stroke::new(2.0, Color32::from_rgba_unmultiplied(34, 197, 94, 85)),
                );
            }
            draw_ground(
                painter,
                rect,
                horizon,
                Color32::from_rgb(14, 26, 22),
                Color32::from_rgb(8, 14, 12),
                Color32::from_rgb(34, 104, 68),
            );
        }
        BackgroundId::BonfireFinale => {
            draw_sky_gradient(
                painter,
                rect,
                horizon,
                Color32::from_rgb(10, 14, 28),
                Color32::from_rgb(24, 24, 48),
                Color32::from_rgb(64, 36, 44),
            );
            draw_stars(painter, rect, horizon, t, 42, 220);
            draw_moon(
                painter,
                Pos2::new(rect.min.x + w * 0.84, rect.min.y + h * 0.20),
                19.0,
                Color32::from_rgb(240, 245, 255),
            );
            draw_skyline(
                painter,
                rect,
                horizon,
                7,
                Color32::from_rgb(18, 20, 34),
                Color32::from_rgb(251, 191, 90),
                0.48,
                false,
            );
            draw_ground(
                painter,
                rect,
                horizon,
                Color32::from_rgb(28, 22, 26),
                Color32::from_rgb(14, 12, 18),
                Color32::from_rgb(82, 56, 48),
            );
            draw_bonfire_crate(painter, rect, horizon, t);
        }
    }
}

fn draw_sky_gradient(
    painter: &Painter,
    rect: Rect,
    horizon: f32,
    top: Color32,
    mid: Color32,
    bottom: Color32,
) {
    let steps = 18;
    let sky_h = (horizon - rect.min.y).max(1.0);
    for i in 0..steps {
        let f0 = i as f32 / steps as f32;
        let f1 = (i + 1) as f32 / steps as f32;
        let fm = (f0 + f1) * 0.5;
        let col = if fm < 0.5 {
            lerp_color(top, mid, fm * 2.0)
        } else {
            lerp_color(mid, bottom, (fm - 0.5) * 2.0)
        };
        let band = Rect::from_min_max(
            Pos2::new(rect.min.x, rect.min.y + sky_h * f0),
            Pos2::new(rect.max.x, rect.min.y + sky_h * f1 + 1.0),
        );
        painter.rect_filled(band, CornerRadius::ZERO, col);
    }
}

fn draw_clouds(painter: &Painter, rect: Rect, horizon: f32, t: f32) {
    let sky_h = (horizon - rect.min.y).max(40.0);
    for i in 0..4 {
        let fi = i as f32;
        let cx = rect.min.x + ((fi * 0.28 + t * 0.012) % 1.15 - 0.08) * rect.width();
        let cy = rect.min.y + sky_h * (0.20 + (i % 2) as f32 * 0.16);
        let col = Color32::from_rgba_unmultiplied(235, 245, 255, 42);
        painter.circle_filled(Pos2::new(cx, cy), 22.0, col);
        painter.circle_filled(Pos2::new(cx + 18.0, cy + 3.0), 17.0, col);
        painter.circle_filled(Pos2::new(cx - 18.0, cy + 4.0), 16.0, col);
    }
}

fn draw_ground(
    painter: &Painter,
    rect: Rect,
    horizon: f32,
    near_col: Color32,
    far_col: Color32,
    line_col: Color32,
) {
    let ground_h = (rect.max.y - horizon).max(1.0);
    let steps = 8;
    for i in 0..steps {
        let f0 = i as f32 / steps as f32;
        let f1 = (i + 1) as f32 / steps as f32;
        let col = lerp_color(far_col, near_col, (f0 + f1) * 0.5);
        let band = Rect::from_min_max(
            Pos2::new(rect.min.x, horizon + ground_h * f0),
            Pos2::new(rect.max.x, horizon + ground_h * f1 + 1.0),
        );
        painter.rect_filled(band, CornerRadius::ZERO, col);
    }

    painter.line_segment(
        [Pos2::new(rect.min.x, horizon), Pos2::new(rect.max.x, horizon)],
        Stroke::new(1.5, line_col),
    );

    let vp_x = rect.center().x;
    for i in -5..=5 {
        let top_x = vp_x + i as f32 * rect.width() * 0.095;
        let bot_x = vp_x + i as f32 * rect.width() * 0.165;
        painter.line_segment(
            [Pos2::new(top_x, horizon), Pos2::new(bot_x, rect.max.y)],
            Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(line_col.r(), line_col.g(), line_col.b(), 40),
            ),
        );
    }
}

fn draw_snow_ground(painter: &Painter, rect: Rect, horizon: f32) {
    let ground_rect = Rect::from_min_max(Pos2::new(rect.min.x, horizon), rect.max);
    painter.rect_filled(
        ground_rect,
        CornerRadius::ZERO,
        Color32::from_rgb(206, 224, 244),
    );
    let near_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, horizon + (rect.max.y - horizon) * 0.45),
        rect.max,
    );
    painter.rect_filled(
        near_rect,
        CornerRadius::ZERO,
        Color32::from_rgb(226, 238, 252),
    );
    for i in 0..5 {
        let sx = rect.min.x + rect.width() * (0.10 + i as f32 * 0.21);
        let sy = horizon + 4.0 + (i % 2) as f32 * 6.0;
        painter.circle_filled(
            Pos2::new(sx, sy),
            rect.width() * 0.14,
            Color32::from_rgb(220, 235, 252),
        );
    }
}

fn draw_stars(painter: &Painter, rect: Rect, horizon: f32, t: f32, count: usize, max_alpha: u8) {
    let sky_h = (horizon - rect.min.y).max(20.0);
    for i in 0..count {
        let fi = i as f32;
        let x = rect.min.x + (((fi * 73.1 + 19.0) % 100.0) / 100.0) * rect.width();
        let y = rect.min.y + 8.0 + (((fi * 41.7 + 7.0) % 72.0) / 100.0) * sky_h;
        let twinkle = ((t * 1.9 + fi * 1.3).sin() * 0.5 + 0.5) * f32::from(max_alpha);
        let r = if i % 7 == 0 { 2.0 } else { 1.2 };
        painter.circle_filled(
            Pos2::new(x, y),
            r,
            Color32::from_rgba_unmultiplied(232, 240, 255, twinkle as u8),
        );
    }
}

fn draw_moon(painter: &Painter, center: Pos2, radius: f32, col: Color32) {
    painter.circle_filled(
        center,
        radius * 2.2,
        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 18),
    );
    painter.circle_filled(
        center,
        radius * 1.45,
        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 36),
    );
    painter.circle_filled(center, radius, col);
}

fn draw_mountain_ridge(
    painter: &Painter,
    rect: Rect,
    horizon: f32,
    peak_h: f32,
    phase: f32,
    col: Color32,
    peaks: usize,
) {
    let step = rect.width() / peaks as f32;
    for i in 0..peaks {
        let x0 = rect.min.x + i as f32 * step - 12.0;
        let x2 = x0 + step + 24.0;
        let xm = (x0 + x2) * 0.5 + ((i as f32 + phase).sin() * 14.0);
        let top_y = horizon - peak_h * (0.8 + 0.55 * ((i as f32 * 1.7 + phase).sin() * 0.5 + 0.5));
        let pts = vec![
            Pos2::new(x0, horizon),
            Pos2::new(xm, top_y),
            Pos2::new(x2, horizon),
        ];
        painter.add(Shape::convex_polygon(pts, col, PathStroke::NONE));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_skyline(
    painter: &Painter,
    rect: Rect,
    horizon: f32,
    count: usize,
    bldg_col: Color32,
    win_col: Color32,
    win_intensity: f32,
    ruined: bool,
) {
    let step = rect.width() / count as f32;
    for i in 0..count {
        let fi = i as f32;
        let bw = step * (0.68 + 0.22 * ((fi * 2.1).sin() * 0.5 + 0.5));
        let bh = rect.height() * (0.14 + 0.20 * ((fi * 1.37 + 0.4).cos() * 0.5 + 0.5));
        let bx = rect.min.x + i as f32 * step + (step - bw) * 0.5;
        let by = horizon - bh;
        let r = Rect::from_min_max(Pos2::new(bx, by), Pos2::new(bx + bw, horizon));
        painter.rect_filled(r, CornerRadius::same(2), bldg_col);

        if ruined && i % 2 == 0 {
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(bx + bw * 0.35, by - 8.0),
                    Pos2::new(bx + bw * 0.65, by + 4.0),
                ),
                CornerRadius::ZERO,
                bldg_col,
            );
        }

        let cols = ((bw / 16.0) as usize).max(1);
        let rows = ((bh / 20.0) as usize).max(1);
        for ry in 0..rows {
            for cx in 0..cols {
                if (i + ry * 3 + cx * 5) % 4 == 0 {
                    let wx = bx + 6.0 + cx as f32 * 14.0;
                    let wy = by + 8.0 + ry as f32 * 16.0;
                    if wx + 5.0 < bx + bw - 4.0 && wy + 7.0 < horizon - 6.0 {
                        let a = (win_intensity * 200.0) as u8;
                        painter.rect_filled(
                            Rect::from_min_size(Pos2::new(wx, wy), Vec2::new(5.0, 7.0)),
                            CornerRadius::same(1),
                            Color32::from_rgba_unmultiplied(win_col.r(), win_col.g(), win_col.b(), a),
                        );
                    }
                }
            }
        }
    }
}

fn draw_pine_forest(
    painter: &Painter,
    rect: Rect,
    horizon: f32,
    count: usize,
    col: Color32,
    snow_col: Color32,
) {
    let step = rect.width() / count as f32;
    for i in 0..count {
        let cx = rect.min.x + (i as f32 + 0.5) * step;
        let tree_h = rect.height() * (0.20 + 0.14 * ((i as f32 * 1.9).sin() * 0.5 + 0.5));
        let half_w = step * 0.55;
        for tier in 0..3 {
            let tf = tier as f32 / 3.0;
            let base_y = horizon - tree_h * tf * 0.65;
            let tip_y = horizon - tree_h * (0.45 + tf * 0.55);
            let tw = half_w * (1.0 - tf * 0.35);
            let pts = vec![
                Pos2::new(cx - tw, base_y),
                Pos2::new(cx, tip_y),
                Pos2::new(cx + tw, base_y),
            ];
            painter.add(Shape::convex_polygon(pts, col, PathStroke::NONE));
            let cap = vec![
                Pos2::new(cx - tw * 0.42, tip_y + (base_y - tip_y) * 0.35),
                Pos2::new(cx, tip_y),
                Pos2::new(cx + tw * 0.42, tip_y + (base_y - tip_y) * 0.35),
            ];
            painter.add(Shape::convex_polygon(cap, snow_col, PathStroke::NONE));
        }
    }
}

fn draw_bonfire_crate(painter: &Painter, rect: Rect, horizon: f32, t: f32) {
    let cx = rect.min.x + rect.width() * 0.36;
    let base_y = horizon + (rect.max.y - horizon) * 0.25;
    let crate_w = (rect.width() * 0.088).clamp(56.0, 90.0);
    let crate_h = crate_w * 0.62;

    for ring in (1..=4).rev() {
        let r = crate_w * (0.9 + ring as f32 * 0.65);
        painter.circle_filled(
            Pos2::new(cx, base_y - 6.0),
            r,
            Color32::from_rgba_unmultiplied(251, 146, 60, 18),
        );
    }

    let crate_rect = Rect::from_min_max(
        Pos2::new(cx - crate_w * 0.5, base_y - crate_h),
        Pos2::new(cx + crate_w * 0.5, base_y),
    );
    painter.rect_filled(crate_rect, CornerRadius::same(3), Color32::from_rgb(108, 60, 28));
    painter.rect_stroke(
        crate_rect,
        CornerRadius::same(3),
        Stroke::new(2.0, Color32::from_rgb(156, 94, 48)),
        egui::StrokeKind::Inside,
    );

    for frac in [0.33_f32, 0.66_f32] {
        let y = crate_rect.min.y + crate_h * frac;
        painter.line_segment(
            [
                Pos2::new(crate_rect.min.x + 2.0, y),
                Pos2::new(crate_rect.max.x - 2.0, y),
            ],
            Stroke::new(1.5, Color32::from_rgb(76, 40, 18)),
        );
    }
    painter.line_segment(
        [crate_rect.min, crate_rect.max],
        Stroke::new(2.0, Color32::from_rgb(142, 82, 40)),
    );
    painter.line_segment(
        [
            Pos2::new(crate_rect.max.x, crate_rect.min.y),
            Pos2::new(crate_rect.min.x, crate_rect.max.y),
        ],
        Stroke::new(2.0, Color32::from_rgb(142, 82, 40)),
    );

    for i in 0..7 {
        let fi = i as f32;
        let offset = (fi - 3.0) * (crate_w * 0.11);
        let flicker = (t * (5.2 + fi * 0.6) + fi).sin() * 7.0;
        let flame_h = crate_h * (1.28 - (fi - 3.0).abs() * 0.14) + flicker.abs();
        let top = Pos2::new(
            cx + offset * 0.6 + flicker * 0.35,
            crate_rect.min.y - flame_h,
        );
        let base_l = Pos2::new(cx + offset - 9.0, crate_rect.min.y + 4.0);
        let base_r = Pos2::new(cx + offset + 9.0, crate_rect.min.y + 4.0);
        let col = if i % 2 == 0 {
            Color32::from_rgba_unmultiplied(239, 68, 68, 220)
        } else {
            Color32::from_rgba_unmultiplied(249, 115, 22, 230)
        };
        painter.add(Shape::convex_polygon(vec![base_l, top, base_r], col, PathStroke::NONE));
    }

    for i in 0..4 {
        let fi = i as f32;
        let offset = (fi - 1.5) * (crate_w * 0.10);
        let flicker = (t * 7.5 + fi * 1.4).cos() * 4.5;
        let top = Pos2::new(
            cx + offset * 0.5 + flicker * 0.3,
            crate_rect.min.y - crate_h * 0.74 - flicker.abs(),
        );
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(cx + offset - 6.0, crate_rect.min.y + 3.0),
                top,
                Pos2::new(cx + offset + 6.0, crate_rect.min.y + 3.0),
            ],
            Color32::from_rgb(253, 224, 71),
            PathStroke::NONE,
        ));
    }

    for i in 0..14 {
        let fi = i as f32;
        let progress = (t * 0.42 + fi * 0.13) % 1.0;
        let ex = cx + (t * 2.2 + fi * 1.7).sin() * (14.0 + progress * 26.0);
        let ey = crate_rect.min.y - 20.0 - progress * (rect.height() * 0.52);
        let alpha = ((1.0 - progress) * 230.0) as u8;
        painter.circle_filled(
            Pos2::new(ex, ey),
            2.0,
            Color32::from_rgba_unmultiplied(253, 224, 110, alpha),
        );
    }
}

pub fn draw_character(
    painter: &Painter,
    stage: Rect,
    sp: &SpritePlacement,
    atlas: &SpriteAtlas,
    time: f64,
    talk_bounce: f32,
) {
    let t = time as f32;
    let cx = match sp.slot {
        SpriteSlot::Left => stage.min.x + stage.width() * 0.20,
        SpriteSlot::Center => stage.min.x + stage.width() * 0.54,
        SpriteSlot::Right => stage.min.x + stage.width() * 0.82,
    };

    let horizon = stage.min.y + stage.height() * 0.68;
    let base_size = (stage.height() * 0.43).clamp(74.0, 152.0);
    let size = if sp.highlighted {
        base_size * 1.06
    } else {
        base_size * 0.95
    };

    let talk_y = if sp.highlighted { -talk_bounce * 4.0 } else { 0.0 };
    let bob = if sp.form == CharacterForm::Hurt {
        (t * 24.0).sin() * 3.0
    } else if sp.highlighted {
        (t * 2.8).sin() * 2.2 - 3.0
    } else {
        (t * 2.0 + cx * 0.01).sin() * 1.5
    };
    let shake_x = if sp.form == CharacterForm::Hurt {
        (t * 36.0).cos() * 3.5
    } else if sp.form == CharacterForm::Battle {
        (t * 14.0).sin() * 1.0
    } else {
        0.0
    };

    let feet_y = horizon + (stage.max.y - horizon) * 0.36;
    let cy = feet_y - size * 0.46 + bob + talk_y;
    let center = Pos2::new(cx + shake_x, cy);

    // Subtle ground contact shadow
    let shadow_w = size * 0.72;
    let shadow_h = size * 0.16;
    let shadow_rect =
        Rect::from_center_size(Pos2::new(cx, feet_y + 2.0), Vec2::new(shadow_w, shadow_h));
    painter.rect_filled(
        shadow_rect,
        CornerRadius::same((shadow_h * 0.5) as u8),
        Color32::from_rgba_unmultiplied(4, 6, 12, 115),
    );

    // Gentle speaker atmosphere glow behind the sprite (no hard ugly plate or text label)
    if sp.highlighted {
        let accent = sp.character.badge_color();
        painter.circle_filled(
            center,
            size * 0.62,
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 24),
        );
    }

    let sprite_rect = Rect::from_center_size(center, Vec2::splat(size));

    // Human-disguise form: clean subtle cloak silhouette behind the pixel-art character
    if sp.form == CharacterForm::Human {
        let cloak_pts = vec![
            Pos2::new(center.x - size * 0.34, center.y - size * 0.12),
            Pos2::new(center.x + size * 0.34, center.y - size * 0.12),
            Pos2::new(center.x + size * 0.46, feet_y - 1.0),
            Pos2::new(center.x - size * 0.46, feet_y - 1.0),
        ];
        let cloak_col = match sp.character {
            CharacterId::BuK => Color32::from_rgba_unmultiplied(56, 189, 248, 165),
            CharacterId::Azum => Color32::from_rgba_unmultiplied(59, 130, 246, 165),
            CharacterId::Astra => Color32::from_rgba_unmultiplied(124, 58, 237, 165),
            _ => Color32::from_rgba_unmultiplied(99, 102, 241, 160),
        };
        painter.add(Shape::convex_polygon(
            cloak_pts,
            cloak_col,
            PathStroke::new(1.2, Color32::from_rgba_unmultiplied(226, 232, 240, 110)),
        ));
    }

    // Crisp nearest-neighbor author pixel-art texture
    if let Some(tex) = atlas.texture_for(sp.character) {
        let tint = match sp.form {
            CharacterForm::Hurt => Color32::from_rgb(255, 195, 195),
            _ if !sp.highlighted => Color32::from_rgb(208, 214, 228),
            _ => Color32::WHITE,
        };
        painter.image(
            tex.id(),
            sprite_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            tint,
        );
    }

    // Minimal clean FX without ugly circle plates or text tags
    match sp.form {
        CharacterForm::Magic => {
            for k in 0..4 {
                let ang = t * 2.6 + k as f32 * 1.57;
                let px = center.x + ang.cos() * size * 0.56;
                let py = center.y + ang.sin() * size * 0.44;
                painter.circle_filled(
                    Pos2::new(px, py),
                    3.2,
                    Color32::from_rgba_unmultiplied(103, 232, 249, 210),
                );
            }
        }
        CharacterForm::Hurt => {
            for k in 0..3 {
                let a = (k as f32 - 1.0) * 0.6;
                let p0 = Pos2::new(center.x + a * size * 0.35, center.y - size * 0.42);
                let p1 = Pos2::new(p0.x + a * 10.0, p0.y - 12.0);
                painter.line_segment([p0, p1], Stroke::new(2.2, Color32::from_rgb(248, 113, 113)));
            }
        }
        CharacterForm::Battle => {
            let accent = sp.character.badge_color();
            for side in [-1.0_f32, 1.0_f32] {
                let px = center.x + side * size * 0.54;
                let py = center.y + (t * 8.0 + side).sin() * 6.0;
                painter.line_segment(
                    [
                        Pos2::new(px, py - 8.0),
                        Pos2::new(px + side * 6.0, py + 8.0),
                    ],
                    Stroke::new(
                        2.0,
                        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 185),
                    ),
                );
            }
        }
        CharacterForm::Normal | CharacterForm::Human => {}
    }
}

pub fn draw_weather(painter: &Painter, rect: Rect, fx: WeatherFx, time: f64) {
    let t = time as f32;
    let w = rect.width();
    let h = rect.height();
    match fx {
        WeatherFx::None | WeatherFx::ScreenShake => {}
        WeatherFx::Snowfall => {
            for i in 0..42 {
                let fi = i as f32;
                let x = rect.min.x + ((fi * 37.0 + t * (16.0 + (i % 4) as f32 * 5.0)) % w);
                let y = rect.min.y + ((fi * 23.0 + t * (34.0 + (i % 5) as f32 * 8.0)) % h);
                let r = 1.4 + (i % 3) as f32 * 0.8;
                painter.circle_filled(
                    Pos2::new(x, y),
                    r,
                    Color32::from_rgba_unmultiplied(240, 248, 255, 195),
                );
            }
        }
        WeatherFx::BattleSparks => {
            for i in 0..26 {
                let fi = i as f32;
                let x = rect.min.x + ((fi * 51.0 + (t * 3.0 + fi).sin() * 24.0) % w);
                let y = rect.max.y - ((fi * 31.0 + t * 44.0) % h);
                painter.circle_filled(
                    Pos2::new(x, y),
                    2.1,
                    Color32::from_rgba_unmultiplied(253, 224, 71, 210),
                );
            }
        }
        WeatherFx::DarkGlitch => {
            for i in 0..28 {
                let fi = i as f32;
                let x = rect.min.x + ((fi * 47.0 + (t * 1.4 + fi).cos() * 22.0) % w);
                let y = rect.min.y + ((fi * 37.0 + t * 22.0) % h);
                painter.circle_filled(
                    Pos2::new(x, y),
                    2.5,
                    Color32::from_rgba_unmultiplied(74, 222, 128, 120),
                );
            }
        }
        WeatherFx::FireEmbers => {
            for i in 0..32 {
                let fi = i as f32;
                let x = rect.min.x + ((fi * 43.0 + t * 14.0 + (t * 2.0 + fi).sin() * 14.0) % w);
                let y = rect.max.y - ((fi * 29.0 + t * (28.0 + (i % 4) as f32 * 6.0)) % h);
                let col = if i % 3 == 0 {
                    Color32::from_rgba_unmultiplied(251, 146, 60, 190)
                } else {
                    Color32::from_rgba_unmultiplied(253, 224, 110, 150)
                };
                painter.circle_filled(Pos2::new(x, y), 1.9, col);
            }
        }
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8
    };
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}
