use std::path::PathBuf;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, RichText, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};

use crate::editor::{EditorAction, EditorState};
use crate::model::{
    BacklogEntry, BackgroundId, CharacterForm, CharacterId, SpritePlacement, SpriteSlot,
    StoryNode, StoryProject, WeatherFx,
};
use crate::render::{draw_character, draw_stage};
use crate::save::{MAX_MANUAL_SLOTS, SaveManager, SaveSlotData, format_timestamp_short};
use crate::sprites::SpriteAtlas;
use crate::story_cb4::build_cb4_story;
use crate::theme::{
    self, BG_CARD, BG_DEEP, BG_SURFACE, BORDER_SUBTLE, CAT_CONTROL, CAT_DANGER, CAT_DIALOG,
    CAT_EVENT, CAT_LOOK, CAT_SPRITE, IconKind, TEXT_MUTED, TEXT_PRIMARY,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    MainMenu,
    Playing,
    Chapters,
    SaveLoad { saving: bool },
    Backlog,
    Codex,
    Settings,
    Editor,
}

pub struct Cb4VnApp {
    story: StoryProject,
    atlas: SpriteAtlas,
    save_mgr: SaveManager,
    screen: Screen,
    return_screen: Screen,

    current_node_id: String,
    flags: Vec<String>,
    visited_nodes: Vec<String>,
    backlog: Vec<BacklogEntry>,

    typed_chars: f32,
    typewriter_cps: f32,
    auto_mode: bool,
    auto_wait_elapsed: f32,
    auto_delay_secs: f32,
    ui_scale: f32,

    codex_char: CharacterId,
    codex_form: CharacterForm,
    editor: EditorState,

    toast: Option<(String, f32)>,
    last_time: f64,
}

impl Cb4VnApp {
    pub fn new(cc: &eframe::CreationContext<'_>, save_dir: PathBuf) -> Self {
        theme::apply_android_pocket_theme(&cc.egui_ctx);
        let atlas = SpriteAtlas::load(&cc.egui_ctx);

        let save_mgr = SaveManager::new(save_dir);
        let story = match save_mgr.load_custom_story() {
            Ok(Some(custom)) => custom,
            _ => build_cb4_story(),
        };
        let start_node = story.start_node.clone();

        let mut app = Self {
            story,
            atlas,
            save_mgr,
            screen: Screen::MainMenu,
            return_screen: Screen::MainMenu,
            current_node_id: start_node,
            flags: Vec::new(),
            visited_nodes: Vec::new(),
            backlog: Vec::new(),
            typed_chars: 0.0,
            typewriter_cps: 42.0,
            auto_mode: false,
            auto_wait_elapsed: 0.0,
            auto_delay_secs: 2.2,
            ui_scale: 1.0,
            codex_char: CharacterId::BuK,
            codex_form: CharacterForm::Normal,
            editor: EditorState::default(),
            toast: None,
            last_time: 0.0,
        };
        app.enter_current_node(false);
        app
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 3.0));
    }

    fn current_node(&self) -> Option<&StoryNode> {
        self.story.find_node(&self.current_node_id)
    }

    fn start_new_game_at(&mut self, node_id: &str) {
        self.current_node_id = node_id.to_owned();
        self.flags.clear();
        self.visited_nodes.clear();
        self.backlog.clear();
        self.auto_mode = false;
        self.screen = Screen::Playing;
        self.enter_current_node(true);
    }

    fn enter_current_node(&mut self, record_autosave: bool) {
        self.typed_chars = 0.0;
        self.auto_wait_elapsed = 0.0;

        let Some(node) = self.story.find_node(&self.current_node_id).cloned() else {
            return;
        };

        if let Some(flag) = &node.set_flag_on_enter
            && !self.flags.contains(flag)
        {
            self.flags.push(flag.clone());
        }
        if !self.visited_nodes.contains(&node.id) {
            self.visited_nodes.push(node.id.clone());
        }
        let should_push_backlog = self
            .backlog
            .last()
            .map(|b| b.text != node.text || b.speaker != node.speaker)
            .unwrap_or(true);
        if should_push_backlog {
            self.backlog.push(BacklogEntry {
                chapter: node.chapter,
                speaker: node.speaker,
                text: node.text.clone(),
            });
        }

        if record_autosave {
            let _ = self.write_slot(0);
        }
    }

    fn write_slot(&self, slot_index: u8) -> Result<usize, String> {
        let node = self
            .current_node()
            .ok_or_else(|| "Текущая сцена не найдена".to_owned())?;
        let preview: String = node.text.chars().take(72).collect();
        let data = SaveSlotData {
            slot_index,
            saved_unix_secs: SaveManager::now_unix_secs(),
            chapter: node.chapter,
            chapter_title: node.chapter_title.clone(),
            current_node_id: node.id.clone(),
            speaker_preview: node.speaker.display_name().to_owned(),
            text_preview: preview,
            flags: self.flags.clone(),
            visited_nodes: self.visited_nodes.clone(),
            backlog: self.backlog.clone(),
        };
        self.save_mgr.save_slot(&data)
    }

    fn load_from_slot(&mut self, slot_index: u8) -> Result<(), String> {
        let data = self.save_mgr.load_slot(slot_index)?;
        if self.story.find_node(&data.current_node_id).is_none() {
            return Err(format!(
                "Узел '{}' отсутствует в текущем сценарии",
                data.current_node_id
            ));
        }
        self.current_node_id = data.current_node_id;
        self.flags = data.flags;
        self.visited_nodes = data.visited_nodes;
        self.backlog = data.backlog;
        self.typed_chars = 10_000.0;
        self.auto_wait_elapsed = 0.0;
        self.screen = Screen::Playing;
        Ok(())
    }

    fn advance_or_complete_typing(&mut self) {
        let Some(node) = self.current_node().cloned() else {
            return;
        };
        let total_chars = node.text.chars().count() as f32;
        if self.typed_chars < total_chars {
            self.typed_chars = total_chars;
            return;
        }

        if !node.choices.is_empty() {
            return;
        }

        if let Some(next_id) = &node.next_node {
            if self.story.find_node(next_id).is_some() {
                self.current_node_id = next_id.clone();
                self.enter_current_node(true);
            } else {
                self.show_toast(format!("Не найден узел '{next_id}'"));
            }
        }
    }

    fn pick_choice(&mut self, target_node: &str, set_flag: &Option<String>) {
        if let Some(flag) = set_flag
            && !self.flags.contains(flag)
        {
            self.flags.push(flag.clone());
        }
        if self.story.find_node(target_node).is_some() {
            self.current_node_id = target_node.to_owned();
            self.enter_current_node(true);
        } else {
            self.show_toast(format!("Целевой узел '{target_node}' не найден"));
        }
    }
}

