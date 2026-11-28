use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Response, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2,
};

pub const BG_DEEP: Color32 = Color32::from_rgb(13, 18, 30);
pub const BG_SURFACE: Color32 = Color32::from_rgb(23, 31, 48);
pub const BG_CARD: Color32 = Color32::from_rgb(31, 41, 63);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(56, 70, 96);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 250, 252);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);

// Pocket Code block category colors
pub const CAT_EVENT: Color32 = Color32::from_rgb(217, 119, 6);
pub const CAT_LOOK: Color32 = Color32::from_rgb(124, 58, 237);
pub const CAT_SPRITE: Color32 = Color32::from_rgb(79, 70, 229);
pub const CAT_DIALOG: Color32 = Color32::from_rgb(37, 99, 235);
pub const CAT_CONTROL: Color32 = Color32::from_rgb(5, 150, 105);
pub const CAT_DANGER: Color32 = Color32::from_rgb(220, 38, 38);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    Play,
    Menu,
    Save,
    Load,
    History,
    Blocks,
    Book,
    Users,
    Settings,
    Back,
    Auto,
    Plus,
    Copy,
    Up,
    Down,
    Trash,
    Star,
    Next,
}

pub fn apply_android_pocket_theme(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 8.0);
    style.spacing.interact_size = Vec2::new(44.0, 40.0);
    style.spacing.scroll.bar_width = 10.0;

    style.visuals.dark_mode = true;
    style.visuals.panel_fill = BG_DEEP;
    style.visuals.window_fill = BG_SURFACE;
    style.visuals.extreme_bg_color = Color32::from_rgb(10, 14, 24);
    style.visuals.faint_bg_color = BG_CARD;
    style.visuals.widgets.noninteractive.bg_fill = BG_CARD;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(45, 57, 82);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(63, 79, 112);
    style.visuals.widgets.active.bg_fill = CAT_DIALOG;
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(10);
    style.visuals.selection.bg_fill = CAT_DIALOG;

    ctx.set_global_style(style);
}

pub fn darken(c: Color32, factor: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (f32::from(c.r()) * factor).clamp(0.0, 255.0) as u8,
        (f32::from(c.g()) * factor).clamp(0.0, 255.0) as u8,
        (f32::from(c.b()) * factor).clamp(0.0, 255.0) as u8,
        c.a(),
    )
}

pub fn lighten(c: Color32, add: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r().saturating_add(add),
        c.g().saturating_add(add),
        c.b().saturating_add(add),
        c.a(),
    )
}

