use super::*;
use crate::app::life::{ACTIONS, NAMES, USES, period};
use chrono::{Local, Timelike};
mod arcade;
mod art;
const FOX: usize = 16;
const ORDER: [usize; 16] = [0, 5, 7, 1, 2, 8, 9, 10, 11, 12, 13, 14, 15, 4, 3, 6];
const EXTRA: [&str; 8] = [
    "Tapete",
    "Luminária",
    "Sofá",
    "Quadro",
    "Aquário",
    "Cacto",
    "Mesa",
    "Relógio",
];
fn name(i: usize) -> &'static str {
    if i < 8 {
        NAMES[i]
    } else if i == FOX {
        "Fox"
    } else {
        EXTRA[i - 8]
    }
}

pub(crate) struct State {
    drag: Option<(usize, Vec2, bool)>,
    pending: Option<usize>,
    page: usize,
    options: bool,
    editing: bool,
    game: Option<arcade::Console>,
    loaded: bool,
    love: Option<Instant>,
    #[cfg(test)]
    areas: Option<(Rect, Rect)>,
    next: Instant,
    desk: Instant,
    seed: u64,
    run: Option<(usize, Instant, Vec2)>,
    fox: Vec2,
}
impl Default for State {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            drag: None,
            pending: None,
            page: 0,
            options: false,
            editing: false,
            game: None,
            loaded: false,
            love: None,
            #[cfg(test)]
            areas: None,
            next: now + Duration::from_secs(15),
            desk: now + Duration::from_secs(45),
            seed: Local::now().timestamp_micros() as u64,
            run: None,
            fox: vec2(161., 141.),
        }
    }
}
impl State {
    pub(crate) fn lock(&mut self) {
        self.editing = false;
        self.pending = None;
        self.drag = None;
    }

