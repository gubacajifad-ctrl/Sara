use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Toy {
    Ball,
    Feather,
    Bubbles,
    Treat,
}
use Toy::*;

const FLOOR: f32 = 90.;
pub(crate) struct Room {
    toy: Toy,
    last: f64,
    time: f32,
    x: f32,
    right: bool,
    running: bool,
    target: Option<Vec2>,
    velocity: Vec2,
    last_feather: Option<Vec2>,
    bubbles: [Vec2; 4],
    hits: u32,
    player: u32,
    burst: Vec2,
    glow: f32,
    jump: f32,
}
impl Room {
    fn new(toy: Toy) -> Self {
        Self {
            toy,
            last: 0.,
            time: 0.,
            x: 285.,
            right: false,
            running: false,
            target: None,
            velocity: Vec2::ZERO,
            last_feather: None,
            bubbles: [
                vec2(49., 26.),
                vec2(142., 61.),
                vec2(230., 42.),
                vec2(352., 80.),
            ],
            hits: 0,
            player: 0,
            burst: Vec2::ZERO,
            glow: 0.,
            jump: 0.,
        }
    }
    fn pop(&mut self, i: usize) {
        self.burst = self.bubbles[i];
        self.glow = 0.44;
        self.bubbles[i] = vec2(48. + i as f32 * 97., 114.);
    }
    fn interact(&mut self, p: Vec2) {
        let x = p.x.clamp(15., 385.);
        match self.toy {
            Ball => {
                self.target = Some(vec2(x, p.y.clamp(15., 78.)));
                self.velocity = vec2(if x < 200. { 128. } else { -128. }, -170.);
            }
            Treat => self.target = Some(vec2(x, 80.)),
            Feather => {
                let tip = vec2(x, p.y.clamp(20., 78.));
                if self.last_feather.is_none_or(|v| (v - tip).length() > 9.) {
                    self.target = Some(tip);
                    self.last_feather = Some(tip);
                }
            }
            Bubbles => {
                if let Some(i) = self.bubbles.iter().position(|b| (*b - p).length() <= 15.) {
                    self.pop(i);
                    self.player += 1;
                }
            }
        }
    }
    fn advance(&mut self, dt: f32) {
        self.time += dt;
        self.glow = (self.glow - dt).max(0.);
        self.jump = (self.jump - dt).max(0.);
        self.running = false;
        let mut bubble = None;
        if self.toy == Bubbles {
            for (i, b) in self.bubbles.iter_mut().enumerate() {
                b.x = 48. + i as f32 * 97. + (self.time * 1.8 + i as f32).sin() * 19.;
                b.y -= dt * (21. + i as f32 * 4.);
                if b.y < -12. {
                    b.y = 115.;
                }
            }
            bubble = self
                .bubbles
                .iter()
                .enumerate()
                .filter(|(_, b)| (12. ..=85.).contains(&b.y))
                .min_by_key(|(_, b)| (b.x - self.x).abs() as i32)
                .map(|(i, _)| i);
            self.target = bubble.map(|i| self.bubbles[i]);
            if self.glow > 0. {
                return;
            }
        }
        let Some(p) = &mut self.target else { return };
        if self.toy == Ball {
            self.velocity.y += 740. * dt;
            *p += self.velocity * dt;
            if p.y < 11. {
                p.y = 11.;
                self.velocity.y = self.velocity.y.abs();
            }
            if p.y >= 80. {
                p.y = 80.;
                self.velocity.y = if self.velocity.y > 65. {
                    -self.velocity.y * 0.54
                } else {
                    0.
                };
                self.velocity.x *= 0.72;
            }
        }
        let dx = p.x - self.x;
        if dx.abs() > 8. {
            self.right = dx > 0.;
        }
        let speed = if self.toy == Bubbles { 64. } else { 186. };
        if dx.abs() > 19. {
            self.x = (self.x + dx.signum() * (speed * dt).min(dx.abs() - 18.)).clamp(36., 364.);
            self.running = true;
        }
        if (p.x - self.x).abs() > 23. {
            return;
        }
        if p.y < 43. && self.jump == 0. {
            self.jump = 0.42;
        }
        if p.y < 43. && self.jump > 0.27 || self.toy == Ball && p.y < 66. {
            return;
        }
        self.hits += 1;
        self.burst = *p;
        self.glow = 0.65;
        if let Some(i) = bubble {
            self.pop(i);
        }
        self.target = None;
    }
    fn active(&self) -> bool {
        self.toy == Bubbles || self.target.is_some() || self.glow > 0. || self.jump > 0.
    }
}
fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn scene(p: &Painter, r: Rect) {
    p.rect_filled(r, 8, rgb(0x212442));
    for i in 0..26 {
        let at = r.min + vec2((i * 83 % 398) as f32, (i * i * 7 % 51 + 4) as f32);
        p.rect_filled(Rect::from_min_size(at, Vec2::splat(2.)), 0, rgb(0x969acb));
    }
    p.circle_filled(r.min + vec2(367., 20.), 12., rgb(0xffe7aa));
    p.circle_filled(r.min + vec2(362., 16.), 11., rgb(0x212442));
    for i in 0..51 {
        let x = i as f32 * 8.;
        let y = 54. + ((x / 39.).sin() * 5.).round() * 3.;
        for (top, c) in [
            (y, 0x383962),
            (69. + ((x / 22.).sin() * 3.).round() * 3., 0x26505a),
            (87., 0x64bc92),
            (90., 0x29564a),
        ] {
            p.rect_filled(
                Rect::from_min_size(r.min + vec2(x, top), vec2(8., 100. - top)),
                0,
                rgb(c),
            );
        }
        if i % 6 == 1 {
            p.rect_filled(
                Rect::from_min_size(r.min + vec2(x, 84.), vec2(4., 3.)),
                0,
                PEACH,
            );
        }
    }
}
fn sprite(p: &Painter, at: Pos2, rows: &[&str]) {
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            let color = match c {
                b'w' => 0xfff4dc,
                b'r' => 0xff5365,
                b'g' => 0x79de89,
                b'b' => 0x65d9ff,
                b'p' => 0xc190ff,
                b'y' => 0xffcb54,
                _ => continue,
            };
            p.rect_filled(
                Rect::from_min_size(
                    at + vec2(x as f32 - 4., y as f32 - 4.) * 2.,
                    Vec2::splat(2.),
                ),
                0,
                rgb(color),
            );
        }
    }
}
impl Pet {
    pub(super) fn start_play(&mut self) {
        self.wardrobe = true;
        self.pending_click = None;
        self.fox.reset();
        self.playroom = Some(Room::new(Ball));
    }
    pub(super) fn play(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        let room = self.playroom.as_mut().unwrap();
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        CentralPanel::default()
            .frame(Frame::NONE.fill(SIDE).corner_radius(15).inner_margin(7))
            .show_inside(root, |ui| {
                compact(ui);
                ui.spacing_mut().item_spacing = vec2(5., 4.);
                ui.horizontal(|ui| {
                    for (toy, label) in [
                        (Ball, "Bolinha"),
                        (Feather, "Pena"),
                        (Bubbles, "Bolhas"),
                        (Treat, "Petisco"),
                    ] {
                        if ui.selectable_label(room.toy == toy, label).clicked() && room.toy != toy
                        {
                            *room = Room::new(toy);
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close |= ui.button(" × ").on_hover_text("Fechar (Esc)").clicked();
                    });
                });
                let (r, res) = ui.allocate_exact_size(vec2(400., 98.), Sense::click());
                let p = ui.painter_at(r);
                scene(&p, r);
                let now = ctx.input(|i| i.time);
                let dt = (now - room.last).clamp(0., 0.066) as f32;
                room.last = now;
                if (res.clicked() || room.toy == Feather && res.hovered())
                    && let Some(at) = res.hover_pos()
                {
                    room.interact(at - r.min);
                }
                for _ in 0..4 {
                    room.advance(dt / 4.);
                }
                let hop = 18. * (room.jump * std::f32::consts::PI / 0.42).sin();
                let frame = if room.jump > 0. {
                    32
                } else if room.glow > 0. && room.toy != Bubbles {
                    43 + ((0.65 - room.glow) * 7.) as usize
                } else if room.running {
                    29 + (room.time * 12.) as usize % 8
                } else {
                    24
                };
                let mut pose = motion::Pose::still(frame, 30);
                pose.flip = room.right;
                self.fox
                    .paint(ui, r.min + vec2(room.x, FLOOR - 32. - hop), 72., pose);
                match room.toy {
                    Bubbles => {
                        for b in room.bubbles {
                            let at = r.min + b;
                            p.circle_filled(
                                at,
                                11.,
                                Color32::from_rgba_unmultiplied(130, 194, 255, 65),
                            );
                            p.circle_stroke(at, 11., Stroke::new(1.5_f32, rgb(0x8ae5ff)));
                            p.circle_filled(at - vec2(4., 4.), 2.5, Color32::WHITE);
                            p.circle_filled(at + vec2(4., 7.), 2., PEACH);
                        }
                    }
                    Ball => {
                        sprite(
                            &p,
                            r.min + room.target.unwrap_or(vec2(94., 80.)),
                            &[
                                "..rrrr..", ".rwwrrr.", "rwwrrrrr", "rrrwwwww", "wwwbbbbb",
                                "bbbbbbbb", ".bbbbbb.", "..bbbb..",
                            ],
                        );
                    }
                    Feather => sprite(
                        &p,
                        r.min + room.last_feather.unwrap_or(vec2(95., 50.)),
                        &[
                            ".....ppp", "....ppwp", "...ppwp.", "..ppwpp.", ".pbwb...", "..wb....",
                            ".w......", "w.......",
                        ],
                    ),
                    Treat => {
                        if let Some(v) = room.target {
                            sprite(
                                &p,
                                r.min + v,
                                &[
                                    "...gg.g.", "..gggg..", ".rrrrrr.", "rrwrrrrr", "rrrrryrr",
                                    ".ryrryr.", "..rrrr..", "...rr...",
                                ],
                            );
                        }
                    }
                }
                if room.glow > 0. {
                    for i in 0..8 {
                        let at = r.min
                            + room.burst
                            + Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4)
                                * (34. - room.glow * 40.);
                        p.rect_filled(
                            Rect::from_center_size(at, Vec2::splat(room.glow * 7.)),
                            0,
                            rgb(0xffdf79),
                        );
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(match room.toy {
                        Ball => "Clique para jogar a bolinha",
                        Feather => "Mova o mouse para guiar a pena",
                        Bubbles => "Clique nas bolhas antes da Fox",
                        Treat => "Clique para oferecer um morango",
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.colored_label(
                            PEACH,
                            if room.toy == Bubbles {
                                format!("Fox {}", room.hits)
                            } else {
                                format!("× {}", room.hits)
                            },
                        );
                        if room.toy == Bubbles {
                            ui.label(format!("Você {}  ·", room.player));
                        }
                    });
                });
            });
        if close {
            self.playroom = None;
            self.wardrobe = false;
            ctx.request_repaint();
        } else if room.active() {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catches_once_and_rests() {
        for t in [Ball, Feather, Treat] {
            for x in [0., 200., 400.] {
                let mut room = Room::new(t);
                let point = vec2(x, 5.);
                room.interact(point);
                for _ in 0..600 {
                    if t == Feather {
                        room.interact(point);
                    }
                    room.advance(0.01);
                }
                assert_eq!(room.hits, 1);
                assert!(!room.active());
                assert!((36. ..=364.).contains(&room.x));
            }
        }
    }
    #[test]
    fn bubble_race() {
        let mut room = Room::new(Bubbles);
        let b = room.bubbles[0];
        room.interact(b);
        room.interact(b);
        assert_eq!(room.player, 1);
        for _ in 0..1800 {
            room.advance(0.01);
        }
        assert!(room.hits > 0);
        assert_eq!(room.player, 1);
    }
}

#[test]
fn playground_layout() {
    use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
    let ctx = Context::default();
    super::style(&ctx);
    let mut app = Pet::new(&ctx, Default::default());
    app.start_play();
    let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false);
    let mut pixels = vec![[0u8; 4]; 414 * 166];
    for (i, toy) in [Ball, Feather, Bubbles, Treat].into_iter().enumerate() {
        let mut room = Room::new(toy);
        if toy != Bubbles {
            room.interact(vec2(123., 45.));
        }
        app.playroom = Some(room);
        for _ in 0..3 {
            let out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(414., 166.))),
                    ..Default::default()
                },
                |ui| app.mini(ui),
            );
            let meshes = ctx.tessellate(out.shapes, out.pixels_per_point);
            pixels.fill([0; 4]);
            renderer.render(
                &mut BufferMutRef::new(&mut pixels, 414, 166),
                &meshes,
                &out.textures_delta,
                out.pixels_per_point,
            );
        }
        assert!(pixels.iter().filter(|p| p[3] > 0).count() > 60000);
        if std::env::var_os("SARA_SPRITE_DEMO").is_some() {
            std::fs::write(format!("target/play-{i}.raw"), pixels.as_flattened()).unwrap();
        }
    }
}
