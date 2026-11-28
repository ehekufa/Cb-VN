use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind,
    Vec2,
};

use crate::model::{
    BackgroundId, CharacterForm, CharacterId, SpritePlacement, SpriteSlot, WeatherFx,
};

pub fn stage_shake_offset(fx: WeatherFx, time: f64) -> Vec2 {
    if fx == WeatherFx::ScreenShake {
        Vec2::new(
            ((time * 38.0).sin() * 5.0) as f32,
            ((time * 47.0).cos() * 4.0) as f32,
        )
    } else {
        Vec2::ZERO
    }
}

pub fn draw_stage(
    painter: &Painter,
    rect: Rect,
    bg: BackgroundId,
    fx: WeatherFx,
    sprites: &[SpritePlacement],
    time: f64,
    talk_bounce: f32,
) {
    let clipped = painter.with_clip_rect(rect);
    let shake = stage_shake_offset(fx, time);
    let stage_rect = rect.translate(shake);

    draw_background(&clipped, stage_rect, bg, time);

    for sp in sprites {
        draw_character_slot(&clipped, stage_rect, sp, time, talk_bounce);
    }

    draw_fx_overlay(&clipped, stage_rect, fx, time);
}

pub fn draw_background(painter: &Painter, rect: Rect, bg: BackgroundId, time: f64) {
    let (top_col, mid_col, ground_col) = match bg {
        BackgroundId::CubeCityDay => (
            Color32::from_rgb(29, 78, 216),
            Color32::from_rgb(56, 189, 248),
            Color32::from_rgb(30, 41, 59),
        ),
        BackgroundId::CubeCityDusk => (
            Color32::from_rgb(88, 28, 135),
            Color32::from_rgb(234, 88, 12),
            Color32::from_rgb(24, 24, 37),
        ),
        BackgroundId::Battlefield => (
            Color32::from_rgb(69, 10, 10),
            Color32::from_rgb(153, 27, 27),
            Color32::from_rgb(28, 25, 23),
        ),
        BackgroundId::SnowStorm => (
            Color32::from_rgb(15, 23, 42),
            Color32::from_rgb(51, 65, 85),
            Color32::from_rgb(203, 213, 225),
        ),
        BackgroundId::DarkVoid => (
            Color32::from_rgb(2, 6, 23),
            Color32::from_rgb(6, 78, 59),
            Color32::from_rgb(9, 13, 22),
        ),
        BackgroundId::BonfireFinale => (
            Color32::from_rgb(15, 23, 42),
            Color32::from_rgb(67, 20, 7),
            Color32::from_rgb(28, 25, 23),
        ),
    };

    // Vertical sky bands
    let bands = 10;
    let sky_h = rect.height() * 0.76;
    for i in 0..bands {
        let t0 = i as f32 / bands as f32;
        let t1 = (i + 1) as f32 / bands as f32;
        let band_rect = Rect::from_min_max(
            Pos2::new(rect.min.x, rect.min.y + sky_h * t0),
            Pos2::new(rect.max.x, rect.min.y + sky_h * t1 + 1.0),
        );
        painter.rect_filled(band_rect, CornerRadius::ZERO, lerp_color(top_col, mid_col, t0));
    }

    // Stars in night/void/bonfire scenes
    if matches!(
        bg,
        BackgroundId::DarkVoid | BackgroundId::BonfireFinale | BackgroundId::SnowStorm
    ) {
        for i in 0..24 {
            let fx = ((i * 73 + 19) % 97) as f32 / 97.0;
            let fy = ((i * 41 + 7) % 61) as f32 / 100.0;
            let twinkle = (((time * 2.2 + i as f64).sin() + 1.0) * 0.5) as f32;
            let alpha = (90.0 + twinkle * 150.0) as u8;
            let pos = Pos2::new(rect.min.x + rect.width() * fx, rect.min.y + rect.height() * fy);
            painter.circle_filled(
                pos,
                1.4 + (i % 2) as f32 * 0.8,
                Color32::from_rgba_unmultiplied(248, 250, 252, alpha),
            );
        }
    }

    // Distant cubic skyline silhouettes
    let horizon_y = rect.min.y + sky_h;
    let tower_col = match bg {
        BackgroundId::CubeCityDay => Color32::from_rgba_unmultiplied(15, 23, 42, 130),
        BackgroundId::CubeCityDusk => Color32::from_rgba_unmultiplied(24, 24, 37, 175),
        BackgroundId::Battlefield => Color32::from_rgba_unmultiplied(41, 15, 15, 190),
        BackgroundId::SnowStorm => Color32::from_rgba_unmultiplied(71, 85, 105, 160),
        BackgroundId::DarkVoid => Color32::from_rgba_unmultiplied(5, 46, 22, 170),
        BackgroundId::BonfireFinale => Color32::from_rgba_unmultiplied(17, 24, 39, 170),
    };

    let tower_count = 8;
    let step = rect.width() / tower_count as f32;
    for i in 0..tower_count {
        let seed = ((i * 37 + 13) % 5) as f32;
        let w = step * (0.68 + (i % 2) as f32 * 0.12);
        let h = rect.height() * (0.14 + seed * 0.045);
        let x = rect.min.x + i as f32 * step + step * 0.1;
        let tower = Rect::from_min_max(Pos2::new(x, horizon_y - h), Pos2::new(x + w, horizon_y + 2.0));
        painter.rect_filled(tower, CornerRadius::same(3), tower_col);

        // Glowing cube windows
        if !matches!(bg, BackgroundId::Battlefield) {
            let win_col = bg.accent_color();
            let wy = horizon_y - h + 12.0;
            if wy + 10.0 < horizon_y {
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x + w * 0.25, wy), Vec2::splat(7.0)),
                    CornerRadius::same(1),
                    win_col,
                );
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x + w * 0.58, wy + 14.0), Vec2::splat(7.0)),
                    CornerRadius::same(1),
                    win_col,
                );
            }
        }
    }

    // Floating cube monoliths in CubeCityDay / Dusk
    if matches!(bg, BackgroundId::CubeCityDay | BackgroundId::CubeCityDusk) {
        for i in 0..3 {
            let bob = ((time * 1.4 + i as f64 * 1.7).sin() * 6.0) as f32;
            let cx = rect.min.x + rect.width() * (0.2 + i as f32 * 0.3);
            let cy = rect.min.y + rect.height() * 0.22 + bob;
            let r = Rect::from_center_size(Pos2::new(cx, cy), Vec2::splat(24.0));
            painter.rect(
                r,
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(15, 23, 42, 160),
                Stroke::new(2.0, bg.accent_color()),
                StrokeKind::Inside,
            );
        }
    }

    // Dark Void green fractures
    if bg == BackgroundId::DarkVoid {
        for i in 0..4 {
            let x = rect.min.x + rect.width() * (0.18 + i as f32 * 0.22);
            let p1 = Pos2::new(x, rect.min.y + 18.0);
            let p2 = Pos2::new(x - 16.0, rect.min.y + sky_h * 0.45);
            let p3 = Pos2::new(x + 12.0, rect.min.y + sky_h * 0.85);
            painter.line_segment([p1, p2], Stroke::new(3.0, Color32::from_rgb(34, 197, 94)));
            painter.line_segment([p2, p3], Stroke::new(2.0, Color32::from_rgb(74, 222, 128)));
        }
    }

    // Ground plane
    let ground_rect = Rect::from_min_max(Pos2::new(rect.min.x, horizon_y), rect.max);
    painter.rect_filled(ground_rect, CornerRadius::ZERO, ground_col);

    // Perspective grid lines on the ground
    let grid_col = Color32::from_rgba_unmultiplied(148, 163, 184, 48);
    for i in 0..=6 {
        let t = i as f32 / 6.0;
        let top_x = rect.min.x + rect.width() * (0.15 + t * 0.7);
        let bot_x = rect.min.x + rect.width() * t;
        painter.line_segment(
            [Pos2::new(top_x, horizon_y), Pos2::new(bot_x, rect.max.y)],
            Stroke::new(1.0, grid_col),
        );
    }

    // Burning crate / bonfire in Finale!
    if bg == BackgroundId::BonfireFinale {
        let cx = rect.center().x;
        let by = horizon_y + rect.height() * 0.08;
        let crate_rect = Rect::from_center_size(Pos2::new(cx, by), Vec2::new(72.0, 44.0));
        painter.rect(
            crate_rect,
            CornerRadius::same(4),
            Color32::from_rgb(120, 53, 15),
            Stroke::new(2.0, Color32::from_rgb(180, 83, 9)),
            StrokeKind::Inside,
        );
        painter.line_segment(
            [crate_rect.left_top(), crate_rect.right_bottom()],
            Stroke::new(2.0, Color32::from_rgb(92, 40, 10)),
        );
        painter.line_segment(
            [crate_rect.right_top(), crate_rect.left_bottom()],
            Stroke::new(2.0, Color32::from_rgb(92, 40, 10)),
        );
        // Animated flames above the crate
        for f in 0..5 {
            let phase = time * 5.0 + f as f64 * 1.1;
            let fx = cx + (f as f32 - 2.0) * 12.0 + (phase.sin() * 3.0) as f32;
            let fh = 26.0 + ((phase * 1.3).cos() * 10.0) as f32;
            let base_y = crate_rect.min.y + 4.0;
            painter.add(Shape::convex_polygon(
                vec![
                    Pos2::new(fx - 10.0, base_y),
                    Pos2::new(fx, base_y - fh),
                    Pos2::new(fx + 10.0, base_y),
                ],
                if f % 2 == 0 {
                    Color32::from_rgba_unmultiplied(249, 115, 22, 220)
                } else {
                    Color32::from_rgba_unmultiplied(250, 204, 21, 220)
                },
                Stroke::NONE,
            ));
        }
    }
}

