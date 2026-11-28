use eframe::egui::{
    self, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke, Ui, Vec2,
};

use crate::model::{
    BackgroundId, CharacterForm, CharacterId, ChoiceAccent, ChoiceOption, SpritePlacement,
    SpriteSlot, StoryNode, StoryProject, WeatherFx,
};
use crate::render::draw_stage;
use crate::sprites::SpriteAtlas;
use crate::theme::{
    self, BG_CARD, BG_SURFACE, CAT_CONTROL, CAT_DANGER, CAT_DIALOG, CAT_EVENT, CAT_LOOK,
    CAT_SPRITE, IconKind, TEXT_MUTED, TEXT_PRIMARY,
};

pub struct EditorState {
    pub selected_idx: usize,
    pub status_msg: Option<String>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            selected_idx: 0,
            status_msg: None,
        }
    }
}

pub enum EditorAction {
    None,
    BackToMenu,
    PlayFromNode(String),
    SaveCustomProject,
    ResetToDefaultCb4,
}

impl EditorState {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        story: &mut StoryProject,
        atlas: &SpriteAtlas,
        time: f64,
        has_custom_file: bool,
    ) -> EditorAction {
        let mut action = EditorAction::None;

        if story.nodes.is_empty() {
            story.nodes.push(StoryNode {
                id: "scene_1".into(),
                chapter: 1,
                chapter_title: "Глава 1 — Новая сцена".into(),
                background: BackgroundId::CubeCityDay,
                fx: WeatherFx::None,
                sprites: vec![],
                speaker: CharacterId::NormalCube,
                text: "Новая сцена в стиле Pocket Code!".into(),
                choices: vec![],
                next_node: None,
                set_flag_on_enter: None,
                is_ending: true,
            });
            story.start_node = "scene_1".into();
        }
        if self.selected_idx >= story.nodes.len() {
            self.selected_idx = story.nodes.len().saturating_sub(1);
        }

        // Top Pocket Code Editor Toolbar (full width)
        Frame::NONE
            .fill(BG_SURFACE)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(10, 8))
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    if theme::pill_button(
                        ui,
                        Some(IconKind::Back),
                        "Меню",
                        Color32::from_rgb(63, 79, 112),
                        38.0,
                    )
                    .clicked()
                    {
                        action = EditorAction::BackToMenu;
                    }
                    let play_id = story.nodes[self.selected_idx].id.clone();
                    if theme::pill_button(
                        ui,
                        Some(IconKind::Play),
                        "Тест сцены",
                        CAT_CONTROL,
                        38.0,
                    )
                    .clicked()
                    {
                        action = EditorAction::PlayFromNode(play_id);
                    }
                    if theme::pill_button(
                        ui,
                        Some(IconKind::Save),
                        "Сохранить (.cb4proj)",
                        CAT_DIALOG,
                        38.0,
                    )
                    .clicked()
                    {
                        action = EditorAction::SaveCustomProject;
                    }
                    if theme::pill_button(
                        ui,
                        Some(IconKind::Trash),
                        if has_custom_file {
                            "Сбросить к CB4"
                        } else {
                            "Оригинал CB4"
                        },
                        CAT_DANGER,
                        38.0,
                    )
                    .clicked()
                    {
                        action = EditorAction::ResetToDefaultCb4;
                    }
                });

                if let Some(msg) = &self.status_msg {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(msg)
                            .size(13.0)
                            .color(Color32::from_rgb(134, 239, 172)),
                    );
                }
            });

        ui.add_space(6.0);

        let is_wide = ui.available_width() >= 700.0;

        if is_wide {
            ui.columns(2, |cols| {
                self.show_node_list(&mut cols[0], story);
                self.show_block_stack(&mut cols[1], story, atlas, time);
            });
        } else {
            ScrollArea::vertical()
                .id_salt("editor_mobile_scroll")
                .show(ui, |ui| {
                    self.show_node_list_compact(ui, story);
                    ui.add_space(8.0);
                    self.show_block_stack_inner(ui, story, atlas, time);
                });
        }

        action
    }

    fn show_node_list(&mut self, ui: &mut Ui, story: &mut StoryProject) {
        self.show_node_toolbar(ui, story);
        ui.add_space(6.0);
        ScrollArea::vertical()
            .id_salt("editor_nodes_list")
            .max_height(ui.available_height())
            .show(ui, |ui| {
                self.render_node_items(ui, story);
            });
    }

    fn show_node_list_compact(&mut self, ui: &mut Ui, story: &mut StoryProject) {
        self.show_node_toolbar(ui, story);
        ui.add_space(6.0);
        ScrollArea::vertical()
            .id_salt("editor_nodes_list_compact")
            .max_height(180.0)
            .show(ui, |ui| {
                self.render_node_items(ui, story);
            });
    }

    fn show_node_toolbar(&mut self, ui: &mut Ui, story: &mut StoryProject) {
        ui.horizontal_wrapped(|ui| {
            if theme::pill_button(ui, Some(IconKind::Plus), "Блок", CAT_EVENT, 36.0).clicked() {
                let next_num = story.nodes.len() + 1;
                let mut new_id = format!("custom_{next_num}");
                while story.find_node(&new_id).is_some() {
                    new_id.push('_');
                }
                let template_ch = story
                    .nodes
                    .get(self.selected_idx)
                    .map(|n| n.chapter)
                    .unwrap_or(1);
                let template_title = story
                    .nodes
                    .get(self.selected_idx)
                    .map(|n| n.chapter_title.clone())
                    .unwrap_or_else(|| "Глава 1".to_owned());
                let new_node = StoryNode {
                    id: new_id,
                    chapter: template_ch,
                    chapter_title: template_title,
                    background: BackgroundId::CubeCityDay,
                    fx: WeatherFx::None,
                    sprites: vec![SpritePlacement {
                        character: CharacterId::BuK,
                        slot: SpriteSlot::Center,
                        form: CharacterForm::Normal,
                        highlighted: true,
                    }],
                    speaker: CharacterId::BuK,
                    text: "Текст нового блока сцены...".into(),
                    choices: vec![],
                    next_node: None,
                    set_flag_on_enter: None,
                    is_ending: false,
                };
                let insert_at = (self.selected_idx + 1).min(story.nodes.len());
                story.nodes.insert(insert_at, new_node);
                self.selected_idx = insert_at;
                self.status_msg = Some("Добавлен новый блок-сцена".into());
            }

            if theme::pill_button(ui, Some(IconKind::Copy), "Копия", CAT_SPRITE, 36.0).clicked() {
                let mut cloned = story.nodes[self.selected_idx].clone();
                cloned.id = format!("{}_copy", cloned.id);
                while story.find_node(&cloned.id).is_some() {
                    cloned.id.push('2');
                }
                let insert_at = self.selected_idx + 1;
                story.nodes.insert(insert_at, cloned);
                self.selected_idx = insert_at;
                self.status_msg = Some("Блок дублирован".into());
            }

            if theme::pill_button(
                ui,
                Some(IconKind::Up),
                "",
                Color32::from_rgb(63, 79, 112),
                36.0,
            )
            .clicked()
                && self.selected_idx > 0
            {
                story.nodes.swap(self.selected_idx, self.selected_idx - 1);
                self.selected_idx -= 1;
            }

            if theme::pill_button(
                ui,
                Some(IconKind::Down),
                "",
                Color32::from_rgb(63, 79, 112),
                36.0,
            )
            .clicked()
                && self.selected_idx + 1 < story.nodes.len()
            {
                story.nodes.swap(self.selected_idx, self.selected_idx + 1);
                self.selected_idx += 1;
            }

            if theme::pill_button(ui, Some(IconKind::Trash), "", CAT_DANGER, 36.0).clicked()
                && story.nodes.len() > 1
            {
                story.nodes.remove(self.selected_idx);
                if self.selected_idx >= story.nodes.len() {
                    self.selected_idx = story.nodes.len() - 1;
                }
                self.status_msg = Some("Блок удалён".into());
            }
        });
    }

    fn render_node_items(&mut self, ui: &mut Ui, story: &StoryProject) {
        for (idx, node) in story.nodes.iter().enumerate() {
            let selected = idx == self.selected_idx;
            let accent = if selected {
                CAT_EVENT
            } else {
                node.speaker.badge_color()
            };
            let fill = if selected {
                Color32::from_rgb(45, 57, 82)
            } else {
                BG_CARD
            };

            let resp = Frame::NONE
                .fill(fill)
                .stroke(Stroke::new(if selected { 2.0 } else { 1.0 }, accent))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("#{} Гл.{}", idx + 1, node.chapter))
                                .monospace()
                                .strong()
                                .color(accent),
                        );
                        ui.label(
                            RichText::new(&node.id)
                                .monospace()
                                .size(12.5)
                                .color(TEXT_PRIMARY),
                        );
                        if node.is_ending {
                            ui.label(
                                RichText::new("[ФИНАЛ]")
                                    .size(11.5)
                                    .color(Color32::from_rgb(251, 191, 36)),
                            );
                        }
                    });
                    let preview: String = node.text.chars().take(54).collect();
                    ui.label(
                        RichText::new(format!("{}: {}", node.speaker.display_name(), preview))
                            .size(12.5)
                            .color(TEXT_MUTED),
                    );
                })
                .response
                .interact(egui::Sense::click());

            if resp.clicked() {
                self.selected_idx = idx;
            }
            ui.add_space(4.0);
        }
    }

    fn show_block_stack(
        &mut self,
        ui: &mut Ui,
        story: &mut StoryProject,
        atlas: &SpriteAtlas,
        time: f64,
    ) {
        ScrollArea::vertical()
            .id_salt("editor_block_stack")
            .max_height(ui.available_height())
            .show(ui, |ui| {
                self.show_block_stack_inner(ui, story, atlas, time);
            });
    }

    fn show_block_stack_inner(
        &mut self,
        ui: &mut Ui,
        story: &mut StoryProject,
        atlas: &SpriteAtlas,
        time: f64,
    ) {
        let all_ids: Vec<String> = story.nodes.iter().map(|n| n.id.clone()).collect();
        let node = &mut story.nodes[self.selected_idx];

        let preview_w = ui.available_width().max(200.0);
        let preview_h = (preview_w * 0.40).clamp(130.0, 200.0);
        let (stage_rect, _) =
            ui.allocate_exact_size(Vec2::new(preview_w, preview_h), egui::Sense::hover());
        draw_stage(
            ui.painter(),
            stage_rect,
            node.background,
            node.fx,
            &node.sprites,
            atlas,
            time,
            0.0,
        );
        ui.painter().rect_stroke(
            stage_rect,
            CornerRadius::same(10),
            Stroke::new(1.5, theme::BORDER_SUBTLE),
            egui::StrokeKind::Inside,
        );
        ui.add_space(8.0);

        theme::pocket_block_card(ui, CAT_EVENT, "Когда сцена начинается", "СОБЫТИЕ", |ui| {
            ui.horizontal(|ui| {
                ui.label("ID узла:");
                ui.text_edit_singleline(&mut node.id);
            });
            ui.horizontal(|ui| {
                ui.label("Глава:");
                let mut ch = i32::from(node.chapter);
                if ui
                    .add(egui::DragValue::new(&mut ch).range(1..=20))
                    .changed()
                {
                    node.chapter = ch.clamp(1, 20) as u8;
                }
                ui.label("Заголовок:");
                ui.text_edit_singleline(&mut node.chapter_title);
            });
            ui.horizontal_wrapped(|ui| {
                let mut has_enter_flag = node.set_flag_on_enter.is_some();
                if ui.checkbox(&mut has_enter_flag, "Флаг при входе").changed() {
                    node.set_flag_on_enter = if has_enter_flag {
                        Some("custom_flag".into())
                    } else {
                        None
                    };
                }
                if let Some(flag) = &mut node.set_flag_on_enter {
                    ui.text_edit_singleline(flag);
                }
                ui.checkbox(&mut node.is_ending, "Финальная сцена");
            });
        });

        ui.add_space(8.0);

        theme::pocket_block_card(ui, CAT_LOOK, "Задать фон и эффект", "ВНЕШНИЙ ВИД", |ui| {
            ui.label(RichText::new("Фон сцены:").strong());
            ui.horizontal_wrapped(|ui| {
                for bg in BackgroundId::ALL {
                    let active = node.background == bg;
                    let fill = if active {
                        CAT_LOOK
                    } else {
                        Color32::from_rgb(51, 65, 85)
                    };
                    if theme::pill_button(ui, None, bg.label(), fill, 32.0).clicked() {
                        node.background = bg;
                    }
                }
            });
            ui.add_space(6.0);
            ui.label(RichText::new("Эффект / Погода:").strong());
            ui.horizontal_wrapped(|ui| {
                for fx in WeatherFx::ALL {
                    let active = node.fx == fx;
                    let fill = if active {
                        CAT_LOOK
                    } else {
                        Color32::from_rgb(51, 65, 85)
                    };
                    if theme::pill_button(ui, None, fx.label(), fill, 32.0).clicked() {
                        node.fx = fx;
                    }
                }
            });
        });

        ui.add_space(8.0);

        theme::pocket_block_card(ui, CAT_SPRITE, "Показать персонажей", "СПРАЙТЫ", |ui| {
            let mut remove_sprite: Option<usize> = None;
            for (i, sp) in node.sprites.iter_mut().enumerate() {
                Frame::NONE
                    .fill(BG_SURFACE)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            egui::ComboBox::from_id_salt(("ed_sp_char", i))
                                .selected_text(sp.character.display_name())
                                .show_ui(ui, |ui| {
                                    for c in CharacterId::SPRITES {
                                        ui.selectable_value(&mut sp.character, c, c.display_name());
                                    }
                                });
                            egui::ComboBox::from_id_salt(("ed_sp_slot", i))
                                .selected_text(sp.slot.label())
                                .show_ui(ui, |ui| {
                                    for sl in SpriteSlot::ALL {
                                        ui.selectable_value(&mut sp.slot, sl, sl.label());
                                    }
                                });
                            egui::ComboBox::from_id_salt(("ed_sp_form", i))
                                .selected_text(sp.form.label())
                                .show_ui(ui, |ui| {
                                    for fm in CharacterForm::ALL {
                                        ui.selectable_value(&mut sp.form, fm, fm.label());
                                    }
                                });
                            ui.checkbox(&mut sp.highlighted, "Активен");
                            if theme::pill_button(ui, Some(IconKind::Trash), "", CAT_DANGER, 30.0)
                                .clicked()
                            {
                                remove_sprite = Some(i);
                            }
                        });
                    });
                ui.add_space(4.0);
            }
            if let Some(i) = remove_sprite {
                node.sprites.remove(i);
            }
            if node.sprites.len() < 3
                && theme::pill_button(
                    ui,
                    Some(IconKind::Plus),
                    "Добавить персонажа",
                    CAT_SPRITE,
                    34.0,
                )
                .clicked()
            {
                let slot = match node.sprites.len() {
                    0 => SpriteSlot::Center,
                    1 => SpriteSlot::Left,
                    _ => SpriteSlot::Right,
                };
                node.sprites.push(SpritePlacement {
                    character: CharacterId::BuK,
                    slot,
                    form: CharacterForm::Normal,
                    highlighted: false,
                });
            }
        });

        ui.add_space(8.0);

        theme::pocket_block_card(ui, CAT_DIALOG, "Сказать реплику", "ДИАЛОГ", |ui| {
            ui.horizontal(|ui| {
                ui.label("Говорит:");
                egui::ComboBox::from_id_salt("ed_speaker")
                    .selected_text(node.speaker.display_name())
                    .show_ui(ui, |ui| {
                        for c in CharacterId::ALL {
                            ui.selectable_value(&mut node.speaker, c, c.display_name());
                        }
                    });
            });
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::multiline(&mut node.text)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
        });

        ui.add_space(8.0);

        theme::pocket_block_card(ui, CAT_CONTROL, "Ветвление и переход", "УПРАВЛЕНИЕ", |ui| {
            let mut remove_choice: Option<usize> = None;
            for (ci, ch) in node.choices.iter_mut().enumerate() {
                Frame::NONE
                    .fill(BG_SURFACE)
                    .stroke(Stroke::new(1.5, ch.accent.color()))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(format!("Выбор #{}:", ci + 1));
                            ui.text_edit_singleline(&mut ch.label);
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Переход к ID:");
                            ui.text_edit_singleline(&mut ch.target_node);
                            if !all_ids.contains(&ch.target_node) {
                                ui.label(
                                    RichText::new("[!] ID не найден")
                                        .color(Color32::from_rgb(252, 165, 165)),
                                );
                            }
                            egui::ComboBox::from_id_salt(("ed_ch_acc", ci))
                                .selected_text(ch.accent.label())
                                .show_ui(ui, |ui| {
                                    for a in ChoiceAccent::ALL {
                                        ui.selectable_value(&mut ch.accent, a, a.label());
                                    }
                                });
                            if theme::pill_button(
                                ui,
                                Some(IconKind::Trash),
                                "Удалить",
                                CAT_DANGER,
                                30.0,
                            )
                            .clicked()
                            {
                                remove_choice = Some(ci);
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            let mut sets = ch.set_flag.is_some();
                            if ui.checkbox(&mut sets, "Задать флаг").changed() {
                                ch.set_flag = if sets { Some("flag_1".into()) } else { None };
                            }
                            if let Some(f) = &mut ch.set_flag {
                                ui.text_edit_singleline(f);
                            }
                        });
                    });
                ui.add_space(4.0);
            }
            if let Some(ci) = remove_choice {
                node.choices.remove(ci);
            }

            if theme::pill_button(
                ui,
                Some(IconKind::Plus),
                "Добавить вариант выбора",
                CAT_CONTROL,
                34.0,
            )
            .clicked()
            {
                let fallback_target = all_ids
                    .get(self.selected_idx + 1)
                    .cloned()
                    .unwrap_or_else(|| node.id.clone());
                node.choices.push(ChoiceOption {
                    label: "Новый выбор".into(),
                    target_node: fallback_target,
                    set_flag: None,
                    required_flag: None,
                    accent: ChoiceAccent::Default,
                });
            }

            if node.choices.is_empty() && !node.is_ending {
                ui.add_space(6.0);
                let mut next_buf = node.next_node.clone().unwrap_or_default();
                ui.horizontal_wrapped(|ui| {
                    ui.label("Следующий узел ID:");
                    if ui.text_edit_singleline(&mut next_buf).changed() {
                        node.next_node = if next_buf.trim().is_empty() {
                            None
                        } else {
                            Some(next_buf.trim().to_owned())
                        };
                    }
                    if let Some(next_id) = &node.next_node
                        && !all_ids.contains(next_id)
                    {
                        ui.label(
                            RichText::new("[!] ID не найден")
                                .color(Color32::from_rgb(252, 165, 165)),
                        );
                    }
                });
            }
        });
    }
}
