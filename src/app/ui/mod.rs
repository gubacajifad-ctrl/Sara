use super::*;
use egui::Frame;
mod bubble;
mod icons;
pub(super) mod planner;
mod settings;
use icons::Icon;
const BG: Color32 = Color32::from_rgb(23, 23, 31);
const SIDE: Color32 = Color32::from_rgb(29, 29, 38);
const CARD: Color32 = Color32::from_rgb(35, 35, 46);
const LINE: Color32 = Color32::from_rgb(59, 59, 74);
const SEL: Color32 = Color32::from_rgb(62, 55, 82);
const MUTED: Color32 = Color32::from_rgb(181, 181, 202);
const PEACH: Color32 = Color32::from_rgb(255, 218, 190);
const BLUE: Color32 = Color32::from_rgb(50, 108, 218);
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
    ctx.set_fonts(fonts);
    ctx.global_style_mut(|s| {
        for k in [TextStyle::Body, TextStyle::Button] {
            s.text_styles.insert(k, FontId::proportional(17.));
        }
        s.spacing.item_spacing = vec2(9., 9.);
        s.spacing.button_padding = vec2(10., 7.);
        s.visuals.override_text_color = Some(Color32::from_rgb(244, 244, 251));
        s.visuals.panel_fill = BG;
        s.visuals.window_fill = CARD;
        s.visuals.extreme_bg_color = BG;
        s.visuals.widgets.inactive.bg_fill = LINE;
        s.visuals.widgets.inactive.weak_bg_fill = LINE;
        s.visuals.widgets.hovered.weak_bg_fill = SEL;
        s.visuals.selection.bg_fill = SEL;
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, LINE);
    });
}
fn tool(ui: &mut Ui, c: Icon, help: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(34.), Sense::click());
    let hover = response.hovered();
    if hover {
        ui.painter()
            .rect_filled(rect, 9, Color32::from_white_alpha(22));
    }
    c.draw(
        ui.painter(),
        rect.center(),
        21.,
        if hover {
            Color32::WHITE
        } else {
            Color32::from_rgb(213, 217, 236)
        },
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
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 41.), Sense::click());
    if active || response.hovered() {
        ui.painter()
            .rect_filled(rect, 10, if active { SEL } else { CARD });
    }
    let mut x = rect.left() + 13.;
    if c != Icon::None {
        c.draw(
            ui.painter(),
            pos2(x + 10., rect.center().y),
            21.,
            if active || response.hovered() {
                Color32::from_rgb(154, 208, 255)
            } else {
                Color32::from_rgb(203, 210, 234)
            },
        );
        x += 32.;
    }
    let r = Rect::from_min_max(pos2(x, rect.top()), rect.max - vec2(9., 0.));
    ui.painter()
        .with_clip_rect(r.intersect(ui.clip_rect()))
        .text(
            r.left_center(),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(17.),
            Color32::WHITE,
        );
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
fn short(s: &str, n: usize) -> String {
    if let Some((end, _)) = s.char_indices().nth(n) {
        format!("{}…", &s[..end])
    } else {
        s.into()
    }
}
impl Pet {
    pub fn mini(&mut self, root: &mut Ui) {
        let ctx = &root.ctx().clone();
        CentralPanel::default()
            .frame(Frame::NONE)
            .show_inside(root, |ui| {
                let c = pos2(ui.max_rect().right() - 74., 83.);
                let r = ui
                    .interact(
                        Rect::from_center_size(c, Vec2::splat(134.)),
                        Id::new("fox"),
                        Sense::click_and_drag(),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand);
                let active =
                    self.alert.is_some() || self.pending.is_some() || !self.status().is_empty();
                self.fox.mini(ui, c, &r, active, self.mic.is_some());
                if r.drag_started() {
                    self.pending = None;
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag)
                }
                if r.clicked() {
                    if self.pending.is_some() {
                        self.expand(ctx, true)
                    } else {
                        self.pending = Some(Instant::now() + Duration::from_millis(355))
                    }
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
    fn sidebar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(48., 50.), Sense::hover());
            self.fox.draw(ui, rect.center(), 42., 0);
            ui.label(RichText::new("Sara").strong().size(27.));
        });
        ui.add_space(19.);
        if line(ui, Icon::Compose, "Novo chat", false) {
            self.new_chat(None)
        }
        if line(ui, Icon::History, "Histórico", self.page == Page::History) {
            self.page = Page::History
        }
        if line(ui, Icon::Tasks, "Minhas tarefas", self.page == Page::Tasks) {
            self.page = Page::Tasks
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
        let h = (ui.available_height() - 70.).max(30.);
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
        for i in (0..self.data.chats.len()).rev() {
            let chat = &self.data.chats[i];
            if chat.messages.is_empty() {
                continue;
            }
            count += 1;
            if line(
                ui,
                if mini { Icon::None } else { Icon::Chat },
                chat.title(),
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
    pub fn desktop(&mut self, root: &mut Ui) {
        let ctx = &root.ctx().clone();
        if self.page == Page::Settings {
            self.settings(root);
            return;
        }
        if self.sidebar {
            Panel::left("menu")
                .exact_size(264.)
                .resizable(false)
                .frame(card(SIDE, 0, 15).stroke(Stroke::new(1_f32, LINE)))
                .show_inside(root, |ui| self.sidebar(ui));
        }
        Panel::top("header")
            .frame(card(BG, 0, 13))
            .show_inside(root, |ui| {
                ui.horizontal(|ui| {
                    if tool(ui, Icon::Sidebar, "Menu") {
                        self.sidebar = !self.sidebar
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if tool(ui, Icon::Collapse, "Voltar à raposa • Esc") {
                            self.expand(ctx, false)
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let title = match self.page {
                                Page::Chat => self.data.chats[self.data.current].title(),
                                Page::History => "Histórico",
                                Page::Tasks => "Tarefas e lembretes",
                                Page::Settings => "Configurações",
                            };
                            ui.add(Label::new(RichText::new(title).strong().size(18.)).truncate());
                        });
                    });
                });
            });
        CentralPanel::default()
            .frame(card(BG, 0, 16))
            .show_inside(root, |ui| {
                let available = ui.available_rect_before_wrap();
                let bounds = Rect::from_center_size(
                    available.center(),
                    vec2(available.width().min(900.), available.height()),
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(bounds)
                        .layout(Layout::top_down(Align::Min)),
                    |ui| match self.page {
                        Page::Chat => self.conversation(ui, ctx),
                        Page::Settings => ctx.request_repaint(),
                        Page::History => {
                            ScrollArea::vertical().show(ui, |ui| self.history(ui, false));
                        }
                        Page::Tasks => self.tasks(ui),
                    },
                );
            });
    }
    fn conversation(&mut self, ui: &mut Ui, ctx: &Context) {
        let chat = &self.data.chats[self.data.current];
        let h = (ui.available_height()
            - if self.attachment.is_some() {
                244.
            } else {
                196.
            })
        .max(60.);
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
            if chat.messages.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space((h * 0.45 - 98.).max(0.));
                    let (rect, _) = ui.allocate_exact_size(vec2(130., 120.), Sense::hover());
                    self.fox.chat(ui, rect.center(), self.mic.is_some());
                    ui.label(RichText::new("Como posso ajudar?").size(29.).strong());
                    if let Some(folder) = &chat.folder {
                        ui.colored_label(MUTED, folder.display().to_string());
                    }
                });
            }
            for m in &chat.messages {
                if m.mine {
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        card(SEL, 16, 15).show(ui, |ui| {
                            ui.set_max_width(ui.available_width() * 0.76);
                            ui.add(Label::new(&m.text).wrap());
                        });
                    });
                } else {
                    ui.colored_label(PEACH, RichText::new("Sara").strong());
                    ui.add(Label::new(&m.text).wrap());
                }
                ui.add_space(16.);
            }
        });
        card(Color32::from_rgb(48, 49, 56), 24, 16)
            .stroke(Stroke::new(1_f32, Color32::from_gray(74)))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if let Some(a) = &self.attachment {
                    let name = short(&a.file_name().unwrap_or_default().to_string_lossy(), 44);
                    if ui.button(format!("{name}   ×")).clicked() {
                        self.attachment = None
                    }
                }
                if let Some(stop) = &self.running {
                    if stop.load(std::sync::atomic::Ordering::Relaxed) {
                        ui.label("Pausando após a chamada atual…");
                    } else if ui.button("Pausar tarefa").clicked() {
                        stop.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                } else if self.data.chats[self.data.current].goal.is_some() {
                    ui.horizontal(|ui| {
                        for (label, cmd) in [("Retomar", "/retomar"), ("Encerrar", "/encerrar")] {
                            if ui.button(label).clicked() {
                                self.send(ui.ctx(), self.data.current, cmd.into())
                            }
                        }
                    });
                }
                let ready = self.mic.is_none() && self.working.is_none();
                let enter = ready
                    && ui.memory(|m| m.has_focus(Id::new("draft")))
                    && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
                ScrollArea::vertical()
                    .id_salt("edit")
                    .max_height(48.)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            TextEdit::multiline(&mut self.draft)
                                .id(Id::new("draft"))
                                .hint_text("Peça qualquer coisa")
                                .frame(Frame::NONE)
                                .desired_width(f32::INFINITY)
                                .desired_rows(2),
                        );
                    });
                ui.horizontal(|ui| {
                    if tool(ui, Icon::Attach, "Anexar texto") {
                        self.attachment = rfd::FileDialog::new()
                            .add_filter("Texto", &["txt", "md", "rs", "json", "csv", "toml"])
                            .pick_file();
                    }
                    let small = ui.available_width() < 595.;
                    if ui
                        .add(
                            Button::new(
                                RichText::new(if small {
                                    "Acesso"
                                } else {
                                    MODES[self.data.approval]
                                })
                                .color(PEACH),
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
                            Vec2::splat(42.),
                            if ready {
                                Sense::click()
                            } else {
                                Sense::hover()
                            },
                        );
                        let color = if !ready {
                            Color32::from_rgb(58, 79, 122)
                        } else if button.hovered() {
                            Color32::from_rgb(74, 142, 255)
                        } else {
                            BLUE
                        };
                        ui.painter().circle_filled(rect.center(), 21., color);
                        Icon::Send.draw(
                            ui.painter(),
                            rect.center(),
                            24.,
                            if ready {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(174, 199, 243)
                            },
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
                        let mut choice = None;
                        ComboBox::from_id_salt("model")
                            .width(if small { 118. } else { 212. })
                            .selected_text(if self.data.model.is_empty() {
                                "Escolher modelo".to_owned()
                            } else {
                                short(&self.data.model, if small { 10 } else { 22 })
                            })
                            .show_ui(ui, |ui| {
                                for (i, p) in self
                                    .data
                                    .providers
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, p)| p.ready())
                                {
                                    ui.colored_label(PEACH, &p.name);
                                    for m in &p.enabled {
                                        if ui
                                            .selectable_label(
                                                i == self.data.active && m == &self.data.model,
                                                m,
                                            )
                                            .clicked()
                                        {
                                            choice = Some((i, m.clone()))
                                        }
                                    }
                                }
                                if ui.button("Configurar provedores").clicked() {
                                    self.page = Page::Settings;
                                    self.section = 1
                                }
                            });
                        if let Some((i, m)) = choice {
                            self.data.active = i;
                            self.data.model = m;
                            self.save()
                        }
                    });
                });
            });
        let status = if self.status().is_empty() {
            "Pronta"
        } else {
            self.status()
        };
        ui.colored_label(MUTED, RichText::new(status).size(15.));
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
    fn render_icon_previews() {
        use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
        use std::io::Write;
        let (w, h) = (1280usize, 720usize);
        for (name, page) in [
            ("chat", Page::Chat),
            ("voz", Page::Settings),
            ("agenda", Page::Tasks),
            ("balao", Page::Chat),
        ] {
            let ctx = Context::default();
            let mut app = Pet::new(&ctx, Data::default());
            app.page = page;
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
            app.section = 3;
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
            assert!(pixels.iter().filter(|c| c[2] > 200).count() > 500);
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
    fn manual_agenda() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        app.page = Page::Tasks;
        let size = vec2(1280., 720.);
        render(&ctx, &mut app, size, vec![]);
        click(&ctx, &mut app, pos2(627., 110.));
        click(&ctx, &mut app, pos2(485., 267.));
        click(&ctx, &mut app, pos2(831., 111.));
        click(&ctx, &mut app, pos2(754., 157.));
        render(
            &ctx,
            &mut app,
            size,
            vec![egui::Event::Text("Regar plantas".into())],
        );
        click(&ctx, &mut app, pos2(837., 204.));
        render(
            &ctx,
            &mut app,
            size,
            vec![egui::Event::Text("11:35".into())],
        );
        click(&ctx, &mut app, pos2(891., 252.));
        click(&ctx, &mut app, pos2(933., 207.));
        let t = &app.data.tasks[0];
        assert_eq!(t.repeat, agenda::Repeat::Daily);
        assert_eq!(t.title, "Regar plantas");
        assert!(t.reminder);
        assert_eq!(t.time, agenda::clock("11:35"));
        assert!(t.due().unwrap() > agenda::now());
        assert_eq!(Data::load().unwrap().tasks[0].title, t.title);
        click(&ctx, &mut app, pos2(698., 362.));
        assert!(app.data.tasks[0].done);
        click(&ctx, &mut app, pos2(1166., 372.));
        assert!(app.data.tasks.is_empty());
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn sidebar_navigation() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        render(&ctx, &mut app, vec2(1280., 720.), vec![]);
        for (y, page) in [
            (166., Page::History),
            (217., Page::Tasks),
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
    fn composer_at_bottom() {
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        for size in [vec2(1280., 720.), vec2(1920., 1080.), vec2(1024., 640.)] {
            for sidebar in [true, false] {
                app.sidebar = sidebar;
                for filled in [false, true] {
                    app.data.chats[0].messages.clear();
                    if filled {
                        app.data.chats[0].messages.push(Message {
                            local: false,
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
                    let edit = y("Peça qualquer coisa");
                    assert!(edit > size.y - 200. && y("Pronta") < size.y - 10.);
                    assert!(
                        y(if filled {
                            "Teste de mensagem"
                        } else {
                            "Como posso ajudar?"
                        }) + 40.
                            < edit
                    );
                }
            }
        }
    }
}

pub(super) mod fox;