pub fn draw_icon(p: &egui::Painter, center: Pos2, sz: f32, kind: IconKind, color: Color32) {
    let r = sz * 0.5;
    let stroke = Stroke::new(1.8, color);
    match kind {
        IconKind::Play | IconKind::Next => {
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(center.x - r * 0.45, center.y - r * 0.65),
                    Pos2::new(center.x + r * 0.65, center.y),
                    Pos2::new(center.x - r * 0.45, center.y + r * 0.65),
                ],
                color,
                Stroke::NONE,
            ));
        }
        IconKind::Back => {
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(center.x + r * 0.45, center.y - r * 0.65),
                    Pos2::new(center.x - r * 0.65, center.y),
                    Pos2::new(center.x + r * 0.45, center.y + r * 0.65),
                ],
                color,
                Stroke::NONE,
            ));
        }
        IconKind::Menu => {
            for dy in [-r * 0.5, 0.0, r * 0.5] {
                p.line_segment(
                    [
                        Pos2::new(center.x - r * 0.65, center.y + dy),
                        Pos2::new(center.x + r * 0.65, center.y + dy),
                    ],
                    stroke,
                );
            }
        }
        IconKind::Save => {
            let box_r = Rect::from_center_size(center, Vec2::splat(sz * 0.85));
            p.rect_stroke(box_r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(box_r.min.x + 3.0, box_r.min.y + 2.0),
                    Pos2::new(box_r.max.x - 4.0, box_r.center().y - 1.0),
                ),
                CornerRadius::same(1),
                color,
            );
        }
        IconKind::Load => {
            let folder = Rect::from_center_size(
                Pos2::new(center.x, center.y + 1.0),
                Vec2::new(sz * 0.9, sz * 0.68),
            );
            p.rect_stroke(folder, CornerRadius::same(2), stroke, StrokeKind::Inside);
            p.rect_filled(
                Rect::from_min_size(
                    Pos2::new(folder.min.x, folder.min.y - 3.0),
                    Vec2::new(sz * 0.42, 3.0),
                ),
                CornerRadius::same(1),
                color,
            );
        }
        IconKind::History | IconKind::Book => {
            let pg = Rect::from_center_size(center, Vec2::new(sz * 0.78, sz * 0.88));
            p.rect_stroke(pg, CornerRadius::same(2), stroke, StrokeKind::Inside);
            for dy in [-r * 0.3, 0.0, r * 0.3] {
                p.line_segment(
                    [
                        Pos2::new(center.x - r * 0.4, center.y + dy),
                        Pos2::new(center.x + r * 0.4, center.y + dy),
                    ],
                    Stroke::new(1.4, color),
                );
            }
        }
        IconKind::Blocks => {
            let top = Rect::from_center_size(
                Pos2::new(center.x - r * 0.15, center.y - r * 0.32),
                Vec2::new(sz * 0.62, sz * 0.32),
            );
            let bot = Rect::from_center_size(
                Pos2::new(center.x + r * 0.15, center.y + r * 0.25),
                Vec2::new(sz * 0.62, sz * 0.32),
            );
            p.rect_filled(top, CornerRadius::same(2), color);
            p.rect_filled(bot, CornerRadius::same(2), color);
        }
        IconKind::Users => {
            p.circle_filled(Pos2::new(center.x, center.y - r * 0.32), r * 0.32, color);
            p.rect_filled(
                Rect::from_center_size(
                    Pos2::new(center.x, center.y + r * 0.42),
                    Vec2::new(sz * 0.72, sz * 0.36),
                ),
                CornerRadius::same(4),
                color,
            );
        }
        IconKind::Settings => {
            p.circle_stroke(center, r * 0.48, stroke);
            p.circle_filled(center, r * 0.18, color);
        }
        IconKind::Auto => {
            p.circle_stroke(center, r * 0.56, stroke);
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(center.x - r * 0.18, center.y - r * 0.30),
                    Pos2::new(center.x + r * 0.32, center.y),
                    Pos2::new(center.x - r * 0.18, center.y + r * 0.30),
                ],
                color,
                Stroke::NONE,
            ));
        }
        IconKind::Plus => {
            p.line_segment(
                [Pos2::new(center.x - r * 0.6, center.y), Pos2::new(center.x + r * 0.6, center.y)],
                stroke,
            );
            p.line_segment(
                [Pos2::new(center.x, center.y - r * 0.6), Pos2::new(center.x, center.y + r * 0.6)],
                stroke,
            );
        }
        IconKind::Copy => {
            let b1 = Rect::from_center_size(
                Pos2::new(center.x - 1.5, center.y - 1.5),
                Vec2::splat(sz * 0.55),
            );
            let b2 = Rect::from_center_size(
                Pos2::new(center.x + 2.0, center.y + 2.0),
                Vec2::splat(sz * 0.55),
            );
            p.rect_stroke(b1, CornerRadius::same(1), stroke, StrokeKind::Inside);
            p.rect_filled(b2, CornerRadius::same(1), color);
        }
        IconKind::Up => {
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(center.x, center.y - r * 0.5),
                    Pos2::new(center.x + r * 0.6, center.y + r * 0.4),
                    Pos2::new(center.x - r * 0.6, center.y + r * 0.4),
                ],
                color,
                Stroke::NONE,
            ));
        }
        IconKind::Down => {
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(center.x - r * 0.6, center.y - r * 0.4),
                    Pos2::new(center.x + r * 0.6, center.y - r * 0.4),
                    Pos2::new(center.x, center.y + r * 0.5),
                ],
                color,
                Stroke::NONE,
            ));
        }
        IconKind::Trash => {
            let can = Rect::from_center_size(
                Pos2::new(center.x, center.y + 1.5),
                Vec2::new(sz * 0.55, sz * 0.62),
            );
            p.rect_stroke(can, CornerRadius::same(2), stroke, StrokeKind::Inside);
            p.line_segment(
                [
                    Pos2::new(center.x - r * 0.65, can.min.y - 1.5),
                    Pos2::new(center.x + r * 0.65, can.min.y - 1.5),
                ],
                stroke,
            );
        }
        IconKind::Star => {
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(center.x, center.y - r * 0.72),
                    Pos2::new(center.x + r * 0.65, center.y),
                    Pos2::new(center.x, center.y + r * 0.72),
                    Pos2::new(center.x - r * 0.65, center.y),
                ],
                color,
                Stroke::NONE,
            ));
        }
    }
}

