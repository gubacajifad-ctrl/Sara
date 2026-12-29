use super::*;
const LEVELS: [&str; 3] = ["Low", "High", "Max"];
fn row(ui: &mut Ui, name: &str, selected: bool, model: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 32.), Sense::click());
    #[cfg(test)]
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(("item", name)), rect.center()));
    if r.hovered() || selected && model {
        ui.painter().rect_filled(
            rect,
            6,
            Color32::from_gray(if r.hovered() { 64 } else { 56 }),
        );
    }
    if model {
        Icon::Chip.draw(ui.painter(), rect.left_center() + vec2(15., 0.), 13., MUTED);
    }
    let mut label = rect.shrink2(vec2(10., 0.));
    label.max.x -= 20.;
    if model {
        label.min.x += 20.;
    }
    clipped_title(ui, label, name, Color32::from_gray(242));
    if selected {
        Icon::Check.draw(
            ui.painter(),
            rect.right_center() - vec2(15., 0.),
            14.,
            Color32::LIGHT_GRAY,
        );
    }
    r.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(name)
        .clicked()
}
fn menu(
    ui: &mut Ui,
    key: &str,
    label: &str,
    width: f32,
    size: Vec2,
    contents: impl FnOnce(&mut Ui, bool) -> bool,
) {
    let ctx = ui.ctx().clone();
    let active = Id::new("picker-active");
    let id = ui.make_persistent_id(("choices", key));
    let mut open = ctx.data(|d| d.get_temp::<String>(active)).as_deref() == Some(key);
    let (rect, r) = ui.allocate_exact_size(vec2(width.max(52.), 27.), Sense::click());
    #[cfg(test)]
    ctx.data_mut(|d| d.insert_temp(Id::new(("trigger", key)), rect.center()));
    let clicked = r.clicked();
    if clicked {
        open = !open;
        ctx.data_mut(|d| d.insert_temp(active, if open { key.to_owned() } else { String::new() }));
    }
    ui.painter().rect_filled(
        rect,
        6,
        if open || r.hovered() {
            Color32::from_gray(58)
        } else {
            SEL
        },
    );
    let mut text = rect.shrink2(vec2(9., 0.));
    text.max.x -= 17.;
    clipped_title(ui, text, label, Color32::from_gray(240));
    (if open { Icon::Up } else { Icon::Down }).draw(
        ui.painter(),
        rect.right_center() - vec2(13., 0.),
        11.,
        MUTED,
    );
    r.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label);
    if clicked && open {
        ctx.data_mut(|d| d.insert_temp(id.with("focus"), true));
    }
    let a = ctx.animate_bool_with_time(id.with("opacity"), open, 0.105);
    if a <= 0. {
        return;
    }
    let screen = ctx.content_rect().shrink(8.);
    let above = rect.top() - screen.top();
    let below = screen.bottom() - rect.bottom();
    let up = above > below && (key == "model" || below < size.y + 8.);
    let w = size.x.min(screen.width());
    let h = size.y.min((if up { above } else { below }) - 8.).max(50.);
    let x = if key == "model" {
        rect.left()
    } else {
        rect.right() - w
    }
    .clamp(screen.left(), (screen.right() - w).max(screen.left()));
    let gap = 3. + a * 3.;
    let y = if up {
        rect.top() - gap
    } else {
        rect.bottom() + gap
    };
    let area = Area::new(id)
        .order(Order::Foreground)
        .movable(false)
        .fade_in(false)
        .interactable(open)
        .pivot(if up {
            Align2::LEFT_BOTTOM
        } else {
            Align2::LEFT_TOP
        })
        .fixed_pos(pos2(x, y))
        .default_size(vec2(w, h))
        .show(&ctx, |ui| {
            ui.set_opacity(a);
            compact(ui);
            ui.spacing_mut().item_spacing = vec2(4., 0.);
            card(CARD, 9, 7)
                .stroke(Stroke::new(1_f32, Color32::from_gray(53)))
                .shadow(Shadow {
                    offset: [0, 6],
                    blur: 18,
                    spread: 1,
                    color: Color32::from_black_alpha(105),
                })
                .show(ui, |ui| {
                    ui.set_width(w - 16.);
                    ui.set_max_height(h - 16.);
                    if !open {
                        ui.disable();
                    }
                    contents(
                        ui,
                        ctx.data_mut(|d| d.remove_temp::<bool>(id.with("focus")))
                            .unwrap_or(false),
                    )
                })
                .inner
        });
    if open
        && (area.inner
            || ctx.input(|i| {
                i.key_pressed(Key::Escape)
                    || (!clicked
                        && i.pointer.any_pressed()
                        && i.pointer
                            .interact_pos()
                            .is_some_and(|p| !area.response.rect.contains(p) && !rect.contains(p)))
            }))
    {
        ctx.data_mut(|d| d.remove::<String>(active));
        ctx.request_repaint();
    }
}
pub(super) fn select(ui: &mut Ui, key: &str, w: f32, ix: &mut usize, names: &[&str]) -> bool {
    let old = *ix;
    menu(
        ui,
        key,
        names.get(old).copied().unwrap_or("Selecionar"),
        w,
        vec2(w.max(184.), 16. + 32. * names.len() as f32),
        |ui, _| {
            let mut close = false;
            ScrollArea::vertical()
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    for (i, n) in names.iter().enumerate() {
                        if row(ui, n, i == old, false) {
                            *ix = i;
                            close = true;
                        }
                    }
                });
            close
        },
    );
    *ix != old
}
fn title(ui: &mut Ui, text: &str) {
    ui.add_space(9.);
    ui.horizontal(|ui| {
        ui.add_space(6.);
        ui.label(RichText::new(text).size(12.5).color(MUTED).strong());
    });
    ui.add_space(4.);
}
impl Pet {
    pub(super) fn model_picker(&mut self, ui: &mut Ui, small: bool) {
        let mut choice = None;
        let mut configure = false;
        let mut detail = self.data.detail;
        let mut label = if self.data.model.is_empty() {
            "Escolher modelo".into()
        } else {
            self.data.model.clone()
        };
        if let Some(level) = detail.and_then(|i| LEVELS.get(i)) {
            label.push_str(&format!("   {level}"));
        }
        let width = if small {
            118.
        } else {
            (ui.painter()
                .layout_no_wrap(label.clone(), FontId::proportional(14.), Color32::WHITE)
                .size()
                .x
                + 42.)
                .max(120.)
                .min((ui.available_width() * 0.42).min(300.))
        };
        menu(ui, "model", &label, width, vec2(424., 390.), |ui, first| {
            let key = Id::new("model-query");
            let mut query = if first {
                String::new()
            } else {
                ui.ctx()
                    .data(|d| d.get_temp::<String>(key))
                    .unwrap_or_default()
            };
            let search = ui.add(
                TextEdit::singleline(&mut query)
                    .hint_text("Buscar modelos")
                    .desired_width(f32::INFINITY)
                    .margin(8)
                    .background_color(SEL),
            );
            if first {
                search.request_focus();
            }
            let q = query.trim().to_lowercase();
            ui.ctx().data_mut(|d| d.insert_temp(key, query));
            ui.add_space(4.);
            let list_h = (ui.available_height() - 49.).max(32.);
            let scroll = ScrollArea::vertical()
                .id_salt("models")
                .auto_shrink([false, false])
                .max_height(list_h);
            let scroll = if search.changed() || first {
                scroll.vertical_scroll_offset(0.)
            } else {
                scroll
            };
            scroll.show(ui, |ui| {
                let providers = &self.data.providers;
                let selected = |i, m: &str| i == self.data.active && m == self.data.model;
                let mut recent = vec![];
                if q.is_empty() {
                    if let Some(p) = providers.get(self.data.active)
                        && p.ready()
                        && p.enabled.contains(&self.data.model)
                    {
                        recent.push((self.data.active, &self.data.model));
                    }
                    for (name, m) in &self.data.recent_models {
                        if let Some(i) = providers
                            .iter()
                            .position(|p| p.ready() && p.name == *name && p.enabled.contains(m))
                            && !recent.contains(&(i, m))
                        {
                            recent.push((i, m));
                        }
                    }
                    if !recent.is_empty() {
                        title(ui, "Recentes");
                    }
                    for (i, m) in recent.into_iter().take(3) {
                        if row(ui, m, selected(i, m), true) {
                            choice = Some((i, m.clone()));
                        }
                    }
                }
                let mut any = false;
                for (i, p) in providers.iter().enumerate().filter(|(_, p)| p.ready()) {
                    let mut heading = false;
                    for m in &p.enabled {
                        if !q.is_empty()
                            && !m.to_lowercase().contains(&q)
                            && !p.name.to_lowercase().contains(&q)
                        {
                            continue;
                        }
                        if !heading {
                            title(ui, &p.name);
                            heading = true;
                            any = true;
                        }
                        if row(ui, m, selected(i, m), true) {
                            choice = Some((i, m.clone()));
                        }
                    }
                }
                if !any {
                    title(ui, "Nenhum modelo encontrado");
                }
                ui.add_space(5.);
                if ui
                    .weak("Configurar provedores")
                    .interact(Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    configure = true;
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Detalhe").size(12.).color(MUTED));
                let w = (ui.available_width() - 12.) / 3.;
                for (i, name) in LEVELS.iter().enumerate() {
                    if ui
                        .add_sized(
                            [w, 25.],
                            Button::new(*name).frame(detail == Some(i)).fill(
                                if detail == Some(i) {
                                    LINE
                                } else {
                                    Color32::TRANSPARENT
                                },
                            ),
                        )
                        .on_hover_text("Detalhe da resposta • clique novamente para usar o padrão")
                        .clicked()
                    {
                        detail = if detail == Some(i) { None } else { Some(i) };
                    }
                }
            });
            choice.is_some() || configure
        });
        if configure {
            self.page = Page::Settings;
            self.section = 1;
        }
        if choice.is_some() || detail != self.data.detail {
            if let Some((i, m)) = choice {
                let recent = &mut self.data.recent_models;
                for (ix, model) in [(self.data.active, &self.data.model), (i, &m)] {
                    let pair = (self.data.providers[ix].name.clone(), model.clone());
                    recent.retain(|v| *v != pair);
                    recent.insert(0, pair);
                }
                recent.truncate(3);
                self.data.active = i;
                self.data.model = m;
            }
            self.data.detail = detail;
            self.save();
        }
    }
}
