use super::{Pet, ui::motion::Act};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use egui::{Color32, Context, Pos2, Rect, Ui, vec2};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc,
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetTickCount() -> u32;
}
fn idle() -> Option<u32> {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // Both values are 32-bit Windows session ticks, including wraparound.
    unsafe { (GetLastInputInfo(&mut info) != 0).then(|| GetTickCount().wrapping_sub(info.dwTime)) }
}
#[derive(Default)]
struct Detector {
    bass: f32,
    sum: f32,
    avg: f32,
    count: u32,
    cool: u32,
    windows: u32,
}
impl Detector {
    // Compare bass energy in 10 ms windows against the recent noise floor.
    fn push(&mut self, x: f32, hz: u32) -> bool {
        self.bass += (x - self.bass) * (1000. / hz as f32);
        self.sum += self.bass * self.bass;
        self.count += 1;
        if self.count < hz / 100 {
            return false;
        }
        let energy = self.sum / self.count as f32;
        self.sum = 0.;
        self.count = 0;
        self.windows = self.windows.saturating_add(1);
        self.cool = self.cool.saturating_sub(1);
        let hit =
            self.windows > 12 && self.cool == 0 && energy > 0.00015 && energy > self.avg * 3.4;
        self.avg += (energy - self.avg) * 0.085;
        if hit {
            self.cool = 24;
        }
        hit
    }
}
fn listen(
    ctx: Context,
    beat: Arc<AtomicBool>,
    fail: Arc<AtomicBool>,
    stop: mpsc::Receiver<()>,
) -> anyhow::Result<()> {
    let dev = cpal::default_host()
        .default_output_device()
        .ok_or_else(|| anyhow::anyhow!("saída"))?;
    let cfg = dev.default_output_config()?;
    let hz = cfg.sample_rate().0;
    let channels = cfg.channels() as usize;
    let mut det = Detector::default();
    // WASAPI loopback on the render endpoint only. Never fall back to a microphone.
    let stream = dev.build_input_stream_raw(
        &cfg.config(),
        cfg.sample_format(),
        move |data, _| {
            macro_rules! process {
                ($ty:ty,$scale:expr) => {
                    if let Some(samples) = data.as_slice::<$ty>() {
                        for frame in samples.chunks_exact(channels) {
                            if det.push(frame[0] as f32 * $scale, hz) && !beat.swap(true, Relaxed) {
                                ctx.request_repaint();
                            }
                        }
                    }
                };
            }
            match data.sample_format() {
                cpal::SampleFormat::F32 => process!(f32, 1.),
                cpal::SampleFormat::I16 => process!(i16, 1. / 32768.),
                cpal::SampleFormat::I32 => process!(i32, 1. / 2147483648.),
                _ => (),
            }
        },
        move |_| fail.store(true, Relaxed),
        None,
    )?;
    stream.play()?;
    let _ = stop.recv();
    Ok(())
}
#[derive(Default)]
pub(super) struct Rhythm {
    stop: Option<mpsc::Sender<()>>,
    fail: Arc<AtomicBool>,
    beat: Arc<AtomicBool>,
    retry: Option<Instant>,
    check: Option<Instant>,
    away: bool,
    tap: Option<Instant>,
    typing: bool,
    bounce: Option<Instant>,
    left: bool,
}
impl Rhythm {
    pub fn failed(&self) -> bool {
        self.fail.load(Relaxed)
    }
    pub fn stop(&mut self) {
        if !self.failed() {
            self.retry = None;
        }
        self.stop = None;
        self.tap = None;
        self.typing = false;
        self.bounce = None;
        self.check = None;
    }
    fn sound(&mut self, ctx: &Context, now: Instant) {
        if self.failed() {
            self.stop = None;
        }
        if self.stop.is_some() {
            return;
        }
        if let Some(t) = self.retry.filter(|t| now < *t) {
            ctx.request_repaint_after(t - now);
            return;
        }
        self.retry = Some(now + Duration::from_secs(30));
        let (tx, rx) = mpsc::channel();
        self.stop = Some(tx);
        self.fail = Arc::default();
        self.beat = Arc::default();
        let (ctx, beat, fail) = (ctx.clone(), self.beat.clone(), self.fail.clone());
        std::thread::spawn(move || {
            if listen(ctx, beat, fail.clone(), rx).is_err() {
                fail.store(true, Relaxed)
            }
        });
    }
    fn key(&mut self, now: Instant) -> bool {
        let gap = self
            .tap
            .map(|t| now.duration_since(t).as_millis())
            .unwrap_or(u128::MAX);
        if gap < 65 {
            return false;
        }
        self.typing = gap < 550;
        self.tap = Some(now);
        self.left = !self.left;
        self.typing
    }
    fn absence(&mut self, ms: u32) -> bool {
        let old = self.away;
        self.away = ms >= 180000;
        old && !self.away
    }
}
impl Pet {
    pub(crate) fn typing(&self) -> bool {
        self.is_pet()
            && self.data.animation.typing
            && self.data.animation.frequency != 0
            && self.playroom.is_none()
            && !self.quiet_life()
    }
    pub(crate) fn tap(&mut self) -> bool {
        self.rhythm.key(Instant::now())
    }
    pub(super) fn respond(&mut self, ui: &Ui, c: Pos2, blocked: bool) -> bool {
        let p = &self.data.animation;
        let r = &mut self.rhythm;
        if blocked || p.frequency == 0 || !(p.dance || p.away || p.typing) {
            r.stop();
            r.away = false;
            return false;
        }
        let now = Instant::now();
        if p.away && p.enabled(Act::Sleep) {
            if r.check.is_none_or(|t| now >= t) {
                r.check = Some(now + Duration::from_secs(if r.away { 2 } else { 12 }));
                if let Some(ms) = idle() {
                    if r.absence(ms) {
                        self.fox.wake(p);
                    }
                }
            }
            if r.away && (self.fox.idle() || self.fox.sleeping()) {
                r.stop = None;
                r.retry = None;
                r.tap = None;
                r.bounce = None;
                self.fox.nap(ui, c, p);
                ui.ctx().request_repaint_after(Duration::from_secs(2));
                r.check = Some(r.check.unwrap().min(now + Duration::from_secs(2)));
                return true;
            }
            ui.ctx()
                .request_repaint_after(r.check.unwrap().saturating_duration_since(now));
        } else {
            r.away = false
        }
        if p.dance {
            r.sound(ui.ctx(), now);
            if r.beat.swap(false, Relaxed) {
                r.bounce = Some(now);
                r.left = !r.left;
            }
        } else {
            r.stop = None;
            r.bounce = None;
        }
        let tap = r
            .tap
            .map(|t| now.duration_since(t).as_millis())
            .unwrap_or(u128::MAX);
        let beat = r
            .bounce
            .map(|t| now.duration_since(t).as_millis())
            .unwrap_or(u128::MAX);
        let typing = p.typing && r.typing && tap < 740;
        if !typing && beat >= 300 {
            return false;
        }
        if self.fox.sleeping() {
            self.fox.reset();
        }
        if !self.fox.idle() {
            return false;
        }
        let side = if r.left { -1. } else { 1. };
        if typing {
            self.fox
                .draw(ui, c + vec2(0., if tap < 110 { 2. } else { 0. }), 136., 24);
            keyboard(ui, c + vec2(0., 39.), side, tap < 110);
            ui.ctx()
                .request_repaint_after(Duration::from_millis(if tap < 110 {
                    110 - tap as u64
                } else {
                    740 - tap as u64
                }));
        } else {
            let k = (std::f32::consts::PI * beat as f32 / 300.).sin();
            self.fox.draw(
                ui,
                c + vec2(side * 5. * k, -10. * k),
                136.,
                if k > 0.58 { 49 } else { 24 },
            );
            ui.ctx().request_repaint_after(Duration::from_millis(40));
        }
        true
    }
}
fn keyboard(ui: &Ui, c: Pos2, side: f32, down: bool) {
    let rect = |x: f32, y: f32, w: f32, h: f32, col: [u8; 3]| {
        ui.painter().rect_filled(
            Rect::from_center_size(c + vec2(x, y), vec2(w, h)),
            0.,
            Color32::from_rgb(col[0], col[1], col[2]),
        );
    };
    rect(0., 0., 76., 20., [54, 32, 54]);
    rect(0., -2., 72., 14., [121, 83, 110]);
    for row in 0..2 {
        for i in 0..10 {
            rect(
                -31. + 7. * i as f32,
                -5. + 6. * row as f32,
                5.,
                4.,
                [255, 218, 168],
            );
        }
    }
    for s in [-1., 1.] {
        let y = if down && s == side { -4. } else { -10. };
        rect(s * 15., y, 14., 10., [82, 41, 48]);
        rect(s * 15., y - 1., 10., 8., [255, 188, 107]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_pulses_not_silence_or_constant_sound() {
        for hz in [44100, 48000] {
            let mut d = Detector::default();
            let mut hits = 0;
            for i in 0..hz * 6 {
                let x = (i as f32 * std::f32::consts::TAU * 80. / hz as f32).sin();
                let level = if i < hz {
                    0.
                } else if i < hz * 2 {
                    0.05
                } else if i % (hz / 2) < hz / 18 {
                    0.55
                } else {
                    0.
                };
                if d.push(x * level, hz) {
                    assert!(i >= hz);
                    hits += 1;
                }
            }
            assert_eq!(hits, 9);
        }
    }
    #[test]
    fn input_and_return() {
        let mut r = Rhythm::default();
        let now = Instant::now();
        assert!(!r.key(now));
        assert!(!r.key(now + Duration::from_millis(22)));
        assert!(r.key(now + Duration::from_millis(140)));
        assert!(!r.key(now + Duration::from_secs(1)));
        assert!(!r.absence(179999));
        assert!(!r.away);
        assert!(!r.absence(180000));
        assert!(r.away);
        assert!(r.absence(1));
        assert!(!r.absence(2));
        assert!(idle().is_some());
    }
    #[test]
    fn focus_and_opt_in() {
        let mut pet = Pet::new(&Context::default(), Default::default());
        assert!(!pet.typing());
        assert!(pet.rhythm.stop.is_none());
        pet.data.animation.typing = true;
        assert!(pet.typing());
        pet.data.daily.prefs.quiet = true;
        assert!(!pet.typing());
        pet.data.daily.prefs.quiet = false;
        pet.full = true;
        assert!(!pet.typing());
    }
    #[test]
    #[ignore = "abre a saída padrão do Windows por 1 segundo"]
    fn windows_loopback() {
        let mut r = Rhythm::default();
        r.sound(&Context::default(), Instant::now());
        std::thread::sleep(Duration::from_secs(1));
        assert!(!r.failed());
        r.stop();
        assert!(r.stop.is_none());
    }
}
#[cfg(test)]
mod frames {
    use super::*;
    #[test]
    fn render_and_pause() {
        let ctx = Context::default();
        let mut pet = Pet::new(&ctx, Default::default());
        let _ = ctx.run_ui(Default::default(), |ui| {
            let c = egui::pos2(80., 80.);
            pet.data.animation.typing = true;
            let now = Instant::now();
            pet.rhythm.key(now - Duration::from_millis(160));
            pet.rhythm.key(now);
            assert!(pet.respond(ui, c, false));
            assert!(!pet.respond(ui, c, true));
            pet.data.animation.typing = false;
            pet.data.animation.dance = true;
            let (tx, rx) = mpsc::channel();
            pet.rhythm.stop = Some(tx);
            pet.rhythm.beat.store(true, Relaxed);
            assert!(pet.respond(ui, c, false));
            pet.rhythm.bounce = Some(Instant::now() - Duration::from_millis(150));
            assert!(pet.respond(ui, c, false));
            assert!(!pet.respond(ui, c, true));
            assert!(matches!(
                rx.try_recv(),
                Err(mpsc::TryRecvError::Disconnected)
            ));
            pet.data.animation.dance = false;
            pet.data.animation.away = true;
            pet.rhythm.away = true;
            pet.rhythm.check = Some(Instant::now() + Duration::from_secs(1));
            assert!(pet.respond(ui, c, false));
            assert!(pet.fox.sleeping());
        });
    }
}
#[cfg(test)]
mod perf {
    use super::*;
    #[test]
    #[ignore = "mede somente a preparação dos quadros no egui"]
    fn frame_cost() {
        let ctx = Context::default();
        let mut pet = Pet::new(&ctx, Default::default());
        pet.data.animation.locked = true;
        let (tx, _rx) = mpsc::channel();
        for mode in ["base", "ativa", "teclado", "batida"] {
            let a = &mut pet.data.animation;
            a.typing = mode != "base";
            a.dance = a.typing;
            a.away = a.typing;
            pet.rhythm.stop = Some(tx.clone());
            pet.rhythm.check = Some(Instant::now() + Duration::from_secs(60));
            let at = Instant::now();
            for _ in 0..500 {
                let _ = ctx.run_ui(Default::default(), |ui| {
                    let now = Instant::now();
                    pet.rhythm.tap = (mode == "teclado").then_some(now);
                    pet.rhythm.typing = mode == "teclado";
                    pet.rhythm.bounce =
                        (mode == "batida").then_some(now - Duration::from_millis(120));
                    let c = egui::pos2(80., 80.);
                    if !pet.respond(ui, c, false) {
                        pet.fox.draw(ui, c, 136., 24);
                    }
                });
            }
            println!("{mode}: {:?}", at.elapsed() / 500);
        }
    }
}
