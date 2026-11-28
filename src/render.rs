use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2,
};

use crate::model::{
    BackgroundId, CharacterForm, CharacterId, SpritePlacement, SpriteSlot, WeatherFx,
};
use crate::sprites::SpriteAtlas;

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
    atlas: &SpriteAtlas,
    time: f64,
    talk_bounce: f32,
) {
    let clipped = painter.with_clip_rect(rect);
    let shake = stage_shake_offset(fx, time);
    let stage_rect = rect.translate(shake);

    draw_background(&clipped, stage_rect, bg, time);

    for sp in sprites {
        draw_character_slot(&clipped, stage_rect, sp, atlas, time, talk_bounce);
    }

    draw_fx_overlay(&clipped, stage_rect, fx, time);
}

pub fn draw_background(painter: &Painter, rect: Rect, bg: BackgroundId, time: f64) {
    let (top_col, mid_col, ground_col) = match bg {
        BackgroundId::CubeCityDay => (
            Color32::from_rgb(24, 65, 175),
            Color32::from_rgb(56, 178, 236),
            Color32::from_rgb(26, 35, 52),
        ),
        BackgroundId::CubeCityDusk => (
            Color32::from_rgb(76, 29, 149),
            Color32::from_rgb(217, 70, 22),
            Color32::from_rgb(24, 24, 37),
        ),
        BackgroundId::Battlefield => (
            Color32::from_rgb(64, 12, 16),
            Color32::from_rgb(138, 28, 30),
            Color32::from_rgb(26, 22, 22),
        ),
        BackgroundId::SnowStorm => (
            Color32::from_rgb(15, 23, 42),
            Color32::from_rgb(60, 76, 99),
            Color32::from_rgb(186, 200, 218),
        ),
        BackgroundId::DarkVoid => (
            Color32::from_rgb(3, 8, 22),
            Color32::from_rgb(6, 78, 59),
            Color32::from_rgb(10, 14, 24),
        ),
        BackgroundId::BonfireFinale => (
            Color32::from_rgb(14, 20, 38),
            Color32::from_rgb(67, 20, 7),
            Color32::from_rgb(26, 22, 20),
        ),
    };

    let bands = 10;
    let sky_h = rect.height() * 0.74;
    for i in 0..bands {
        let t0 = i as f32 / bands as f32;
        let t1 = (i + 1) as f32 / bands as f32;
        let band_rect = Rect::from_min_max(
            Pos2::new(rect.min.x, rect.min.y + sky_h * t0),
            Pos2::new(rect.max.x, rect.min.y + sky_h * t1 + 1.0),
        );
        painter.rect_filled(band_rect, CornerRadius::ZERO, lerp_color(top_col, mid_col, t0));
    }

    if matches!(
        bg,
        BackgroundId::DarkVoid | BackgroundId::BonfireFinale | BackgroundId::SnowStorm
    ) {
        for i in 0..24 {
            let fx = ((i * 73 + 19) % 97) as f32 / 97.0;
            let fy = ((i * 41 + 7) % 61) as f32 / 100.0;
            let twinkle = (((time * 2.2 + i as f64).sin() + 1.0) * 0.5) as f32;
            let alpha = (80.0 + twinkle * 150.0) as u8;
            let pos = Pos2::new(rect.min.x + rect.width() * fx, rect.min.y + rect.height() * fy);
            painter.circle_filled(
                pos,
                1.3 + (i % 2) as f32 * 0.8,
                Color32::from_rgba_unmultiplied(248, 250, 252, alpha),
            );
        }
    }

    let horizon_y = rect.min.y + sky_h;
    let tower_col = match bg {
        BackgroundId::CubeCityDay => Color32::from_rgba_unmultiplied(15, 23, 42, 130),
        BackgroundId::CubeCityDusk => Color32::from_rgba_unmultiplied(24, 24, 37, 170),
        BackgroundId::Battlefield => Color32::from_rgba_unmultiplied(41, 15, 15, 190),
        BackgroundId::SnowStorm => Color32::from_rgba_unmultiplied(71, 85, 105, 160),
        BackgroundId::DarkVoid => Color32::from_rgba_unmultiplied(5, 46, 22, 170),
        BackgroundId::BonfireFinale => Color32::from_rgba_unmultiplied(17, 24, 39, 170),
    };

    let tower_count = 9;
    let step = rect.width() / tower_count as f32;
    for i in 0..tower_count {
        let seed = ((i * 37 + 13) % 5) as f32;
        let w = step * (0.68 + (i % 2) as f32 * 0.12);
        let h = rect.height() * (0.14 + seed * 0.04);
        let x = rect.min.x + i as f32 * step + step * 0.1;
        let tower = Rect::from_min_max(Pos2::new(x, horizon_y - h), Pos2::new(x + w, horizon_y + 2.0));
        painter.rect_filled(tower, CornerRadius::same(3), tower_col);

        if !matches!(bg, BackgroundId::Battlefield) {
            let win_col = bg.accent_color();
            let wy = horizon_y - h + 10.0;
            if wy + 10.0 < horizon_y {
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x + w * 0.25, wy), Vec2::splat(6.0)),
                    CornerRadius::same(1),
                    win_col,
                );
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x + w * 0.58, wy + 12.0), Vec2::splat(6.0)),
                    CornerRadius::same(1),
                    win_col,
                );
            }
        }
    }

    if matches!(bg, BackgroundId::CubeCityDay | BackgroundId::CubeCityDusk) {
        for i in 0..3 {
            let bob = ((time * 1.4 + i as f64 * 1.7).sin() * 5.0) as f32;
            let cx = rect.min.x + rect.width() * (0.18 + i as f32 * 0.32);
            let cy = rect.min.y + rect.height() * 0.20 + bob;
            let r = Rect::from_center_size(Pos2::new(cx, cy), Vec2::splat(20.0));
            painter.rect(
                r,
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(15, 23, 42, 160),
                Stroke::new(2.0, bg.accent_color()),
                StrokeKind::Inside,
            );
        }
    }

    if bg == BackgroundId::DarkVoid {
        for i in 0..4 {
            let x = rect.min.x + rect.width() * (0.16 + i as f32 * 0.22);
            let p1 = Pos2::new(x, rect.min.y + 14.0);
            let p2 = Pos2::new(x - 14.0, rect.min.y + sky_h * 0.45);
            let p3 = Pos2::new(x + 12.0, rect.min.y + sky_h * 0.85);
            painter.line_segment([p1, p2], Stroke::new(3.0, Color32::from_rgb(34, 197, 94)));
            painter.line_segment([p2, p3], Stroke::new(2.0, Color32::from_rgb(74, 222, 128)));
        }
    }

    let ground_rect = Rect::from_min_max(Pos2::new(rect.min.x, horizon_y), rect.max);
    painter.rect_filled(ground_rect, CornerRadius::ZERO, ground_col);

    let grid_col = Color32::from_rgba_unmultiplied(148, 163, 184, 42);
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        let top_x = rect.min.x + rect.width() * (0.12 + t * 0.76);
        let bot_x = rect.min.x + rect.width() * t;
        painter.line_segment(
            [Pos2::new(top_x, horizon_y), Pos2::new(bot_x, rect.max.y)],
            Stroke::new(1.0, grid_col),
        );
    }

    // Burning crate placed cleanly between Left & Center slots so it never overlaps characters
    if bg == BackgroundId::BonfireFinale {
        let cx = rect.min.x + rect.width() * 0.36;
        let by = horizon_y + rect.height() * 0.09;
        let crate_rect = Rect::from_center_size(Pos2::new(cx, by), Vec2::new(56.0, 34.0));
        painter.rect(
            crate_rect,
            CornerRadius::same(4),
            Color32::from_rgb(120, 53, 15),
            Stroke::new(2.0, Color32::from_rgb(180, 83, 9)),
            StrokeKind::Inside,
        );
        painter.line_segment(
            [crate_rect.left_top(), crate_rect.right_bottom()],
            Stroke::new(1.8, Color32::from_rgb(92, 40, 10)),
        );
        painter.line_segment(
            [crate_rect.right_top(), crate_rect.left_bottom()],
            Stroke::new(1.8, Color32::from_rgb(92, 40, 10)),
        );
        for f in 0..5 {
            let phase = time * 5.0 + f as f64 * 1.1;
            let fx = cx + (f as f32 - 2.0) * 9.0 + (phase.sin() * 2.5) as f32;
            let fh = 22.0 + ((phase * 1.3).cos() * 8.0) as f32;
            let base_y = crate_rect.min.y + 3.0;
            painter.add(Shape::convex_polygon(
                vec![
                    Pos2::new(fx - 8.0, base_y),
                    Pos2::new(fx, base_y - fh),
                    Pos2::new(fx + 8.0, base_y),
                ],
                if f % 2 == 0 {
                    Color32::from_rgba_unmultiplied(249, 115, 22, 225)
                } else {
                    Color32::from_rgba_unmultiplied(250, 204, 21, 225)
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
    atlas: &SpriteAtlas,
    time: f64,
    talk_bounce: f32,
) {
    let x_frac = match sp.slot {
        SpriteSlot::Left => 0.20,
        SpriteSlot::Center => 0.50,
        SpriteSlot::Right => 0.80,
    };

    let size = (stage_rect.height() * 0.52).clamp(64.0, 175.0);
    let idle_bob = ((time * 2.4 + x_frac as f64 * 4.0).sin() * 2.5) as f32;
    let active_lift = if sp.highlighted {
        -5.0 - talk_bounce * 4.0
    } else {
        0.0
    };
    let hurt_shake = if sp.form == CharacterForm::Hurt {
        ((time * 28.0).sin() * 2.5) as f32
    } else {
        0.0
    };

    let center = Pos2::new(
        stage_rect.min.x + stage_rect.width() * x_frac + hurt_shake,
        stage_rect.min.y + stage_rect.height() * 0.56 + idle_bob + active_lift,
    );

    draw_character(
        painter,
        center,
        size,
        sp.character,
        sp.form,
        sp.highlighted,
        atlas,
        time,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn draw_character(
    painter: &Painter,
    center: Pos2,
    size: f32,
    character: CharacterId,
    form: CharacterForm,
    highlighted: bool,
    atlas: &SpriteAtlas,
    time: f64,
) {
    if character == CharacterId::Narrator {
        return;
    }

    // Ground shadow
    painter.circle_filled(
        Pos2::new(center.x, center.y + size * 0.44),
        size * 0.30,
        Color32::from_rgba_unmultiplied(0, 0, 0, 95),
    );

    // Aura for highlighted / battle / magic
    if highlighted || matches!(form, CharacterForm::Battle | CharacterForm::Magic) {
        let pulse = (((time * 4.0).sin() + 1.0) * 0.5) as f32;
        let aura_col = match (character, form) {
            (CharacterId::Azum, CharacterForm::Magic) => {
                Color32::from_rgba_unmultiplied(56, 189, 248, 72)
            }
            (CharacterId::EvilCopy, _) => Color32::from_rgba_unmultiplied(255, 255, 255, 95),
            (CharacterId::IzumDark, _) => Color32::from_rgba_unmultiplied(34, 197, 94, 85),
            (CharacterId::Santa, _) => Color32::from_rgba_unmultiplied(147, 197, 253, 80),
            _ => {
                let c = character.badge_color();
                Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 48)
            }
        };
        painter.circle_filled(center, size * (0.50 + pulse * 0.05), aura_col);
    }

    let tint = if form == CharacterForm::Hurt {
        if highlighted {
            Color32::from_rgb(255, 190, 190)
        } else {
            Color32::from_rgba_unmultiplied(230, 160, 160, 210)
        }
    } else if highlighted {
        Color32::WHITE
    } else {
        Color32::from_rgba_unmultiplied(215, 220, 230, 225)
    };

    // Human form outside battle for cube characters: human cloak/body + pixel sprite head
    if form == CharacterForm::Human
        && matches!(
            character,
            CharacterId::NormalCube | CharacterId::BuK | CharacterId::CodeCracker
        )
    {
        let cloak_col = match character {
            CharacterId::BuK => Color32::from_rgb(56, 189, 248),
            CharacterId::CodeCracker => Color32::from_rgb(99, 102, 241),
            _ => Color32::from_rgb(71, 85, 105),
        };
        let torso = Rect::from_center_size(
            Pos2::new(center.x, center.y + size * 0.16),
            Vec2::new(size * 0.44, size * 0.46),
        );
        painter.rect(
            torso,
            CornerRadius::same(10),
            cloak_col,
            Stroke::new(2.0, Color32::from_rgb(226, 232, 240)),
            StrokeKind::Inside,
        );
        if let Some(tex) = atlas.texture_for(character) {
            let head_rect = Rect::from_center_size(
                Pos2::new(center.x, center.y - size * 0.18),
                Vec2::splat(size * 0.56),
            );
            painter.image(
                tex.id(),
                head_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                tint,
            );
        }
    } else if let Some(tex) = atlas.texture_for(character) {
        let sprite_rect = Rect::from_center_size(center, Vec2::splat(size));
        painter.image(
            tex.id(),
            sprite_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            tint,
        );
    }

    // Hurt mark overlay
    if form == CharacterForm::Hurt {
        let r = size * 0.25;
        painter.line_segment(
            [
                Pos2::new(center.x - r, center.y - r * 0.7),
                Pos2::new(center.x + r * 0.2, center.y + r * 0.2),
            ],
            Stroke::new(2.5, Color32::from_rgb(239, 68, 68)),
        );
        painter.line_segment(
            [
                Pos2::new(center.x + r * 0.8, center.y - r * 0.4),
                Pos2::new(center.x - r * 0.2, center.y + r * 0.6),
            ],
            Stroke::new(2.5, Color32::from_rgb(239, 68, 68)),
        );
    }

    // Azum's second-life halo in Magic form
    if character == CharacterId::Azum && form == CharacterForm::Magic {
        painter.circle_stroke(
            Pos2::new(center.x, center.y - size * 0.46),
            size * 0.14,
            Stroke::new(2.2, Color32::from_rgb(125, 211, 252)),
        );
    }

    let tag_text = match form {
        CharacterForm::Human => Some("ЧЕЛОВЕК"),
        CharacterForm::Battle => Some("БОЙ"),
        CharacterForm::Hurt => Some("РАНЕН"),
        CharacterForm::Magic => Some("СИЛА"),
        CharacterForm::Normal => None,
    };
    if let Some(tag) = tag_text {
        let tag_pos = Pos2::new(center.x, center.y + size * 0.46);
        let pill = Rect::from_center_size(tag_pos, Vec2::new(62.0, 16.0));
        painter.rect_filled(
            pill,
            CornerRadius::same(5),
            Color32::from_rgba_unmultiplied(15, 23, 42, 220),
        );
        painter.text(
            tag_pos,
            Align2::CENTER_CENTER,
            tag,
            FontId::monospace(9.5),
            Color32::from_rgb(226, 232, 240),
        );
    }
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
                    2.2 + (i % 3) as f32 * 0.8,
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
                    2.4,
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
                painter.circle_filled(Pos2::new(x, y), 2.4, col);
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