fn draw_character_slot(
    painter: &Painter,
    stage_rect: Rect,
    sp: &SpritePlacement,
    time: f64,
    talk_bounce: f32,
) {
    let x_frac = match sp.slot {
        SpriteSlot::Left => 0.22,
        SpriteSlot::Center => 0.50,
        SpriteSlot::Right => 0.78,
    };

    let size = (stage_rect.height() * 0.44).clamp(76.0, 170.0);
    let idle_bob = ((time * 2.4 + x_frac as f64 * 4.0).sin() * 3.0) as f32;
    let active_lift = if sp.highlighted { -6.0 - talk_bounce * 5.0 } else { 0.0 };
    let hurt_shake = if sp.form == CharacterForm::Hurt {
        ((time * 28.0).sin() * 2.5) as f32
    } else {
        0.0
    };

    let center = Pos2::new(
        stage_rect.min.x + stage_rect.width() * x_frac + hurt_shake,
        stage_rect.min.y + stage_rect.height() * 0.57 + idle_bob + active_lift,
    );

    draw_character(painter, center, size, sp.character, sp.form, sp.highlighted, time);
}

pub fn draw_character(
    painter: &Painter,
    center: Pos2,
    size: f32,
    character: CharacterId,
    form: CharacterForm,
    highlighted: bool,
    time: f64,
) {
    if character == CharacterId::Narrator {
        return;
    }

    let dim_alpha: u8 = if highlighted { 255 } else { 195 };

    // Ground shadow
    painter.circle_filled(
        Pos2::new(center.x, center.y + size * 0.56),
        size * 0.34,
        Color32::from_rgba_unmultiplied(0, 0, 0, 90),
    );

    // Highlight / Magic / Second-life aura
    if highlighted || matches!(form, CharacterForm::Battle | CharacterForm::Magic) {
        let pulse = (((time * 4.0).sin() + 1.0) * 0.5) as f32;
        let aura_col = match (character, form) {
            (CharacterId::Azum, CharacterForm::Magic) => Color32::from_rgba_unmultiplied(56, 189, 248, 80),
            (CharacterId::EvilCopy, _) => Color32::from_rgba_unmultiplied(255, 255, 255, 110),
            (CharacterId::IzumDark, _) => Color32::from_rgba_unmultiplied(34, 197, 94, 95),
            (CharacterId::Santa, _) => Color32::from_rgba_unmultiplied(147, 197, 253, 85),
            _ => {
                let c = character.badge_color();
                Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 55)
            }
        };
        painter.circle_filled(center, size * (0.58 + pulse * 0.06), aura_col);
    }

    // Human form outside battle for cubes (and human-cloak silhouette)
    if form == CharacterForm::Human
        && matches!(
            character,
            CharacterId::NormalCube | CharacterId::BuK | CharacterId::CodeCracker
        )
    {
        draw_human_form_cube(painter, center, size, character, dim_alpha);
        return;
    }

    match character {
        CharacterId::NormalCube => {
            draw_cube_character(
                painter,
                center,
                size,
                Color32::from_rgba_unmultiplied(15, 17, 23, dim_alpha),
                Color32::from_rgba_unmultiplied(248, 250, 252, dim_alpha),
                Color32::from_rgb(71, 85, 105),
                form,
            );
        }
        CharacterId::BuK => {
            draw_cube_character(
                painter,
                center,
                size,
                Color32::from_rgba_unmultiplied(235, 244, 255, dim_alpha),
                Color32::from_rgba_unmultiplied(15, 23, 42, dim_alpha),
                Color32::from_rgb(56, 189, 248),
                form,
            );
        }
        CharacterId::CodeCracker => {
            draw_split_cube_codecracker(painter, center, size, dim_alpha, form);
        }
        CharacterId::EvilCopy => {
            draw_evil_copy(painter, center, size, dim_alpha, form);
        }
        CharacterId::Azum => {
            draw_cat_character(
                painter,
                center,
                size,
                Color32::from_rgba_unmultiplied(56, 189, 248, dim_alpha),
                Color32::from_rgba_unmultiplied(248, 250, 252, dim_alpha),
                Color32::from_rgb(14, 116, 144),
                false,
                form,
            );
        }
        CharacterId::Astra => {
            draw_cat_character(
                painter,
                center,
                size,
                Color32::from_rgba_unmultiplied(244, 114, 182, dim_alpha),
                Color32::from_rgba_unmultiplied(255, 241, 242, dim_alpha),
                Color32::from_rgb(190, 24, 93),
                true,
                form,
            );
        }
        CharacterId::IzumDark => {
            draw_cat_character(
                painter,
                center,
                size,
                Color32::from_rgba_unmultiplied(15, 17, 21, dim_alpha),
                Color32::from_rgba_unmultiplied(34, 197, 94, dim_alpha),
                Color32::from_rgb(22, 163, 74),
                false,
                form,
            );
        }
        CharacterId::IzumNormal => {
            draw_cat_character(
                painter,
                center,
                size,
                Color32::from_rgba_unmultiplied(16, 185, 129, dim_alpha),
                Color32::from_rgba_unmultiplied(236, 253, 245, dim_alpha),
                Color32::from_rgb(4, 120, 87),
                false,
                form,
            );
        }
        CharacterId::Santa => {
            draw_santa_mage(painter, center, size, dim_alpha, time);
        }
        CharacterId::Narrator => {}
    }

    // Hurt cracks/marks
    if form == CharacterForm::Hurt {
        let r = size * 0.34;
        painter.line_segment(
            [
                Pos2::new(center.x - r * 0.5, center.y - r * 0.4),
                Pos2::new(center.x + r * 0.1, center.y + r * 0.15),
            ],
            Stroke::new(2.5, Color32::from_rgb(239, 68, 68)),
        );
        painter.line_segment(
            [
                Pos2::new(center.x + r * 0.45, center.y - r * 0.2),
                Pos2::new(center.x - r * 0.1, center.y + r * 0.35),
            ],
            Stroke::new(2.5, Color32::from_rgb(239, 68, 68)),
        );
    }

    // Form badge tag below sprite
    let tag_text = match form {
        CharacterForm::Human => Some("ЧЕЛОВЕК"),
        CharacterForm::Battle => Some("БОЙ"),
        CharacterForm::Hurt => Some("РАНЕН"),
        CharacterForm::Magic => Some("СИЛА"),
        CharacterForm::Normal => None,
    };
    if let Some(tag) = tag_text {
        let tag_pos = Pos2::new(center.x, center.y + size * 0.53);
        let pill = Rect::from_center_size(tag_pos, Vec2::new(66.0, 18.0));
        painter.rect_filled(pill, CornerRadius::same(6), Color32::from_rgba_unmultiplied(15, 23, 42, 210));
        painter.text(
            tag_pos,
            Align2::CENTER_CENTER,
            tag,
            FontId::monospace(10.0),
            Color32::from_rgb(226, 232, 240),
        );
    }
}

