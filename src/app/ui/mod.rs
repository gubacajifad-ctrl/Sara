use super::*;
use egui::Frame;
mod bubble;
pub(super) mod dashboard;
mod icons;
mod memory;
pub(crate) mod motion;
mod picker;
pub(super) mod planner;
mod settings;
mod talk;
mod transcript;
use icons::Icon;
const BG: Color32 = Color32::from_gray(23);
const SIDE: Color32 = Color32::from_gray(29);
const CARD: Color32 = Color32::from_gray(36);
const LINE: Color32 = Color32::from_gray(52);
const SEL: Color32 = Color32::from_gray(47);
const MUTED: Color32 = Color32::from_gray(164);
const PEACH: Color32 = Color32::from_rgb(249, 189, 148);
const BLUE: Color32 = Color32::from_rgb(25, 141, 246);
const MODES: [&str; 3] = ["Solicitar aprovação", "Aprovar por mim", "Acesso completo"];
pub fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
        fonts
            .font_data
            .insert("Segoe".into(), FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "Segoe".into());
    }
    fonts.font_data.insert(
        "Awesome".into(),
        FontData::from_static(include_bytes!("../../../assets/fa-solid-900.ttf")).into(),
    );
    fonts
        .families
        .insert(FontFamily::Name("Awesome".into()), vec!["Awesome".into()]);
    let mut semibold = fonts.families[&FontFamily::Proportional].clone();
    if let Ok(data) = std::fs::read("C:/Windows/Fonts/seguisb.ttf") {
        fonts
            .font_data
            .insert("Semibold".into(), FontData::from_owned(data).into());
        semibold.insert(0, "Semibold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("Semibold".into()), semibold);
    ctx.set_fonts(fonts);
    ctx.global_style_mut(|s| {
        for k in [TextStyle::Body, TextStyle::Button] {
            s.text_styles.insert(k, FontId::proportional(17.));
        }
        s.spacing.item_spacing = vec2(9., 9.);
        s.spacing.button_padding = vec2(10., 7.);
        s.visuals.override_text_color = Some(Color32::from_gray(241));
        s.visuals.panel_fill = BG;
        s.visuals.window_fill = CARD;
        s.visuals.extreme_bg_color = BG;
        s.visuals.widgets.inactive.bg_fill = LINE;
        s.visuals.widgets.inactive.weak_bg_fill = LINE;
        s.visuals.widgets.hovered.weak_bg_fill = SEL;
        s.visuals.selection.bg_fill = Color32::from_rgb(51, 80, 112);
        for state in [
            &mut s.visuals.widgets.inactive,
            &mut s.visuals.widgets.hovered,
            &mut s.visuals.widgets.active,
        ] {
            state.corner_radius = CornerRadius::same(7);
            state.bg_stroke = Stroke::NONE;
        }
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, LINE);
    });
}
fn tool(ui: &mut Ui, c: Icon, help: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.), Sense::click());
    let hover = response.hovered();
    if hover {
        ui.painter()
            .rect_filled(rect, 9, Color32::from_white_alpha(22));
    }
    c.draw(
        ui.painter(),
        rect.center(),
        17.,
        if hover { Color32::WHITE } else { MUTED },
    );
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(help)
        .clicked()
}
fn card(color: Color32, r: u8, m: i8) -> Frame {
    Frame::new().fill(color).corner_radius(r).inner_margin(m)
}
fn line(ui: &mut Ui, c: Icon, label: &str, active: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 33.), Sense::click());
    if active || response.hovered() {
        ui.painter()
            .rect_filled(rect, 10, if active { SEL } else { CARD });
    }
    let mut x = rect.left() + 8.;
    if c != Icon::None {
        c.draw(
            ui.painter(),
            pos2(x + 10., rect.center().y),
            17.,
            if active || response.hovered() {
                Color32::from_rgb(154, 208, 255)
            } else {
                MUTED
            },
        );
        x += 25.;
    }
    let r = Rect::from_min_max(pos2(x, rect.top()), rect.max - vec2(9., 0.));
    clipped_title(ui, r, label, Color32::from_gray(230));
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
        .clicked()
}
fn clipped_title(ui: &Ui, rect: Rect, text: &str, color: Color32) {
    let mut job = egui::text::LayoutJob::simple(
        text.into(),
        FontId::proportional(14.),
        color,
        rect.width().max(1.),
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(
            rect.left_center() - vec2(0., galley.size().y * 0.5),
            galley,
            color,
        );
}
fn compact(ui: &mut Ui) {
    for style in [TextStyle::Body, TextStyle::Button] {
        ui.style_mut()
            .text_styles
            .insert(style, FontId::proportional(14.));
    }
    ui.spacing_mut().item_spacing = vec2(6., 5.);
    ui.spacing_mut().button_padding = vec2(7., 4.);
    ui.spacing_mut().interact_size.y = 23.;
}
fn short(s: &str, n: usize) -> String {
    if let Some((end, _)) = s.char_indices().nth(n) {
        format!("{}…", &s[..end])
    } else {
        s.into()
    }
}
impl Pet {
    fn accessories(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        let before = (self.data.animation.hat, self.data.animation.corner);
        CentralPanel::default()
            .frame(Frame::NONE.fill(SIDE).corner_radius(15).inner_margin(10))
            .show_inside(root, |ui| {
                compact(ui);
                ui.spacing_mut().button_padding = vec2(8., 3.);
                ui.spacing_mut().item_spacing = vec2(6., 4.);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Acessórios da Fox").size(16.).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("  ×  ").on_hover_text("Fechar").clicked()
                            || ctx.input(|i| i.key_pressed(Key::Escape))
                        {
                            self.wardrobe = false;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(90., 86.), Sense::hover());
                    self.fox.draw(ui, rect.center(), 86., 24);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            for (i, name) in ["Sem gorro", "Pompom", "Tricô"].iter().enumerate() {
                                ui.selectable_value(&mut self.data.animation.hat, i as u8, *name);
                            }
                        });
                        ui.add_space(3.);
                        ui.colored_label(PEACH, "Galho de descanso");
                        ui.horizontal(|ui| {
                            for (i, name) in ["Retirar", "↖", "↗", "↙", "↘"].iter().enumerate()
                            {
                                ui.selectable_value(
                                    &mut self.data.animation.corner,
                                    i as u8,
                                    *name,
                                )
                                .on_hover_text(
                                    [
                                        "Sem galho",
                                        "Superior esquerdo",
                                        "Superior direito",
                                        "Inferior esquerdo",
                                        "Inferior direito",
                                    ][i],
                                );
                            }
                        });
                    });
                });
                ui.label(
                    RichText::new("Feche e arraste a Fox até o galho para dormir.")
                        .size(13.)
                        .color(MUTED),
                );
            });
        if before != (self.data.animation.hat, self.data.animation.corner) {
            if before.1 != self.data.animation.corner {
                if self.perched {
                    self.fox.wake(&self.data.animation);
                }
                self.perched = false;
            }
            self.fox.dress(&ctx, self.data.animation.hat);
            self.save();
            ctx.request_repaint();
        }
    }
    pub fn mini(&mut self, root: &mut Ui) {
        let ctx = &root.ctx().clone();
        if self.wardrobe {
            self.accessories(root);
            return;
        }
        CentralPanel::default()
            .frame(Frame::NONE)
            .show_inside(root, |ui| {
                let c = pos2(ui.max_rect().right() - 74., 83.);
                let r = ui
                    .interact(
                        Rect::from_center_size(c + self.fox.offset, Vec2::splat(134.)),
                        Id::new("fox"),
                        Sense::click_and_drag(),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand);
                if r.drag_started_by(PointerButton::Primary) {
                    self.wake_on_drop = self.perched || self.fox.sleeping();
                    self.fox.reset();
                    self.perched = false;
                    self.pending_click = None;
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag)
                } else if r.clicked() || r.secondary_clicked() {
                    let right = r.secondary_clicked();
                    let now = Instant::now();
                    if self
                        .pending_click
                        .take()
                        .is_some_and(|(at, act)| now <= at && act.is_some() == right)
                    {
                        if right {
                            self.wardrobe = true;
                            ctx.request_repaint();
                        } else {
                            self.expand(ctx, true);
                        }
                    } else {
                        let act = if right {
                            Some(
                                self.fox
                                    .interaction(
                                        r.interact_pointer_pos().unwrap_or(c) - c - self.fox.offset,
                                        ctx.pixels_per_point(),
                                    )
                                    .unwrap_or(Act::Sleep),
                            )
                        } else {
                            None
                        };
                        self.pending_click = Some((now + Duration::from_millis(360), act));
                    }
                }
                if let Some((at, act)) = self.pending_click {
                    if Instant::now() >= at {
                        self.pending_click = None;
                        match act {
                            None => self.record(ctx),
                            Some(_) if self.perched => {}
                            Some(_) if self.fox.sleeping() => self.fox.wake(&self.data.animation),
                            Some(a) if self.data.animation.enabled(a) => {
                                self.fox.react(a);
                                if a == Act::Pet
                                    && self.data.profile.enabled
                                    && !self.data.daily.companion
                                    && self.alert.is_none()
                                    && self.status().is_empty()
                                    && !self.data.profile.ritual.trim().is_empty()
                                {
                                    self.notify(self.data.profile.ritual.clone());
                                    self.until = Instant::now() + Duration::from_secs(4);
                                }
                            }
                            _ => {}
                        }
                    } else {
                        ctx.request_repaint_after(at.saturating_duration_since(Instant::now()));
                    }
                }
                let busy = self.mic.is_some()
                    || self.alert.is_some()
                    || self.data.chats[self.data.current].working.is_some();
                let quiet = self.data.daily.companion
                    || !self.status().is_empty()
                    || r.hovered()
                    || r.is_pointer_button_down_on();
                if self.perched && !busy {
                    self.fox.nap(ui, c, &self.data.animation);
                } else if let Some(deadline) =
                    self.fox
                        .mini(ui, c, &self.data.animation, busy, quiet || self.perched)
                {
                    self.data.animation.next_walk_ms = deadline;
                    self.save();
                }
                self.bubble(ui, c);
            });
    }
    fn folder(&mut self) {
        if let Some(p) = rfd::FileDialog::new().pick_folder() {
            if !self.data.folders.contains(&p) {
                self.data.folders.push(p.clone())
            }
            self.new_chat(Some(p));
        }
    }
    fn window_controls(&mut self, ui: &mut Ui, ctx: &Context) {
        if tool(ui, Icon::Close, "Sair da Sara") {
            match self.save_session() {
                Ok(()) => self.exit_requested = true,
                Err(e) => self.notify(format!("Erro ao salvar • {e}")),
            }
        }
        if tool(ui, Icon::Minimize, "Voltar ao pet • Esc") {
            self.expand(ctx, false);
        }
    }
    fn sidebar(&mut self, ui: &mut Ui) {
        compact(ui);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(36., 37.), Sense::hover());
            self.fox.draw(ui, rect.center(), 32., 0);
            ui.label(RichText::new("Sara").strong().size(21.));
        });
        ui.add_space(12.);
        if line(ui, Icon::Compose, "Nova sessão", false) {
            self.new_chat(None)
        }
        if line(ui, Icon::History, "Histórico", self.page == Page::History) {
            self.page = Page::History
        }
        if line(ui, Icon::Tasks, "Minhas tarefas", self.page == Page::Tasks) {
            self.page = Page::Tasks
        }
        if line(ui, Icon::Calendar, "Dia a dia", self.page == Page::Daily) {
            self.page = Page::Daily;
        }
        ui.add_space(14.);
        ui.horizontal(|ui| {
            ui.add_space(5.);
            ui.colored_label(MUTED, "Projetos");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if tool(ui, Icon::Plus, "Adicionar pasta") {
                    self.folder()
                }
            });
        });
        let h = (ui.available_height() - 54.).max(30.);
        ScrollArea::vertical()
            .id_salt("side")
            .max_height(h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.data.folders.is_empty() && line(ui, Icon::Folder, "Escolher pasta", false) {
                    self.folder()
                }
                for idx in 0..self.data.folders.len() {
                    let p = &self.data.folders[idx];
                    if line(
                        ui,
                        Icon::Folder,
                        &p.file_name().unwrap_or(p.as_os_str()).to_string_lossy(),
                        self.data.chats[self.data.current].folder.as_ref() == Some(p),
                    ) {
                        if let Some(i) = self
                            .data
                            .chats
                            .iter()
                            .rposition(|c| c.folder.as_ref() == Some(p))
                        {
                            self.chat(i)
                        } else {
                            self.new_chat(Some(p.clone()))
                        }
                    }
                }
                ui.add_space(14.);
                ui.horizontal(|ui| {
                    ui.add_space(6.);
                    ui.colored_label(MUTED, "Recentes");
                });
                self.history(ui, true);
            });
        ui.separator();
        if line(
            ui,
            Icon::Settings,
            "Configurações",
            self.page == Page::Settings,
        ) {
            self.page = Page::Settings
        }
    }
    fn history(&mut self, ui: &mut Ui, mini: bool) {
        let mut count = 0;
        let q = self.history_search.to_lowercase();
        for i in (0..self.data.chats.len()).rev() {
            let chat = &self.data.chats[i];
            if chat.messages.is_empty() && chat.draft.is_empty() {
                continue;
            }
            if !mini && !q.is_empty() {
                if !chat.draft.to_lowercase().contains(&q)
                    && !chat
                        .messages
                        .iter()
                        .any(|m| m.text.to_lowercase().contains(&q))
                {
                    continue;
                }
            }
            count += 1;
            if line(
                ui,
                if mini { Icon::None } else { Icon::Chat },
                if chat.messages.is_empty() {
                    &chat.draft
                } else {
                    chat.title()
                },
                self.page == Page::Chat && i == self.data.current,
            ) {
                self.chat(i)
            }
            if mini && count >= 10 {
                break;
            }
        }
        if count == 0 {
            ui.colored_label(MUTED, "  Nenhuma conversa ainda");
        }
    }
    fn session_tabs(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let tab_width = (width * 0.24).clamp(145., 232.).min((width - 45.).max(60.));
        let strip = (width - 41.).min(self.data.tabs.len() as f32 * (tab_width + 5.));
        let mut activate = None;
        let mut close = None;
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(vec2(strip, 30.), Layout::top_down(Align::Min), |ui| {
                ScrollArea::horizontal()
                    .id_salt("sessions")
                    .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (pos, &id) in self.data.tabs.iter().enumerate() {
                                let active = self.page == Page::Chat && id == self.data.current;
                                let (rect, _) =
                                    ui.allocate_exact_size(vec2(tab_width, 30.), Sense::hover());
                                let end = Rect::from_center_size(
                                    rect.right_center() - vec2(16., 0.),
                                    Vec2::splat(22.),
                                );
                                let hit = ui.interact(
                                    Rect::from_min_max(rect.min, rect.max - vec2(30., 0.)),
                                    Id::new(("tab", id)),
                                    Sense::click(),
                                );
                                let x = ui.interact(end, Id::new(("close", id)), Sense::click());
                                if active || hit.hovered() || x.hovered() {
                                    ui.painter().rect_filled(
                                        rect,
                                        8,
                                        if active { CARD } else { SIDE },
                                    );
                                }
                                let color = if active { Color32::WHITE } else { MUTED };
                                Icon::Compose.draw(
                                    ui.painter(),
                                    rect.left_center() + vec2(17., 0.),
                                    17.,
                                    color,
                                );
                                let title = self.data.chats[id].title();
                                clipped_title(ui, rect.shrink2(vec2(29., 0.)), title, color);
                                if x.hovered() {
                                    ui.painter().rect_filled(end, 6, LINE);
                                }
                                ui.painter().text(
                                    end.center(),
                                    Align2::CENTER_CENTER,
                                    "×",
                                    FontId::proportional(20.),
                                    MUTED,
                                );
                                if hit
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text(title)
                                    .clicked()
                                {
                                    activate = Some(id);
                                }
                                if x.on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text("Fechar sessão")
                                    .clicked()
                                {
                                    close = Some(pos);
                                }
                                if active && self.reveal_tab {
                                    ui.scroll_to_rect(rect, None);
                                    self.reveal_tab = false;
                                }
                            }
                        });
                    });
            });
            if tool(ui, Icon::Plus, "Nova sessão • Ctrl+T") {
                self.new_chat(self.data.chats[self.data.current].folder.clone());
            }
        });
        if let Some(id) = activate {
            self.chat(id);
        }
        if let Some(pos) = close {
            self.close_tab(pos);
        }
    }
    fn small_chat(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(BG)
                    .corner_radius(18)
                    .stroke(Stroke::new(1_f32, Color32::from_gray(68)))
                    .inner_margin(12),
            )
            .show_inside(root, |ui| {
                compact(ui);
                ui.horizontal(|ui| {
                    let (avatar, _) = ui.allocate_exact_size(Vec2::splat(34.), Sense::hover());
                    self.fox.draw(ui, avatar.center(), 34., 0);
                    let (handle, drag) = ui.allocate_exact_size(
                        vec2((ui.available_width() - 194.).max(50.), 34.),
                        Sense::drag(),
                    );
                    ui.painter().text(
                        handle.left_center(),
                        Align2::LEFT_CENTER,
                        "Sara",
                        FontId::proportional(18.),
                        PEACH,
                    );
                    if drag.on_hover_cursor(CursorIcon::Grab).drag_started() {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if tool(ui, Icon::Minimize, "Voltar ao pet • Esc") {
                            self.expand(&ctx, false);
                        }
                        if tool(ui, Icon::Settings, "Configurações") {
                            self.page = Page::Settings;
                            ctx.request_repaint();
                        }
                        if ui
                            .button("Ampliar")
                            .on_hover_text("Abrir a janela completa")
                            .clicked()
                        {
                            self.resize_chat(&ctx, false);
                        }
                        if tool(ui, Icon::Plus, "Nova conversa") {
                            self.new_chat(None);
                        }
                    });
                });
                ui.separator();
                self.conversation(ui, &ctx);
            });
    }
    pub fn desktop(&mut self, root: &mut Ui) {
        let ctx = &root.ctx().clone();
        if self.page == Page::Settings {
            self.settings(root);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::T)) {
            self.new_chat(self.data.chats[self.data.current].folder.clone());
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::W))
            && let Some(pos) = self
                .data
                .tabs
                .iter()
                .position(|&id| id == self.data.current)
        {
            self.close_tab(pos);
        }
        if self.compact_chat {
            self.small_chat(root);
            return;
        }
        if self.sidebar {
            Panel::left("menu")
                .exact_size(224.)
                .resizable(false)
                .frame(card(SIDE, 0, 10))
                .show_inside(root, |ui| self.sidebar(ui));
        }
        Panel::top("header")
            .frame(card(Color32::from_gray(10), 0, 6))
            .show_inside(root, |ui| {
                compact(ui);
                ui.spacing_mut().item_spacing.x = 5.;
                ui.horizontal(|ui| {
                    if tool(ui, Icon::Sidebar, "Menu") {
                        self.sidebar = !self.sidebar;
                    }
                    if tool(ui, Icon::History, "Histórico e pesquisa") {
                        self.page = Page::History;
                    }
                    if tool(ui, Icon::Tasks, "Tarefas e lembretes") {
                        self.page = Page::Tasks;
                    }
                    if tool(ui, Icon::Calendar, "Dia a dia • Foco, notas e hábitos") {
                        self.page = Page::Daily;
                    }
                    let show_avatar = self.page != Page::Chat
                        || !self.data.chats[self.data.current].messages.is_empty();
                    let width =
                        (ui.available_width() - if show_avatar { 224. } else { 185. }).max(90.);
                    ui.allocate_ui_with_layout(
                        vec2(width, 30.),
                        Layout::top_down(Align::Min),
                        |ui| self.session_tabs(ui),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        self.window_controls(ui, ctx);
                        if tool(ui, Icon::Settings, "Configurações") {
                            self.page = Page::Settings;
                        }
                        if self.page == Page::Chat && ui.button("Compacto").clicked() {
                            self.resize_chat(ctx, true);
                        }
                        if show_avatar {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(30.), Sense::hover());
                            self.fox.draw(ui, rect.center(), 30., 0);
                        }
                    });
                });
            });
        CentralPanel::default()
            .frame(Frame::NONE.fill(BG).inner_margin(16))
            .show_inside(root, |ui| {
                let available = ui.available_rect_before_wrap();
                let bounds = Rect::from_center_size(
                    available.center(),
                    vec2(
                        if self.page == Page::Chat {
                            (available.width() * 0.76)
                                .clamp(720., 960.)
                                .min(available.width())
                        } else {
                            available.width().min(900.)
                        },
                        available.height(),
                    ),
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(bounds)
                        .layout(Layout::top_down(Align::Min)),
                    |ui| match self.page {
                        Page::Chat => self.conversation(ui, ctx),
                        Page::Settings => ctx.request_repaint(),
                        Page::History => {
                            ui.heading("Histórico de sessões");
                            ui.add(
                                TextEdit::singleline(&mut self.history_search)
                                    .hint_text("Pesquisar nas conversas")
                                    .desired_width(f32::INFINITY)
                                    .margin(12),
                            );
                            ScrollArea::vertical().show(ui, |ui| self.history(ui, false));
                        }
                        Page::Tasks => self.tasks(ui),
                        Page::Daily => self.daily_panel(ui, ctx),
                    },
                );
            });
    }
    fn conversation(&mut self, ui: &mut Ui, ctx: &Context) {
        compact(ui);
        let id = self.data.current;
        let chat = &self.data.chats[id];
        let empty = chat.messages.is_empty();
        let height = ui.available_height();
        let h = (height
            - if chat.attachment.is_some() {
                157.
            } else {
                123.
            })
        .max(60.);
        let h = if empty && !self.compact_chat {
            h.min(height * 0.47)
        } else {
            h
        };
        let mut area = ScrollArea::vertical()
            .id_salt(("conversation", self.data.current))
            .auto_shrink([false, false])
            .max_height(h)
            .stick_to_bottom(true);
        if self.scroll {
            area = area.vertical_scroll_offset(1_000_000.);
            self.scroll = false
        }
        area.show(ui, |ui| {
            if empty {
                let rect = ui.max_rect();
                let center = pos2(rect.center().x, rect.top() + h - (h * 0.5).min(76.));
                let can_pet = self.data.animation.enabled(Act::Pet) && !self.data.daily.companion;
                if can_pet
                    && ui
                        .interact(
                            Rect::from_center_size(center, Vec2::splat(94.)),
                            ui.id().with("carinho"),
                            Sense::click(),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text("Fazer cafuné")
                        .clicked()
                {
                    self.cuddle = Some(Instant::now());
                }
                let elapsed = self
                    .cuddle
                    .map_or(u64::MAX, |v| v.elapsed().as_millis() as u64);
                let petting = can_pet && elapsed < Act::Pet.length();
                if petting {
                    let pose = Act::Pet.pose(elapsed);
                    self.fox.paint(ui, center, 100., pose);
                    ctx.request_repaint_after(Duration::from_millis(pose.delay));
                } else {
                    self.fox.draw(ui, center, 100., 0);
                }
                let p = &self.data.profile;
                if p.enabled && h > 140. {
                    let caption = if petting && !p.ritual.trim().is_empty() {
                        short(&p.ritual, 42)
                    } else if !p.nickname.trim().is_empty() {
                        format!("Oi, {}!", short(p.nickname.trim(), 24))
                    } else {
                        String::new()
                    };
                    if !caption.is_empty() {
                        ui.painter().text(
                            center + vec2(0., 54.),
                            Align2::CENTER_TOP,
                            caption,
                            FontId::proportional(14.),
                            PEACH,
                        );
                    }
                }
            }
            for m in &chat.messages {
                if m.mine {
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        card(SEL, 12, 10).show(ui, |ui| {
                            ui.set_max_width(ui.available_width() * 0.76);
                            ui.add(Label::new(RichText::new(&m.text).size(15.)).wrap());
                        });
                    });
                } else {
                    transcript::reply(ui, &m.text);
                }
                ui.add_space(11.);
            }
            if let Some(status) = chat.working {
                ui.colored_label(PEACH, RichText::new(status).strong());
            }
        });
        card(CARD, 12, 8)
            .stroke(Stroke::new(1_f32, Color32::from_gray(58)))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if let Some(a) = &self.data.chats[id].attachment {
                    let name = short(&a.file_name().unwrap_or_default().to_string_lossy(), 44);
                    if ui.button(format!("{name}   ×")).clicked() {
                        self.data.chats[id].attachment = None
                    }
                }
                let ready = self.mic.is_none() && self.data.chats[id].working.is_none();
                let enter = ready
                    && ui.memory(|m| m.has_focus(Id::new(("draft", id))))
                    && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
                ScrollArea::vertical()
                    .id_salt("edit")
                    .min_scrolled_height(23.)
                    .max_height(25.)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            TextEdit::multiline(&mut self.data.chats[id].draft)
                                .id(Id::new(("draft", id)))
                                .hint_text("Pergunte qualquer coisa")
                                .frame(Frame::NONE)
                                .desired_width(f32::INFINITY)
                                .desired_rows(1),
                        );
                    });
                ui.horizontal(|ui| {
                    if tool(ui, Icon::Plus, "Anexar texto") {
                        self.data.chats[id].attachment = rfd::FileDialog::new()
                            .add_filter("Texto", &["txt", "md", "rs", "json", "csv", "toml"])
                            .pick_file();
                    }
                    if ui.available_width() > 360.
                        && tool(
                            ui,
                            Icon::Search,
                            "Pesquisar na internet • use também “pesquise…”",
                        )
                    {
                        let draft = &mut self.data.chats[id].draft;
                        if !draft.to_lowercase().starts_with("pesquise ") {
                            draft.insert_str(0, "Pesquise ");
                        }
                        ctx.memory_mut(|m| m.request_focus(Id::new(("draft", id))));
                    }
                    let small = ui.available_width() < 595.;
                    self.model_picker(ui, small);
                    if ui.available_width() > 265.
                        && ui
                            .add(
                                Button::new(
                                    RichText::new(if small {
                                        "Acesso"
                                    } else {
                                        MODES[self.data.approval]
                                    })
                                    .color(MUTED),
                                )
                                .frame(false),
                            )
                            .clicked()
                    {
                        self.page = Page::Settings;
                        self.section = 2
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (rect, button) = ui.allocate_exact_size(
                            Vec2::splat(28.),
                            if ready {
                                Sense::click()
                            } else {
                                Sense::hover()
                            },
                        );
                        let color = if !ready
                            || self.data.chats[id].draft.trim().is_empty()
                                && self.data.chats[id].attachment.is_none()
                        {
                            Color32::from_gray(69)
                        } else if button.hovered() {
                            Color32::from_rgb(74, 142, 255)
                        } else {
                            BLUE
                        };
                        ui.painter().rect_filled(rect, 7, color);
                        Icon::Send.draw(
                            ui.painter(),
                            rect.center(),
                            18.,
                            if ready { Color32::WHITE } else { MUTED },
                        );
                        let send = button
                            .on_hover_cursor(if ready {
                                CursorIcon::PointingHand
                            } else {
                                CursorIcon::Default
                            })
                            .on_hover_text("Enviar")
                            .clicked();
                        if (send || enter) && ready {
                            self.submit(ctx)
                        }
                        if tool(
                            ui,
                            if self.mic.is_some() {
                                Icon::Stop
                            } else {
                                Icon::Mic
                            },
                            "Gravar ou transcrever",
                        ) {
                            self.record(ctx)
                        }
                    });
                });
            });
        ui.horizontal(|ui| {
            ui.add_enabled_ui(
                self.mic.is_none() && self.data.chats[id].working.is_none(),
                |ui| self.talk_menu(ui, id),
            );
            let (icon, _) = ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
            Icon::Folder.draw(ui.painter(), icon.center(), 18., MUTED);
            let folder = self.data.chats[id].folder.as_deref();
            let name = folder
                .and_then(|p| p.file_name())
                .and_then(|v| v.to_str())
                .unwrap_or("Escolher pasta");
            let path = folder.map(|p| p.display().to_string()).unwrap_or_default();
            if ui
                .add(Button::new(RichText::new(short(name, 22)).color(MUTED)).frame(false))
                .clicked()
            {
                self.folder();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let text = if self.status().is_empty() {
                    &path
                } else {
                    self.status()
                };
                ui.add(Label::new(RichText::new(text).size(15.).color(MUTED)).truncate())
                    .on_hover_text(text);
            });
        });
        if empty
            && !self.compact_chat
            && height > 400.
            && self.mic.is_none()
            && self.data.chats[id].working.is_none()
        {
            ui.add_space(8.);
            ui.horizontal_wrapped(|ui| {
                for scene in crate::app::dialogue::SCENES {
                    if ui
                        .button(RichText::new(scene.label()).color(PEACH))
                        .clicked()
                    {
                        self.talk_control(id, crate::app::dialogue::Control::Start(scene));
                    }
                }
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn render(ctx: &Context, app: &mut Pet, size: Vec2, events: Vec<egui::Event>) -> FullOutput {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        };
        ctx.run_ui(input, |ui| app.desktop(ui))
    }

    fn click(ctx: &Context, app: &mut Pet, pos: Pos2) {
        for pressed in [true, false] {
            render(
                ctx,
                app,
                vec2(1280., 720.),
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
    }
    #[test]
    fn picker_filter_and_close() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.data.providers[app.data.active]
            .enabled
            .push("qwen3:8b".into());
        let size = vec2(1280., 720.);
        for _ in 0..3 {
            render(&ctx, &mut app, size, vec![]);
        }
        let point = |key| ctx.data(|d| d.get_temp::<Pos2>(key)).unwrap();
        click(&ctx, &mut app, point(Id::new(("trigger", "model"))));
        for _ in 0..12 {
            render(&ctx, &mut app, size, vec![]);
        }
        assert_eq!(
            ctx.data(|d| d.get_temp::<String>(Id::new("picker-active")))
                .as_deref(),
            Some("model")
        );
        render(&ctx, &mut app, size, vec![egui::Event::Text("qwen".into())]);
        for _ in 0..3 {
            render(&ctx, &mut app, size, vec![]);
        }
        assert_eq!(
            ctx.data(|d| d.get_temp::<String>(Id::new("model-query")))
                .as_deref(),
            Some("qwen")
        );
        click(&ctx, &mut app, point(Id::new(("item", "qwen3:8b"))));
        assert_eq!(app.data.model, "qwen3:8b");
        assert!(
            ctx.data(|d| d.get_temp::<String>(Id::new("picker-active")))
                .is_none()
        );
        for _ in 0..12 {
            render(&ctx, &mut app, size, vec![]);
        }
    }
    #[test]
    fn render_icon_previews() {
        use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
        use std::io::Write;
        let (w, h) = (1280usize, 720usize);
        for (name, page) in [
            ("chat", Page::Chat),
            ("perfil-sara", Page::Settings),
            ("grafo3d", Page::Settings),
            ("acolhimento", Page::Chat),
            ("modelos", Page::Chat),
            ("lista", Page::Settings),
            ("compacto", Page::Chat),
            ("conversa", Page::Chat),
            ("voz", Page::Settings),
            ("agenda", Page::Tasks),
            ("dia", Page::Daily),
            ("foco", Page::Daily),
            ("notas", Page::Daily),
            ("habitos", Page::Daily),
            ("preferencias", Page::Settings),
            ("raposa", Page::Settings),
            ("balao", Page::Chat),
        ] {
            let ctx = Context::default();
            let mut app = Pet::new(&ctx, Data::default());
            app.page = page;
            app.compact_chat = name == "compacto";
            let (w, h) = if app.compact_chat { (442, 488) } else { (w, h) };
            if app.compact_chat {
                app.data.chats[0].messages.push(Message {
                    mine: true,
                    text: "Sara, vamos organizar meu dia?".into(),
                });
                app.data.chats[0].messages.push(Message {
                    mine: false,
                    text: "Vamos! Qual é a primeira coisa que você quer resolver hoje?".into(),
                });
            }
            if name == "modelos" {
                let p = &mut app.data.providers[app.data.active];
                p.enabled = vec!["llama3.2".into(), "qwen3:8b".into(), "mistral:7b".into()];
                app.data.model = p.enabled[0].clone();
                app.data.detail = Some(1);
                app.data
                    .recent_models
                    .push((p.name.clone(), p.enabled[1].clone()));
                ctx.data_mut(|d| d.insert_temp(Id::new("picker-active"), "model".to_string()));
            }
            if name == "lista" {
                app.section = 6;
                ctx.data_mut(|d| d.insert_temp(Id::new("picker-active"), "Frequência".to_string()));
            }
            if name == "chat" {
                app.data.chats.push(Chat::default());
                app.data.tabs.push(1);
                app.data.current = 1;
            }
            if name == "conversa" {
                app.sidebar = true;
                let messages = &mut app.data.chats[0].messages;
                messages.push(Message {
                    mine: true,
                    text: "Você pode criar um lembrete para amanhã às nove horas para beber água?"
                        .into(),
                });
                messages.push(Message {
                    mine: false,
                    text: "Lembrete criado • Amanhã às 09:00 • Beber água".into(),
                });
            }
            if name == "conversa" {
                app.data.chats[0].messages.push(Message{mine:false,text:"## Agenda de amanhã\n- **09:00** · Beber água\n- **10:30** · Reunião de equipe\n\nVocê pode alterar os horários em `Minhas tarefas`.".into()});
            }
            if name == "agenda" {
                app.planner.preview();
                for sample in [
                    "Crie uma tarefa de organizar arquivos",
                    "Me lembre de ligar para Ana toda semana às nove",
                ] {
                    app.data
                        .tasks
                        .push(agenda::parse(sample, agenda::now()).unwrap().unwrap())
                }
            }
            if matches!(name, "perfil-sara" | "acolhimento") {
                app.data.profile.enabled = true;
                app.data.profile.nickname = "Lia".into();
                app.data.profile.ritual = "Uma coisa de cada vez".into();
            }
            app.section = match name {
                "grafo3d" => {
                    app.graph_open = true;
                    let p = &mut app.data.profile;
                    p.enabled = true;
                    for t in [
                        "Fotografia",
                        "Viagem",
                        "Exposição",
                        "Lisboa",
                        "Inglês",
                        "Roteiro",
                        "Violão",
                        "Canto",
                        "Jazz",
                        "Show de sábado",
                        "Caminhadas",
                        "Parque",
                        "Livro de receitas",
                        "Café",
                        "Culinária",
                        "Família",
                        "Curso de Rust",
                        "Projeto Sara",
                        "Jogos",
                        "Clube de leitura",
                        "Poesia",
                        "Biblioteca",
                        "Aprender piano",
                        "Bicicleta",
                    ] {
                        p.remember(t);
                    }
                    for (a, b) in [
                        (0, 1),
                        (0, 2),
                        (1, 3),
                        (3, 4),
                        (1, 5),
                        (3, 5),
                        (6, 7),
                        (7, 8),
                        (6, 8),
                        (8, 9),
                        (8, 22),
                        (10, 11),
                        (10, 23),
                        (11, 23),
                        (12, 13),
                        (12, 14),
                        (14, 15),
                        (13, 15),
                        (16, 17),
                        (16, 18),
                        (19, 20),
                        (20, 21),
                        (19, 21),
                        (13, 19),
                        (2, 3),
                    ] {
                        p.toggle_link(a, b);
                    }
                    7
                }
                "perfil-sara" => {
                    for t in ["Fotografia", "Viagem", "Exposição"] {
                        app.data.profile.remember(t);
                    }
                    app.data.profile.toggle_link(0, 2);
                    7
                }
                "preferencias" => 5,
                "raposa" | "lista" => 6,
                _ => 3,
            };
            if app.page == Page::Daily {
                app.dashboard.tab = match name {
                    "foco" => 1,
                    "notas" => 2,
                    "habitos" => 3,
                    _ => 0,
                };
                for phrase in [
                    "Crie um hábito de caminhar às oito horas",
                    "Anote comprar café na categoria Mercado",
                    "Inicie um Pomodoro",
                    "Agende um compromisso com Ana amanhã às 15h",
                    "Crie uma tarefa de revisar relatório com prioridade alta",
                ] {
                    commands::run(&mut app.data, phrase, agenda::now());
                }
            }
            let mut pixels = vec![[0u8; 4]; w * h];
            let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false);
            for _ in 0..3 {
                let out = if name == "balao" {
                    app.notify("Está na hora de regar as plantas!");
                    ctx.run_ui(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, MINI.into())),
                            ..Default::default()
                        },
                        |ui| app.mini(ui),
                    )
                } else {
                    render(&ctx, &mut app, vec2(w as f32, h as f32), vec![])
                };
                let shapes = ctx.tessellate(out.shapes, out.pixels_per_point);
                pixels.fill([0; 4]);
                renderer.render(
                    &mut BufferMutRef::new(&mut pixels, w, h),
                    &shapes,
                    &out.textures_delta,
                    out.pixels_per_point,
                );
            }
            assert!(
                pixels.iter().filter(|c| c[2] > 125).count() > 500,
                "Sem contraste em {name}"
            );
            assert!(
                pixels.iter().any(|c| c[2] > 220),
                "Sem texto claro em {name}"
            );
            if app.compact_chat {
                assert_eq!(pixels[0][3], 0);
                assert_eq!(pixels[w * h / 2 + w / 2][3], 255);
            } else if name != "balao" {
                assert!(
                    pixels.iter().all(|px| px[3] == 255),
                    "Transparência em {name}"
                );
                let bottom = &pixels[(h - 1) * w..];
                assert_eq!(bottom[w - 1], bottom[w / 2], "Moldura em {name}");
            }
            std::fs::create_dir_all("target/previews").unwrap();
            let mut f = std::fs::File::create(format!("target/previews/{name}.bmp")).unwrap();
            f.write_all(b"BM").unwrap();
            for v in [
                (54 + 4 * w * h) as i32,
                0,
                54,
                40,
                w as i32,
                -(h as i32),
                0x200001,
                0,
                0,
                0,
                0,
                0,
                0,
            ] {
                f.write_all(&v.to_le_bytes()).unwrap();
            }
            f.write_all(pixels.as_flattened()).unwrap();
        }
    }
    #[test]
    fn compact_mode_keeps_draft() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.data.chats[0].draft = "meu rascunho".into();
        app.expand(&ctx, true);
        assert!(app.floating());
        for _ in 0..2 {
            render(&ctx, &mut app, vec2(442., 488.), vec![]);
        }
        let out = render(&ctx, &mut app, vec2(442., 488.), vec![]);
        for label in ["Ampliar", "Sara", "meu rascunho", "Conversa"] {
            assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==label && t.pos.y+t.galley.size().y<=488. && t.pos.x+t.galley.size().x<=442.)),"{label}");
        }
        app.resize_chat(&ctx, false);
        assert!(!app.floating());
        assert_eq!(app.data.chats[0].draft, "meu rascunho");
    }
    #[test]
    fn manual_agenda() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.page = Page::Tasks;
        app.sidebar = true;
        let size = vec2(1280., 720.);
        render(&ctx, &mut app, size, vec![]);
        click(&ctx, &mut app, pos2(607., 98.));
        click(&ctx, &mut app, pos2(465., 255.));
        click(&ctx, &mut app, pos2(811., 99.));
        click(&ctx, &mut app, pos2(734., 145.));
        render(
            &ctx,
            &mut app,
            size,
            vec![egui::Event::Text("Regar plantas".into())],
        );
        click(&ctx, &mut app, pos2(817., 192.));
        render(
            &ctx,
            &mut app,
            size,
            vec![egui::Event::Text("11:35".into())],
        );
        click(&ctx, &mut app, pos2(871., 240.));
        click(&ctx, &mut app, pos2(913., 195.));
        let t = &app.data.tasks[0];
        assert_eq!(t.repeat, agenda::Repeat::Daily);
        assert_eq!(t.title, "Regar plantas");
        assert!(t.reminder);
        assert_eq!(t.time, agenda::clock("11:35"));
        assert!(t.due().unwrap() > agenda::now());
        assert_eq!(Data::load().unwrap().tasks[0].title, t.title);
        click(&ctx, &mut app, pos2(678., 350.));
        assert!(app.data.tasks[0].done);
        click(&ctx, &mut app, pos2(1146., 360.));
        assert!(app.data.tasks.is_empty());
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn sidebar_navigation() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.sidebar = true;
        render(&ctx, &mut app, vec2(1280., 720.), vec![]);
        for (y, page) in [
            (116., Page::History),
            (154., Page::Tasks),
            (678., Page::Settings),
        ] {
            click(&ctx, &mut app, pos2(102., y));
            assert!(app.page == page, "Falha na navegação em {y}");
        }
    }
    #[test]
    fn settings_long_names_and_small_screens() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.page = Page::Settings;
        app.data.voice.device = Some("Microfone Realtek ".repeat(30));
        app.data.providers[app.data.active].models = vec!["nome-de-modelo-longo-".repeat(40)];
        for size in [
            vec2(640., 480.),
            vec2(820., 576.),
            vec2(1050., 635.),
            vec2(1280., 720.),
        ] {
            for section in [0, 1, 2, 3, 4] {
                app.section = section;
                app.expanded = Some(app.data.active);
                render(&ctx, &mut app, size, vec![]);
                let out = render(&ctx, &mut app, size, vec![]);
                let locate = |label: &str| {
                    out.shapes.iter().find_map(|s| match &s.shape {
                        Shape::Text(t) if t.galley.text() == label => Some(t.pos),
                        _ => None,
                    })
                };
                let save = locate("Salvar configurações").unwrap();
                assert!(save.y > size.y - 110. && save.y < size.y - 18.);
                if section == 3 && size.x >= 820. {
                    let x = locate("Microfone").unwrap().x;
                    for label in ["Sensibilidade", "Idioma da fala"] {
                        assert!((locate(label).unwrap().x - x).abs() < 1.);
                    }
                }
            }
        }
    }
    #[test]
    fn settings_pages() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.page = Page::Settings;
        for size in [vec2(1024., 640.), vec2(1280., 720.), vec2(1920., 1080.)] {
            for (section, expected) in [
                (0, "Instruções da Sara"),
                (7, "Meu perfil de conversa"),
                (1, "Conexões de conversa"),
                (2, "Aprovação de ações"),
                (3, "Transcrição local"),
                (4, "Modelos de conversa"),
            ] {
                app.section = section;
                render(&ctx, &mut app, size, vec![]);
                let out = render(&ctx, &mut app, size, vec![]);
                for label in ["Voltar ao aplicativo", "Salvar configurações", expected] {
                    assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.galley.text()==label && t.pos.y+t.galley.size().y<size.y && t.pos.x+t.galley.size().x<size.x)),"{label} em {size:?}");
                }
            }
        }
    }
    #[test]
    fn window_actions_save_and_exit_only_on_close() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.full = true;
        app.data.chats[0].draft = "rascunho".into();
        render(&ctx, &mut app, vec2(1280., 720.), vec![]);
        click(&ctx, &mut app, pos2(1227., 21.));
        assert!(!app.full && !app.finished());
        assert_eq!(Data::load().unwrap().chats[0].draft, "rascunho");
        app.full = true;
        app.data.chats[0].draft = "salvo ao sair".into();
        click(&ctx, &mut app, pos2(1260., 21.));
        assert!(app.finished());
        assert_eq!(Data::load().unwrap().chats[0].draft, "salvo ao sair");
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn session_lifecycle() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.data.chats[0].draft = "primeiro".into();
        render(&ctx, &mut app, vec2(1280., 720.), vec![]);
        click(&ctx, &mut app, pos2(391., 21.));
        assert_eq!(app.data.tabs, vec![0, 1]);
        app.data.chats[1].draft = "segundo".into();
        render(&ctx, &mut app, vec2(1280., 720.), vec![]);
        click(&ctx, &mut app, pos2(590., 21.));
        assert_eq!(app.data.current, 0);
        assert_eq!(app.data.chats[0].draft, "primeiro");
        app.chat(1);
        let saved = Data::load().unwrap();
        assert_eq!(saved.tabs, vec![0, 1]);
        assert_eq!(saved.chats[1].draft, "segundo");
        app.close_tab(1);
        app.close_tab(0);
        assert_eq!(app.data.tabs.len(), 1);
        assert!(app.data.chats[app.data.current].draft.is_empty());
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn connection_shortcuts() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.data.profile.enabled = true;
        app.data.profile.nickname = "Lia".into();
        let size = vec2(1280., 720.);
        render(&ctx, &mut app, size, vec![]);
        let output = render(&ctx, &mut app, size, vec![]);
        let find = |name: &str| {
            output.shapes.iter().find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == name => Some(t.pos + t.galley.size() / 2.),
                _ => None,
            })
        };
        assert!(find("Oi, Lia!").is_some());
        assert!(find("Conversa").is_some());
        let at = find("Dia difícil").unwrap();
        click(&ctx, &mut app, at);
        assert_eq!(app.data.chats[0].messages.len(), 1);
        assert!(app.data.chats[0].working.is_none());
        assert!(app.data.chats[0].dialogue.feedback.is_some());
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn composer_position() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        for size in [vec2(1280., 720.), vec2(1920., 1080.), vec2(1024., 640.)] {
            for sidebar in [true, false] {
                app.sidebar = sidebar;
                for filled in [false, true] {
                    app.data.chats[0].messages.clear();
                    if filled {
                        app.data.chats[0].messages.push(Message {
                            mine: true,
                            text: "Teste de mensagem".into(),
                        });
                    }
                    app.scroll = true;
                    render(&ctx, &mut app, size, vec![]);
                    let output = render(&ctx, &mut app, size, vec![]);
                    let y = |needle: &str| {
                        output
                            .shapes
                            .iter()
                            .find_map(|shape| match &shape.shape {
                                Shape::Text(t) if t.galley.text() == needle => Some(t.pos.y),
                                _ => None,
                            })
                            .unwrap_or_else(|| panic!("Texto não encontrado: {needle}"))
                    };
                    let edit = y("Pergunte qualquer coisa");
                    if filled {
                        assert!(edit > size.y - 210. && y("Teste de mensagem") + 40. < edit);
                    } else {
                        assert!((edit - size.y * 0.5).abs() < 70.);
                    }
                    assert!(y("Escolher pasta") < size.y - 5. || sidebar);
                }
            }
        }
    }
}

pub(super) mod fox;
