use super::motion::{Act, GazeTarget, Motion, Pose, Preferences};
use egui::*;
use std::time::{Duration, Instant};
const SIDE: usize = 48;
const WIDTH: usize = SIDE * 5;
// Slots 1–7 and 17–19 are legacy artwork, never drawn in the app.
const ROWS: usize = 8;
fn atlas_frame(slot: usize) -> usize {
    match slot {
        0 => 0,
        1..=9 => slot + 7,
        _ => slot + 10,
    }
}
fn atlas_slot(frame: usize) -> usize {
    match frame {
        8..=16 => frame - 7,
        20..=48 => frame - 10,
        _ => 0,
    }
}
const BASE: &[u8; 68 + WIDTH * SIDE * 4] = include_bytes!("../../../assets/fox.idx");
const EXTRA: &[u8; 29 * SIDE * SIDE] = include_bytes!("../../../assets/expressions.idx");

fn pixel(frame: usize, x: usize, y: usize) -> [u8; 4] {
    let index = match frame {
        0..20 => BASE[68 + (frame / 5 * SIDE + y) * WIDTH + frame % 5 * SIDE + x],
        20..49 => EXTRA[((frame - 20) * SIDE + y) * SIDE + x],
        _ => 0,
    };
    let i = usize::from(index) * 4;
    BASE[i..i + 4].try_into().unwrap()
}
// Head anchors in sprite pixels, before mirroring and DPI scaling.
fn dressed(hat: u8, f: usize, x: usize, y: usize) -> [u8; 4] {
    let base = pixel(f, x, y);
    if !(1..=2).contains(&hat) || f > 48 {
        return base;
    }
    let (cx, cy) = match f {
        29..=36 => (16, 3 + [0, 1, 0, -1][(f - 29) % 4]),
        37 => (16, 4),
        48 => (24, 3),
        38..=42 => {
            let n = f as i32 - 37;
            (17 - n / 3, 4 + 2 * n)
        }
        43..=47 => (19, 2 + [0, 1, 2, 1, 0][f - 43]),
        8..=12 => {
            let q = f as i32 - 7;
            (19 - q / 3, 2 + 2 * q)
        }
        13..=16 => (17, 14 + i32::from(f == 14)),
        _ => (19, 2),
    };
    let dx = x as i32 - cx;
    let dy = y as i32 - cy + 2;
    let red = hat == 1;
    let pattern = if red {
        [
            ".......www.......",
            "......wwwww......",
            ".......www.......",
            "......hhrrd......",
            ".....hhrrrrd.....",
            "....hhrrrrrdd....",
            "...hhrrrrrrrdd...",
            "..hhrrrrrrrrrdd..",
            ".hrrrrrrrrrrrddd.",
            ".rrrrrrrrrrrrddd.",
            "wwwwwwwwwwwwwwwww",
            "wsssssssssssssssw",
            ".sssssssssssssss.",
            ".###############.",
        ]
    } else {
        [
            ".................",
            ".................",
            ".....hhhhhhh.....",
            "....hhrrrrrrd....",
            "...hhrrrrrrrdd...",
            "..hhrrrrrrrrrdd..",
            ".hrwwrrwwrrwwrdd.",
            ".hrwwrrwwrrwwrdd.",
            ".hrrrrrrrrrrrrdd.",
            "hhhhhhhhhhhhhhhhh",
            "hrhrhrhrhrhrhrhrd",
            "hrhrhrhrhrhrhrhrd",
            ".ddddddddddddddd.",
            ".###############.",
        ]
    };
    match pattern
        .get(dy as usize)
        .and_then(|row| row.as_bytes().get((dx + 8) as usize))
    {
        Some(b'w') => [255, 249, 222, 255],
        Some(b's') => [245, 213, 177, 255],
        Some(b'#') => [60, 29, 42, 255],
        Some(b'h') => {
            if red {
                [255, 105, 96, 255]
            } else {
                [118, 219, 221, 255]
            }
        }
        Some(b'r') => {
            if red {
                [209, 47, 64, 255]
            } else {
                [34, 144, 165, 255]
            }
        }
        Some(b'd') => {
            if red {
                [147, 32, 61, 255]
            } else {
                [28, 78, 116, 255]
            }
        }
        _ => base,
    }
}
pub(crate) fn window_icon() -> Option<winit::window::Icon> {
    let pixels = (0..SIDE * SIDE)
        .flat_map(|i| pixel(0, i % SIDE, i / SIDE))
        .collect();
    winit::window::Icon::from_rgba(pixels, 48, 48).ok()
}
pub(crate) struct Fox {
    sheet: TextureHandle,
    hat: u8,
    start: Instant,
    motion: Motion,
    pub step: Vec2,
    last_step: Option<u64>,
    pub gaze: GazeTarget,
    flip: bool,
    pub offset: Vec2,
    preview: Option<(Act, Instant)>,
}
impl Fox {
    fn texture(ctx: &Context, hat: u8) -> TextureHandle {
        let pixels = (0..WIDTH * SIDE * ROWS)
            .map(|i| {
                let (x, y) = (i % WIDTH, i / WIDTH);
                let [r, g, b, a] = dressed(
                    hat,
                    atlas_frame(y / SIDE * 5 + x / SIDE),
                    x % SIDE,
                    y % SIDE,
                );
                Color32::from_rgba_premultiplied(r, g, b, a)
            })
            .collect();
        let image = ColorImage::new([WIDTH, SIDE * ROWS], pixels);
        ctx.load_texture("Sara • sprites", image, TextureOptions::NEAREST)
    }
    pub fn dress(&mut self, ctx: &Context, hat: u8) {
        if self.hat != hat {
            self.sheet = Self::texture(ctx, hat);
            self.hat = hat;
        }
    }
    pub fn new(ctx: &Context) -> Self {
        Self {
            sheet: Self::texture(ctx, 0),
            hat: 0,
            start: Instant::now(),
            motion: Motion::new(),
            step: Vec2::ZERO,
            last_step: None,
            gaze: Default::default(),
            flip: false,
            offset: Vec2::ZERO,
            preview: None,
        }
    }
    fn now(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
    pub fn turn(&mut self, x: bool, y: bool) {
        if x {
            self.motion.heading.x *= -1.;
        }
        if y {
            self.motion.heading.y *= -1.;
        }
    }
    pub fn restore_walk(&mut self, deadline: i64) {
        self.motion
            .restore_walk(deadline.saturating_sub(chrono::Utc::now().timestamp_millis()));
    }
    pub fn reset(&mut self) {
        self.step = Vec2::ZERO;
        self.last_step = None;
        self.motion.reset(self.now());
        self.offset = Vec2::ZERO;
        self.flip = false;
    }
    pub fn wake(&mut self, p: &Preferences) {
        self.motion.wake(self.now(), p);
    }
    pub fn react(&mut self, a: Act) {
        self.motion.start(a, self.now());
    }
    fn sprite(&self, ui: &Ui, center: Pos2, size: f32, index: usize, flip: bool) {
        let ppp = ui.ctx().pixels_per_point();
        let scale = (size * ppp / SIDE as f32).round().max(1.);
        let side = (SIDE as f32 * scale / ppp).min(size);
        let index = atlas_slot(index);
        let origin = pos2((index % 5) as f32 / 5., (index / 5) as f32 / ROWS as f32);
        let mut uv = Rect::from_min_size(origin, vec2(0.2, 1. / ROWS as f32));
        if flip {
            std::mem::swap(&mut uv.min.x, &mut uv.max.x);
        }
        ui.painter().image(
            self.sheet.id(),
            Rect::from_center_size(center, Vec2::splat(side)),
            uv,
            Color32::WHITE,
        );
    }
    pub fn draw(&self, ui: &Ui, c: Pos2, size: f32, index: usize) {
        self.sprite(ui, c, size, index, false);
    }
    pub fn paint(&self, ui: &Ui, c: Pos2, size: f32, pose: Pose) {
        let scale = size / 136.;
        self.sprite(ui, c + pose.offset * scale, size, pose.frame, pose.flip);
    }
    pub fn interaction(&self, delta: Vec2, ppp: f32) -> Option<Act> {
        let side = (48. * (136. * ppp / 48.).round().max(1.) / ppp).min(136.);
        let pos = delta * (48. / side) + Vec2::splat(24.);
        let x = if self.flip { 48. - pos.x } else { pos.x };
        if (3.0..34.0).contains(&x) && pos.y < 30. && (x < 31. || pos.y < 25.) {
            Some(Act::Pet)
        } else {
            None
        }
    }
    pub fn nap(&mut self, ui: &Ui, c: Pos2, p: &Preferences) {
        let pose = self.motion.perch(self.now(), p);
        self.offset = Vec2::ZERO;
        self.flip = false;
        self.paint(ui, c, 136., pose);
        ui.ctx()
            .request_repaint_after(Duration::from_millis(pose.delay.max(30)));
    }
    pub fn sleeping(&self) -> bool {
        self.motion.current == Some(Act::Sleep)
    }
    pub fn mini(
        &mut self,
        ui: &mut Ui,
        c: Pos2,
        p: &Preferences,
        busy: bool,
        quiet: bool,
    ) -> Option<i64> {
        let was_walking = self.motion.current == Some(Act::Walk);
        let pose = self
            .motion
            .sample(self.now(), p, busy, quiet, self.gaze.frame());
        let now = self.now();
        self.step = if self.motion.current == Some(Act::Walk) {
            let ms = now
                .saturating_sub(self.last_step.replace(now).unwrap_or(now))
                .min(100);
            self.motion.heading * (ms as f32 * 0.082)
        } else {
            self.last_step = None;
            Vec2::ZERO
        };
        self.offset = pose.offset;
        self.flip = pose.flip;
        self.paint(ui, c, 136., pose);
        ui.ctx()
            .request_repaint_after(Duration::from_millis(pose.delay.max(30)));
        (!was_walking && self.motion.current == Some(Act::Walk))
            .then(|| chrono::Utc::now().timestamp_millis() + self.motion.remaining(now))
    }
    pub fn preview(&mut self, a: Act) {
        self.preview = Some((a, Instant::now()));
    }
    pub fn show_preview(&mut self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 138.), Sense::hover());
        let center = rect.center() + vec2(20., 0.);
        if let Some((a, start)) = self.preview {
            let elapsed = start.elapsed().as_millis() as u64;
            if elapsed < a.length() {
                let pose = a.pose(elapsed);
                self.paint(ui, center, 104., pose);
                ui.ctx()
                    .request_repaint_after(Duration::from_millis(pose.delay.max(75)));
                return;
            }
            self.preview = None;
        }
        self.draw(ui, center, 104., 0);
    }
}

#[cfg(test)]
#[path = "fox_tests.rs"]
mod tests;