fn draw_cube_character(
    painter: &Painter,
    center: Pos2,
    size: f32,
    body_col: Color32,
    eye_col: Color32,
    stroke_col: Color32,
    form: CharacterForm,
) {
    let cube_sz = size * 0.72;
    let body = Rect::from_center_size(center, Vec2::splat(cube_sz));
    painter.rect(
        body,
        CornerRadius::same(8),
        body_col,
        Stroke::new(2.5, stroke_col),
        StrokeKind::Inside,
    );

    // Square eyes
    let eye_sz = cube_sz * 0.20;
    let eye_y = center.y - cube_sz * 0.08;
    let left_eye = Rect::from_center_size(Pos2::new(center.x - cube_sz * 0.20, eye_y), Vec2::splat(eye_sz));
    let right_eye = Rect::from_center_size(Pos2::new(center.x + cube_sz * 0.20, eye_y), Vec2::splat(eye_sz));
    painter.rect_filled(left_eye, CornerRadius::same(2), eye_col);
    painter.rect_filled(right_eye, CornerRadius::same(2), eye_col);

    if form == CharacterForm::Battle {
        // Determined battle brow lines
        painter.line_segment(
            [
                Pos2::new(left_eye.min.x, left_eye.min.y - 4.0),
                Pos2::new(left_eye.max.x + 2.0, left_eye.min.y + 2.0),
            ],
            Stroke::new(2.5, stroke_col),
        );
        painter.line_segment(
            [
                Pos2::new(right_eye.max.x, right_eye.min.y - 4.0),
                Pos2::new(right_eye.min.x - 2.0, right_eye.min.y + 2.0),
            ],
            Stroke::new(2.5, stroke_col),
        );
    }
}