impl eframe::App for Cb4VnApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.set_zoom_factor(self.ui_scale);

        let time = ctx.input(|i| i.time);
        let dt = if self.last_time <= 0.0 {
            0.016
        } else {
            ((time - self.last_time) as f32).clamp(0.0, 0.1)
        };
        self.last_time = time;

        let clear_toast = if let Some((_, ttl)) = &mut self.toast {
            *ttl -= dt;
            *ttl <= 0.0
        } else {
            false
        };
        if clear_toast {
            self.toast = None;
        }

        if self.screen == Screen::Playing
            && let Some(node) = self.current_node().cloned()
        {
            let total_chars = node.text.chars().count() as f32;
            if self.typed_chars < total_chars {
                self.typed_chars = (self.typed_chars + dt * self.typewriter_cps).min(total_chars);
            } else if self.auto_mode && node.choices.is_empty() && node.next_node.is_some() {
                self.auto_wait_elapsed += dt;
                if self.auto_wait_elapsed >= self.auto_delay_secs {
                    self.advance_or_complete_typing();
                }
            }
        }

        ctx.request_repaint();

        #[cfg(target_os = "android")]
        egui::Panel::top("android_status_bar_space")
            .frame(Frame::NONE.fill(BG_DEEP))
            .show(ui, |ui| {
                ui.set_height(26.0);
            });

        #[cfg(target_os = "android")]
        egui::Panel::bottom("android_gesture_bar_space")
            .frame(Frame::NONE.fill(BG_DEEP))
            .show(ui, |ui| {
                ui.set_height(10.0);
            });

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(BG_DEEP).inner_margin(Margin::symmetric(12, 6)))
            .show(ui, |ui| {
                match self.screen {
                    Screen::MainMenu => self.ui_main_menu(ui, time),
                    Screen::Playing => self.ui_playing(ui, time),
                    Screen::Chapters => self.ui_chapters(ui),
                    Screen::SaveLoad { saving } => self.ui_save_load(ui, saving),
                    Screen::Backlog => self.ui_backlog(ui),
                    Screen::Codex => self.ui_codex(ui, time),
                    Screen::Settings => self.ui_settings(ui),
                    Screen::Editor => self.ui_editor(ui, time),
                }
            });

        if let Some((msg, _)) = &self.toast {
            egui::Area::new(egui::Id::NULL.with("cb4_toast_area"))
                .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 40.0))
                .interactable(false)
                .show(&ctx, |ui| {
                    Frame::NONE
                        .fill(Color32::from_rgba_unmultiplied(15, 23, 42, 242))
                        .stroke(Stroke::new(1.5, CAT_CONTROL))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(16, 8))
                        .show(ui, |ui| {
                            ui.label(RichText::new(msg).size(14.5).strong().color(Color32::WHITE));
                        });
                });
        }
    }
}

