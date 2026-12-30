use super::*;
use crate::app::daily::{Kind, Note, duration};
#[derive(Default)]
pub(crate) struct Dashboard {
    pub(super) tab: usize,
    note: Note,
    editing: Option<usize>,
    filter: String,
    habit: String,
    time: String,
    alarm: String,
    minutes: u32,
}
fn section(ui: &mut Ui, title: &str) {
    ui.add_space(10.);
    ui.label(RichText::new(title).size(18.).strong());
    ui.separator();
}
impl Pet {
    pub(super) fn daily_panel(&mut self, ui: &mut Ui, ctx: &Context) {
        compact(ui);
        ui.visuals_mut().extreme_bg_color = CARD;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Dia a dia").size(25.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if tool(ui, Icon::Settings, "Preferências do dia a dia") {
                    self.page = Page::Settings;
                    self.section = 5;
                }
                if tool(
                    ui,
                    if self.mic.is_some() {
                        Icon::Stop
                    } else {
                        Icon::Mic
                    },
                    "Comando de voz",
                ) {
                    self.record(ctx);
                }
                ui.add(Label::new(RichText::new(self.status()).color(PEACH)).truncate());
            });
        });
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            for (i, label) in ["Hoje", "Foco e tempo", "Notas", "Hábitos"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.dashboard.tab, i, *label);
            }
        });
        ui.add_space(10.);
        ScrollArea::vertical()
            .id_salt(("daily", self.dashboard.tab))
            .show(ui, |ui| {
                ui.set_width((ui.available_width() - 10.).max(100.));
                match self.dashboard.tab {
                    0 => self.today_panel(ui, ctx),
                    1 => self.focus_panel(ui, ctx),
                    2 => self.notes_panel(ui),
                    _ => self.habits_panel(ui),
                }
            });
    }
    fn today_panel(&mut self, ui: &mut Ui, ctx: &Context) {
        let now = agenda::now();
        let mut save = false;
        self.request_weather(ctx, None);
        card(CARD, 12, 16).show(ui, |ui| {
            ui.set_min_width(ui.available_width());

            ui.label(RichText::new(self.data.summary(now)).size(17.));
            if self.monitor.loading {
                ui.spinner();
            }
            if !self.monitor.status.is_empty() {
                ui.colored_label(MUTED, &self.monitor.status);
            }
            if ui.button("Abrir agenda").clicked() {
                self.page = Page::Tasks;
            }
        });
        section(ui, "Companhia");
        save |= ui
            .checkbox(&mut self.data.daily.companion, "Modo companhia")
            .changed();
        ui.colored_label(MUTED,"A raposa fica presente e silencia avisos contextuais. Alarmes, lembretes e contagens continuam ativos.");
        section(ui, "Experimente por voz ou texto");
        for example in [
            "Crie uma tarefa de revisar o relatório com prioridade alta na lista Trabalho",
            "Agende um compromisso com Ana amanhã às 15h",
            "Inicie um Pomodoro",
            "Anote comprar café na categoria Mercado",
            "Crie um hábito de caminhar às 8h",
        ] {
            ui.label(example);
        }

        if save {
            self.save();
        }
    }
    fn focus_panel(&mut self, ui: &mut Ui, ctx: &Context) {
        let now = agenda::now();
        let mut save = false;
        let d = &mut self.data.daily;
        section(ui, "Cronômetro");
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(duration(d.watch(now))).monospace().size(30.));
            if d.watch_start.is_some() {
                ctx.request_repaint_after(Duration::from_millis(500));
                if ui.button("Pausar").clicked() {
                    d.elapsed = d.watch(now);
                    d.watch_start = None;
                    save = true;
                }
            } else if ui.button("Iniciar").clicked() {
                d.watch_start = Some(now);
                save = true;
            }
            if ui.button("Zerar").clicked() {
                d.watch_start = None;
                d.elapsed = 0;
                save = true;
            }
        });
        section(ui, "Pomodoro e temporizador");
        let prefs = &d.prefs;
        let focus = prefs.focus;
        ui.colored_label(
            MUTED,
            format!(
                "{} min de foco. Confirme o aviso para iniciar a pausa de {} min.",
                focus, prefs.rest
            ),
        );
        if self.dashboard.minutes == 0 {
            self.dashboard.minutes = prefs.timer;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Iniciar Pomodoro").clicked() {
                let msg = self.data.countdown(Kind::Focus, i64::from(focus) * 60, now);
                self.notify(msg);
                save = true;
            }
            ui.add(
                DragValue::new(&mut self.dashboard.minutes)
                    .range(1..=1440)
                    .suffix(" min"),
            );
            if ui.button("Iniciar temporizador").clicked() {
                self.data
                    .countdown(Kind::Timer, i64::from(self.dashboard.minutes) * 60, now);
                save = true;
            }
        });
        for (i, t) in self
            .data
            .tasks
            .iter_mut()
            .enumerate()
            .filter(|(_, t)| t.extra.kind.countdown() && !t.done && !t.seen)
        {
            ui.push_id(i, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(t.extra.kind.label());
                    ui.label(
                        RichText::new(duration(t.remaining(now)))
                            .monospace()
                            .size(24.)
                            .color(PEACH),
                    );
                    if t.extra.paused.is_none() {
                        ctx.request_repaint_after(Duration::from_millis(500));
                    }
                    if ui
                        .button(if t.extra.paused.is_some() {
                            "Retomar"
                        } else {
                            "Pausar"
                        })
                        .clicked()
                    {
                        t.pause_resume(now);
                        save = true;
                    }
                    if ui.button("Cancelar").clicked() {
                        t.done = true;
                        save = true;
                    }
                });
            });
        }
        section(ui, "Alarmes");
        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.dashboard.alarm)
                    .hint_text("HH:MM")
                    .desired_width(88.),
            );
            if ui.button("Criar alarme").clicked() {
                let cmd = format!("Alarme às {}", self.dashboard.alarm.trim());
                if let Some(msg) = commands::run(&mut self.data, &cmd, now) {
                    self.notify(msg);
                    save = true;
                }
            }
        });
        for t in self
            .data
            .tasks
            .iter_mut()
            .filter(|t| t.extra.kind == Kind::Alarm && !t.done && !t.seen)
        {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{} • {}", t.title, t.when()));
                if ui.button("Cancelar").clicked() {
                    t.done = true;
                    save = true;
                }
            });
        }

        if save {
            self.save();
        }
    }
    fn notes_panel(&mut self, ui: &mut Ui) {
        let mut save = false;
        let page = &mut self.dashboard;
        if page.note.group.is_empty() && page.note.text.is_empty() {
            page.note.group = self.data.daily.prefs.note_group.clone();
        }
        section(
            ui,
            if page.editing.is_some() {
                "Editar nota"
            } else {
                "Nova nota"
            },
        );
        ui.add(
            TextEdit::multiline(&mut page.note.text)
                .hint_text("Escreva uma nota")
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Categoria");
            ui.text_edit_singleline(&mut page.note.group);
            if ui
                .add_enabled(
                    !page.note.text.trim().is_empty(),
                    Button::new("Salvar nota"),
                )
                .clicked()
            {
                let note = std::mem::take(&mut page.note);
                if let Some(i) = page.editing.take() {
                    self.data.daily.notes[i] = note;
                } else {
                    self.data.daily.notes.push(note);
                }
                save = true;
            }
            if page.editing.is_some() && ui.button("Cancelar").clicked() {
                page.editing = None;
                page.note = Note::default();
            }
        });
        section(ui, "Minhas notas");
        ui.add(
            TextEdit::singleline(&mut page.filter)
                .hint_text("Pesquisar texto ou categoria")
                .desired_width(f32::INFINITY),
        );
        let mut remove = None;
        let filter = page.filter.to_lowercase();
        for (i, n) in self.data.daily.notes.iter().enumerate().rev() {
            if !filter.is_empty()
                && !format!("{} {}", n.group, n.text)
                    .to_lowercase()
                    .contains(&filter)
            {
                continue;
            }
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(PEACH, &n.group);
                    if tool(ui, Icon::Compose, "Editar nota") {
                        page.note = n.clone();
                        page.editing = Some(i);
                    }
                    if tool(ui, Icon::Trash, "Excluir nota") {
                        remove = Some(i);
                    }
                });
                ui.add(Label::new(&n.text).wrap());
                ui.separator();
            });
        }
        if let Some(i) = remove {
            self.data.daily.notes.remove(i);
            if let Some(j) = page.editing {
                if j == i {
                    page.editing = None;
                    page.note = Note::default();
                } else if j > i {
                    page.editing = Some(j - 1);
                }
            }
            save = true;
        }

        if save {
            self.save();
        }
    }
    fn habits_panel(&mut self, ui: &mut Ui) {
        let now = agenda::now();
        let mut save = false;
        section(ui, "Minha rotina");
        ui.horizontal_wrapped(|ui| {
            ui.add(TextEdit::singleline(&mut self.dashboard.habit).hint_text("Nome do hábito"));
            ui.add(
                TextEdit::singleline(&mut self.dashboard.time)
                    .desired_width(132.)
                    .hint_text("HH:MM opcional"),
            );
            if ui
                .add_enabled(
                    !self.dashboard.habit.trim().is_empty(),
                    Button::new("Criar hábito"),
                )
                .clicked()
            {
                let mut cmd = format!("Hábito {}", self.dashboard.habit);
                if !self.dashboard.time.is_empty() {
                    cmd.push_str(&format!(" às {}", self.dashboard.time));
                }
                if !self.dashboard.time.is_empty() && agenda::clock(&self.dashboard.time).is_none()
                {
                    self.notify("Use HH:MM.");
                } else if let Some(msg) = commands::run(&mut self.data, &cmd, now) {
                    self.notify(msg);
                    self.dashboard.habit.clear();
                    save = true;
                }
            }
        });
        for (i, t) in self
            .data
            .tasks
            .iter_mut()
            .enumerate()
            .filter(|(_, t)| t.extra.kind == Kind::Habit && !t.done)
        {
            ui.push_id(i, |ui| {
                ui.separator();
                ui.label(RichText::new(&t.title).strong().size(18.));
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .selectable_label(t.extra.days.contains(&now.date()), "Concluído hoje")
                        .clicked()
                    {
                        t.mark_today(now.date());
                        save = true;
                    }
                    ui.label(t.progress(now.date()));
                    ui.label("Meta");
                    save |= ui
                        .add(
                            DragValue::new(&mut t.extra.goal)
                                .range(1..=7)
                                .suffix(" dias"),
                        )
                        .changed();
                    if ui.button("Arquivar").clicked() {
                        t.done = true;
                        save = true;
                    }
                });
                if t.reminder {
                    ui.colored_label(MUTED, t.when());
                }
            });
        }
        if save {
            self.save();
        }
    }
    pub(super) fn daily_settings(&mut self, ui: &mut Ui) {
        ui.visuals_mut().extreme_bg_color = CARD;
        let p = &mut self.data.daily.prefs;
        section(ui, "Resumo diário");
        ui.label("Cidade para a previsão • Open-Meteo");
        if ui
            .add(TextEdit::singleline(&mut p.city).hint_text("Digite sua cidade"))
            .changed()
        {
            self.monitor.retry = None;
            self.monitor.status.clear();
        }
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut p.morning, "Resumo automático com a Sara aberta");
            ui.add(TextEdit::singleline(&mut p.morning_time).desired_width(70.));
        });
        if agenda::clock(&p.morning_time).is_none() {
            ui.colored_label(PEACH, "Use HH:MM.");
        }
        section(ui, "Notificações contextuais");
        ui.checkbox(&mut p.quiet, "Silenciar avisos contextuais");
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut p.battery, "Bateria baixa");
            ui.add(DragValue::new(&mut p.threshold).range(5..=90).suffix("%"));
        });
        ui.checkbox(
            &mut p.downloads,
            "Novos arquivos concluídos na pasta Downloads",
        );
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut p.breaks, "Lembrar de descansar a cada");
            if ui
                .add(
                    DragValue::new(&mut p.interval)
                        .range(1..=240)
                        .suffix(" min"),
                )
                .changed()
            {
                self.monitor.rest = None;
            }
        });
        section(ui, "Produtividade");
        ui.checkbox(&mut p.chime, "Som do Windows para alarmes e contagens");
        for (label, value) in [
            ("Foco", &mut p.focus),
            ("Pausa", &mut p.rest),
            ("Temporizador", &mut p.timer),
        ] {
            ui.horizontal(|ui| {
                ui.label(label);
                if ui
                    .add(DragValue::new(value).range(1..=180).suffix(" min"))
                    .changed()
                {
                    self.dashboard.minutes = 0;
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("Meta semanal de novos hábitos");
            ui.add(DragValue::new(&mut p.goal).range(1..=7).suffix(" dias"));
        });
        ui.label("Categoria padrão das notas");
        ui.text_edit_singleline(&mut p.note_group);
        ui.label("Lista padrão das tarefas");
        ui.text_edit_singleline(&mut p.task_list);
    }
}