fn draw_split_cube_codecracker(
    painter: &Painter,
    center: Pos2,
    size: f32,
    alpha: u8,
    form: CharacterForm,
) {
    let cube_sz = size * 0.72;
    let body = Rect::from_center_size(center, Vec2::splat(cube_sz));
    let left_half = Rect::from_min_max(body.min, Pos2::new(center.x, body.max.y));
    let right_half = Rect::from_min_max(Pos2::new(center.x, body.min.y), body.max);

    painter.rect_filled(
        left_half,
        CornerRadius {
            nw: 8,
            sw: 8,
            ne: 0,
            se: 0,
        },
        Color32::from_rgba_unmultiplied(15, 17, 23, alpha),
    );
    painter.rect_filled(
        right_half,
        CornerRadius {
            nw: 0,
            sw: 0,
            ne: 8,
            se: 8,
        },
        Color32::from_rgba_unmultiplied(241, 245, 249, alpha),
    );
    painter.rect_stroke(
        body,
        CornerRadius::same(8),
        Stroke::new(2.5, Color32::from_rgb(99, 102, 241)),
        StrokeKind::Inside,
    );

    let eye_sz = cube_sz * 0.20;
    let eye_y = center.y - cube_sz * 0.08;
    // Left side is dark -> white eye; right side is white -> dark eye
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(center.x - cube_sz * 0.22, eye_y), Vec2::splat(eye_sz)),
        CornerRadius::same(2),
        Color32::from_rgba_unmultiplied(248, 250, 252, alpha),
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(center.x + cube_sz * 0.22, eye_y), Vec2::splat(eye_sz)),
        CornerRadius::same(2),
        Color32::from_rgba_unmultiplied(15, 23, 42, alpha),
    );

    // Digital code accent bar
    let code_col = if form == CharacterForm::Hurt {
        Color32::from_rgb(239, 68, 68)
    } else {
        Color32::from_rgb(99, 102, 241)
    };
    painter.text(
        Pos2::new(center.x, center.y + cube_sz * 0.24),
        Align2::CENTER_CENTER,
        "</>",
        FontId::monospace(12.0),
        code_col,
    );
}

