use super::*;
use agenda::{Repeat, Task, now};
use chrono::{Datelike, Months, NaiveDate, TimeDelta};
const MONTHS: [&str; 12] = [
    "Janeiro",
    "Fevereiro",
    "Março",
    "Abril",
    "Maio",
    "Junho",
    "Julho",
    "Agosto",
    "Setembro",
    "Outubro",
    "Novembro",
    "Dezembro",
];

pub(crate) struct Planner {
    day: NaiveDate,
    filter: bool,
    dated: bool,
    reminder: bool,
    repeat: Repeat,
    until: Option<NaiveDate>,
    title: String,
    time: String,
    edit: Option<usize>,
    error: String,
    extra: daily::Details,
    list_filter: String,
}
impl Default for Planner {
    fn default() -> Self {
        Self {
            day: now().date(),
            filter: false,
            dated: false,
            reminder: false,
            repeat: Repeat::Once,
            until: None,
            title: String::new(),
            time: String::new(),
            edit: None,
            error: String::new(),
            extra: Default::default(),
            list_filter: String::new(),
        }
    }
}
impl Planner {
    pub(crate) fn show_all(&mut self) {
        self.filter = false
    }
    fn pick(&mut self, d: NaiveDate) {
        self.day = d;
        self.dated = true;
        self.filter = true;
        self.error.clear()
    }
    fn calendar(&mut self, ui: &mut Ui, tasks: &[Task]) {
        let today = now().date();
        let first = self.day.with_day(1).unwrap();
        let month = format!("{} {}", MONTHS[self.day.month0() as usize], self.day.year());
        ui.horizontal(|ui| {
            if tool(ui, Icon::Back, "Mês anterior") {
                self.pick(first - Months::new(1))
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (r, res) = ui.allocate_exact_size(Vec2::splat(34.), Sense::click());
                if res.hovered() {
                    ui.painter().rect_filled(r, 9, LINE);
                }
                let c = r.center();
                ui.painter().add(Shape::line(
                    vec![c + vec2(-3., -7.), c + vec2(4., 0.), c + vec2(-3., 7.)],
                    Stroke::new(2_f32, MUTED),
                ));
                if res
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text("Próximo mês")
                    .clicked()
                {
                    self.pick(first + Months::new(1))
                }
                ui.centered_and_justified(|ui| ui.label(RichText::new(month).size(18.).strong()));
            });
        });
        ui.add_space(6.);
        let start = first - TimeDelta::days(first.weekday().num_days_from_sunday() as i64);
        let width = ui.available_width() / 7.;
        let (r, _) = ui.allocate_exact_size(vec2(width * 7., 268.), Sense::hover());
        for (i, d) in ["D", "S", "T", "Q", "Q", "S", "S"].iter().enumerate() {
            ui.painter().text(
                r.min + vec2((i as f32 + 0.5) * width, 10.),
                Align2::CENTER_CENTER,
                d,
                FontId::proportional(14.),
                MUTED,
            );
        }
        let marked = agenda::calendar_days(tasks, start);
        for i in 0..42 {
            let day = start + TimeDelta::days(i);
            let c = r.min
                + vec2(
                    (i % 7) as f32 * width + width / 2.,
                    46. + (i / 7) as f32 * 39.,
                );
            let cell = Rect::from_center_size(c, Vec2::splat((width - 2.).min(37.)));
            let hit = ui
                .interact(cell, ui.id().with(i), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if hit.clicked() {
                self.pick(day)
            }
            let selected = self.day == day;
            let p = ui.painter();
            if selected || hit.hovered() {
                p.rect_filled(cell, 10, if selected { PEACH } else { SEL });
            }
            if day == today && !selected {
                p.rect_stroke(cell, 10, Stroke::new(1_f32, PEACH), StrokeKind::Inside);
            }
            let ink = if selected {
                BG
            } else if day.month() != first.month() {
                Color32::from_gray(130)
            } else {
                Color32::WHITE
            };
            p.text(
                c - vec2(0., 2.),
                Align2::CENTER_CENTER,
                day.day(),
                FontId::proportional(16.),
                ink,
            );
            if marked[i as usize] {
                p.circle_filled(c + vec2(0., 11.), 2.3, if selected { BG } else { PEACH });
            }
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Hoje").clicked() {
                self.pick(today)
            }
            if ui.selectable_label(!self.filter, "Ver todas").clicked() {
                self.filter = false
            }
        });
    }
    fn build(&self) -> Result<Task, &'static str> {
        let title = self.title.trim();
        if title.is_empty() {
            return Err("Escreva o que deseja lembrar.");
        }
        let time = if self.time.trim().is_empty() {
            None
        } else {
            Some(agenda::clock(self.time.trim()).ok_or("Use um horário de 00:00 a 23:59.")?)
        };
        let repeat = if self.reminder {
            self.repeat
        } else {
            Repeat::Once
        };
        if self.reminder && time.is_none() {
            return Err("Informe o horário do lembrete.");
        }
        let mut date = self.day;
        if let Some(t) = time
            && date.and_time(t) <= now()
        {
            if repeat != Repeat::Once {
                date = repeat
                    .after(date.and_time(t), now())
                    .ok_or("Data inválida.")?
                    .date()
            } else {
                return Err("Escolha uma data e um horário futuros.");
            }
        }
        let until = if repeat == Repeat::Daily {
            self.until
        } else {
            None
        };
        if until.is_some_and(|end| date > end) {
            return Err("A data está depois do fim da repetição.");
        }
        Ok(Task {
            extra: self.extra.clone(),
            until,
            title: title.to_owned(),
            day: (self.dated || self.reminder || time.is_some()).then_some(date),
            repeat,
            time,
            reminder: self.reminder,
            ..Default::default()
        })
    }
}
impl Pet {
    pub(super) fn tasks(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().id_salt("agenda").show(ui, |ui| {
            if ui.available_width() >= 740. {
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        vec2(338., 400.),
                        Layout::top_down(Align::Min),
                        |ui| self.calendar_card(ui),
                    );
                    ui.add_space(8.);
                    ui.vertical(|ui| self.list(ui));
                });
            } else {
                self.calendar_card(ui);
                self.list(ui)
            }
        });
    }
    fn calendar_card(&mut self, ui: &mut Ui) {
        card(CARD, 18, 16).show(ui, |ui| {
            ui.set_width(ui.available_width().min(360.));
            self.planner.calendar(ui, &self.data.tasks);
            ui.separator();
            ui.label("Lista e prioridade");
            ui.add(
                TextEdit::singleline(&mut self.planner.extra.list)
                    .hint_text("Nome da lista")
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal_wrapped(|ui| {
                for (i, label) in ["Baixa", "Média", "Alta"].iter().enumerate() {
                    ui.selectable_value(&mut self.planner.extra.priority, i as u8, *label);
                }
            });
            ui.add(
                TextEdit::singleline(&mut self.planner.list_filter)
                    .hint_text("Filtrar por lista")
                    .desired_width(f32::INFINITY),
            );
        });
    }
    fn list(&mut self, ui: &mut Ui) {
        let mut toggle_mic = false;
        let mut save = false;
        card(CARD, 18, 16).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let a = &mut self.planner;
            ui.horizontal_wrapped(|ui| {
                if ui.selectable_label(!a.reminder, "Tarefa").clicked() {
                    a.reminder = false;
                    a.extra.kind = daily::Kind::Regular;
                }
                if ui
                    .selectable_label(
                        a.reminder && a.extra.kind != daily::Kind::Appointment,
                        "Lembrete",
                    )
                    .clicked()
                {
                    a.reminder = true;
                    a.extra.kind = daily::Kind::Regular;
                }
                if ui
                    .selectable_label(a.extra.kind == daily::Kind::Appointment, "Compromisso")
                    .clicked()
                {
                    a.extra.kind = daily::Kind::Appointment;
                    a.reminder = true;
                }
                if tool(
                    ui,
                    if self.mic.is_some() {
                        Icon::Stop
                    } else {
                        Icon::Mic
                    },
                    "Diga “Me lembre de ligar em dez minutos”",
                ) {
                    toggle_mic = true
                }
            });
            let r = ui.add(
                TextEdit::singleline(&mut a.title)
                    .desired_width(f32::INFINITY)
                    .margin(9)
                    .hint_text(if a.reminder {
                        "O que devo lembrar?"
                    } else {
                        "Nova tarefa"
                    }),
            );
            let submit = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            ui.horizontal_wrapped(|ui| {
                if a.reminder {
                    a.dated = true;
                }
                if ui
                    .add_enabled(
                        !a.reminder,
                        Checkbox::new(&mut a.dated, a.day.format("%d/%m/%Y").to_string()),
                    )
                    .changed()
                    && !a.dated
                {
                    a.time.clear();
                    a.filter = false
                }
                if ui
                    .add(
                        TextEdit::singleline(&mut a.time)
                            .desired_width(76.)
                            .margin(7)
                            .hint_text("HH:MM")
                            .char_limit(5),
                    )
                    .changed()
                {
                    a.dated = true
                }
                if ui
                    .add(
                        Button::new(
                            RichText::new(if a.edit.is_some() {
                                "Salvar"
                            } else {
                                "Adicionar"
                            })
                            .color(BG),
                        )
                        .fill(PEACH)
                        .corner_radius(9),
                    )
                    .clicked()
                    || submit
                {
                    match a.build() {
                        Ok(item) => {
                            if let Some(i) = a.edit.take() {
                                self.data.tasks[i] = item
                            } else {
                                self.data.tasks.push(item)
                            }
                            a.repeat = Repeat::Once;
                            a.until = None;
                            a.extra = Default::default();
                            a.title.clear();
                            a.time.clear();
                            a.error.clear();
                            save = true;
                        }
                        Err(msg) => a.error = msg.into(),
                    }
                }
            });
            if a.reminder {
                if a.repeat == Repeat::Daily
                    && let Some(end) = a.until
                {
                    ui.colored_label(MUTED, format!("Até {}", end.format("%d/%m/%Y")));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(MUTED, "Repetir");
                    for kind in [Repeat::Once, Repeat::Daily, Repeat::Weekly] {
                        ui.selectable_value(&mut a.repeat, kind, kind.label());
                    }
                });
            }
        });
        if save {
            self.save()
        }
        if toggle_mic {
            self.record(ui.ctx())
        }
        if self.planner.edit.is_some() && ui.button("Cancelar edição").clicked() {
            self.planner = Default::default()
        }
        if self.alarm.failed {
            ui.colored_label(
                PEACH,
                "Agendador do Windows indisponível. Deixe a Sara aberta para receber os avisos.",
            );
        }
        if !self.planner.error.is_empty() {
            ui.colored_label(PEACH, &self.planner.error);
        }
        if !self.status().is_empty() {
            ui.colored_label(MUTED, self.status());
        }
        ui.add_space(8.);
        let a = &self.planner;
        let header = if a.filter {
            format!("Agenda de {}", a.day.format("%d/%m"))
        } else {
            "Todas as tarefas e lembretes".into()
        };
        ui.label(RichText::new(header).strong().size(19.));
        let filter = a.list_filter.to_lowercase();
        let mut ids: Vec<_> = self
            .data
            .tasks
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                !t.extra.kind.countdown()
                    && (filter.is_empty() || t.extra.list.to_lowercase().contains(&filter))
            })
            .filter(|(_, t)| !a.filter || t.occurs(a.day))
            .map(|(i, _)| i)
            .collect();
        ids.sort_by_key(|&i| {
            let t = &self.data.tasks[i];
            (
                t.done,
                std::cmp::Reverse(t.extra.priority),
                t.day.unwrap_or(NaiveDate::MAX),
                t.time,
            )
        });
        if ids.is_empty() {
            ui.colored_label(MUTED, "Nenhum item por aqui.");
            ui.label(
                RichText::new("Experimente dizer “Sara, me lembre de beber água em dez minutos”.")
                    .size(15.)
                    .color(MUTED),
            );
        }
        let mut remove = None;
        for i in ids {
            ui.push_id(i, |ui| {
                card(CARD, 12, 12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let t = &mut self.data.tasks[i];
                    let mut changed = false;
                    ui.horizontal(|ui| {
                        changed = ui.checkbox(&mut t.done, "").changed();
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 113.).max(64.));
                            let label = RichText::new(&t.title).size(17.);
                            ui.label(if t.done {
                                label.strikethrough().color(MUTED)
                            } else {
                                label
                            });
                            let kind = if t.extra.kind != daily::Kind::Regular {
                                t.extra.kind.label()
                            } else if t.reminder {
                                "Lembrete"
                            } else {
                                "Tarefa"
                            };
                            if !t.extra.list.is_empty() || t.extra.priority > 0 {
                                ui.colored_label(
                                    MUTED,
                                    format!(
                                        "{}  {}",
                                        t.extra.list,
                                        ["Baixa", "Média", "Alta"]
                                            [usize::from(t.extra.priority.min(2))]
                                    ),
                                );
                            }
                            let ink = if t.done { MUTED } else { PEACH };
                            ui.label(
                                RichText::new(format!("{kind} • {}", t.when()))
                                    .size(14.)
                                    .color(ink),
                            );
                        });
                        if tool(ui, Icon::Compose, "Editar") {
                            self.planner = Planner {
                                title: t.title.clone(),
                                extra: t.extra.clone(),
                                day: t.day.unwrap_or_else(|| now().date()),
                                time: t
                                    .time
                                    .map(|s| s.format("%H:%M").to_string())
                                    .unwrap_or_default(),
                                dated: t.day.is_some(),
                                reminder: t.reminder,
                                repeat: t.repeat,
                                until: t.until,
                                edit: Some(i),
                                ..Default::default()
                            }
                        }
                        if tool(ui, Icon::Trash, "Excluir") {
                            remove = Some(i)
                        }
                    });
                    if changed {
                        self.save()
                    }
                });
            });
        }
        if let Some(i) = remove {
            self.data.tasks.remove(i);
            if let Some(j) = self.planner.edit {
                if i == j {
                    self.planner = Default::default()
                } else if i < j {
                    self.planner.edit = Some(j - 1)
                }
            }
            self.save()
        }
    }
}
#[cfg(test)]
impl Planner {
    pub(super) fn preview(&mut self) {
        self.reminder = true;
        self.repeat = Repeat::Daily;
    }
}
