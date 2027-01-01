use super::*;
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Toy {
    Ball,
    Feather,
    Bubbles,
    Treat,
    Butterfly,
}
use Toy::*;
impl Toy {
    pub fn pixels(self) -> [&'static str; 8] {
        match self {
            Butterfly => [
                "p......p", "pw.yy.wp", "ppyyyypp", ".bbyybb.", ".ppyyp..", "pwbyybwp", ".bb..bb.",
                "........",
            ],
            Ball => [
                "..rrrr..", ".rwwrrr.", "rwwrrrrr", "rrrwwwww", "wwwbbbbb", "bbbbbbbb", ".bbbbbb.",
                "..bbbb..",
            ],
            Feather => [
                ".....ppp", "....ppwp", "...ppwp.", "..ppwpp.", ".pbwb...", "..wb....", ".w......",
                "w.......",
            ],
            Bubbles => [
                "..bbbb..", ".bwtttb.", "bwtttttb", "bttttttb", "bttttttp", "bttttttp", ".btttpp.",
                "..bppp..",
            ],
            Treat => [
                "...gg.g.", "..gggg..", ".rrrrrr.", "rrwrrrrr", "rrrrryrr", ".ryrryr.", "..rrrr..",
                "...rr...",
            ],
        }
    }
    pub fn color(c: u8) -> Color32 {
        match c {
            b'w' => Color32::WHITE,
            b'r' => Color32::from_rgb(255, 73, 99),
            b'b' => Color32::from_rgb(77, 193, 250),
            b'p' => Color32::from_rgb(208, 138, 255),
            b'g' => Color32::LIGHT_GREEN,
            b'y' => Color32::GOLD,
            b't' => Color32::from_rgba_unmultiplied(100, 190, 255, 90),
            _ => Color32::TRANSPARENT,
        }
    }
}
#[derive(Default)]
pub(crate) struct Room {
    pub jump: Option<Instant>,
    pub lift: f32,
    pub game: Option<Game>,
}
pub(crate) struct Game {
    pub toy: Toy,
    pub fox: Vec2,
    pub items: [Vec2; 4],
    pub dragging: bool,
    pub paused: bool,
    flight: Option<(Vec2, Vec2, f32)>,
    size: Vec2,
    v: Vec2,
    held: bool,
    time: f32,
    glow: f32,
    right: bool,
    running: bool,
    hits: u32,
    player: u32,
}
fn limit(v: Vec2, max: f32) -> Vec2 {
    v.normalized() * v.length().min(max)
}
impl Game {
    pub fn new(toy: Toy) -> Self {
        Self {
            toy,
            fox: Vec2::ZERO,
            items: [Vec2::ZERO; 4],
            dragging: false,
            paused: false,
            flight: None,
            size: Vec2::ZERO,
            v: Vec2::ZERO,
            held: false,
            time: 0.,
            glow: 0.,
            right: false,
            running: false,
            hits: 0,
            player: 0,
        }
    }
    pub fn layout(&mut self, size: Vec2, start: Vec2) {
        if self.size == size {
            return;
        }
        self.size = size;
        self.fox = start.clamp(vec2(74., 83.), size - vec2(74., 83.));
        for (i, p) in self.items.iter_mut().enumerate() {
            *p = vec2(
                size.x * (0.14 + i as f32 * 0.24),
                size.y * (0.32 + i as f32 * 0.17),
            );
        }
        if self.toy == Butterfly {
            self.items[0] = self.fox;
            self.flutter();
        } else if self.toy != Bubbles {
            self.launch();
        }
    }
    fn flutter(&mut self) {
        let start = self.items[0];
        let x = if start.x > self.size.x * 0.5 {
            0.22
        } else {
            0.78
        };
        let y = if start.y > self.size.y * 0.5 {
            0.35
        } else {
            0.65
        };
        let end = vec2(self.size.x * x, self.size.y * y);
        self.flight = Some((start, end, self.time));
        self.held = false;
        self.glow = 0.;
    }
    pub fn folded(&self) -> bool {
        self.flight.is_some() && (self.time * 10.) as u32 % 2 == 1
    }
    pub fn launch(&mut self) {
        self.held = false;
        self.dragging = false;
        let dir = if self.fox.x > self.size.x / 2. {
            -1.
        } else {
            1.
        };
        self.items[0] = vec2(
            (self.fox.x + dir * 85.).clamp(20., self.size.x - 20.),
            (self.fox.y - 48.).max(20.),
        );
        self.v = vec2(if self.toy == Ball { dir * 440. } else { 0. }, -130.);
    }
    pub fn press(&mut self, i: usize) {
        match self.toy {
            Butterfly => self.flutter(),
            Bubbles => {
                self.player += 1;
                self.recycle(i);
            }
            Ball | Treat => {
                self.held = false;
                self.dragging = true;
                self.v = Vec2::ZERO;
            }
            Feather => {}
        }
    }
    fn recycle(&mut self, i: usize) {
        self.items[i].y = self.size.y - 21.;
        self.items[i].x = 24. + (self.items[i].x + self.size.x * 0.39) % (self.size.x - 48.);
    }
    pub fn tick(&mut self, dt: f32, cursor: Vec2, down: bool) {
        self.time += dt;
        self.glow = (self.glow - dt).max(0.);
        let end = self.size - Vec2::splat(20.);
        let at = cursor.clamp(Vec2::splat(20.), end);
        let mut index = 0;
        match self.toy {
            Butterfly => {
                if let Some((from, to, start)) = self.flight {
                    let t = ((self.time - start) / 2.6).min(1.);
                    let phase = std::f32::consts::PI * t;
                    let arc = vec2(
                        (phase * 4.).sin() * 48.,
                        (phase * 5.).sin() * self.size.y.min(800.) * 0.15,
                    );
                    self.items[0] =
                        (from + (to - from) * (t * t * (3. - 2. * t)) + arc * phase.sin())
                            .clamp(Vec2::splat(20.), end);
                    if t >= 1. {
                        self.flight = None;
                    }
                }
            }

            Bubbles => {
                for (i, p) in self.items.iter_mut().enumerate() {
                    p.y -= dt * (62. + i as f32 * 16.);
                    p.x = (p.x + dt * 39. * (self.time + i as f32).sin()).clamp(20., end.x);
                    if p.y < 20. {
                        p.y = end.y;
                    }
                }
                index = (0..4)
                    .min_by_key(|&i| (self.items[i] - self.fox).length_sq() as i32)
                    .unwrap();
            }
            Feather => {
                if (self.items[0] - at).length() > 1. {
                    self.held = false;
                }
                self.items[0] = at;
            }
            Ball | Treat => {
                let p = &mut self.items[0];
                if self.dragging {
                    if dt > 0. {
                        self.v = limit(self.v * 0.55 + (at - *p) * (0.45 / dt), 1600.);
                    }
                    *p = at;
                    if !down {
                        self.dragging = false;
                        if self.toy == Treat {
                            self.v = Vec2::ZERO;
                        }
                    }
                } else if !self.held {
                    self.v.x *= (-dt * 0.54).exp();
                    self.v.y += dt * 1500.;
                    *p += self.v * dt;
                    if p.x < 20. || p.x > end.x {
                        self.v.x *= -0.48;
                    }
                    if p.y < 20. {
                        self.v.y = self.v.y.abs();
                    }
                    if p.y >= end.y {
                        self.v.y = if self.toy == Ball && self.v.y > 140. {
                            -self.v.y * 0.52
                        } else {
                            0.
                        };
                        // Lose speed on impact, then apply time-based friction while rolling.
                        self.v.x *= if self.v.y < 0. {
                            0.68
                        } else {
                            (-dt * 8.).exp()
                        };
                    }
                    *p = p.clamp(Vec2::splat(20.), end);
                }
            }
        }
        let target = self.items[index];
        let delta = target.clamp(vec2(74., 83.), self.size - vec2(74., 83.)) - self.fox;
        self.running = false;
        if self.paused || self.dragging || self.held || self.glow > 0. {
            return;
        }
        if self.flight.is_some()
            || delta.length() > 32.
            || (matches!(self.toy, Ball | Treat)
                && (self.v.length() > 220. || target.y < end.y - 35.))
        {
            let speed = if self.toy == Butterfly {
                370.
            } else if self.toy == Bubbles {
                220.
            } else {
                540.
            };
            self.fox += limit(delta, speed * dt);
            self.running = true;
            if delta.x.abs() > 4. {
                self.right = delta.x > 0.;
            }
        } else {
            self.glow = 0.65;
            self.hits += 1;
            match self.toy {
                Bubbles => self.recycle(index),
                Butterfly => {
                    self.held = true;
                    let side = if self.fox.x > self.size.x * 0.5 {
                        -1.
                    } else {
                        1.
                    };
                    self.items[0] = self.fox + vec2(side * 51., -29.);
                }
                Feather | Ball | Treat => self.held = true,
            }
        }
    }
    pub fn visible(&self) -> bool {
        self.toy != Treat || !self.held
    }
    pub fn active(&self) -> bool {
        self.toy == Feather || !self.held || self.glow > 0.
    }
}
impl Pet {
    pub(super) fn jump(&mut self) {
        self.start_play();
        self.playroom.as_mut().unwrap().jump = Some(Instant::now());
    }
    pub(super) fn start_play(&mut self) {
        self.wardrobe = true;
        self.pending_click = None;
        self.fox.reset();
        self.playroom = Some(Room::default());
    }
    pub(super) fn play(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        let room = self.playroom.as_mut().unwrap();
        let mut back = false;
        let mut jump = false;
        if let Some(start) = room.jump {
            let ms = start.elapsed().as_millis() as u64;
            let pose = Act::Jump.pose(ms);
            room.lift = -pose.offset.y * 4.;
            CentralPanel::default()
                .frame(Frame::NONE)
                .show_inside(root, |ui| {
                    self.fox
                        .paint(ui, pos2(ui.max_rect().right() - 74., 83.), 136., pose);
                });
            close |= ms >= Act::Jump.length();
            ctx.request_repaint_after(Duration::from_millis(25));
        } else if let Some(game) = room.game.as_mut() {
            CentralPanel::default()
                .frame(Frame::NONE)
                .show_inside(root, |ui| {
                    let c = pos2(ui.max_rect().right() - 74., 83.);
                    let frame = if game.glow > 0. {
                        43 + ((0.65 - game.glow) * 7.) as usize
                    } else if game.running {
                        29 + (game.time * 12.) as usize % 8
                    } else {
                        24
                    };
                    let mut pose = motion::Pose::still(frame, 30);
                    pose.flip = game.right;
                    self.fox.paint(ui, c, 132., pose);
                    let r = ui.interact(
                        Rect::from_center_size(c + vec2(0., 13.), vec2(126., 134.)),
                        Id::new("playfox"),
                        Sense::click(),
                    );
                    let bar = Rect::from_center_size(c - vec2(0., 69.), vec2(146., 27.));
                    game.paused = ui.rect_contains_pointer(bar.expand(10.));
                    ui.painter().rect_filled(bar, 12, SIDE);
                    let label = match game.toy {
                        Bubbles => format!("{} × {}", game.player, game.hits),
                        Butterfly => "Borboleta".into(),
                        Ball => "Bolinha".into(),
                        Feather => "Pena".into(),
                        Treat => "Petisco".into(),
                    };
                    let menu = ui
                        .put(
                            Rect::from_min_size(bar.min, vec2(84., 27.)),
                            Button::new(RichText::new(label).color(PEACH)).frame(false),
                        )
                        .on_hover_text("Trocar brinquedo")
                        .clicked();
                    close |= ui
                        .put(
                            Rect::from_min_size(bar.min + vec2(84., 0.), vec2(62., 27.)),
                            Button::new("Parar").corner_radius(12),
                        )
                        .clicked()
                        || r.middle_clicked();
                    if r.clicked() && game.toy == Butterfly {
                        game.flutter();
                    }
                    if r.clicked() && matches!(game.toy, Ball | Treat) {
                        game.launch();
                    }
                    if game.active() {
                        ctx.request_repaint_after(Duration::from_millis(25));
                    }
                    if menu
                        || r.double_clicked_by(PointerButton::Secondary)
                            && ctx.input(|i| i.modifiers.shift)
                    {
                        back = true;
                        ctx.request_repaint();
                    }
                });
        } else {
            CentralPanel::default()
                .frame(Frame::NONE.fill(SIDE).inner_margin(10).corner_radius(15))
                .show_inside(root, |ui| {
                    compact(ui);
                    ui.horizontal(|ui| {
                        ui.strong("Brinquedos da Fox");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            close |= ui.button(" × ").clicked();
                            jump = ui
                                .add_enabled(
                                    self.data.animation.enabled(Act::Jump),
                                    Button::new("Pular ↑"),
                                )
                                .on_hover_text("Shift + clique esquerdo na Fox")
                                .clicked();
                        });
                    });
                    let mut tip = "Escolha um brinquedo para soltar na área de trabalho";
                    ui.horizontal(|ui| {
                        for (toy, name, hint) in [
                            (
                                Ball,
                                "Bolinha",
                                "Arraste e solte a bola para lançar. Clique na Fox para repetir.",
                            ),
                            (
                                Feather,
                                "Pena",
                                "Mova o mouse e a Fox vai perseguir a pena.",
                            ),
                            (
                                Bubbles,
                                "Bolhas",
                                "Estoure as bolhas. O placar mostra seus pontos e os da Fox.",
                            ),
                            (
                                Treat,
                                "Petisco",
                                "Solte um morango. Clique na Fox para oferecer outro.",
                            ),
                            (
                                Butterfly,
                                "Borboleta",
                                "Clique na borboleta ou na Fox para fazê-la voar de novo.",
                            ),
                        ] {
                            let (rect, res) =
                                ui.allocate_exact_size(vec2(74., 78.), Sense::click());
                            ui.painter().rect_filled(
                                rect,
                                10,
                                if res.hovered() { SEL } else { CARD },
                            );
                            for (y, row) in toy.pixels().iter().enumerate() {
                                for (x, c) in row.bytes().enumerate() {
                                    ui.painter().rect_filled(
                                        Rect::from_min_size(
                                            rect.center()
                                                + vec2(x as f32 * 4. - 16., y as f32 * 4. - 26.),
                                            Vec2::splat(4.),
                                        ),
                                        0,
                                        Toy::color(c),
                                    );
                                }
                            }
                            ui.painter().text(
                                rect.center() + vec2(0., 22.),
                                Align2::CENTER_CENTER,
                                name,
                                FontId::proportional(14.),
                                PEACH,
                            );
                            if res.hovered() {
                                tip = hint;
                            }
                            if res.clicked() {
                                room.game = Some(Game::new(toy));
                                ctx.request_repaint();
                            }
                        }
                    });
                    ui.label(RichText::new(tip).size(13.));
                });
        }
        let played = (close || back) && room.game.as_ref().is_some_and(|g| g.hits + g.player > 0);
        if back {
            room.game = None;
        }
        if played {
            let den = &mut self.data.den;
            den.mood = (den.mood + 6).min(100);
            den.energy = (den.energy - 5).max(0);
            den.note("Brincou na área de trabalho".into());
            self.save();
        }
        if jump {
            self.jump();
            ctx.request_repaint();
        }
        if close {
            self.playroom = None;
            self.wardrobe = false;
            ctx.request_repaint();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn across_screen() {
        for toy in [Ball, Treat, Feather, Bubbles] {
            let mut g = Game::new(toy);
            let size = vec2(1920., 1040.);
            g.layout(size, vec2(1800., 150.));
            if toy == Bubbles {
                g.press(2);
                assert_eq!(g.player, 1);
            }
            if toy == Ball {
                g.press(0);
                g.tick(0.03, vec2(1100., 250.), true);
                g.tick(0.03, vec2(950., 220.), false);
                assert!(g.v.x < 0.);
            }
            for _ in 0..400 {
                g.tick(0.025, vec2(20., 1000.), false);
                assert!((74. ..=1846.).contains(&g.fox.x) && (83. ..=957.).contains(&g.fox.y));
            }
            assert!(g.hits > 0);
            if toy != Bubbles {
                assert_eq!(g.hits, 1);
                assert!(g.held);
            }
            if toy == Ball || toy == Feather {
                assert!(g.fox.x < 950.);
            }
            if toy == Treat {
                assert!(!g.visible());
                g.launch();
                assert!(g.visible());
            }
        }
    }
    #[test]
    fn butterfly_flies_and_rests() {
        let mut g = Game::new(Butterfly);
        g.layout(vec2(1920., 1040.), vec2(300., 800.));
        for i in 1..=3 {
            for _ in 0..320 {
                g.tick(0.025, Vec2::ZERO, false);
            }
            assert_eq!(g.hits, i);
            assert!(!g.active());
            assert!((g.fox - g.items[0]).length() < 65.);
            g.press(0);
            assert!(g.active());
        }
    }
    #[test]
    fn inventory_then_stop() {
        let ctx = Context::default();
        super::super::style(&ctx);
        let mut app = Pet::new(&ctx, Default::default());
        let frame = |app: &mut Pet, events| {
            let _ = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(414., 166.))),
                    events,
                    modifiers: Modifiers::SHIFT,
                    ..Default::default()
                },
                |ui| app.mini(ui),
            );
        };
        let click = |app: &mut Pet, pos, button| {
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button,
                            pressed,
                            modifiers: Modifiers::SHIFT,
                        },
                    ],
                );
            }
            frame(app, vec![]);
        };
        frame(&mut app, vec![]);
        for _ in 0..2 {
            click(&mut app, pos2(340., 83.), PointerButton::Secondary);
        }
        assert!(app.playroom.is_some());
        click(&mut app, pos2(53., 75.), PointerButton::Primary);
        assert!(app.playroom.as_ref().unwrap().game.is_some());
        click(&mut app, pos2(378., 15.), PointerButton::Primary);
        assert!(app.playroom.is_none() && app.is_pet());
        frame(&mut app, vec![]);
        click(&mut app, pos2(340., 83.), PointerButton::Primary);
        let room = app.playroom.as_mut().unwrap();
        assert!(room.jump.is_some());
        room.jump = Some(Instant::now() - Duration::from_millis(460));
        frame(&mut app, vec![]);
        assert!(app.playroom.as_ref().unwrap().lift > 42.);
        app.playroom.as_mut().unwrap().jump = Some(Instant::now() - Duration::from_secs(2));
        frame(&mut app, vec![]);
        assert!(app.is_pet() && app.playroom.is_none() && app.mic.is_none());
    }
    #[test]
    fn jump_ends_seated() {
        let apex = Act::Jump.pose(460);
        assert_eq!(apex.frame, 49);
        assert_eq!(apex.offset.y, -14.);
        let end = Act::Jump.pose(Act::Jump.length());
        assert_eq!(end.offset, Vec2::ZERO);
        assert_eq!(end.frame, 24);
    }
}
