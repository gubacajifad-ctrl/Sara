use super::*;
use crate::app::data::{Quality, chat_model};
const CANVAS: Color32 = Color32::from_gray(23);
const TILE: Color32 = Color32::from_gray(36);
const EDGE: Color32 = Color32::from_gray(52);
const DIM: Color32 = Color32::from_gray(175);
const GREEN: Color32 = Color32::from_rgb(103, 211, 146);
const PAGES: [(usize, Icon, &str, &str, &str); 8] = [
    (
        6,
        Icon::Paw,
        "Raposa",
        "Ajuste os gestos da Sara. Clique no nome para testar uma animação.",
        "pet frequência animação movimentos sprites carinhos guarda-roupa roupas acessórios gorro cauda vestir",
    ),
    (
        5,
        Icon::Calendar,
        "Dia a dia",
        "Personalize sua rotina e os avisos locais.",
        "bateria downloads hábitos descanso clima cidade previsão foco pomodoro",
    ),
    (
        0,
        Icon::User,
        "Persona",
        "Personalize o jeito de conversar da Sara.",
        "personalidade estilo instruções",
    ),
    (
        7,
        Icon::Chip,
        "Memória",
        "Veja o que a Sara guarda neste computador.",
        "memoria grafo preferências detalhes exemplos perfil conversa apoio escuta cafuné assuntos feedback",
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
    Frame::NONE.inner_margin(Margin::symmetric(0, 10))
}
fn heading(ui: &mut Ui, s: &str) {
    ui.add_space(16.);
    ui.label(RichText::new(s).size(18.).strong());
    ui.add_space(5.);
    ui.separator();
}
fn switch(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2((ui.available_width() - 53.).max(60.), 30.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_width(ui.available_width());
                ui.add(Label::new(label).wrap())
            },
        );
        let (r, mut response) = ui.allocate_exact_size(vec2(41., 24.), Sense::click());
        if response.clicked() {
            *value = !*value;
            response.mark_changed();
        }
        let t = ui.ctx().animate_bool(response.id, *value);
        ui.painter()
            .rect_filled(r, 12, if *value { BLUE } else { Color32::from_gray(82) });
        ui.painter().circle_filled(
            pos2(r.left() + 12. + 17. * t, r.center().y),
            9.5,
            Color32::WHITE,
        );
        response.on_hover_cursor(CursorIcon::PointingHand)
    })
    .inner
}
fn nav(ui: &mut Ui, c: Icon, label: &str, on: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::click());
    if on || r.hovered() {
        ui.painter()
            .rect_filled(rect, 8, if on { SEL } else { TILE });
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
        if on { Color32::WHITE } else { color },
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
        picker::select(ui, title, width, selected, names);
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
        if self.graph_open {
            CentralPanel::default()
                .frame(Frame::NONE.fill(CANVAS).inner_margin(16))
                .show_inside(root, |ui| {
                    memory::graph(ui, &mut self.data.profile, &mut self.graph_open);
                });
            return;
        }
        let ctx = &root.ctx().clone();
        CentralPanel::default()
            .frame(Frame::NONE.fill(CANVAS))
            .show_inside(root, |ui| {
                ui.visuals_mut().extreme_bg_color = CANVAS;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::from_gray(32);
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
                let left = screen.left() + 12.;
                let rail = if narrow {
                    0.
                } else {
                    (screen.width() * 0.20).clamp(232., 350.)
                };
                let canvas = Rect::from_min_max(screen.min + vec2(rail, 0.), screen.max);
                ui.painter().rect_filled(screen, 0, SIDE);
                ui.painter().rect_filled(canvas, 0, CANVAS);
                let controls = Rect::from_min_size(
                    pos2(screen.right() - 76., screen.top() + 10.),
                    vec2(66., 28.),
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(controls)
                        .layout(Layout::right_to_left(Align::Center)),
                    |ui| {
                        self.window_controls(ui, ctx);
                    },
                );
                let top = screen.top() + 22.;
                let inset = if narrow {
                    14.
                } else {
                    (canvas.width() * 0.115).clamp(34., 180.)
                };
                let bounds = Rect::from_min_max(
                    canvas.min + vec2(inset, 32.),
                    canvas.max - vec2(inset, 12.),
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
                        let mut idx = PAGES.iter().position(|p| p.0 == self.section).unwrap_or(0);
                        if picker::select(ui, "menu", 170., &mut idx, &PAGES.map(|p| p.2)) {
                            self.section = PAGES[idx].0;
                            if self.section == 3 {
                                self.devices = audio::devices().unwrap_or_default();
                            }
                        }
                    });
                } else {
                    let menu = Rect::from_min_max(
                        pos2(left, top),
                        pos2(canvas.left() - 12., bounds.bottom()),
                    );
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
        card(SIDE, 21, 10)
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
        ui.add_space(20.);
        ui.colored_label(DIM, RichText::new("Aplicativo").strong());
        ui.add_space(6.);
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
            ui.label(RichText::new(*title).size(29.).strong());
        });
        ui.add(Label::new(RichText::new(*subtitle).color(DIM)).wrap());
        if self.section == 6 {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.styling, false, "Movimento");
                ui.selectable_value(&mut self.styling, true, "Guarda-roupa");
            });
            self.fox.show_preview(ui);
        }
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
            .id_salt(("body", self.styling))
            .auto_shrink([false, false])
            .show(&mut panel, |ui| {
                ui.set_width(ui.available_width() - 12.);
                if body.height() < 545. {
                    ui.spacing_mut().item_spacing.y = 4.;
                }
                match self.section {
                    0 => self.persona(ui),
                    7 => self.memory(ui),
                    1 => self.providers(ui, ctx),
                    2 => self.computer(ui),
                    3 => self.voice_options(ui),
                    5 => self.daily_settings(ui),
                    6 if self.styling => self.style_fox(ui),
                    6 => self.fox_settings(ui),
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

    fn fox_settings(&mut self, ui: &mut Ui) {
        let p = &mut self.data.animation;
        switch(ui,&mut p.typing,"Digitar junto comigo");
        description(ui,"Acompanha o ritmo do teclado na área de trabalho. Nenhuma tecla é guardada.");
        switch(ui,&mut p.dance,"Dançar com o som do PC");
        description(ui,"Analisa batidas na saída padrão enquanto a Fox está na tela. Não grava áudio nem usa o microfone.");
        if p.dance && self.rhythm.failed(){ui.label("Saída indisponível. Confira o dispositivo de som.");}
        switch(ui,&mut p.away,"Descansar quando eu sair");
        description(ui,"Após 3 minutos sem atividade, a Fox descansa e se espreguiça na volta. Pausa durante o foco.");
        switch(ui, &mut p.locked, "Fixar a Sara no lugar");
        description(
            ui,
            "Mesmo fixa, você pode arrastar a Sara para outra posição.",
        );
        ui.add_enabled_ui(!p.locked,|ui|{switch(ui,&mut p.edges,"Passear sobre janelas");
            description(ui,"Solte a Sara perto da borda superior de uma janela para ela acompanhar a janela. Arraste para longe para soltar.");
        });
        choose(
            ui,
            "Frequência",
            &mut p.frequency,
            &["Desativada", "Discreta", "Natural", "Animada"],
        );
        ui.colored_label(DIM,"Esquerdo para voz • Duplo esquerdo para abrir • Direito na cabeça para cafuné ou no corpo para dormir • Shift + esquerdo para pular • Shift + duplo direito para brincar • Duplo direito para acessórios");
        ui.horizontal(|ui| {
            ui.label("Dormir após");
            ui.add(
                DragValue::new(&mut p.sleep_seconds)
                    .range(10..=3600)
                    .suffix(" s"),
            );
            ui.weak("sem interação");
        });
        ui.colored_label(DIM," Clique para acordar ou arraste para sair do galho. No máximo 3 passeios a cada 30 minutos. A frequência ajusta o intervalo. Desativada pausa todos os gestos.");
        for &(title, items) in motion::GROUPS {
            heading(ui, title);
            let columns = ((ui.available_width() / 205.) as usize).clamp(1, 4);
            for row in items.chunks(columns) {
                ui.columns(columns, |cells| {
                    for (cell, &(action, label)) in cells.iter_mut().zip(row) {
                        cell.horizontal(|ui| {
                            let mut on = !p.disabled.contains(&action);
                            if ui
                                .checkbox(&mut on, "")
                                .on_hover_text("Ativar ou desativar")
                                .changed()
                            {
                                if on {
                                    p.disabled.remove(&action);
                                } else {
                                    p.disabled.insert(action);
                                }
                            }
                            if ui
                                .add(Button::new(label).frame(false))
                                .on_hover_text("Ver animação")
                                .clicked()
                            {
                                self.fox.preview(action);
                                ui.ctx().request_repaint();
                            }
                        });
                    }
                });
            }
        }
    }
    fn connection_settings(&mut self, ui: &mut Ui) {
        use crate::app::dialogue::{SCENES, STYLES};
        heading(ui, "Meu perfil de conversa");
        let mut clear = false;
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let profile = &mut self.data.profile;
            if switch(ui,&mut profile.enabled,"Aprender com meu feedback").changed(){
                for chat in &mut self.data.chats{chat.dialogue.feedback=None; chat.dialogue.pending=None;chat.dialogue.scene=None;}
            }
            description(ui,"Use Ajudou ou Não ajudou em Conversa. O perfil fica neste PC. O modelo recebe o estilo e o contexto do chat. Pausar mantém os ajustes.");
            if profile.enabled{
                switch(ui,&mut profile.automatic,"Criar memórias e conexões automaticamente");
                description(ui,"A partir de agora, a Sara pode guardar interesses, projetos e rotinas que você mencionar por voz ou texto. O processamento é local e pode errar. Para pular uma mensagem, diga “não guarde”.");
                switch(ui,&mut profile.reflection,"Refletir sobre pedidos repetidos");
                description(ui,"Ao conversar, compara apenas pedidos curtos de estilo nos chats locais. Requer adaptação de estilo e uso de memórias ativos. Nenhum histórico adicional é enviado.");
                switch(ui,&mut profile.recall,"Usar memórias nas conversas");
                description(ui,"Em qualquer chat, até três assuntos relevantes podem ser enviados ao provedor de conversa selecionado. A busca é local. Diga “sem memória” para pular uma mensagem. Desligar esta opção mantém os assuntos salvos.");
                memory::graph(ui,profile,&mut self.graph_open);
                ui.separator();
                ui.label("Como quer aparecer na saudação?");
                ui.add(TextEdit::singleline(&mut profile.nickname).hint_text("Apelido opcional").char_limit(32).desired_width(f32::INFINITY));
                ui.label("Frase que você quer ver ao fazer cafuné");
                ui.add(TextEdit::singleline(&mut profile.ritual).hint_text("Um lembrete gentil para você").char_limit(64).desired_width(f32::INFINITY));
                ui.separator();
                description(ui,"Em Automático, cada avaliação ajusta apenas a situação escolhida. Uma escolha manual tem prioridade. Você pode mudar o jeito de conversar em cada chat.");
                choose(ui,"Ao decidir, valorizar",&mut profile.priority,&crate::app::dialogue::VALUES);
                description(ui,"Se você escolher uma prioridade, o modelo a receberá em conversas sobre decisões. Use “Perguntar na hora” para não enviar nenhuma.");
                for scene in SCENES{
                    ui.push_id(scene as usize,|ui|{
                        let mut i=profile.preferred[scene as usize] as usize;
                        choose(ui,scene.label(),&mut i,&STYLES.map(|s|s.label()));
                        profile.preferred[scene as usize]=STYLES[i];
                        let [a,b,c]=profile.scores(scene);
                        ui.horizontal_wrapped(|ui|{
                            ui.label(RichText::new(format!("{} · escuta {a:+} · reflexão {b:+} · ação {c:+}",profile.style(scene).label())).small().color(MUTED));
                            if ui.small_button("Redefinir").clicked(){profile.reset(scene);}
                        });
                    });
                }
                ui.separator();
                ui.label(RichText::new("Assuntos para retomar").strong());
                description(ui,"Com o uso automático desligado, você ainda pode retomar um assunto manualmente. Em Conversa, escolha um para abrir um rascunho. Enviar inclui o assunto no histórico e na mensagem ao provedor.");
                let mut remove=None;
                let mut filter=ui.data(|d|d.get_temp::<String>(ui.id().with("filter"))).unwrap_or_default();
                ui.add(TextEdit::singleline(&mut filter).hint_text("Pesquisar memórias"));
                ui.data_mut(|d|d.insert_temp(ui.id().with("filter"),filter.clone()));
                let query=filter.to_lowercase();
                let rows:Vec<_>=profile.topics.iter().enumerate().rev().filter(|(_,s)|query.is_empty()||s.to_lowercase().contains(&query)).collect();
                ScrollArea::vertical().id_salt("topic-list").max_height(210.).show_rows(ui,28.,rows.len(),|ui,range|{
                for &(i,topic) in &rows[range]{
                    ui.push_id(i,|ui|{ui.horizontal_wrapped(|ui|{
                        if ui.small_button("Remover").clicked(){remove=Some(i);}
                        if let Some(period)=profile.timeline.get(i){
                            if let Some(end)=period.until{ui.weak(format!("Até {}",end.format("%d/%m/%y")));}
                            else if let Some(start)=period.since{ui.weak(format!("Desde {}",start.format("%d/%m/%y")));}
                        }
                        ui.add(Label::new(topic).truncate()).on_hover_text(topic);
                    });});
                }
                }); drop(rows); if let Some(i)=remove{profile.remove_topic(i);}
                ui.add(TextEdit::singleline(&mut self.topic_draft).char_limit(120).desired_width(f32::INFINITY).hint_text("Ex. preparar minha primeira exposição"));
                if ui.add_enabled(!self.topic_draft.trim().is_empty(),Button::new("Guardar assunto")).clicked(){
                    let old=profile.topics.len();
                    let msg=profile.remember(&self.topic_draft);
                    if old!=profile.topics.len(){self.topic_draft.clear();}
                    self.notify(msg);
                }
            }
            ui.separator();
            if self.erase_profile{
                ui.label("Apagar apelido, frase, assuntos e avaliações? As conversas e rascunhos serão mantidos.");
                ui.horizontal_wrapped(|ui|{
                    if ui.button("Confirmar exclusão").clicked(){clear=true;}
                    if ui.button("Cancelar").clicked(){self.erase_profile=false;}
                });
            }else if ui.button("Apagar perfil de conversa…").clicked(){self.erase_profile=true;}
        });
        if clear {
            self.clear_profile();
        }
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
        if ui.button("Restaurar persona da Sara").clicked() {
            self.data.persona = crate::app::dialogue::PERSONA.into();
        }
    }
    fn memory(&mut self, ui: &mut Ui) {
        self.connection_settings(ui);
        heading(ui, "Preferências");
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            switch(
                ui,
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
        description(
            ui,
            "Em Aprovar por mim, a Fox pesquisa sem abrir o navegador. Apenas a consulta vai ao Bing RSS, Google Notícias ou Wikipédia. Desative uma ação abaixo para bloqueá-la.",
        );
        heading(ui, "Ações permitidas");
        tile().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            for (i, name) in actions::NAMES.iter().enumerate() {
                if switch(ui, &mut self.data.allowed[i], *name).changed() {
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
                let mut devices = vec!["Padrão do Windows"];
                devices.extend(self.devices.iter().map(String::as_str));
                if let Some(d) = v.device.as_deref()
                    && !devices.contains(&d)
                {
                    devices.push(d);
                }
                let mut ix = devices
                    .iter()
                    .position(|d| Some(*d) == v.device.as_deref())
                    .unwrap_or(0);
                if picker::select(ui, "mic", width - 42., &mut ix, &devices) {
                    v.device = (ix != 0).then(|| devices[ix].to_string());
                }
                if tool(ui, Icon::Refresh, "Atualizar microfones") {
                    self.devices = audio::devices().unwrap_or_default()
                }
            });
            ui.separator();
            choose(
                ui,
                "Sensibilidade",
                &mut v.sensitivity,
                &["Automática", "Voz baixa", "Ambiente ruidoso"],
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
            if switch(ui, &mut limited, "Economizar RAM durante a transcrição").changed() {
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
                                ui.label("Alterar o endereço remove a chave anterior. Use HTTPS ou um servidor local.");
                                if ui.add(
                                    TextEdit::singleline(&mut p.url)
                                        .desired_width(f32::INFINITY)
                                        .margin(7),
                                ).changed(){p.key.clear();}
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
                if picker::select(
                    ui,
                    "connection",
                    185.,
                    &mut index,
                    &self
                        .data
                        .providers
                        .iter()
                        .map(|p| p.name.as_str())
                        .collect::<Vec<_>>(),
                ) {
                    self.expanded = Some(index);
                    self.custom.clear();
                }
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
