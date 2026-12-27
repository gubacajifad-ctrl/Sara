use egui::*;
use std::time::{Duration, Instant};

const SIDE: usize = 48;
const WIDTH: usize = SIDE * 5;
const ATLAS: &[u8; 68 + WIDTH * SIDE * 4] = include_bytes!("../../../assets/fox.idx");
const SLEEP_AFTER: u64 = 15_000;
const AWAKE: &[(usize, u64)] = &[
    (0, 920),
    (1, 260),
    (2, 330),
    (1, 230),
    (0, 550),
    (4, 65),
    (5, 85),
    (4, 60),
    (0, 880),
    (6, 120),
    (0, 380),
    (3, 300),
    (0, 980),
];
const ASLEEP: &[(usize, u64)] = &[(13, 750), (14, 830), (15, 870), (16, 720)];
const LISTEN: &[(usize, u64)] = &[(17, 220), (18, 220), (0, 180), (3, 160)];

fn rgba(i: usize) -> [u8; 4] {
    let offset = ATLAS[68 + i] as usize * 4;
    ATLAS[offset..offset + 4].try_into().unwrap()
}

pub(crate) fn window_icon() -> Option<winit::window::Icon> {
    let pixels = (0..SIDE * SIDE)
        .flat_map(|i| rgba(i / SIDE * WIDTH + i % SIDE))
        .collect();
    winit::window::Icon::from_rgba(pixels, SIDE as u32, SIDE as u32).ok()
}

fn cycle(sequence: &[(usize, u64)], ms: u64) -> (usize, u64) {
    let mut offset = ms % sequence.iter().map(|f| f.1).sum::<u64>();
    for &(frame, duration) in sequence {
        if offset < duration {
            return (frame, duration - offset);
        }
        offset -= duration;
    }
    unreachable!()
}

struct Motion {
    last_active: u64,
    depth: u64,
    changed: u64,
    sleeping: bool,
    bounce_until: u64,
}
impl Motion {
    fn new() -> Self {
        Self {
            last_active: 0,
            depth: 0,
            changed: 0,
            sleeping: false,
            bounce_until: 0,
        }
    }
    fn sample(&mut self, now: u64, active: bool, listen: bool) -> (usize, u64) {
        if active || listen {
            self.last_active = now;
        }
        let idle = now.saturating_sub(self.last_active);
        let sleep = idle >= SLEEP_AFTER;
        if sleep != self.sleeping {
            self.sleeping = sleep;
            if sleep {
                self.depth = 1;
            }
            self.changed = now;
        }
        let step = if sleep { 115 } else { 65 };
        let elapsed = now.saturating_sub(self.changed);
        if sleep && self.depth < 6 && elapsed >= step {
            self.depth = (self.depth + elapsed / step).min(6);
            self.changed = now;
        } else if !sleep && self.depth > 0 && elapsed >= step {
            self.depth = self.depth.saturating_sub(elapsed / step);
            self.changed = now;
            if self.depth == 0 {
                self.bounce_until = now + 300;
            }
        }
        if sleep && self.depth == 6 {
            return cycle(ASLEEP, now - self.changed);
        }
        if self.depth > 0 {
            return (
                7 + self.depth as usize,
                (self.changed + step).saturating_sub(now).max(1),
            );
        }
        if listen {
            return cycle(LISTEN, now);
        }
        if now < self.bounce_until {
            let left = self.bounce_until - now;
            return if left > 110 {
                (7, left - 110)
            } else {
                (19, left)
            };
        }
        let (frame, delay) = cycle(AWAKE, now);
        (frame, delay.min(SLEEP_AFTER - idle))
    }
}

pub(crate) struct Fox {
    sheet: TextureHandle,
    start: Instant,
    motion: Motion,
    hovering: bool,
}
impl Fox {
    pub fn new(ctx: &Context) -> Self {
        let pixels = (0..WIDTH * SIDE * 4)
            .map(|i| {
                let [r, g, b, a] = rgba(i);
                Color32::from_rgba_premultiplied(r, g, b, a)
            })
            .collect();
        let image = ColorImage::new([WIDTH, SIDE * 4], pixels);
        Self {
            sheet: ctx.load_texture("Sara • raposa", image, TextureOptions::NEAREST),
            start: Instant::now(),
            motion: Motion::new(),
            hovering: false,
        }
    }
    pub fn wake(&mut self) {
        self.motion.last_active = self.start.elapsed().as_millis() as u64;
    }
    pub fn draw(&self, ui: &Ui, center: Pos2, size: f32, index: usize) {
        let ppp = ui.ctx().pixels_per_point();
        let scale = (size * ppp / SIDE as f32).round().max(1.);
        let side = SIDE as f32 * scale / ppp;
        let offset = pos2((index % 5) as f32 / 5., (index / 5) as f32 / 4.);
        let rect = Rect::from_center_size(center, Vec2::splat(side));
        ui.painter().image(
            self.sheet.id(),
            rect,
            Rect::from_min_size(offset, vec2(0.2, 0.25)),
            Color32::WHITE,
        );
    }
    pub fn mini(&mut self, ui: &Ui, c: Pos2, r: &Response, active: bool, listen: bool) {
        let hovered = r.hovered();
        let moving = hovered && (!self.hovering || ui.input(|i| i.pointer.delta() != Vec2::ZERO));
        self.hovering = hovered;
        let now = self.start.elapsed().as_millis() as u64;
        let (frame, delay) = self.motion.sample(
            now,
            active || moving || r.is_pointer_button_down_on(),
            listen,
        );
        self.draw(ui, c, 136., frame);
        ui.ctx().request_repaint_after(Duration::from_millis(delay));
    }
    pub fn chat(&self, ui: &Ui, c: Pos2, listen: bool) {
        let frame = if listen {
            cycle(LISTEN, self.start.elapsed().as_millis() as u64).0
        } else {
            0
        };
        self.draw(ui, c, 100., frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sleep_wake_and_interrupt() {
        let mut m = Motion::new();
        assert_eq!(m.sample(0, false, false).0, 0);
        for n in 0..6 {
            assert_eq!(
                m.sample(SLEEP_AFTER + n * 115, false, false).0,
                8 + n as usize
            );
        }
        assert_eq!(m.sample(17_000, false, false).0, 14);
        m.sample(17_001, true, false);
        assert_eq!(m.sample(17_066, false, false).0, 12);
        assert_eq!(m.sample(17_391, false, false).0, 7);
        assert_eq!(m.sample(33_000, false, false).0, 8);
        m.sample(33_010, false, true);
        assert!(matches!(m.sample(33_075, false, true).0, 0 | 3 | 17 | 18));
    }
    #[test]
    fn frames_are_bounded() {
        for k in 0..20 {
            let mut count = 0;
            for y in 0..SIDE {
                for x in 0..SIDE {
                    let c = rgba((k / 5 * SIDE + y) * WIDTH + k % 5 * SIDE + x);
                    if c[3] > 0 {
                        count += 1;
                        assert!(x > 0 && x < SIDE - 1, "frame {k}, {x} {y}");
                    }
                }
            }
            assert!(count > 480);
        }
    }
}