fn draw_evil_copy(
    painter: &Painter,
    center: Pos2,
    size: f32,
    alpha: u8,
    form: CharacterForm,
) {
    let cube_sz = size * 0.74;
    let body = Rect::from_center_size(center, Vec2::splat(cube_sz));

    // Ultra-white outer bloom ("whiter than original")
    painter.rect_filled(
        body.expand(5.0),
        CornerRadius::same(10),
        Color32::from_rgba_unmultiplied(255, 255, 255, 90),
    );
    painter.rect(
        body,
        CornerRadius::same(6),
        Color32::from_rgba_unmultiplied(255, 255, 255, alpha),
        Stroke::new(2.5, Color32::from_rgb(226, 232, 240)),
        StrokeKind::Inside,
    );

    // Jagged menacing eyes
    let eye_y = center.y - cube_sz * 0.08;
    let eye_col = if form == CharacterForm::Hurt {
        Color32::from_rgb(100, 116, 139)
    } else {
        Color32::from_rgb(15, 23, 42)
    };
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(center.x - cube_sz * 0.30, eye_y - 8.0),
            Pos2::new(center.x - cube_sz * 0.10, eye_y),
            Pos2::new(center.x - cube_sz * 0.28, eye_y + 7.0),
        ],
        eye_col,
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(center.x + cube_sz * 0.30, eye_y - 8.0),
            Pos2::new(center.x + cube_sz * 0.10, eye_y),
            Pos2::new(center.x + cube_sz * 0.28, eye_y + 7.0),
        ],
        eye_col,
        Stroke::NONE,
    ));
}

