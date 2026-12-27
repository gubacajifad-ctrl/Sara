use super::*;
use crate::app::data::{Quality, chat_model};
const CANVAS: Color32 = Color32::from_gray(23);
const TILE: Color32 = Color32::from_gray(36);
const EDGE: Color32 = Color32::from_gray(52);
const DIM: Color32 = Color32::from_gray(175);
const GREEN: Color32 = Color32::from_rgb(103, 211, 146);
const PAGES: [(usize, Icon, &str, &str, &str); 5] = [
    (
        0,
        Icon::User,
        "Persona",
        "Personalize o jeito de conversar da Sara.",
        "preferências personalidade estilo detalhes exemplos",
    ),
    (
        1,
        Icon::Plug,
        "Provedores",
        "Gerencie as conexões usadas pelo chat.",
        "conexões api chave conta ollama openai nvidia gemini deepseek openrouter",
    ),
    (
        4,
        Icon::Layers,
        "Modelos",
        "Escolha os modelos que aparecem no chat.",
        "ia modelos conversa",
    ),
    (
        3,
        Icon::Mic,
        "Voz",
        "Transcreva a fala no computador com o Whisper.",
        "microfone voz áudio transcrição idioma audio transcricao velocidade sensibilidade",
    ),
    (
        2,
        Icon::Monitor,
        "Computador",
        "Controle quais ações a Sara pode executar.",
        "permissões acesso aprovação pesquisa computador",
    ),
];
fn tile() -> Frame {
    card(TILE, 12, 0)
        .inner_margin(Margin::symmetric(16, 12))
        .stroke(Stroke::new(1_f32, EDGE))
}
fn heading(ui: &mut Ui, s: &str) {
    ui.add_space(10.);
    ui.label(RichText::new(s).size(18.).strong());
    ui.add_space(2.);
}
fn nav(ui: &mut Ui, c: Icon, label: &str, on: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::click());
    if on || r.hovered() {
        ui.painter()
            .rect_filled(rect, 8, if on { Color32::from_gray(57) } else { TILE });
    }
    let color = if on || r.hovered() {
        Color32::WHITE
    } else {
        DIM
    };
    c.draw(
        ui.painter(),
        rect.left_center() + vec2(20., 0.),
        20.,
        if on {
            Color32::from_rgb(154, 208, 255)
        } else {
            color
        },
    );
    ui.painter().text(
        rect.left_center() + vec2(40., 0.),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(16.5),
        color,
    );
    r.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