/// Tactile Java-Android / Pocket Code tile button with left icon badge & clean typography.
pub fn android_button(
    ui: &mut Ui,
    icon: Option<IconKind>,
    title: &str,
    subtitle: Option<&str>,
    accent: Color32,
    width: f32,
    height: f32,
) -> Response {
    let desired = Vec2::new(width.max(120.0), height);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();

        let base = if pressed {
            darken(accent, 0.84)
        } else if hovered {
            lighten(accent, 14)
        } else {
            accent
        };

        let shadow_offset = if pressed { 1.0 } else { 3.0 };
        let shadow_rect = Rect::from_min_max(
            Pos2::new(rect.min.x, rect.min.y + shadow_offset),
            Pos2::new(rect.max.x, rect.max.y + shadow_offset),
        );
        p.rect_filled(shadow_rect, CornerRadius::same(12), darken(accent, 0.42));

        let face_rect = if pressed {
            rect.translate(Vec2::new(0.0, 2.0))
        } else {
            rect
        };

        p.rect(
            face_rect,
            CornerRadius::same(12),
            base,
            Stroke::new(1.0, lighten(accent, 28)),
            StrokeKind::Inside,
        );

        let text_left = if let Some(ic) = icon {
            let badge_center = Pos2::new(face_rect.min.x + 26.0, face_rect.center().y);
            p.circle_filled(
                badge_center,
                15.0,
                Color32::from_rgba_unmultiplied(15, 23, 42, 70),
            );
            draw_icon(p, badge_center, 15.0, ic, Color32::WHITE);
            face_rect.min.x + 50.0
        } else {
            face_rect.min.x + 14.0
        };

        if let Some(sub) = subtitle {
            p.text(
                Pos2::new(text_left, face_rect.center().y - 8.5),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(15.5),
                Color32::WHITE,
            );
            p.text(
                Pos2::new(text_left, face_rect.center().y + 10.0),
                Align2::LEFT_CENTER,
                sub,
                FontId::proportional(11.8),
                Color32::from_rgba_unmultiplied(241, 245, 249, 215),
            );
        } else {
            p.text(
                Pos2::new(text_left, face_rect.center().y),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(15.0),
                Color32::WHITE,
            );
        }
    }
    response
}

/// Compact pill button with optional vector icon for top bar & editor controls.
pub fn pill_button(
    ui: &mut Ui,
    icon: Option<IconKind>,
    label: &str,
    fill: Color32,
    min_height: f32,
) -> Response {
    let font = FontId::proportional(13.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE);
    let icon_space = if icon.is_some() { 20.0 } else { 0.0 };
    let pad_x = if label.is_empty() { 10.0 } else { 12.0 };
    let width = (galley.size().x + icon_space + pad_x * 2.0).max(min_height);
    let desired = Vec2::new(width, min_height);

    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();
        let bg = if pressed {
            darken(fill, 0.82)
        } else if hovered {
            lighten(fill, 15)
        } else {
            fill
        };
        p.rect(
            rect,
            CornerRadius::same(9),
            bg,
            Stroke::new(1.0, lighten(fill, 24)),
            StrokeKind::Inside,
        );

        if let Some(ic) = icon {
            if label.is_empty() {
                draw_icon(p, rect.center(), 14.0, ic, Color32::WHITE);
            } else {
                let ic_pos = Pos2::new(rect.min.x + pad_x + 7.0, rect.center().y);
                draw_icon(p, ic_pos, 13.0, ic, Color32::WHITE);
                p.text(
                    Pos2::new(rect.min.x + pad_x + 20.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    font,
                    Color32::WHITE,
                );
            }
        } else {
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                font,
                Color32::WHITE,
            );
        }
    }
    response
}

/// Pocket Code interlocking-style block card with colored header strip & notch indicator.
pub fn pocket_block_card(
    ui: &mut Ui,
    accent: Color32,
    header: &str,
    tag: &str,
    add_body: impl FnOnce(&mut Ui),
) {
    let outer_frame = Frame::NONE
        .fill(BG_CARD)
        .stroke(Stroke::new(1.5, accent))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::same(0));

    outer_frame.show(ui, |ui| {
        ui.set_width(ui.available_width());

        let (hdr_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(
            hdr_rect,
            CornerRadius {
                nw: 10,
                ne: 10,
                sw: 0,
                se: 0,
            },
            accent,
        );

        let notch = Rect::from_min_size(
            Pos2::new(hdr_rect.min.x + 16.0, hdr_rect.min.y),
            Vec2::new(24.0, 4.5),
        );
        p.rect_filled(notch, CornerRadius::same(2), darken(accent, 0.55));

        p.text(
            Pos2::new(hdr_rect.min.x + 12.0, hdr_rect.center().y),
            Align2::LEFT_CENTER,
            header,
            FontId::proportional(14.0),
            Color32::WHITE,
        );
        if !tag.is_empty() {
            p.text(
                Pos2::new(hdr_rect.max.x - 12.0, hdr_rect.center().y),
                Align2::RIGHT_CENTER,
                tag,
                FontId::monospace(11.0),
                Color32::from_rgba_unmultiplied(255, 255, 255, 220),
            );
        }

        Frame::NONE
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                add_body(ui);
            });
    });
}