    fn roll(&mut self) -> u64 {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.seed >> 16
    }
}
impl Pet {
    pub(super) fn desktop_life(&mut self, ctx: &Context, blocked: bool) {
        let now = Instant::now();
        let state = &mut self.den_ui;
        if !self.data.den.autonomy
            || self.data.animation.frequency == 0
            || self.data.animation.locked
        {
            return;
        }
        if blocked || self.fox.sleeping() {
            state.desk = now + Duration::from_secs(55);
            return;
        }
        if now >= state.desk {
            let roll = state.roll();
            state.desk = now + Duration::from_secs(160 + roll % 240);
            let clock = Local::now();
            if self.fox.idle()
                && period(clock.hour()) != 3
                && let Some(a) = self.data.choice(clock.hour(), roll, true)
            {
                self.fox.react(ACTIONS[a]);
                self.data.den.recover(clock.timestamp());
                self.data
                    .den
                    .experience(a, period(clock.hour()), false, true);
                self.save();
            }
        }
        ctx.request_repaint_after(self.den_ui.desk.saturating_duration_since(now));
    }
    fn begin_den(&mut self, a: usize, manual: bool) {
        let now = Instant::now();
        let clock = Local::now();
        let st = &mut self.den_ui;
        st.run = Some((a, now, st.fox));
        st.next = now + Duration::from_secs(35 + st.roll() % 65);
        self.data.den.recover(clock.timestamp());
        self.data
            .den
            .experience(a, period(clock.hour()), manual, false);
    }
    pub(super) fn den_panel(&mut self, ui: &mut Ui) {
        compact(ui);
        let now = Instant::now();
        let clock = Local::now();
        let block = period(clock.hour());
        let quiet = self.quiet_life()
            || !self.status().is_empty()
            || self.data.chats.iter().any(|c| c.working.is_some());
        if !self.den_ui.loaded {
            self.den_ui.fox = place(FOX, Vec2::from(self.data.den.fox));
            self.den_ui.loaded = true;
        }
        let mut dirty = false;
        if self.data.den.autonomy
            && !quiet
            && !self.den_ui.editing
            && self.den_ui.drag.is_none()
            && self.den_ui.pending.is_none()
            && self.den_ui.game.is_none()
            && !self.den_ui.options
            && self.data.animation.frequency != 0
        {
            if now >= self.den_ui.next {
                let roll = self.den_ui.roll();
                self.data.den.recover(clock.timestamp());
                self.den_ui.next = now + Duration::from_secs(55);
                if let Some(a) = self.data.choice(clock.hour(), roll, false) {
                    self.begin_den(a, false);
                    dirty = true;
                }
            }
            ui.ctx()
                .request_repaint_after(self.den_ui.next.saturating_duration_since(now));
        } else {
            self.den_ui.next = now + Duration::from_secs(25);
        }
        let mut request = None;
        let st = &mut self.den_ui;
        let d = &mut self.data.den;
        let mut dragged = false;
        let mut return_id = None;
        let mut open = None;
        let size = ui.available_size();
        let mut panel = |ui: &mut Ui| {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if st.options {
                        "× Fechar"
                    } else {
                        "☰ Opções"
                    })
                    .clicked()
                {
                    st.options = !st.options;
                }
                ui.heading("Toca da Sara");
                ui.colored_label(
                    PEACH,
                    if quiet {
                        "Momento tranquilo"
                    } else if let Some((a, _, _)) = st.run {
                        USES[a]
                    } else if d.energy < 25 {
                        "Sonolenta"
                    } else if d.mood > 75 {
                        "Animada"
                    } else {
                        "Sossegada"
                    },
                );
                ui.add_space(8.);
                for (label, v, col) in [
                    ("Energia", d.energy, 0x8ddab0),
                    ("Humor", d.mood, 0xffba91),
                    ("Curiosidade", d.curiosity, 0xb4a3fc),
                ] {
                    ui.label(RichText::new(label).size(12.).color(MUTED));
                    let (r, _) = ui.allocate_exact_size(vec2(46., 5.), Sense::hover());
                    ui.painter().rect_filled(r, 3, LINE);
                    ui.painter().rect_filled(
                        Rect::from_min_size(r.min, vec2(r.width() * v as f32 / 100., 5.)),
                        3,
                        art::rgb(col),
                    );
                }
            });
            if st.options {
                Frame::NONE
                    .fill(SIDE)
                    .inner_margin(9)
                    .corner_radius(8)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (i, label) in ["Mel", "Ameixa", "Bosque"].iter().enumerate() {
                                dirty |= ui.selectable_value(&mut d.theme, i, *label).changed();
                            }
                            dirty |= ui.checkbox(&mut d.lit, "Luzes").changed();
                            dirty |= ui.checkbox(&mut d.garland, "Bandeirinhas").changed();
                            dirty |= ui
                                .checkbox(&mut d.autonomy, "Escolhas espontâneas")
                                .changed();
                            dirty |= ui.checkbox(&mut d.learn, "Aprender com o uso").changed();
                        });
                        ui.collapsing("Hábitos e diário", |ui| {
                            if let Some(a) = d.favorite() {
                                ui.label(format!(
                                    "Preferência • {} · {} usos",
                                    USES[a], d.visits[a]
                                ));
                            }
                            if let Some(a) = (0..16).max_by_key(|&a| d.habits[block][a])
                                && d.habits[block][a] >= 5
                            {
                                ui.label(format!("Hábito neste horário • {}", USES[a]));
                            }
                            if let Some(a) = d.last
                                && let Some(b) = (0..16).max_by_key(|&i| d.pairs[a][i])
                                && d.pairs[a][b] >= 4
                            {
                                ui.label(format!("Combinação • {} → {}", USES[a], USES[b]));
                            }
                            if let Some(a) = d.last
                                && d.learn
                                && !d.rated
                            {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(USES[a]);
                                    for (label, ok) in
                                        [("Mais vezes", true), ("Menos vezes", false)]
                                    {
                                        if ui.button(label).clicked() {
                                            d.rate(ok);
                                            dirty = true;
                                        }
                                    }
                                });
                            }
                            for entry in &d.journal {
                                ui.label(entry);
                            }
                            ui.horizontal_wrapped(|ui| {
                                if ui.small_button("Limpar diário").clicked() {
                                    d.journal.clear();
                                    dirty = true;
                                }
                                if ui.small_button("Esquecer hábitos").clicked() {
                                    d.pairs = [[0; 16]; 16];
                                    d.previous = None;
                                    d.gesture = None;
                                    d.likes = [0; 16];
                                    d.habits = [[0; 16]; 4];
                                    d.visits = [0; 16];
                                    d.last = None;
                                    dirty = true;
                                }
                            });
                        });
                    });
            }
            ui.add_space(3.);
            let scale = (ui.available_width() / 400.).min(((size.y - 197.) / 188.).max(1.32));
            let extent = vec2(400., 188.) * scale;
            let (full, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), extent.y), Sense::hover());
            let area = Rect::from_center_size(full.center(), extent);
            if let Some(game) = &mut st.game {
                let (close, changed) = game.show(ui, area, &mut d.records);
                dirty |= changed;
                if close {
                    st.game = None;
                    ui.ctx().request_repaint();
                }
                ui.label("Use Sair para voltar à toca.");
                return;
            }
            let canvas = art::Canvas {
                p: ui.painter_at(area),
                origin: area.min,
                s: scale,
            };
            canvas.room(d.theme, d.lit, block, d.garland);
            let pointer = ui.input(|i| i.pointer.interact_pos());
            let local = |pos: Pos2| (pos - area.min) / scale;
            let mut pose = motion::Pose::still(24, 100);
            let mut effect = None;
            if let Some((a, at, start)) = st.run
                && let Some(coords) = d.layout[a / 2]
            {
                let pt = Vec2::from(coords);
                let target = place(
                    FOX,
                    pt + if a == 1 {
                        vec2(0., -19.)
                    } else {
                        vec2(if pt.x < 200. { 37. } else { -37. }, 0.)
                    },
                );
                let t = now.duration_since(at).as_secs_f32();
                let walk = ((target - start).length() / 145.).clamp(0.15, 2.6);
                if t < walk {
                    let f = t / walk;
                    st.fox = start + (target - start) * f * f * (3. - 2. * f);
                    pose.frame = 29 + (t * 12.) as usize % 8;
                    pose.flip = target.x > start.x;
                    ui.ctx().request_repaint_after(Duration::from_millis(33));
                } else {
                    st.fox = target;
                    let ms = ((t - walk) * 1000.) as u64;
                    let act = ACTIONS[a];
                    let len = if act == Act::Sleep {
                        18000
                    } else if act == Act::Jump {
                        act.length()
                    } else {
                        act.length() * 2
                    };
                    if ms < len {
                        pose = if act == Act::Sleep {
                            act.pose(if ms < 4900 {
                                ms
                            } else if ms >= len - 500 {
                                4900 + ms - (len - 500)
                            } else {
                                500 + (ms - 500) % 2200
                            })
                        } else {
                            act.pose(ms % act.length())
                        };
                        pose.flip = pt.x > 200.;
                        effect = Some((a, ms as f32 / 1000.));
                        ui.ctx().request_repaint_after(Duration::from_millis(
                            if act == Act::Sleep { 120 } else { 45 },
                        ));
                    } else {
                        st.run = None;
                    }
                }
            }
            if let Some(at) = st.love {
                let ms = now.duration_since(at).as_millis() as u64;
                if ms < Act::Pet.length() {
                    pose = Act::Pet.pose(ms);
                    ui.ctx().request_repaint_after(Duration::from_millis(90));
                } else {
                    st.love = None;
                }
            }
            let board = ui.interact(area, Id::new("den-floor"), Sense::click());
            if st.editing
                && board.clicked()
                && let Some(id) = st.pending.take()
                && let Some(p) = pointer
            {
                st.drag = Some((id, Vec2::ZERO, true));
                dragged = area.contains(p);
            }
            let mut list: Vec<_> = d
                .layout
                .iter()
                .enumerate()
                .filter_map(|(id, v)| v.map(|pt| (id, Vec2::from(pt))))
                .collect();
            list.sort_by_key(|(i, p)| if *i == 8 { 0 } else { p.y as usize });
            list.push((FOX, st.fox));
            for (id, pt) in list {
                if st.drag.is_some_and(|(i, _, _)| i == id) {
                    continue;
                }
                let dim = if id == FOX {
                    Vec2::splat(43.)
                } else {
                    art::dimensions(id)
                };
                let rect = Rect::from_center_size(
                    area.min + (pt - vec2(0., dim.y / 2.)) * scale,
                    dim * scale,
                );
                if id == FOX {
                    canvas.box_at(pt.x - 13., pt.y - 2., 26., 3., 0x78434a);
                    self.fox.paint(ui, rect.center(), 43. * scale, pose);
                } else {
                    canvas.item(id, pt, effect.filter(|(a, _)| a / 2 == id).map(|(_, t)| t));
                }
                if st.pending.is_some() {
                    continue;
                }
                let movable = id == FOX || st.editing;
                let r = ui
                    .interact(rect, Id::new(("placed", id)), Sense::click_and_drag())
                    .on_hover_cursor(if movable {
                        CursorIcon::Grab
                    } else {
                        CursorIcon::PointingHand
                    });
                if movable && r.drag_started_by(PointerButton::Primary) {
                    let start = ui
                        .input(|i| i.pointer.press_origin())
                        .unwrap_or(rect.center());
                    st.drag = Some((id, pt - local(start), false));
                    st.run = None;
                }
                if r.drag_stopped() {
                    dragged = true;
                }
                if st.editing && id != FOX && r.secondary_clicked() {
                    return_id = Some(id);
                }
                if r.clicked() {
                    if id == FOX {
                        st.love = Some(now);
                        st.run = None;
                        d.mood = (d.mood + 2).min(100);
                        dirty = true;
                    } else if matches!(id, 5 | 7) {
                        open = Some(id);
                        st.run = None;
                    } else if id < 8 {
                        request = Some(if id == 0 && d.last != Some(1) {
                            1
                        } else if id == 0 {
                            0
                        } else {
                            2 * id + usize::from(d.last == Some(2 * id))
                        });
                    } else if id == 9 {
                        d.lit = !d.lit;
                        dirty = true;
                    }
                }
                if r.hovered() {
                    r.on_hover_text(if id == FOX {
                        "Arraste a Fox"
                    } else if id == 7 {
                        "Abrir os quatro jogos"
                    } else if id == 5 {
                        "Tocar piano"
                    } else {
                        name(id)
                    });
                }
            }
            ui.add_space(3.);
            let page_count = if ui.available_width() < 630. { 4 } else { 8 };
            let pages = 16 / page_count;
            st.page %= pages;
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(!st.editing, "Fixar")
                    .on_hover_text("Manter os objetos no lugar")
                    .clicked()
                {
                    st.lock();
                }
                if ui
                    .selectable_label(st.editing, "Editar")
                    .on_hover_text("Adicionar, mover e guardar objetos")
                    .clicked()
                {
                    st.editing = true;
                }
                ui.separator();
                ui.label(RichText::new("Inventário").strong().size(16.));
                ui.colored_label(PEACH, format!("{}/{}", st.page + 1, pages));
                let width = (ui.available_width() - 80.).max(20.);
                ui.add_sized(
                    [width, 21.],
                    Label::new(
                        RichText::new(if !st.editing {
                            "Objetos fixos  ·  Clique para usar".into()
                        } else if let Some(id) = st.pending {
                            format!("{} • clique no destino", name(id))
                        } else if st.drag.is_some() {
                            "Solte aqui para guardar".into()
                        } else {
                            "Arraste para decorar  ·  Clique para usar".into()
                        })
                        .color(MUTED)
                        .size(13.),
                    )
                    .truncate(),
                );
                if ui.button(" ‹ ").clicked() {
                    st.page = (st.page + pages - 1) % pages;
                }
                if ui.button(" › ").clicked() {
                    st.page = (st.page + 1) % pages;
                }
            });
            let width =
                ((ui.available_width() - 6. * (page_count - 1) as f32) / page_count as f32).floor();
            let (tray, _) = ui.allocate_exact_size(vec2(ui.available_width(), 91.), Sense::hover());
            #[cfg(test)]
            {
                st.areas = Some((area, tray));
            }
            for k in 0..page_count {
                let id = ORDER[st.page * page_count + k];
                let at = tray.min + vec2((width + 6.) * k as f32, 0.);
                let card = Rect::from_min_size(at, vec2(width, 90.));
                let r = ui
                    .interact(
                        card,
                        Id::new(("item", id)),
                        if st.editing {
                            Sense::click_and_drag()
                        } else {
                            Sense::hover()
                        },
                    )
                    .on_hover_cursor(if st.editing {
                        CursorIcon::Grab
                    } else {
                        CursorIcon::Default
                    });
                ui.painter().rect_filled(
                    card,
                    9,
                    if st.pending == Some(id) {
                        art::rgb(0x694932)
                    } else if r.hovered() {
                        SEL
                    } else {
                        CARD
                    },
                );
                let dim = art::dimensions(id);
                let zoom = (49. / dim.y).min((width - 9.) / dim.x).min(1.55);
                let c = art::Canvas {
                    origin: card.center_top() + vec2(0., 32. + zoom * dim.y / 2.),
                    p: ui.painter_at(card),
                    s: zoom,
                };
                c.item(id, Vec2::ZERO, None);
                if d.layout[id].is_some() {
                    ui.painter().circle_filled(
                        card.right_top() + vec2(-9., 9.),
                        3.5,
                        art::rgb(0x8adfbd),
                    );
                }
                ui.painter().text(
                    card.center_bottom() - vec2(0., 15.),
                    Align2::CENTER_CENTER,
                    name(id),
                    FontId::proportional(13.),
                    PEACH,
                );
                if !st.editing {
                    r.on_hover_text("Clique em Editar para alterar a decoração");
                    continue;
                }
                if r.clicked() {
                    st.pending = if st.pending == Some(id) {
                        None
                    } else {
                        Some(id)
                    };
                }
                if r.secondary_clicked() {
                    return_id = Some(id);
                }
                if r.drag_started_by(PointerButton::Primary) {
                    st.pending = None;
                    st.drag = Some((id, vec2(0., dim.y / 2.), true));
                    st.run = None;
                }
                if r.drag_stopped() {
                    dragged = true;
                }
            }
            if let Some((id, offset, from_tray)) = st.drag
                && (st.editing || id == FOX)
            {
                if let Some(pos) = pointer {
                    let inside = area.contains(pos);
                    let dest = place(id, local(pos) + offset);
                    if inside {
                        if id == FOX {
                            self.fox.draw(
                                ui,
                                area.min + (dest - vec2(0., 21.5)) * scale,
                                43. * scale,
                                21,
                            );
                        } else {
                            canvas.item(id, dest, None);
                        }
                    } else if id != FOX {
                        let ghost = art::Canvas {
                            origin: pos + vec2(0., 16.),
                            s: 1.,
                            p: ui
                                .ctx()
                                .layer_painter(LayerId::new(Order::Tooltip, Id::new("carry"))),
                        };
                        ghost.item(id, Vec2::ZERO, None);
                    }
                    if dragged || ui.input(|i| i.pointer.primary_released()) {
                        if inside {
                            if id == FOX {
                                st.fox = dest;
                                d.fox = [dest.x, dest.y];
                            } else {
                                if id < 8 {
                                    d.gift(id);
                                }
                                d.layout[id] = Some([dest.x, dest.y]);
                            }
                            dirty = true;
                        } else if tray.contains(pos) && id != FOX && !from_tray {
                            return_id = Some(id);
                        }
                        st.drag = None;
                        st.next = now + Duration::from_secs(35);
                        ui.ctx().request_repaint();
                    }
                }
                if !ui.input(|i| i.pointer.primary_down()) {
                    st.drag = None;
                }
            }
            if ui.input(|i| i.pointer.secondary_clicked()) {
                st.pending = None;
            }
            ui.label(RichText::new(if st.editing{"Para guardar, arraste até a bandeja ou clique com o botão direito. Ao sair, os objetos ficam fixos."}else{"A Fox continua livre. Clique em Editar para mudar a decoração."}).size(12.).color(MUTED));
        };
        ScrollArea::vertical()
            .id_salt("den")
            .auto_shrink([false, false])
            .show(ui, &mut panel);
        if st.editing
            && let Some(id) = return_id
        {
            d.layout[id] = None;
            st.run = None;
            st.pending = None;
            dirty = true;
        }
        if let Some(id) = open {
            st.game = Some(arcade::Console::new(id == 5, st.roll()));
            d.note(format!("Abriu • {}", name(id)));
            dirty = true;
        }
        if let Some(a) = request {
            self.begin_den(a, true);
            dirty = true;
        }
        if dirty {
            self.save();
            ui.ctx().request_repaint();
        }
    }
}
fn place(id: usize, p: Vec2) -> Vec2 {
    let dim = if id == FOX {
        Vec2::splat(43.)
    } else {
        art::dimensions(id)
    };
    let m = dim.x * 0.5 + 2.;
    vec2(
        p.x.clamp(m, 400. - m),
        p.y.clamp(
            if matches!(id, 11 | 15) {
                dim.y + 6.
            } else if id == FOX {
                65.
            } else {
                80.
            },
            184.,
        ),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
    fn frame(ctx: &Context, app: &mut Pet, events: Vec<egui::Event>) -> FullOutput {
        ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 800.))),
                events,
                ..Default::default()
            },
            |ui| app.desktop(ui),
        )
    }
    fn click(ctx: &Context, app: &mut Pet, pos: Pos2) {
        for pressed in [true, false] {
            frame(
                ctx,
                app,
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
        frame(ctx, app, vec![]);
    }
    fn setup() -> (Context, Pet) {
        let ctx = Context::default();
        super::super::style(&ctx);
        let mut app = Pet::new(&ctx, Default::default());
        app.full = true;
        app.sidebar = true;
        app.page = Page::Den;
        (ctx, app)
    }

    fn drag(ctx: &Context, app: &mut Pet, from: Pos2, to: Pos2) {
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(
            ctx,
            app,
            vec![egui::Event::PointerMoved(from), button(from, true)],
        );
        for t in [0.2, 0.6, 1.] {
            frame(ctx, app, vec![egui::Event::PointerMoved(from.lerp(to, t))]);
        }
        frame(ctx, app, vec![button(to, false)]);
        frame(ctx, app, vec![]);
    }
    fn mode(ctx: &Context, app: &mut Pet, name: &str) {
        let frame = frame(ctx, app, vec![]);
        let pos = frame
            .shapes
            .iter()
            .find_map(|s| {
                if let egui::Shape::Text(t) = &s.shape
                    && t.galley.text() == name
                {
                    Some(t.pos + t.galley.size() * 0.5)
                } else {
                    None
                }
            })
            .unwrap();
        click(ctx, app, pos);
        assert_eq!(app.den_ui.editing, name == "Editar");
    }
    #[test]
    fn lock_and_leave() {
        let (ctx, mut app) = setup();
        app.data.den.layout[5] = Some([80., 120.]);
        frame(&ctx, &mut app, vec![]);
        frame(&ctx, &mut app, vec![]);
        assert!(!app.den_ui.editing);
        let (room, tray) = app.den_ui.areas.unwrap();
        let at = |x, y| room.min + vec2(x, y) * room.width() / 400.;
        let item = tray.left_center() + vec2(55., 0.);
        let original = app.data.den.layout;
        drag(&ctx, &mut app, at(80., 100.), at(162., 120.));
        drag(&ctx, &mut app, item, at(280., 120.));
        for pressed in [true, false] {
            frame(
                &ctx,
                &mut app,
                vec![
                    egui::Event::PointerMoved(at(80., 100.)),
                    egui::Event::PointerButton {
                        pos: at(80., 100.),
                        button: PointerButton::Secondary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        assert_eq!(app.data.den.layout, original);
        drag(&ctx, &mut app, at(200., 116.), at(267., 124.));
        assert!((app.data.den.fox[0] - 267.).abs() < 1.);
        click(&ctx, &mut app, at(80., 100.));
        assert!(app.den_ui.game.take().unwrap().piano);
        frame(&ctx, &mut app, vec![]);
        mode(&ctx, &mut app, "Editar");
        drag(&ctx, &mut app, at(80., 100.), at(140., 100.));
        assert_ne!(app.data.den.layout, original);
        let moved = app.data.den.layout;
        click(&ctx, &mut app, item);
        assert!(app.den_ui.pending.is_some());
        mode(&ctx, &mut app, "Fixar");
        assert!(app.den_ui.pending.is_none());
        drag(&ctx, &mut app, at(140., 100.), item);
        assert_eq!(app.data.den.layout, moved);
        mode(&ctx, &mut app, "Editar");
        click(&ctx, &mut app, pos2(95., 154.));
        assert!(app.page == Page::Tasks && !app.den_ui.editing);
        click(&ctx, &mut app, pos2(95., 192.));
        assert!(app.page == Page::Den && !app.den_ui.editing);
        mode(&ctx, &mut app, "Editar");
        let _ = ctx.run_ui(RawInput::default(), |ui| app.expand(ui.ctx(), false));
        assert!(!app.den_ui.editing);
        let saved = Data::load().unwrap();
        assert_eq!(saved.den.layout, moved);
        assert!(!Pet::new(&ctx, saved).den_ui.editing);
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn free_placement_and_toys() {
        let (ctx, mut app) = setup();
        frame(&ctx, &mut app, vec![]);
        frame(&ctx, &mut app, vec![]);
        mode(&ctx, &mut app, "Editar");
        let (area, tray) = app.den_ui.areas.unwrap();
        assert!(app.data.den.layout.iter().all(Option::is_none));
        let at = |x, y| area.min + vec2(x, y) * (area.width() / 400.);
        let card = |i: f32| tray.left_center() + vec2((i + 0.5) * tray.width() / 8., 0.);
        drag(&ctx, &mut app, at(200., 116.), at(267., 124.));
        assert!(
            (app.data.den.fox[0] - 267.).abs() < 1.,
            "{:?}",
            app.data.den.fox
        );
        drag(&ctx, &mut app, card(0.), at(65., 99.));
        assert!(app.data.den.layout[0].is_some());
        drag(&ctx, &mut app, at(65., 99.), at(76., 103.));
        assert!((app.data.den.layout[0].unwrap()[0] - 76.).abs() < 1.);
        click(&ctx, &mut app, at(76., 103.));
        assert_eq!(app.data.den.last, Some(1));
        drag(&ctx, &mut app, at(76., 103.), card(0.));
        assert!(app.data.den.layout[0].is_none());
        for (id, i, x) in [(5, 1., 165.), (7, 2., 325.)] {
            drag(&ctx, &mut app, card(i), at(x, 110.));
            assert!(app.data.den.layout[id].is_some());
            click(&ctx, &mut app, at(x, 110.));
            assert_eq!(app.den_ui.game.as_ref().unwrap().piano, id == 5);
            app.den_ui.game = None;
            frame(&ctx, &mut app, vec![]);
        }
        assert_eq!(Data::load().unwrap().den.layout, app.data.den.layout);
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn focus_and_autonomy() {
        let (ctx, mut app) = setup();
        app.data.den.layout[0] = Some([100., 120.]);
        app.den_ui.next = Instant::now();
        app.data.countdown(
            crate::app::daily::Kind::Focus,
            600,
            crate::app::agenda::now(),
        );
        frame(&ctx, &mut app, vec![]);
        assert!(app.den_ui.run.is_none());
        app.data.tasks.clear();
        app.den_ui.next = Instant::now();
        frame(&ctx, &mut app, vec![]);
        assert!(app.den_ui.run.is_some());
        std::fs::remove_file(Data::path().unwrap()).unwrap();
    }
    #[test]
    fn render_room() {
        let (ctx, mut app) = setup();
        app.data.den.owned = [true; 8];
        for (id, x, y) in [
            (0, 58., 127.),
            (5, 141., 106.),
            (7, 355., 123.),
            (1, 278., 94.),
            (2, 311., 105.),
            (8, 207., 166.),
            (9, 105., 113.),
            (10, 265., 161.),
            (11, 65., 47.),
            (12, 140., 172.),
            (15, 315., 44.),
        ] {
            app.data.den.layout[id] = Some([x, y]);
        }
        app.data.den.fox = [198., 151.];
        let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false);
        let mut pixels = vec![[0u8; 4]; 1280 * 800];
        for _ in 0..3 {
            let out = frame(&ctx, &mut app, vec![]);
            let meshes = ctx.tessellate(out.shapes, out.pixels_per_point);
            pixels.fill([0; 4]);
            renderer.render(
                &mut BufferMutRef::new(&mut pixels, 1280, 800),
                &meshes,
                &out.textures_delta,
                out.pixels_per_point,
            );
        }
        assert!(pixels.iter().filter(|p| p[3] > 0).count() > 900000);
        if std::env::var_os("SARA_DEN_PREVIEW").is_some() {
            std::fs::write("target/den17.raw", pixels.as_flattened()).unwrap();
        }
    }
}
