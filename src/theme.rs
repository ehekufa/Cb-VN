use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Response, RichText,
    Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub const BG_DEEP: Color32 = Color32::from_rgb(17, 24, 39);
pub const BG_SURFACE: Color32 = Color32::from_rgb(30, 41, 59);
pub const BG_CARD: Color32 = Color32::from_rgb(38, 49, 70);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(71, 85, 105);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 250, 252);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);

// Pocket Code block category colors
pub const CAT_EVENT: Color32 = Color32::from_rgb(217, 119, 6);     // Amber
pub const CAT_LOOK: Color32 = Color32::from_rgb(124, 58, 237);     // Purple
pub const CAT_SPRITE: Color32 = Color32::from_rgb(79, 70, 229);    // Indigo
pub const CAT_DIALOG: Color32 = Color32::from_rgb(37, 99, 235);    // Blue
pub const CAT_CONTROL: Color32 = Color32::from_rgb(5, 150, 105);   // Emerald
pub const CAT_DANGER: Color32 = Color32::from_rgb(220, 38, 38);    // Crimson

pub fn apply_android_pocket_theme(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(14.0, 10.0);
    style.spacing.interact_size = Vec2::new(48.0, 44.0);
    style.spacing.scroll.bar_width = 12.0;

    style.visuals.dark_mode = true;
    style.visuals.panel_fill = BG_DEEP;
    style.visuals.window_fill = BG_SURFACE;
    style.visuals.extreme_bg_color = Color32::from_rgb(15, 23, 42);
    style.visuals.faint_bg_color = BG_CARD;
    style.visuals.widgets.noninteractive.bg_fill = BG_CARD;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(51, 65, 85);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(71, 85, 105);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(37, 99, 235);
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

/// Large tactile Java-Android / Pocket Code style button with bottom bevel shadow.
pub fn android_button(
    ui: &mut Ui,
    title: &str,
    subtitle: Option<&str>,
    accent: Color32,
    width: f32,
    height: f32,
) -> Response {
    let desired = Vec2::new(width, height);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();

        let base = if pressed {
            darken(accent, 0.82)
        } else if hovered {
            lighten(accent, 18)
        } else {
            accent
        };

        // Android Material elevation / Pocket Code bottom lip
        let shadow_offset = if pressed { 1.0 } else { 4.0 };
        let shadow_rect = Rect::from_min_max(
            Pos2::new(rect.min.x, rect.min.y + shadow_offset),
            Pos2::new(rect.max.x, rect.max.y + shadow_offset),
        );
        p.rect_filled(shadow_rect, CornerRadius::same(14), darken(accent, 0.45));

        let face_rect = if pressed {
            rect.translate(Vec2::new(0.0, 2.0))
        } else {
            rect
        };
        p.rect(
            face_rect,
            CornerRadius::same(14),
            base,
            Stroke::new(1.5, lighten(accent, 35)),
            StrokeKind::Inside,
        );

        // Top gloss strip
        let gloss = Rect::from_min_max(
            Pos2::new(face_rect.min.x + 8.0, face_rect.min.y + 3.0),
            Pos2::new(face_rect.max.x - 8.0, face_rect.min.y + 6.0),
        );
        p.rect_filled(
            gloss,
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(255, 255, 255, 42),
        );

        if let Some(sub) = subtitle {
            p.text(
                Pos2::new(face_rect.center().x, face_rect.center().y - 9.0),
                Align2::CENTER_CENTER,
                title,
                FontId::proportional(17.0),
                Color32::WHITE,
            );
            p.text(
                Pos2::new(face_rect.center().x, face_rect.center().y + 11.0),
                Align2::CENTER_CENTER,
                sub,
                FontId::proportional(12.5),
                Color32::from_rgba_unmultiplied(241, 245, 249, 220),
            );
        } else {
            p.text(
                face_rect.center(),
                Align2::CENTER_CENTER,
                title,
                FontId::proportional(17.0),
                Color32::WHITE,
            );
        }
    }
    response
}

/// Compact pill button for top action bar & editor controls.
pub fn pill_button(ui: &mut Ui, label: &str, fill: Color32, min_height: f32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(14.5).strong().color(Color32::WHITE))
            .fill(fill)
            .stroke(Stroke::new(1.0, lighten(fill, 35)))
            .corner_radius(CornerRadius::same(10))
            .min_size(Vec2::new(48.0, min_height)),
    )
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
        .stroke(Stroke::new(2.0, accent))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(0));

    outer_frame.show(ui, |ui| {
        ui.set_width(ui.available_width());

        // Colored Pocket Code header bar
        let (hdr_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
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

        // Interlocking Pocket Code puzzle notch on top-left
        let notch = Rect::from_min_size(
            Pos2::new(hdr_rect.min.x + 18.0, hdr_rect.min.y),
            Vec2::new(26.0, 5.0),
        );
        p.rect_filled(notch, CornerRadius::same(2), darken(accent, 0.55));

        p.text(
            Pos2::new(hdr_rect.min.x + 14.0, hdr_rect.center().y),
            Align2::LEFT_CENTER,
            header,
            FontId::proportional(14.5),
            Color32::WHITE,
        );
        if !tag.is_empty() {
            p.text(
                Pos2::new(hdr_rect.max.x - 12.0, hdr_rect.center().y),
                Align2::RIGHT_CENTER,
                tag,
                FontId::monospace(11.5),
                Color32::from_rgba_unmultiplied(255, 255, 255, 215),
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