impl Cb4VnApp {
    fn draw_cover_card(&self, ui: &mut Ui, w: f32, h: f32, time: f64) {
        let (banner_rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        let hero_sprites = vec![
            SpritePlacement {
                character: CharacterId::BuK,
                slot: SpriteSlot::Left,
                form: CharacterForm::Normal,
                highlighted: false,
            },
            SpritePlacement {
                character: CharacterId::Azum,
                slot: SpriteSlot::Center,
                form: CharacterForm::Magic,
                highlighted: true,
            },
            SpritePlacement {
                character: CharacterId::Astra,
                slot: SpriteSlot::Right,
                form: CharacterForm::Normal,
                highlighted: false,
            },
        ];
        draw_stage(
            ui.painter(),
            banner_rect,
            BackgroundId::CubeCityDay,
            WeatherFx::BattleSparks,
            &hero_sprites,
            &self.atlas,
            time,
            0.0,
        );
        ui.painter().rect_stroke(
            banner_rect,
            CornerRadius::same(14),
            Stroke::new(1.5, BORDER_SUBTLE),
            egui::StrokeKind::Inside,
        );

        let title_pill = Rect::from_center_size(
            Pos2::new(banner_rect.center().x, banner_rect.min.y + 26.0),
            Vec2::new((w - 24.0).min(360.0), 34.0),
        );
        ui.painter().rect(
            title_pill,
            CornerRadius::same(9),
            Color32::from_rgba_unmultiplied(13, 18, 30, 225),
            Stroke::new(1.5, CAT_EVENT),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            title_pill.center(),
            Align2::CENTER_CENTER,
            "CUBIC BATTLE 4 · ВИЗУАЛЬНАЯ НОВЕЛЛА",
            FontId::proportional(14.5),
            Color32::WHITE,
        );

        let foot_pill = Rect::from_center_size(
            Pos2::new(banner_rect.center().x, banner_rect.max.y - 18.0),
            Vec2::new((w - 24.0).min(340.0), 24.0),
        );
        ui.painter().rect_filled(
            foot_pill,
            CornerRadius::same(7),
            Color32::from_rgba_unmultiplied(13, 18, 30, 200),
        );
        ui.painter().text(
            foot_pill.center(),
            Align2::CENTER_CENTER,
            "Pure Rust · eframe / egui · Android Native",
            FontId::proportional(11.5),
            TEXT_MUTED,
        );
    }

    fn ui_menu_buttons(&mut self, ui: &mut Ui, w: f32, compact: bool) {
        let slots = self.save_mgr.list_slots();
        let autosave_title = slots
            .first()
            .and_then(|s| s.as_ref())
            .map(|a| a.chapter_title.clone());

        let btn_h = if compact { 48.0 } else { 56.0 };
        let small_h = if compact { 44.0 } else { 50.0 };

        if let Some(ch_title) = autosave_title {
            if theme::android_button(
                ui,
                Some(IconKind::Play),
                "ПРОДОЛЖИТЬ",
                Some(&ch_title),
                CAT_CONTROL,
                w,
                btn_h,
            )
            .clicked()
                && let Err(e) = self.load_from_slot(0)
            {
                self.show_toast(e);
            }
            ui.add_space(4.0);
        }

        if theme::android_button(
            ui,
            Some(IconKind::Star),
            "НОВАЯ ИГРА (Главы 1-6)",
            Some("Цивилизация кубов, война с копиями и финал"),
            CAT_DIALOG,
            w,
            btn_h,
        )
        .clicked()
        {
            let start = self.story.start_node.clone();
            self.start_new_game_at(&start);
        }
        ui.add_space(4.0);

        if theme::android_button(
            ui,
            Some(IconKind::Book),
            "ВЫБОР ГЛАВЫ",
            Some("Перейти сразу к любой из 6 глав"),
            CAT_SPRITE,
            w,
            small_h,
        )
        .clicked()
        {
            self.return_screen = Screen::MainMenu;
            self.screen = Screen::Chapters;
        }
        ui.add_space(4.0);

        if theme::android_button(
            ui,
            Some(IconKind::Load),
            "ЗАГРУЗИТЬ (.cb4bin)",
            Some("Слоты бинарных сохранений"),
            Color32::from_rgb(51, 65, 85),
            w,
            small_h,
        )
        .clicked()
        {
            self.return_screen = Screen::MainMenu;
            self.screen = Screen::SaveLoad { saving: false };
        }
        ui.add_space(4.0);

        if theme::android_button(
            ui,
            Some(IconKind::Blocks),
            "РЕДАКТОР СЦЕН (Pocket Code)",
            Some("Блоки сцен, спрайты и тест ветвлений"),
            CAT_EVENT,
            w,
            btn_h,
        )
        .clicked()
        {
            self.return_screen = Screen::MainMenu;
            self.screen = Screen::Editor;
        }
        ui.add_space(4.0);

        let half_w = (w - 8.0) * 0.5;
        ui.horizontal(|ui| {
            if theme::android_button(
                ui,
                Some(IconKind::Users),
                "ПЕРСОНАЖИ",
                None,
                CAT_LOOK,
                half_w,
                44.0,
            )
            .clicked()
            {
                self.return_screen = Screen::MainMenu;
                self.screen = Screen::Codex;
            }
            if theme::android_button(
                ui,
                Some(IconKind::Settings),
                "НАСТРОЙКИ",
                None,
                Color32::from_rgb(63, 79, 112),
                half_w,
                44.0,
            )
            .clicked()
            {
                self.return_screen = Screen::MainMenu;
                self.screen = Screen::Settings;
            }
        });
    }

    fn ui_main_menu(&mut self, ui: &mut Ui, time: f64) {
        let avail = ui.available_size();
        let is_landscape = avail.x > avail.y * 1.15 && avail.x >= 620.0;

        if is_landscape {
            let max_total_w = avail.x.min(1040.0);
            let left_w = (max_total_w * 0.44).floor();
            let right_w = (max_total_w - left_w - 16.0).floor();
            let card_h = (avail.y - 12.0).clamp(220.0, 380.0);

            ui.vertical_centered(|ui| {
                ui.allocate_ui(Vec2::new(max_total_w, avail.y), |ui| {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(left_w);
                            self.draw_cover_card(ui, left_w, card_h, time);
                        });
                        ui.add_space(16.0);
                        ScrollArea::vertical()
                            .id_salt("menu_right_scroll")
                            .max_height(avail.y)
                            .show(ui, |ui| {
                                ui.set_width(right_w);
                                let compact = avail.y < 410.0;
                                self.ui_menu_buttons(ui, right_w, compact);
                            });
                    });
                });
            });
        } else {
            ScrollArea::vertical().show(ui, |ui| {
                let w = ui.available_width().min(540.0);
                ui.vertical_centered(|ui| {
                    ui.set_max_width(w);
                    self.draw_cover_card(ui, w, 195.0, time);
                    ui.add_space(10.0);
                    self.ui_menu_buttons(ui, w, false);
                });
            });
        }
    }

    fn ui_playing(&mut self, ui: &mut Ui, time: f64) {
        let Some(node) = self.current_node().cloned() else {
            self.screen = Screen::MainMenu;
            return;
        };

        // Full-width compact Android Top Bar
        Frame::NONE
            .fill(BG_SURFACE)
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    if theme::pill_button(
                        ui,
                        Some(IconKind::Menu),
                        "Меню",
                        Color32::from_rgb(63, 79, 112),
                        34.0,
                    )
                    .clicked()
                    {
                        self.screen = Screen::MainMenu;
                    }
                    if theme::pill_button(ui, Some(IconKind::Save), "Сохр.", CAT_DIALOG, 34.0)
                        .clicked()
                    {
                        self.return_screen = Screen::Playing;
                        self.screen = Screen::SaveLoad { saving: true };
                    }
                    if theme::pill_button(ui, Some(IconKind::Load), "Загр.", CAT_SPRITE, 34.0)
                        .clicked()
                    {
                        self.return_screen = Screen::Playing;
                        self.screen = Screen::SaveLoad { saving: false };
                    }
                    if theme::pill_button(
                        ui,
                        Some(IconKind::History),
                        "Лог",
                        Color32::from_rgb(51, 65, 85),
                        34.0,
                    )
                    .clicked()
                    {
                        self.return_screen = Screen::Playing;
                        self.screen = Screen::Backlog;
                    }
                    let auto_col = if self.auto_mode {
                        CAT_CONTROL
                    } else {
                        Color32::from_rgb(51, 65, 85)
                    };
                    if theme::pill_button(
                        ui,
                        Some(IconKind::Auto),
                        if self.auto_mode { "Авто: ВКЛ" } else { "Авто" },
                        auto_col,
                        34.0,
                    )
                    .clicked()
                    {
                        self.auto_mode = !self.auto_mode;
                        self.auto_wait_elapsed = 0.0;
                    }
                    if theme::pill_button(ui, Some(IconKind::Blocks), "Блоки", CAT_EVENT, 34.0)
                        .clicked()
                    {
                        if let Some(idx) = self.story.find_node_index(&node.id) {
                            self.editor.selected_idx = idx;
                        }
                        self.return_screen = Screen::Playing;
                        self.screen = Screen::Editor;
                    }

                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "{}  ·  {}",
                            node.chapter_title,
                            node.background.label()
                        ))
                        .size(13.0)
                        .strong()
                        .color(node.background.accent_color()),
                    );
                });
            });

        ui.add_space(6.0);

        let total_avail_h = ui.available_height();
        let has_choices = !node.choices.is_empty();
        let dialogue_reserve = if has_choices { 172.0 } else { 118.0 };
        let stage_h = (total_avail_h - dialogue_reserve).clamp(150.0, 460.0);
        let stage_w = ui.available_width();

        let (stage_rect, stage_resp) =
            ui.allocate_exact_size(Vec2::new(stage_w, stage_h), Sense::click());

        let total_chars = node.text.chars().count() as f32;
        let is_typing = self.typed_chars < total_chars;
        let talk_bounce = if is_typing {
            ((time * 16.0).sin().abs()) as f32
        } else {
            0.0
        };

        draw_stage(
            ui.painter(),
            stage_rect,
            node.background,
            node.fx,
            &node.sprites,
            &self.atlas,
            time,
            talk_bounce,
        );
        ui.painter().rect_stroke(
            stage_rect,
            CornerRadius::same(12),
            Stroke::new(1.5, BORDER_SUBTLE),
            egui::StrokeKind::Inside,
        );

        if stage_resp.clicked() && node.choices.is_empty() && !node.is_ending {
            self.advance_or_complete_typing();
        }

        ui.add_space(6.0);

        let visible_char_count = self.typed_chars.floor() as usize;
        let visible_text: String = node.text.chars().take(visible_char_count).collect();
        let speaker_col = node.speaker.badge_color();

        ScrollArea::vertical()
            .id_salt("playing_bottom_scroll")
            .show(ui, |ui| {
                let dlg_resp = Frame::NONE
                    .fill(Color32::from_rgba_unmultiplied(20, 28, 44, 248))
                    .stroke(Stroke::new(1.8, speaker_col))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());

                        ui.horizontal(|ui| {
                            if let Some(tex) = self.atlas.texture_for(node.speaker) {
                                let (icon_r, _) =
                                    ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                                ui.painter().image(
                                    tex.id(),
                                    icon_r,
                                    Rect::from_min_max(Pos2::ZERO, Pos2::ONE),
                                    Color32::WHITE,
                                );
                            }
                            Frame::NONE
                                .fill(speaker_col)
                                .corner_radius(CornerRadius::same(7))
                                .inner_margin(Margin::symmetric(10, 4))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(node.speaker.display_name())
                                            .size(14.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                    );
                                });
                            ui.label(
                                RichText::new(node.speaker.role_title())
                                    .size(12.5)
                                    .color(TEXT_MUTED),
                            );
                        });

                        ui.add_space(6.0);

                        let row_w = ui.available_width();
                        let show_inline_next = node.choices.is_empty();
                        let btn_w = if show_inline_next { 132.0 } else { 0.0 };
                        let text_w = (row_w - btn_w - 12.0).max(160.0);

                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width(text_w);
                                ui.label(
                                    RichText::new(&visible_text)
                                        .size(16.5)
                                        .color(TEXT_PRIMARY),
                                );
                            });
                            if show_inline_next {
                                ui.add_space(8.0);
                                if is_typing {
                                    if theme::pill_button(
                                        ui,
                                        Some(IconKind::Next),
                                        "Пропуск",
                                        Color32::from_rgb(63, 79, 112),
                                        44.0,
                                    )
                                    .clicked()
                                    {
                                        self.typed_chars = total_chars;
                                    }
                                } else if node.is_ending {
                                    if theme::pill_button(
                                        ui,
                                        Some(IconKind::Menu),
                                        "В меню",
                                        CAT_CONTROL,
                                        44.0,
                                    )
                                    .clicked()
                                    {
                                        self.screen = Screen::MainMenu;
                                    }
                                } else if theme::pill_button(
                                    ui,
                                    Some(IconKind::Next),
                                    "Далее",
                                    CAT_DIALOG,
                                    44.0,
                                )
                                .clicked()
                                {
                                    self.advance_or_complete_typing();
                                }
                            }
                        });
                    })
                    .response
                    .interact(Sense::click());

                if dlg_resp.clicked() {
                    if is_typing {
                        self.typed_chars = total_chars;
                    } else if node.choices.is_empty() && !node.is_ending {
                        self.advance_or_complete_typing();
                    }
                }

                if !is_typing && !node.choices.is_empty() {
                    ui.add_space(6.0);
                    let avail_w = ui.available_width();
                    let unlocked_choices: Vec<_> = node
                        .choices
                        .iter()
                        .filter(|ch| {
                            ch.required_flag
                                .as_ref()
                                .map(|f| self.flags.contains(f))
                                .unwrap_or(true)
                        })
                        .collect();

                    if avail_w > 640.0 && unlocked_choices.len() == 2 {
                        let col_w = (avail_w - 8.0) * 0.5;
                        ui.horizontal(|ui| {
                            for ch in unlocked_choices {
                                if theme::android_button(
                                    ui,
                                    Some(IconKind::Play),
                                    &ch.label,
                                    None,
                                    ch.accent.color(),
                                    col_w,
                                    48.0,
                                )
                                .clicked()
                                {
                                    self.pick_choice(&ch.target_node, &ch.set_flag);
                                }
                            }
                        });
                    } else {
                        for ch in unlocked_choices {
                            if theme::android_button(
                                ui,
                                Some(IconKind::Play),
                                &ch.label,
                                None,
                                ch.accent.color(),
                                avail_w,
                                48.0,
                            )
                            .clicked()
                            {
                                self.pick_choice(&ch.target_node, &ch.set_flag);
                            }
                            ui.add_space(4.0);
                        }
                    }
                }
            });
    }

    fn ui_chapters(&mut self, ui: &mut Ui) {
        self.top_back_header(ui, "Выбор главы — Cubic Battle 4");
        ui.add_space(8.0);

        let chapters = self.story.chapter_starts();
        let avail_w = ui.available_width();
        let is_wide = avail_w >= 680.0;

        ScrollArea::vertical().show(ui, |ui| {
            if is_wide {
                let col_w = (avail_w - 10.0) * 0.5;
                for pair in chapters.chunks(2) {
                    ui.horizontal(|ui| {
                        for (ch_num, ch_title, start_id) in pair {
                            let color = chapter_color(*ch_num);
                            if theme::android_button(
                                ui,
                                Some(IconKind::Book),
                                ch_title,
                                Some(&format!("Сцена: {start_id}")),
                                color,
                                col_w,
                                56.0,
                            )
                            .clicked()
                            {
                                self.start_new_game_at(start_id);
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
            } else {
                for (ch_num, ch_title, start_id) in chapters {
                    let color = chapter_color(ch_num);
                    if theme::android_button(
                        ui,
                        Some(IconKind::Book),
                        &ch_title,
                        Some(&format!("Сцена: {start_id}")),
                        color,
                        avail_w,
                        56.0,
                    )
                    .clicked()
                    {
                        self.start_new_game_at(&start_id);
                    }
                    ui.add_space(6.0);
                }
            }
        });
    }

    fn ui_save_load(&mut self, ui: &mut Ui, saving: bool) {
        let title = if saving {
            "Сохранить игру (бинарный формат .cb4bin)"
        } else {
            "Загрузить игру (бинарный формат .cb4bin)"
        };
        self.top_back_header(ui, title);
        ui.add_space(8.0);

        let slots = self.save_mgr.list_slots();
        ScrollArea::vertical().show(ui, |ui| {
            ui.label(
                RichText::new(format!("Папка: {}", self.save_mgr.base_dir().display()))
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(6.0);

            for slot_idx in 0..=MAX_MANUAL_SLOTS {
                let info = slots.get(slot_idx as usize).and_then(|s| s.as_ref());
                let is_auto = slot_idx == 0;
                let header = if is_auto {
                    "Автосохранение (Слот 0)".to_owned()
                } else {
                    format!("Слот #{slot_idx}")
                };

                let accent = if info.is_some() {
                    CAT_CONTROL
                } else {
                    Color32::from_rgb(71, 85, 105)
                };

                theme::pocket_block_card(
                    ui,
                    accent,
                    &header,
                    &info
                        .map(|i| format!("{} байт", i.file_bytes))
                        .unwrap_or_else(|| "Пусто".to_owned()),
                    |ui| {
                        if let Some(i) = info {
                            ui.label(
                                RichText::new(&i.chapter_title)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.label(
                                RichText::new(format!("{}: {}", i.speaker_preview, i.text_preview))
                                    .size(13.0)
                                    .color(TEXT_MUTED),
                            );
                            ui.label(
                                RichText::new(format_timestamp_short(i.saved_unix_secs))
                                    .size(11.5)
                                    .color(TEXT_MUTED),
                            );
                        } else {
                            ui.label(RichText::new("Слот свободен").color(TEXT_MUTED));
                        }

                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if saving && !is_auto {
                                if theme::pill_button(
                                    ui,
                                    Some(IconKind::Save),
                                    "Записать сюда",
                                    CAT_DIALOG,
                                    36.0,
                                )
                                .clicked()
                                {
                                    match self.write_slot(slot_idx) {
                                        Ok(bytes) => {
                                            self.show_toast(format!(
                                                "Сохранено в слот #{slot_idx} ({bytes} байт)"
                                            ));
                                        }
                                        Err(e) => self.show_toast(e),
                                    }
                                }
                            }
                            if info.is_some() {
                                if theme::pill_button(
                                    ui,
                                    Some(IconKind::Play),
                                    "Загрузить",
                                    CAT_CONTROL,
                                    36.0,
                                )
                                .clicked()
                                {
                                    match self.load_from_slot(slot_idx) {
                                        Ok(()) => self.show_toast("Сохранение загружено!"),
                                        Err(e) => self.show_toast(e),
                                    }
                                }
                                if theme::pill_button(
                                    ui,
                                    Some(IconKind::Trash),
                                    "Удалить",
                                    CAT_DANGER,
                                    36.0,
                                )
                                .clicked()
                                {
                                    if let Err(e) = self.save_mgr.delete_slot(slot_idx) {
                                        self.show_toast(e);
                                    } else {
                                        self.show_toast(format!("Слот #{slot_idx} удалён"));
                                    }
                                }
                            }
                        });
                    },
                );
                ui.add_space(8.0);
            }
        });
    }

    fn ui_backlog(&mut self, ui: &mut Ui) {
        self.top_back_header(ui, "История диалогов");
        ui.add_space(8.0);
        ScrollArea::vertical().show(ui, |ui| {
            for entry in self.backlog.iter().rev() {
                Frame::NONE
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.5, entry.speaker.badge_color()))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(entry.speaker.display_name())
                                    .strong()
                                    .color(entry.speaker.badge_color()),
                            );
                            ui.label(
                                RichText::new(format!("Гл. {}", entry.chapter))
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                            );
                        });
                        ui.label(RichText::new(&entry.text).size(14.5).color(TEXT_PRIMARY));
                    });
                ui.add_space(6.0);
            }
        });
    }

    fn ui_codex(&mut self, ui: &mut Ui, time: f64) {
        self.top_back_header(ui, "Персонажи и Лор CB4");
        ui.add_space(8.0);

        ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for ch in CharacterId::SPRITES {
                    let active = self.codex_char == ch;
                    let fill = if active {
                        ch.badge_color()
                    } else {
                        Color32::from_rgb(51, 65, 85)
                    };
                    if theme::pill_button(ui, None, ch.display_name(), fill, 34.0).clicked() {
                        self.codex_char = ch;
                    }
                }
            });
            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Форма:").strong());
                for fm in CharacterForm::ALL {
                    let active = self.codex_form == fm;
                    let fill = if active {
                        CAT_LOOK
                    } else {
                        Color32::from_rgb(51, 65, 85)
                    };
                    if theme::pill_button(ui, None, fm.label(), fill, 32.0).clicked() {
                        self.codex_form = fm;
                    }
                }
            });
            ui.add_space(8.0);

            let avail_w = ui.available_width();
            let is_wide = avail_w >= 640.0;

            if is_wide {
                ui.columns(2, |cols| {
                    let w = cols[0].available_width();
                    let (rect, _) =
                        cols[0].allocate_exact_size(Vec2::new(w, 200.0), Sense::hover());
                    self.draw_codex_stage(&cols[0], rect, time);

                    theme::pocket_block_card(
                        &mut cols[1],
                        self.codex_char.badge_color(),
                        self.codex_char.display_name(),
                        self.codex_char.role_title(),
                        |ui| {
                            ui.label(
                                RichText::new(self.codex_char.lore_summary())
                                    .size(15.5)
                                    .color(TEXT_PRIMARY),
                            );
                        },
                    );
                });
            } else {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(avail_w, 195.0), Sense::hover());
                self.draw_codex_stage(ui, rect, time);
                ui.add_space(8.0);
                theme::pocket_block_card(
                    ui,
                    self.codex_char.badge_color(),
                    self.codex_char.display_name(),
                    self.codex_char.role_title(),
                    |ui| {
                        ui.label(
                            RichText::new(self.codex_char.lore_summary())
                                .size(15.5)
                                .color(TEXT_PRIMARY),
                        );
                    },
                );
            }
        });
    }

    fn draw_codex_stage(&self, ui: &Ui, rect: Rect, time: f64) {
        let bg = match self.codex_char {
            CharacterId::EvilCopy => BackgroundId::Battlefield,
            CharacterId::Santa => BackgroundId::SnowStorm,
            CharacterId::IzumDark => BackgroundId::DarkVoid,
            _ => BackgroundId::CubeCityDay,
        };
        let fx = match self.codex_char {
            CharacterId::Santa => WeatherFx::Snowfall,
            CharacterId::IzumDark => WeatherFx::DarkGlitch,
            _ => WeatherFx::None,
        };
        draw_stage(
            ui.painter(),
            rect,
            bg,
            fx,
            &[],
            &self.atlas,
            time,
            0.0,
        );
        draw_character(
            ui.painter(),
            Pos2::new(rect.center().x, rect.center().y + 10.0),
            120.0,
            self.codex_char,
            self.codex_form,
            true,
            &self.atlas,
            time,
        );
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(12),
            Stroke::new(1.5, self.codex_char.badge_color()),
            egui::StrokeKind::Inside,
        );
    }

    fn ui_settings(&mut self, ui: &mut Ui) {
        self.top_back_header(ui, "Настройки движка CB4");
        ui.add_space(8.0);

        ScrollArea::vertical().show(ui, |ui| {
            theme::pocket_block_card(ui, CAT_DIALOG, "Текст и интерфейс", "НАСТРОЙКИ", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Скорость печатной машинки (симв/с):");
                    ui.add(egui::Slider::new(&mut self.typewriter_cps, 15.0..=120.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Задержка авто-чтения (сек):");
                    ui.add(egui::Slider::new(&mut self.auto_delay_secs, 0.8..=6.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Масштаб интерфейса:");
                    ui.add(egui::Slider::new(&mut self.ui_scale, 0.8..=1.5));
                });
            });

            ui.add_space(8.0);
            theme::pocket_block_card(ui, CAT_EVENT, "Сценарий и файлы", "ХРАНИЛИЩЕ", |ui| {
                ui.label(format!("Активный сценарий: {}", self.story.title));
                ui.label(format!("Количество сцен-блоков: {}", self.story.nodes.len()));
                ui.label(format!(
                    "Кастомный .cb4proj на диске: {}",
                    if self.save_mgr.has_custom_story() {
                        "Да"
                    } else {
                        "Нет (встроенный CB4)"
                    }
                ));
            });
        });
    }

    fn ui_editor(&mut self, ui: &mut Ui, time: f64) {
        let has_custom = self.save_mgr.has_custom_story();
        match self
            .editor
            .show(ui, &mut self.story, &self.atlas, time, has_custom)
        {
            EditorAction::None => {}
            EditorAction::BackToMenu => {
                self.screen = self.return_screen;
            }
            EditorAction::PlayFromNode(node_id) => {
                self.current_node_id = node_id;
                self.screen = Screen::Playing;
                self.enter_current_node(false);
            }
            EditorAction::SaveCustomProject => {
                match self.save_mgr.save_custom_story(&self.story) {
                    Ok(bytes) => {
                        let msg = format!("Проект сохранён в custom_story.cb4proj ({bytes} байт)");
                        self.editor.status_msg = Some(msg.clone());
                        self.show_toast(msg);
                    }
                    Err(e) => self.show_toast(e),
                }
            }
            EditorAction::ResetToDefaultCb4 => {
                let _ = self.save_mgr.delete_custom_story();
                self.story = build_cb4_story();
                self.editor.selected_idx = 0;
                self.editor.status_msg = Some("Сценарий сброшен к оригиналу Cubic Battle 4".into());
                self.show_toast("Сброшено к оригиналу CB4");
            }
        }
    }

    fn top_back_header(&mut self, ui: &mut Ui, title: &str) {
        Frame::NONE
            .fill(BG_SURFACE)
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if theme::pill_button(
                        ui,
                        Some(IconKind::Back),
                        "Назад",
                        Color32::from_rgb(63, 79, 112),
                        36.0,
                    )
                    .clicked()
                    {
                        self.screen = self.return_screen;
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(title).size(16.0).strong().color(TEXT_PRIMARY));
                });
            });
    }
}

fn chapter_color(ch: u8) -> Color32 {
    match ch {
        1 => CAT_DIALOG,
        2 => CAT_SPRITE,
        3 => CAT_LOOK,
        4 => CAT_DANGER,
        5 => CAT_CONTROL,
        _ => CAT_EVENT,
    }
}