fn draw_human_form_cube(
    painter: &Painter,
    center: Pos2,
    size: f32,
    character: CharacterId,
    alpha: u8,
) {
    let (body_col, eye_col, coat_col) = match character {
        CharacterId::BuK => (
            Color32::from_rgba_unmultiplied(241, 245, 249, alpha),
            Color32::from_rgb(15, 23, 42),
            Color32::from_rgba_unmultiplied(56, 189, 248, alpha),
        ),
        CharacterId::CodeCracker => (
            Color32::from_rgba_unmultiplied(30, 41, 59, alpha),
            Color32::from_rgb(129, 140, 248),
            Color32::from_rgba_unmultiplied(99, 102, 241, alpha),
        ),
        _ => (
            Color32::from_rgba_unmultiplied(17, 24, 39, alpha),
            Color32::from_rgb(248, 250, 252),
            Color32::from_rgba_unmultiplied(71, 85, 105, alpha),
        ),
    };

    // Human torso & cloak
    let torso = Rect::from_center_size(
        Pos2::new(center.x, center.y + size * 0.14),
        Vec2::new(size * 0.48, size * 0.50),
    );
    painter.rect(
        torso,
        CornerRadius::same(12),
        coat_col,
        Stroke::new(2.0, Color32::from_rgb(226, 232, 240)),
        StrokeKind::Inside,
    );

    // Human head (still carries subtle cubic heritage)
    let head = Rect::from_center_size(
        Pos2::new(center.x, center.y - size * 0.24),
        Vec2::splat(size * 0.36),
    );
    painter.rect(
        head,
        CornerRadius::same(10),
        body_col,
        Stroke::new(2.0, coat_col),
        StrokeKind::Inside,
    );
    let es = size * 0.07;
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(center.x - size * 0.08, center.y - size * 0.25), Vec2::splat(es)),
        CornerRadius::same(2),
        eye_col,
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(center.x + size * 0.08, center.y - size * 0.25), Vec2::splat(es)),
        CornerRadius::same(2),
        eye_col,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_cat_character(
    painter: &Painter,
    center: Pos2,
    size: f32,
    fur_col: Color32,
    eye_col: Color32,
    outline_col: Color32,
    has_bow: bool,
    form: CharacterForm,
) {
    let head_r = size * 0.30;
    let head_center = Pos2::new(center.x, center.y - size * 0.06);

    // Cat tail
    let tail_start = Pos2::new(center.x + size * 0.18, center.y + size * 0.32);
    let tail_mid = Pos2::new(center.x + size * 0.42, center.y + size * 0.22);
    let tail_end = Pos2::new(center.x + size * 0.38, center.y + size * 0.02);
    painter.line_segment([tail_start, tail_mid], Stroke::new(6.0, fur_col));
    painter.line_segment([tail_mid, tail_end], Stroke::new(5.0, fur_col));

    // Cat body
    let body = Rect::from_center_size(
        Pos2::new(center.x, center.y + size * 0.24),
        Vec2::new(size * 0.42, size * 0.38),
    );
    painter.rect(
        body,
        CornerRadius::same(14),
        fur_col,
        Stroke::new(2.0, outline_col),
        StrokeKind::Inside,
    );

    // Pointed cat ears
    let left_ear = vec![
        Pos2::new(head_center.x - head_r * 0.85, head_center.y - head_r * 0.35),
        Pos2::new(head_center.x - head_r * 0.72, head_center.y - head_r * 1.45),
        Pos2::new(head_center.x - head_r * 0.12, head_center.y - head_r * 0.78),
    ];
    let right_ear = vec![
        Pos2::new(head_center.x + head_r * 0.12, head_center.y - head_r * 0.78),
        Pos2::new(head_center.x + head_r * 0.72, head_center.y - head_r * 1.45),
        Pos2::new(head_center.x + head_r * 0.85, head_center.y - head_r * 0.35),
    ];
    painter.add(Shape::convex_polygon(left_ear, fur_col, Stroke::new(2.0, outline_col)));
    painter.add(Shape::convex_polygon(right_ear, fur_col, Stroke::new(2.0, outline_col)));

    // Head circle
    painter.circle_filled(head_center, head_r, fur_col);
    painter.circle_stroke(head_center, head_r, Stroke::new(2.0, outline_col));

    // Cat eyes
    let eye_r = head_r * 0.22;
    let ey = head_center.y - head_r * 0.06;
    painter.circle_filled(Pos2::new(head_center.x - head_r * 0.38, ey), eye_r, eye_col);
    painter.circle_filled(Pos2::new(head_center.x + head_r * 0.38, ey), eye_r, eye_col);

    // Whiskers
    let w_col = Color32::from_rgba_unmultiplied(241, 245, 249, 170);
    for dy in [-3.0_f32, 3.0_f32] {
        painter.line_segment(
            [
                Pos2::new(head_center.x - head_r * 0.65, head_center.y + 6.0 + dy),
                Pos2::new(head_center.x - head_r * 1.15, head_center.y + 5.0 + dy * 1.4),
            ],
            Stroke::new(1.4, w_col),
        );
        painter.line_segment(
            [
                Pos2::new(head_center.x + head_r * 0.65, head_center.y + 6.0 + dy),
                Pos2::new(head_center.x + head_r * 1.15, head_center.y + 5.0 + dy * 1.4),
            ],
            Stroke::new(1.4, w_col),
        );
    }

    // Astra's bow / star accessory
    if has_bow {
        let bow_pos = Pos2::new(head_center.x + head_r * 0.55, head_center.y - head_r * 0.72);
        painter.circle_filled(bow_pos, 6.0, Color32::from_rgb(253, 224, 71));
    }

    // Azum's second-life halo in Magic/Battle
    if form == CharacterForm::Magic {
        painter.circle_stroke(
            Pos2::new(center.x, head_center.y - head_r * 1.55),
            head_r * 0.45,
            Stroke::new(2.5, Color32::from_rgb(125, 211, 252)),
        );
    }
}

