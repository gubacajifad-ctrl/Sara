use egui::{Vec2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Act {
    Gaze,
    Pet,
    Sleep,
    Walk,
    Stretch,
    Jump,
    // Old preference files can contain retired gestures.
    #[serde(other)]
    Retired,
}
use Act::*;
pub const GROUPS: &[(&str, &[(Act, &str)])] = &[
    (
        "Interação",
        &[
            (Gaze, "Seguir o cursor"),
            (Pet, "Cafuné"),
            (Jump, "Pular"),
            (Sleep, "Dormir"),
        ],
    ),
    (
        "Movimentos espontâneos",
        &[(Walk, "Caminhar"), (Stretch, "Espreguiçar")],
    ),
];
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub frequency: usize,
    pub dance: bool,
    pub typing: bool,
    pub away: bool,
    pub locked: bool,
    pub next_walk_ms: i64,
    pub edges: bool,
    pub sleep_seconds: u64,
    #[serde(flatten)]
    pub look: super::outfit::Look,
    pub corner: u8,
    pub disabled: BTreeSet<Act>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            frequency: 2,
            dance: false,
            typing: false,
            away: false,
            locked: false,
            next_walk_ms: 0,
            edges: true,
            sleep_seconds: 60,
            look: Default::default(),
            corner: 0,
            disabled: BTreeSet::new(),
        }
    }
}
impl Preferences {
    pub fn enabled(&self, a: Act) -> bool {
        self.frequency != 0 && !self.disabled.contains(&a)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub frame: usize,
    pub offset: Vec2,
    pub flip: bool,

    pub delay: u64,
}
impl Pose {
    pub fn still(frame: usize, delay: u64) -> Self {
        Self {
            frame,
            delay,
            ..Self::default()
        }
    }
}
const STRIDE: u64 = 640;
const LEG: u64 = STRIDE * 3;
const TURN: u64 = 420;
const BLOCK: u64 = 30 * 60 * 1000;
// The original atlas includes the settling sequence, curled pose and rising Zs.
fn sleep_pose(t: u64, wake: bool) -> Pose {
    if t < 500 {
        return Pose::still(8 + (t / 100) as usize, 100 - t % 100);
    }
    if wake && t >= 4900 {
        return Pose::still(12 - ((t - 4900) / 100) as usize, 100 - t % 100);
    }
    let phase = (t - 500) % 2200;
    let (frame, end) = match phase {
        0..400 => (13, 400),
        400..1050 => (14, 1050),
        1050..1650 => (15, 1650),
        _ => (16, 2200),
    };
    Pose::still(frame, end - phase)
}

const NAP_DURATION: u64 = 500 + 20 * 2200 + 500;
impl Act {
    pub fn length(self) -> u64 {
        match self {
            Walk => 2 * LEG + TURN + 480,
            Stretch => 2700,
            Pet => 1660,
            Jump => 1140,
            Sleep => 5400,
            Gaze => 1800,
            Retired => 1,
        }
    }
    pub fn pose(self, elapsed: u64) -> Pose {
        let t = elapsed.min(self.length() - 1);
        match self {
            Jump => match t {
                0..=159 => Pose::still(8 + (t / 80) as usize, 40),
                160..=759 => {
                    let u = (t - 160) as f32 / 600.;
                    Pose {
                        offset: vec2(0., -4. * 14. * u * (1. - u)),
                        ..Pose::still(49, 25)
                    }
                }
                760..=839 => Pose::still(9, 40),
                840..=919 => Pose::still(8, 40),
                _ => Pose::still(24, 50),
            },
            Walk => {
                if t < 240 {
                    return Pose::still([23, 37, 31][t as usize / 80], 80);
                }
                if t >= self.length() - 240 {
                    let i = ((self.length() - 1 - t) / 80) as usize;
                    return Pose {
                        flip: i == 2,
                        ..Pose::still([24, 48, 31][i], 80)
                    };
                }
                let t = t - 240;
                if (LEG..LEG + TURN).contains(&t) {
                    let u = t - LEG;
                    let frame = [31, 37, 48, 48, 48, 37, 31][u as usize / 60];
                    return Pose {
                        flip: u >= 300,
                        offset: vec2(-144., 0.),
                        ..Pose::still(frame, 60)
                    };
                }
                let back = t >= LEG + TURN;
                let local = if back { t - LEG - TURN } else { t };
                let x = local as f32 * 144. / LEG as f32;
                Pose {
                    flip: back,
                    offset: vec2(if back { x - 144. } else { -x }, 0.),
                    ..Pose::still(29 + (local / 80 % 8) as usize, 40)
                }
            }
            Stretch => {
                let sequence = [
                    37, 38, 39, 40, 41, 42, 42, 42, 42, 42, 42, 42, 42, 41, 40, 39, 38, 37,
                ];
                Pose::still(sequence[t as usize / 150], 150)
            }
            Pet => {
                let frames = [43, 44, 45, 46, 47, 44, 45, 46, 47, 43];
                Pose::still(frames[t as usize / 166], 166)
            }
            Sleep => sleep_pose(t, true),
            Gaze => Pose::still(
                [24, 23, 20, 21, 22, 25, 28, 27, 26, 24][t as usize / 180],
                180,
            ),
            Retired => Pose::still(0, 60000),
        }
    }
}
#[derive(Default)]
pub struct GazeTarget {
    x: i8,
    y: i8,
}
impl GazeTarget {
    pub fn update(&mut self, dx: f32, dy: f32) -> bool {
        let old = (self.x, self.y);
        let distance = dx.hypot(dy);
        if distance < 12. {
            self.x = 0;
            self.y = 0;
        } else if distance > 20. {
            let axis = |d: f32, last: i8| {
                let v = d / distance;
                if v.abs() > 0.47 {
                    v.signum() as i8
                } else if v.abs() < 0.28 || v.signum() as i8 != last {
                    0
                } else {
                    last
                }
            };
            self.x = axis(dx, self.x);
            self.y = axis(dy, self.y);
        }
        old != (self.x, self.y)
    }
    pub fn frame(&self) -> usize {
        (24 + self.x + 3 * self.y) as usize
    }
}
pub struct Motion {
    pub current: Option<Act>,
    since: u64,
    seed: u64,
    pub heading: Vec2,
    walk_at: Option<u64>,
    stretch_at: u64,
    idle_since: u64,
}
impl Motion {
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Self::seeded(seed)
    }
    pub fn restore_walk(&mut self, remaining: i64) {
        self.walk_at = Some(remaining.clamp(12000, 30 * 60 * 1000) as u64);
    }
    pub fn remaining(&self, now: u64) -> i64 {
        self.walk_at.unwrap_or(now).saturating_sub(now) as i64
    }
    pub fn seeded(seed: u64) -> Self {
        let mut state = Self {
            current: None,
            since: 0,
            seed,
            heading: vec2(-1., 0.),
            walk_at: None,
            stretch_at: 120000,
            idle_since: 0,
        };
        state.walk_at = Some(12000);
        state
    }
    fn random(&mut self) -> u64 {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.seed >> 16
    }
    pub fn reset(&mut self, now: u64) {
        self.current = None;
        self.idle_since = now;
    }
    pub fn wake(&mut self, now: u64, p: &Preferences) {
        self.reset(now);
        if p.enabled(Stretch) {
            self.start(Stretch, now);
            self.stretch_at = now + 120000;
        }
    }
    pub fn perch(&mut self, now: u64, p: &Preferences) -> Pose {
        if !p.enabled(Sleep) {
            self.reset(now);
            return Pose::still(13, 60000);
        }
        if self.current != Some(Sleep) {
            self.start(Sleep, now);
        }
        sleep_pose(now.saturating_sub(self.since), false)
    }
    pub fn start(&mut self, act: Act, now: u64) {
        self.idle_since = now;
        self.current = Some(act);
        self.since = now;
    }
    pub fn sample(
        &mut self,
        now: u64,
        p: &Preferences,
        busy: bool,
        quiet: bool,
        gaze: usize,
    ) -> Pose {
        if (quiet || busy || p.locked) && self.current == Some(Walk) {
            self.reset(now);
        }
        if (quiet || busy) && self.walk_at.is_some_and(|t| t < now + 2500) {
            self.walk_at = Some(now + 2500);
        }
        if busy || quiet {
            self.idle_since = now;
        }
        if let Some(a) = self.current {
            let elapsed = now.saturating_sub(self.since);
            if a == Sleep && p.enabled(a) && !busy && elapsed < NAP_DURATION {
                return if elapsed < NAP_DURATION - 500 {
                    sleep_pose(elapsed, false)
                } else {
                    sleep_pose(4900 + elapsed - (NAP_DURATION - 500), true)
                };
            }
            if a == Walk
                && (!p.enabled(Sleep)
                    || now < self.idle_since + p.sleep_seconds.clamp(10, 3600) * 1000)
                && p.enabled(a)
                && elapsed < 3840
                && !busy
                && !quiet
                && !p.locked
            {
                return Pose {
                    flip: self.heading.x > 0.,
                    ..Pose::still(29 + (elapsed / 80 % 8) as usize, 40)
                };
            }
            if a != Walk && a != Sleep && p.enabled(a) && elapsed < a.length() && !busy {
                return a.pose(elapsed);
            }
            if a == Sleep && !busy && p.enabled(Sleep) {
                self.wake(now, p);
                if self.current == Some(Stretch) {
                    return Stretch.pose(0);
                }
            } else {
                self.current = None;
            }
        }
        let nap_at = self.idle_since + p.sleep_seconds.clamp(10, 3600) * 1000;
        if !busy
            && !quiet
            && !p.locked
            && p.enabled(Walk)
            && self.walk_at.is_some_and(|at| now >= at)
            && (!p.enabled(Sleep) || now < nap_at)
        {
            // From the actual start, never from the scheduled time. No catch-up after idle.
            let minutes = match p.frequency {
                1 => 20,
                3 => 10,
                _ => 12,
            };
            self.walk_at = Some(now + minutes * 60_000 + 1 + self.random() % 60_000);
            let x = if self.random() % 2 == 0 { 1. } else { -1. };
            self.heading = vec2(x, (self.random() % 5) as f32 * 0.2 - 0.4);
            self.current = Some(Walk);
            self.since = now;
            return Walk.pose(0);
        }
        if !busy
            && !quiet
            && p.enabled(Stretch)
            && now >= self.stretch_at
            && (!p.enabled(Sleep) || now < nap_at)
        {
            let base = match p.frequency {
                1 => 360000,
                3 => 45000,
                _ => 120000,
            };
            self.stretch_at = now + base + self.random() % base;
            self.current = Some(Stretch);
            self.since = now;
            return Stretch.pose(0);
        }
        let mut next = now + BLOCK;
        if !quiet && !busy && p.enabled(Sleep) {
            if now >= nap_at {
                self.start(Sleep, now);
                return sleep_pose(0, false);
            }
            next = next.min(nap_at);
        }
        if !quiet && !busy {
            if let Some(at) = self.walk_at
                && !p.locked
                && p.enabled(Walk)
            {
                next = next.min(at);
            }
            if p.enabled(Stretch) {
                next = next.min(self.stretch_at);
            }
        }
        Pose::still(
            if p.enabled(Gaze) { gaze } else { 0 },
            next.saturating_sub(now).max(1),
        )
    }
}