fn select_width(ui: &Ui) -> f32 {
    (ui.available_width() * 0.5).clamp(178., 280.)
}
fn choose(ui: &mut Ui, title: &str, selected: &mut usize, names: &[&str]) {
    let width = select_width(ui);
    ui.horizontal_centered_row(title, width, |ui| {
        ComboBox::from_id_salt(title)
            .width(width)
            .truncate()
            .selected_text(names[*selected])
            .show_ui(ui, |ui| {
                for (i, name) in names.iter().enumerate() {
                    ui.selectable_value(selected, i, *name);
                }
            });
    });
}
trait FormRow {
    fn horizontal_centered_row(&mut self, title: &str, width: f32, control: impl FnOnce(&mut Ui));
}
impl FormRow for Ui {
    fn horizontal_centered_row(&mut self, title: &str, width: f32, control: impl FnOnce(&mut Ui)) {
        let available = self.available_width();
        if available - width < 150. {
            self.label(title);
            control(self);
        } else {
            self.allocate_ui_with_layout(
                vec2(available, 36.),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let (label, _) = ui.allocate_exact_size(
                        vec2(available - width - ui.spacing().item_spacing.x, 36.),
                        Sense::hover(),
                    );
                    ui.painter().text(
                        label.left_center(),
                        Align2::LEFT_CENTER,
                        title,
                        FontId::proportional(16.),
                        Color32::WHITE,
                    );
                    control(ui);
                },
            );
        }
    }
}
fn description(ui: &mut Ui, text: &str) {
    ui.horizontal_top(|ui| {
        ui.add_space(18.);
        ui.add(Label::new(RichText::new(text).size(15.).color(DIM)).wrap());
    });
}
impl Pet {
    pub(super) fn settings(&mut self, root: &mut Ui) {
        let ctx = &root.ctx().clone();
        CentralPanel::default()
            .frame(Frame::NONE.fill(CANVAS))
            .show_inside(root, |ui| {
                ui.visuals_mut().extreme_bg_color = CANVAS;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::from_gray(49);
                ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_gray(64);
                ui.visuals_mut().selection.bg_fill = Color32::from_gray(67);
                ui.visuals_mut().widgets.noninteractive.bg_stroke = Stroke::new(1_f32, EDGE);
                ui.spacing_mut().item_spacing = vec2(8., 6.);
                ui.spacing_mut().button_padding = vec2(12., 7.);
                ui.spacing_mut().interact_size.y = 23.;
                ui.style_mut()
                    .text_styles
                    .insert(TextStyle::Body, FontId::proportional(16.));
                ui.style_mut()
                    .text_styles
                    .insert(TextStyle::Button, FontId::proportional(16.));
                let screen = ui.max_rect();
                let narrow = screen.width() < 800.;
                let padding = (screen.width() * 0.045).clamp(16., 70.);
                let width = (screen.width() - 2. * padding).min(1220.);
                let left = screen.center().x - width / 2.;
                let top = (screen.height() * 0.045).clamp(16., 50.);
                let rail = if narrow {
                    0.
                } else {
                    (width * 0.24).clamp(206., 276.)
                };
                let gap = if narrow { 0. } else { (width * 0.06).min(78.) };
                let bounds = Rect::from_min_max(
                    pos2(left + rail + gap, top),
                    pos2(left + width, screen.bottom() - top),
                );
                let mut content = ui.new_child(
                    UiBuilder::new()
                        .id_salt("prefs_main")
                        .max_rect(bounds)
                        .layout(Layout::top_down(Align::Min)),
                );
                if narrow {
                    content.horizontal(|ui| {
                        if tool(ui, Icon::Back, "Voltar ao aplicativo") {
                            self.page = Page::Chat;
                            ctx.request_repaint()
                        }
                        ComboBox::from_id_salt("menu")
                            .selected_text(
                                PAGES
                                    .iter()
                                    .find(|p| p.0 == self.section)
                                    .unwrap_or(&PAGES[0])
                                    .2,
                            )
                            .width(170.)
                            .show_ui(ui, |ui| {
                                for (id, _, label, _, _) in PAGES {
                                    if ui.selectable_value(&mut self.section, id, label).changed()
                                        && id == 3
                                    {
                                        self.devices = audio::devices().unwrap_or_default()
                                    }
                                }
                            });
                    });
                } else {
                    let menu =
                        Rect::from_min_max(pos2(left, top), pos2(left + rail, bounds.bottom()));
                    let mut side = ui.new_child(
                        UiBuilder::new()
                            .id_salt("prefs_side")
                            .max_rect(menu)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    ScrollArea::vertical()
                        .id_salt("nav_scroll")
                        .show(&mut side, |ui| self.settings_menu(ui, ctx));
                }
                self.settings_body(&mut content, ctx);
            });
    }
    fn settings_menu(&mut self, ui: &mut Ui, ctx: &Context) {
        if nav(ui, Icon::Back, "Voltar ao aplicativo", false) {
            self.page = Page::Chat;
            self.search.clear();
            ctx.request_repaint()
        }
        ui.add_space(24.);
        card(TILE, 9, 8)
            .stroke(Stroke::new(1_f32, EDGE))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(19.), Sense::hover());
                    Icon::Search.draw(ui.painter(), rect.center(), 19., DIM);
                    let width = (ui.available_width() - 32.).max(65.);
                    ui.add(
                        TextEdit::singleline(&mut self.search)
                            .frame(Frame::NONE)
                            .hint_text("Pesquisar")
                            .desired_width(width)
                            .margin(0),
                    );
                    if !self.search.is_empty()
                        && ui
                            .add(
                                Button::new("×")
                                    .frame(false)
                                    .min_size(vec2(20., 22.))
                                    .small(),
                            )
                            .clicked()
                    {
                        self.search.clear()
                    }
                });
            });
        ui.add_space(12.);
        ui.spacing_mut().item_spacing.y = 4.;
        let query = self.search.trim().to_lowercase();
        let mut found = false;
        for (id, c, name, _, keywords) in PAGES {
            if !query.is_empty()
                && !name.to_lowercase().contains(&query)
                && !keywords.contains(&query)
            {
                continue;
            }
            found = true;
            if nav(ui, c, name, self.section == id) {
                self.section = id;
                if id == 3 {
                    self.devices = audio::devices().unwrap_or_default()
                }
            }
        }
        if !found {
            ui.colored_label(DIM, "Nenhum resultado");
        }
    }
    fn settings_body(&mut self, ui: &mut Ui, ctx: &Context) {
        let (_, _, title, subtitle, _) = PAGES
            .iter()
            .find(|p| p.0 == self.section)
            .unwrap_or(&PAGES[0]);
        ui.horizontal(|ui| {
            ui.label(RichText::new(*title).size(25.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if tool(ui, Icon::Collapse, "Voltar à raposa • Esc") {
                    self.expand(ctx, false)
                }
            });
        });
        ui.add(Label::new(RichText::new(*subtitle).color(DIM)).wrap());
        let bounds = ui.available_rect_before_wrap();
        let footer = Rect::from_min_max(pos2(bounds.left(), bounds.bottom() - 58.), bounds.max);
        let body = Rect::from_min_max(bounds.min, pos2(bounds.right(), footer.top() - 10.));
        let mut panel = ui.new_child(
            UiBuilder::new()
                .id_salt(("settings", self.section))
                .max_rect(body),
        );
        panel.set_clip_rect(body);
        ScrollArea::vertical()
            .id_salt("body")
            .auto_shrink([false, false])
            .show(&mut panel, |ui| {
                ui.set_width(ui.available_width() - 12.);
                if body.height() < 545. {
                    ui.spacing_mut().item_spacing.y = 4.;
                }
                match self.section {
                    0 => self.persona(ui),
                    1 => self.providers(ui, ctx),
                    2 => self.computer(ui),
                    3 => self.voice_options(ui),
                    _ => self.models(ui, ctx),
                }
                ui.add_space(12.);
            });
        ui.painter()
            .hline(footer.x_range(), footer.top(), Stroke::new(1_f32, EDGE));
        let mut bottom = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    footer.min + vec2(0., 10.),
                    footer.max - vec2(12., 0.),
                ))
                .layout(Layout::right_to_left(Align::Center)),
        );
        if bottom
            .add(
                Button::new(RichText::new("Salvar configurações").color(CANVAS))
                    .fill(PEACH)
                    .corner_radius(9)
                    .min_size(vec2(184., 41.)),
            )
            .clicked()
        {
            if !self.data.adapt {
                self.data.scores = [0; 2]
            }
            let p = &self.data.providers[self.data.active];
            if !p.enabled.contains(&self.data.model) {
                self.data.model = p.enabled.first().cloned().unwrap_or_default()
            }
            self.notify("Configurações salvas.");
            self.save();
        }
        bottom
            .add(Label::new(RichText::new(self.status()).size(14.).color(DIM)).truncate())
            .on_hover_text(self.status());
    }

    fn persona(&mut self, ui: &mut Ui) {
        heading(ui, "Instruções da Sara");
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(
                TextEdit::multiline(&mut self.data.persona)
                    .desired_rows(7)
                    .hint_text("Como a Sara deve responder?")
                    .desired_width(f32::INFINITY)
                    .margin(12),
            );
        });
        heading(ui, "Preferências");
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.checkbox(
                &mut self.data.adapt,
                "Adaptar o nível de detalhe e o uso de exemplos",
            );
            description(
                ui,
                "Para apagar as preferências aprendidas neste computador, desmarque e salve.",
            );
        });
    }
    fn computer(&mut self, ui: &mut Ui) {
        heading(ui, "Aprovação de ações");
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            for (i, desc) in [
                "Perguntar antes de cada ação.",
                "Permitir pesquisas e Wikipédia. Perguntar antes de abrir pastas.",
                "Respeitar os bloqueios abaixo e liberar as demais ações.",
            ]
            .iter()
            .enumerate()
            {
                if i > 0 {
                    ui.separator();
                }
                if ui
                    .radio_value(&mut self.data.approval, i, MODES[i])
                    .changed()
                {
                    self.save()
                }
                description(ui, desc);
            }
        });
        heading(ui, "Ações permitidas");
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            for (i, name) in actions::NAMES.iter().enumerate() {
                if ui.checkbox(&mut self.data.allowed[i], *name).changed() {
                    self.save()
                }
            }
        });
    }
    fn voice_options(&mut self, ui: &mut Ui) {
        heading(ui, "Entrada de áudio");
        let v = &mut self.data.voice;
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let width = select_width(ui);
            ui.horizontal_centered_row("Microfone", width, |ui| {
                ComboBox::from_id_salt("mic")
                    .width(width - 42.)
                    .truncate()
                    .selected_text(v.device.as_deref().unwrap_or("Padrão do Windows"))
                    .show_ui(ui, |ui| {
                        ui.set_max_width(320.);
                        ui.selectable_value(&mut v.device, None, "Padrão do Windows");
                        for name in &self.devices {
                            ui.selectable_value(&mut v.device, Some(name.clone()), name);
                        }
                    });
                if tool(ui, Icon::Refresh, "Atualizar microfones") {
                    self.devices = audio::devices().unwrap_or_default()
                }
            });
            ui.separator();
            choose(
                ui,
                "Sensibilidade",
                &mut v.sensitivity,
                &["Normal", "Voz baixa", "Ambiente ruidoso"],
            );
            ui.separator();
            choose(
                ui,
                "Idioma da fala",
                &mut v.language,
                &audio::LANGUAGES.map(|s| s.0),
            );
        });
        heading(ui, "Transcrição local");
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let mut limited = !v.unlimited_ram;
            if ui
                .checkbox(&mut limited, "Economizar RAM durante a transcrição")
                .changed()
            {
                v.unlimited_ram = !limited;
            }
            description(
                ui,
                "Mantém o modelo escolhido. Pode aumentar a paginação e o tempo de espera.",
            );
        });
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            for (q, label, desc) in [
                (
                    Quality::Quick,
                    "Rápida",
                    "Whisper Tiny • Menor consumo para comandos curtos.",
                ),
                (
                    Quality::Balanced,
                    "Equilibrada",
                    "Whisper Base • Ajusta o processamento à duração da fala.",
                ),
                (
                    Quality::Precise,
                    "Precisa",
                    "Whisper Base • Avalia mais alternativas e pode demorar mais.",
                ),
            ] {
                if q != Quality::Quick {
                    ui.separator();
                }
                ui.radio_value(&mut v.quality, q, label);
                description(ui, desc);
            }
        });
        ui.colored_label(
            DIM,
            "O áudio fica no computador. O chat recebe apenas o texto transcrito.",
        );
    }

    fn providers(&mut self, ui: &mut Ui, ctx: &Context) {
        heading(ui, "Conexões de conversa");
        let active = self.data.active;
        for i in
            std::iter::once(active).chain((0..self.data.providers.len()).filter(|i| *i != active))
        {
            let p = &mut self.data.providers[i];
            let mut use_it = false;
            let mut models = false;
            ui.push_id(i, |ui| {
                tile()
                    .inner_margin(Margin::symmetric(16, 9))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        let open = self.expanded == Some(i);
                        let (rect, r) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::click());
                        let painter = ui.painter();
                        painter.circle_filled(
                            rect.left_center() + vec2(7., -12.),
                            4.,
                            if active == i {
                                GREEN
                            } else {
                                Color32::from_gray(117)
                            },
                        );
                        let x = rect.left() + 23.;
                        painter.text(
                            pos2(x, rect.top()),
                            Align2::LEFT_TOP,
                            &p.name,
                            FontId::proportional(18.),
                            Color32::WHITE,
                        );
                        let hint = if active == i {
                            "Ativo"
                        } else if p.ready() {
                            "Configurado"
                        } else {
                            "Adicionar"
                        };
                        painter.text(
                            rect.right_center() - vec2(30., 0.),
                            Align2::RIGHT_CENTER,
                            hint,
                            FontId::proportional(15.),
                            if active == i { GREEN } else { DIM },
                        );
                        (if open { Icon::Up } else { Icon::Down }).draw(
                            painter,
                            rect.right_center() - vec2(12., 0.),
                            17.,
                            DIM,
                        );
                        let host = p.url.split_once("://").map_or("", |(_, rest)| {
                            rest.split(['/', '?', '#'])
                                .next()
                                .unwrap_or_default()
                                .rsplit('@')
                                .next()
                                .unwrap_or_default()
                        });
                        painter
                            .with_clip_rect(
                                Rect::from_min_max(rect.min, rect.max - vec2(129., 0.))
                                    .intersect(ui.clip_rect()),
                            )
                            .text(
                                pos2(x, rect.bottom()),
                                Align2::LEFT_BOTTOM,
                                host,
                                FontId::proportional(15.),
                                DIM,
                            );
                        if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            self.expanded = if open { None } else { Some(i) }
                        }
                        if open {
                            ui.separator();
                            ui.label("Chave da API");
                            ui.add(
                                TextEdit::singleline(&mut p.key)
                                    .password(true)
                                    .desired_width(f32::INFINITY)
                                    .hint_text("Opcional para o Ollama")
                                    .margin(8),
                            );
                            ui.collapsing("Endereço e autenticação", |ui| {
                                ui.add(
                                    TextEdit::singleline(&mut p.url)
                                        .desired_width(f32::INFINITY)
                                        .margin(7),
                                );
                                choose(
                                    ui,
                                    "Autenticação",
                                    &mut p.auth,
                                    &["Bearer", "x-api-key", "Sem chave"],
                                );
                            });
                            ui.horizontal_wrapped(|ui| {
                                use_it = ui
                                    .add_enabled(
                                        p.ready() && i != active,
                                        Button::new("Usar no chat"),
                                    )
                                    .clicked();
                                models = ui
                                    .add_enabled(p.ready(), Button::new("Gerenciar modelos"))
                                    .clicked();
                            });
                        }
                    });
            });
            if models || use_it {
                self.expanded = Some(i);
                if use_it {
                    self.data.active = i;
                    self.data.model = p.enabled.first().cloned().unwrap_or_default();
                    self.notify("Provedor selecionado. Salve as configurações.");
                }
                if models {
                    self.section = 4;
                    self.custom.clear();
                    ctx.request_repaint();
                }
            }
        }
    }
    fn models(&mut self, ui: &mut Ui, ctx: &Context) {
        heading(ui, "Modelos de conversa");
        let mut index = self.expanded.unwrap_or(self.data.active);
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ComboBox::from_id_salt("connection")
                    .width(185.)
                    .selected_text(&self.data.providers[index].name)
                    .show_ui(ui, |ui| {
                        for (i, p) in self.data.providers.iter().enumerate() {
                            if ui.selectable_value(&mut index, i, &p.name).changed() {
                                self.expanded = Some(i);
                                self.custom.clear()
                            }
                        }
                    });
                let p = &self.data.providers[index];
                if ui
                    .add_enabled(
                        p.ready() && !self.fetching,
                        Button::new(if self.fetching {
                            "Buscando…"
                        } else {
                            "Buscar modelos"
                        }),
                    )
                    .clicked()
                {
                    self.fetching = true;
                    let provider = p.connection(None);
                    self.job(ctx, move || Event::Models(index, provider.fetch()));
                }
            });
            if !self.data.providers[index].ready() {
                ui.colored_label(
                    DIM,
                    "Configure a chave deste provedor antes de buscar modelos.",
                );
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.custom)
                        .hint_text("ID do modelo")
                        .desired_width(ui.available_width() - 130.)
                        .margin(7),
                );
                if ui.button("Adicionar").clicked() {
                    let m = self.custom.trim().to_owned();
                    if chat_model(&m) {
                        let p = &mut self.data.providers[index];
                        if !p.models.contains(&m) {
                            p.models.push(m.clone())
                        }
                        if !p.enabled.contains(&m) {
                            p.enabled.push(m)
                        }
                        self.custom.clear();
                    } else {
                        self.notify("Informe um modelo de conversa. A transcrição fica em Voz.");
                    }
                }
            });
        });
        let p = &mut self.data.providers[index];
        heading(
            ui,
            &format!("{} de {} selecionados", p.enabled.len(), p.models.len()),
        );
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let all = p.enabled.len() == p.models.len();
            if ui
                .button(if all {
                    "Desmarcar todos"
                } else {
                    "Selecionar todos"
                })
                .clicked()
            {
                p.enabled = if all { vec![] } else { p.models.clone() }
            }
            ui.separator();
            ScrollArea::vertical()
                .id_salt(("list", index))
                .max_height((ui.available_height() - 18.).max(140.))
                .show_rows(ui, 26., p.models.len(), |ui, rows| {
                    ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                    for m in &p.models[rows] {
                        let mut selected = p.enabled.contains(m);
                        if ui
                            .add(Checkbox::new(&mut selected, m))
                            .on_hover_text(m)
                            .changed()
                        {
                            if selected {
                                p.enabled.push(m.clone())
                            } else {
                                p.enabled.retain(|v| v != m)
                            }
                        }
                    }
                });
        });
    }
}