fn draw_santa_mage(painter: &Painter, center: Pos2, size: f32, alpha: u8, time: f64) {
    let red_coat = Color32::from_rgba_unmultiplied(220, 38, 38, alpha);
    let dark_red = Color32::from_rgb(153, 27, 27);
    let white_fur = Color32::from_rgba_unmultiplied(248, 250, 252, alpha);
    let skin = Color32::from_rgba_unmultiplied(254, 215, 170, alpha);

    // Red pulled-tight coat
    let coat = Rect::from_center_size(
        Pos2::new(center.x, center.y + size * 0.16),
        Vec2::new(size * 0.54, size * 0.54),
    );
    painter.rect(
        coat,
        CornerRadius::same(12),
        red_coat,
        Stroke::new(2.0, dark_red),
        StrokeKind::Inside,
    );
    // White vertical trim & belt
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(center.x, coat.center().y), Vec2::new(8.0, coat.height())),
        CornerRadius::same(2),
        white_fur,
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(center.x, coat.center().y + 4.0), Vec2::new(coat.width(), 8.0)),
        CornerRadius::same(2),
        Color32::from_rgb(30, 41, 59),
    );

    // Head & beard
    let head_center = Pos2::new(center.x, center.y - size * 0.18);
    let head_r = size * 0.18;
    painter.circle_filled(head_center, head_r, skin);
    painter.circle_filled(
        Pos2::new(head_center.x, head_center.y + head_r * 0.72),
        head_r * 0.92,
        white_fur,
    );

    // Santa hat
    let hat = vec![
        Pos2::new(head_center.x - head_r * 1.15, head_center.y - head_r * 0.45),
        Pos2::new(head_center.x, head_center.y - head_r * 2.15),
        Pos2::new(head_center.x + head_r * 1.15, head_center.y - head_r * 0.45),
    ];
    painter.add(Shape::convex_polygon(hat, red_coat, Stroke::new(1.5, dark_red)));
    painter.rect_filled(
        Rect::from_center_size(
            Pos2::new(head_center.x, head_center.y - head_r * 0.48),
            Vec2::new(head_r * 2.4, 9.0),
        ),
        CornerRadius::same(4),
        white_fur,
    );
    painter.circle_filled(
        Pos2::new(head_center.x, head_center.y - head_r * 2.15),
        6.0,
        white_fur,
    );

    // Magic staff on the right
    let sx = center.x + size * 0.34;
    painter.line_segment(
        [
            Pos2::new(sx, center.y + size * 0.44),
            Pos2::new(sx, center.y - size * 0.34),
        ],
        Stroke::new(4.5, Color32::from_rgb(180, 83, 9)),
    );
    let orb_glow = (((time * 4.5).sin() + 1.0) * 0.5) as f32;
    painter.circle_filled(
        Pos2::new(sx, center.y - size * 0.38),
        9.0 + orb_glow * 3.0,
        Color32::from_rgba_unmultiplied(125, 211, 252, 130),
    );
    painter.circle_filled(
        Pos2::new(sx, center.y - size * 0.38),
        6.0,
        Color32::from_rgb(224, 242, 254),
    );
}

