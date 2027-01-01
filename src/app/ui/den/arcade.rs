use super::*;
const TITLES: [&str; 4] = ["Pares", "Reflexo", "Estrelas", "Apague a luz"];
pub(super) struct Console {
    pub(super) piano: bool,
    mode: Option<usize>,
    start: Instant,
    score: u32,
    deck: [usize; 12],
    open: u16,
    first: Option<usize>,
    miss: Option<(usize, usize, Instant)>,
    target: usize,
    lights: u16,
    last_beat: u64,
    done: bool,
    seed: u64,
    note: Option<(usize, Instant)>,
}
impl Console {
    pub fn new(piano: bool, seed: u64) -> Self {
        let mut game = Self {
            piano,
            mode: None,
            start: Instant::now(),
            score: 0,
            deck: std::array::from_fn(|i| i / 2),
            open: 0,
            first: None,
            miss: None,
            target: 0,
            lights: 0,
            last_beat: 0,
            done: false,
            seed,
            note: None,
        };
        for i in (1..12).rev() {
            let j = game.random(i + 1);
            game.deck.swap(i, j);
        }
        for _ in 0..7 {
            let k = game.random(9);
            game.toggle(k);
        }
        if game.lights == 0 {
            game.toggle(4);
        }
        game.target = game.random(9);
        game
    }
    fn random(&mut self, n: usize) -> usize {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.seed >> 32) as usize % n
    }
    fn toggle(&mut self, i: usize) {
        for j in 0..9usize {
            if (i % 3).abs_diff(j % 3) + (i / 3).abs_diff(j / 3) <= 1 {
                self.lights ^= 1 << j;
            }
        }
    }
    fn press(&mut self, i: usize, now: Instant) {
        if self.done {
            return;
        }
        match self.mode {
            Some(0) if self.open & (1 << i) == 0 && self.miss.is_none() => {
                self.open |= 1 << i;
                if let Some(a) = self.first.take() {
                    self.score += 1;
                    if self.deck[a] != self.deck[i] {
                        self.miss = Some((a, i, now));
                    }
                    self.done = self.open == 4095;
                } else {
                    self.first = Some(i);
                }
            }
            Some(1) if self.target == i => {
                self.score += 1;
                self.target = (i + 1 + self.random(8)) % 9;
            }
            Some(2) if self.target == i => {
                self.score += 1;
                self.target = 99;
            }
            Some(3) => {
                self.toggle(i);
                self.score += 1;
                self.done = self.lights == 0;
            }
            _ => {}
        }
    }
    fn tick(&mut self, now: Instant) {
        if let Some((a, b, at)) = self.miss
            && now.duration_since(at) >= Duration::from_millis(640)
        {
            self.open &= !((1 << a) | (1 << b));
            self.miss = None;
        }
        let elapsed = now.duration_since(self.start).as_millis() as u64;
        if matches!(self.mode, Some(1 | 2)) {
            self.done = elapsed >= 20000;
        }
        if self.mode == Some(2) && !self.done && elapsed / 850 != self.last_beat {
            self.last_beat = elapsed / 850;
            self.target = self.random(5);
        }
    }
    pub fn show(&mut self, ui: &mut Ui, r: Rect, records: &mut [u32; 4]) -> (bool, bool) {
        let now = Instant::now();
        let p = ui.painter_at(r);
        p.rect_filled(r, 12, art::rgb(0x1d1932));
        let s = (r.width() / 640.).min(r.height() / 300.);
        let center = r.center();
        let pos = |x: f32, y: f32| center + vec2(x, y) * s;
        let text = |x, y, t: &str, sz: f32, c| {
            p.text(
                pos(x, y),
                Align2::CENTER_CENTER,
                t,
                FontId::proportional((sz * s).max(10.)),
                c,
            );
        };
        let button = |ui: &mut Ui, x, y, w, h, label: &str, fill: u32, id: usize| {
            let rect = Rect::from_center_size(pos(x, y), vec2(w, h) * s);
            let res = ui.interact(rect, Id::new(("game-key", id)), Sense::click());
            p.rect_filled(
                rect,
                5,
                if res.hovered() {
                    art::rgb(fill).gamma_multiply(0.8)
                } else {
                    art::rgb(fill)
                },
            );
            text(
                x,
                y,
                label,
                15.,
                if fill == 0xffebc7 || fill == 0x70d7c0 {
                    art::rgb(0x291e40)
                } else {
                    Color32::WHITE
                },
            );
            res.clicked()
        };
        let close = button(ui, 266., -123., 88., 29., "Sair", 0x6a4663, 80);
        let mut dirty = false;
        if self.piano {
            text(0., -108., "Piano da Fox", 24., PEACH);
            text(
                0.,
                -76.,
                "Clique nas teclas ou use A  S  D  F  G  H  J  K",
                14.,
                Color32::LIGHT_GRAY,
            );
            let keys = [
                Key::A,
                Key::S,
                Key::D,
                Key::F,
                Key::G,
                Key::H,
                Key::J,
                Key::K,
            ];
            for (i, k) in keys.iter().enumerate() {
                let active = self
                    .note
                    .is_some_and(|(n, t)| n == i && now.duration_since(t).as_millis() < 200);
                let x = (i as f32 - 3.5) * 60.;
                if button(
                    ui,
                    x,
                    18.,
                    56.,
                    150.,
                    ["Dó", "Ré", "Mi", "Fá", "Sol", "Lá", "Si", "Dó"][i],
                    if active { 0x70d7c0 } else { 0xffebc7 },
                    i,
                ) || ui.input(|e| e.key_pressed(*k))
                {
                    play_note(i);
                    self.note = Some((i, now));
                    ui.ctx().request_repaint();
                }
                text(
                    x,
                    116.,
                    ["A", "S", "D", "F", "G", "H", "J", "K"][i],
                    13.,
                    PEACH,
                );
                if active {
                    ui.ctx().request_repaint_after(Duration::from_millis(205));
                }
            }
        } else if let Some(m) = self.mode {
            self.tick(now);
            if button(ui, -264., -123., 88., 29., "Jogos", 0x493968, 81) {
                self.mode = None;
                ui.ctx().request_repaint();
                return (close, false);
            }
            text(0., -123., TITLES[m], 22., PEACH);
            let timed = matches!(m, 1 | 2);
            let status = if timed {
                format!(
                    "{} pontos   ·   {} s",
                    self.score,
                    20u64.saturating_sub(now.duration_since(self.start).as_secs())
                )
            } else {
                format!("{} jogadas", self.score)
            };
            if self.done {
                if records[m] == 0
                    || if timed {
                        self.score > records[m]
                    } else {
                        self.score < records[m]
                    }
                {
                    records[m] = self.score;
                    dirty = true;
                }
                text(0., -42., "Fim de jogo", 26., PEACH);
                text(
                    0.,
                    -5.,
                    &format!("{}    ·    Recorde {}", status, records[m]),
                    17.,
                    Color32::WHITE,
                );
                if button(ui, 0., 50., 168., 38., "Jogar de novo", 0x527b80, 82) {
                    *self = Self::new(false, self.seed);
                    self.mode = Some(m);
                    ui.ctx().request_repaint();
                }
            } else {
                text(
                    0.,
                    -91.,
                    [
                        "Encontre os seis pares.",
                        "Clique no alvo o mais rápido possível.",
                        "Clique nas estrelas antes que caiam.",
                        "Apague tudo. Cada clique inverte a casa e as vizinhas diretas.",
                    ][m],
                    14.,
                    Color32::LIGHT_GRAY,
                );
                if m == 2 {
                    let phase = (now.duration_since(self.start).as_millis() % 850) as f32 / 850.;
                    for i in 0..5 {
                        let x = (i as f32 - 2.) * 74.;
                        p.rect_filled(
                            Rect::from_center_size(pos(x, 17.), vec2(68., 174.) * s),
                            4,
                            art::rgb(0x302749),
                        );
                        if i == self.target
                            && button(ui, x, -50. + phase * 134., 48., 40., "★", 0xce7745, i)
                        {
                            self.press(i, now);
                        }
                    }
                } else {
                    let cols = if m == 0 { 4 } else { 3 };
                    for i in 0..cols * 3 {
                        let (label, c) = match m {
                            0 if self.open & (1 << i) != 0 => (
                                ["Sol", "Lua", "Flor", "Mar", "Fox", "Luz"][self.deck[i]],
                                [0xbf6938, 0x6357b5, 0xc6466b, 0x286f8d, 0x36836c, 0x85519b]
                                    [self.deck[i]],
                            ),
                            0 => ("?", 0x504475),
                            1 if i == self.target => ("●", 0x70d7c0),
                            3 if self.lights & (1 << i) != 0 => ("✦", 0xffebc7),
                            _ => ("", 0x42365d),
                        };
                        if button(
                            ui,
                            (i % cols) as f32 * 88. - (cols - 1) as f32 * 44.,
                            -45. + (i / cols) as f32 * 59.,
                            81.,
                            52.,
                            label,
                            c,
                            i,
                        ) {
                            self.press(i, now);
                            ui.ctx().request_repaint();
                        }
                    }
                }
                text(0., 126., &status, 15., PEACH);
                if timed || self.miss.is_some() {
                    ui.ctx()
                        .request_repaint_after(Duration::from_millis(if m == 2 {
                            32
                        } else {
                            100
                        }));
                }
            }
        } else {
            text(0., -106., "Fliperama", 27., PEACH);
            for (i, title) in TITLES.iter().enumerate() {
                let x = if i % 2 == 0 { -113. } else { 113. };
                let y = if i < 2 { -28. } else { 62. };
                if button(
                    ui,
                    x,
                    y,
                    212.,
                    74.,
                    title,
                    [0x7059ab, 0xb34c6d, 0x356c9b, 0x398377][i],
                    i + 20,
                ) {
                    *self = Self::new(false, self.seed);
                    self.mode = Some(i);
                    ui.ctx().request_repaint();
                }
            }
        }
        (close, dirty)
    }
}
// Single live notes. Keep the wave buffers alive for asynchronous playback.
fn wave(index: usize) -> Vec<u8> {
    let mut out = b"RIFF".to_vec();
    let count = 17640u32;
    out.extend((36 + count * 2).to_le_bytes());
    out.extend(b"WAVEfmt ");
    for n in [16u32, 65537, 22050, 44100, 1048578] {
        out.extend(n.to_le_bytes());
    }
    out.extend(b"data");
    out.extend((count * 2).to_le_bytes());
    let hz = [261.63, 293.66, 329.63, 349.23, 392., 440., 493.88, 523.25][index];
    for i in 0..count {
        let t = i as f32 / 22050.;
        let p = t * hz * std::f32::consts::TAU;
        let env = (t * 170.).min(1.) * (-5. * t).exp() * ((0.8 - t) * 15.).min(1.);
        let sample =
            ((p.sin() + 0.31 * (2.001 * p).sin() + 0.12 * (3.01 * p).sin()) * env * 7200.) as i16;
        out.extend(sample.to_le_bytes());
    }
    out
}
fn play_note(i: usize) {
    use std::sync::OnceLock;
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(sound: *const u8, module: usize, flags: u32) -> i32;
    }
    static WAVES: [OnceLock<Vec<u8>>; 8] = [const { OnceLock::new() }; 8];
    let bytes = WAVES[i].get_or_init(|| wave(i));
    // SAFETY: immutable static RIFF data. SND_MEMORY | SND_ASYNC | SND_NODEFAULT.
    unsafe {
        PlaySoundW(bytes.as_ptr(), 0, 7);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_games() {
        let now = Instant::now();
        let mut c = Console::new(false, 42);
        c.mode = Some(0);
        for pair in 0..6 {
            for i in 0..12 {
                if c.deck[i] == pair {
                    c.press(i, now);
                }
            }
        }
        assert!(c.done);
        assert_eq!(c.score, 6);
        for mode in 1..=2 {
            let mut g = Console::new(false, 43);
            g.mode = Some(mode);
            g.tick(g.start + Duration::from_secs(1));
            g.press(g.target, now);
            assert_eq!(g.score, 1);
            g.tick(g.start + Duration::from_secs(21));
            assert!(g.done);
        }
        let mut g = Console::new(false, 42);
        g.mode = Some(3);
        let original = g.lights;
        for mask in 1..512 {
            g.lights = original;
            for i in 0..9 {
                if mask & (1 << i) != 0 {
                    g.press(i, now);
                }
            }
            if g.done {
                break;
            }
        }
        assert!(g.done);
    }
    #[test]
    fn keys_sound_distinct() {
        let waves: Vec<_> = (0..8).map(wave).collect();
        for pair in waves.windows(2) {
            assert_eq!(&pair[0][0..4], b"RIFF");
            assert_eq!(pair[0].len(), 35324);
            assert_ne!(pair[0], pair[1]);
        }
    }
}