fn draw_fx_overlay(painter: &Painter, rect: Rect, fx: WeatherFx, time: f64) {
    match fx {
        WeatherFx::None | WeatherFx::ScreenShake => {}
        WeatherFx::Snowfall => {
            for i in 0..32 {
                let speed = 35.0 + (i % 5) as f64 * 12.0;
                let x_base = ((i * 53 + 11) % 100) as f32 / 100.0;
                let drift = ((time * 1.4 + i as f64).sin() * 14.0) as f32;
                let y_prog = ((time * speed + i as f64 * 29.0) % rect.height() as f64) as f32;
                let pos = Pos2::new(rect.min.x + rect.width() * x_base + drift, rect.min.y + y_prog);
                painter.circle_filled(
                    pos,
                    2.2 + (i % 3) as f32 * 0.9,
                    Color32::from_rgba_unmultiplied(241, 245, 249, 210),
                );
            }
        }
        WeatherFx::BattleSparks => {
            for i in 0..16 {
                let t = (time * 2.5 + i as f64 * 0.37) % 1.0;
                let x = rect.min.x + rect.width() * (((i * 61 + 17) % 97) as f32 / 97.0);
                let y = rect.max.y - (t as f32) * rect.height() * 0.85;
                let alpha = ((1.0 - t) * 230.0) as u8;
                painter.circle_filled(
                    Pos2::new(x, y),
                    2.5,
                    Color32::from_rgba_unmultiplied(251, 191, 36, alpha),
                );
            }
        }
        WeatherFx::DarkGlitch => {
            for i in 0..7 {
                let phase = ((time * 6.0 + i as f64).sin() * 0.5 + 0.5) as f32;
                if phase > 0.55 {
                    let y = rect.min.y + rect.height() * (((i * 29 + 13) % 89) as f32 / 100.0);
                    let w = rect.width() * 0.28;
                    let x = rect.min.x + rect.width() * (((i * 43) % 70) as f32 / 100.0);
                    painter.rect_filled(
                        Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, 3.0)),
                        CornerRadius::ZERO,
                        Color32::from_rgba_unmultiplied(34, 197, 94, 120),
                    );
                }
            }
        }
        WeatherFx::FireEmbers => {
            for i in 0..24 {
                let t = (time * 1.1 + i as f64 * 0.23) % 1.0;
                let sway = ((time * 3.0 + i as f64).sin() * 12.0) as f32;
                let x = rect.min.x + rect.width() * (((i * 47 + 23) % 91) as f32 / 91.0) + sway;
                let y = rect.max.y - (t as f32) * rect.height() * 0.92;
                let alpha = ((1.0 - t) * 220.0) as u8;
                let col = if i % 2 == 0 {
                    Color32::from_rgba_unmultiplied(249, 115, 22, alpha)
                } else {
                    Color32::from_rgba_unmultiplied(250, 204, 21, alpha)
                };
                painter.circle_filled(Pos2::new(x, y), 2.5, col);
            }
        }
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (f32::from(a.r()) + (f32::from(b.r()) - f32::from(a.r())) * t) as u8,
        (f32::from(a.g()) + (f32::from(b.g()) - f32::from(a.g())) * t) as u8,
        (f32::from(a.b()) + (f32::from(b.b()) - f32::from(a.b())) * t) as u8,
    )
}
