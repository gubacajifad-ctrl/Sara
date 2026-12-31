use super::fox::pixel;
use serde::{Deserialize, Serialize};
pub const SLOTS: [&str; 5] = ["Cabeça", "Rosto", "Roupa", "Pescoço", "Cauda"];
pub const TONES: [&str; 10] = [
    "Original", "Cereja", "Lagoa", "Mel", "Jeans", "Lavanda", "Noite", "Folha", "Rosa", "Marfim",
];
pub const COLORS: [[u32; 3]; 10] = [
    [0xcccccc, 0xaaaaaa, 0x666666],
    [0xff6960, 0xd12f40, 0x93203d],
    [0x76dbdd, 0x2290a5, 0x1c4e74],
    [0xffef94, 0xffb62d, 0xbb5318],
    [0x89cfff, 0x387ad3, 0x253978],
    [0xd7a4ff, 0x9455ca, 0x53267e],
    [0x68738c, 0x38354d, 0x201c34],
    [0xc2eb7b, 0x5bad58, 0x236058],
    [0xffb2cb, 0xf45d97, 0xa52765],
    [0xffffff, 0xffefc1, 0xd59873],
];
const SHIRTS: [&str; 13] = [
    "Sem roupa",
    "Suéter",
    "Marinheiro",
    "Jaqueta",
    "Jardineira",
    "Cardigã",
    "Estrela",
    "Dólmã",
    "Colete pirata",
    "Equalizador",
    "Moletom XL",
    "Manto arcano",
    "Armadura de lata",
];
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub hat: u8,
    pub face: u8,
    pub shirt: u8,
    pub neck: u8,
    pub tail: u8,
    pub tones: [u8; 5],
}
impl Look {
    pub fn slots(self) -> [u8; 5] {
        [self.hat, self.face, self.shirt, self.neck, self.tail]
    }
    pub fn set(&mut self, i: usize, id: u8) {
        *match i {
            0 => &mut self.hat,
            1 => &mut self.face,
            2 => &mut self.shirt,
            3 => &mut self.neck,
            _ => &mut self.tail,
        } = id;
    }
}
pub const SETS: [(&str, Look); 11] = [
    (
        "Clássica",
        Look {
            hat: 0,
            face: 0,
            shirt: 0,
            neck: 0,
            tail: 0,
            tones: [0; 5],
        },
    ),
    (
        "Estudante",
        Look {
            hat: 4,
            face: 1,
            shirt: 5,
            neck: 5,
            tail: 0,
            tones: [1, 6, 4, 1, 0],
        },
    ),
    (
        "Jardineira",
        Look {
            hat: 7,
            face: 4,
            shirt: 4,
            neck: 0,
            tail: 5,
            tones: [0; 5],
        },
    ),
    (
        "Inverno",
        Look {
            hat: 2,
            face: 0,
            shirt: 2,
            neck: 2,
            tail: 1,
            tones: [0, 0, 2, 1, 1],
        },
    ),
    (
        "Magia",
        Look {
            hat: 9,
            face: 6,
            shirt: 6,
            neck: 1,
            tail: 2,
            tones: [5, 3, 5, 3, 3],
        },
    ),
    (
        "Chef",
        Look {
            hat: 11,
            face: 0,
            shirt: 7,
            neck: 7,
            tail: 6,
            tones: [0; 5],
        },
    ),
    (
        "Corsária",
        Look {
            hat: 12,
            face: 7,
            shirt: 8,
            neck: 8,
            tail: 7,
            tones: [0; 5],
        },
    ),
    (
        "DJ",
        Look {
            hat: 13,
            face: 8,
            shirt: 9,
            neck: 0,
            tail: 8,
            tones: [0; 5],
        },
    ),
    (
        "Rapper",
        Look {
            hat: 14,
            face: 9,
            shirt: 10,
            neck: 9,
            tail: 9,
            tones: [0; 5],
        },
    ),
    (
        "Mago de RPG",
        Look {
            hat: 15,
            face: 10,
            shirt: 11,
            neck: 10,
            tail: 10,
            tones: [0; 5],
        },
    ),
    (
        "Robô Retrô",
        Look {
            hat: 16,
            face: 11,
            shirt: 12,
            neck: 11,
            tail: 11,
            tones: [0; 5],
        },
    ),
];
struct Piece {
    slot: usize,
    id: u8,
    x: i32,
    y: i32,
    color: usize,
    name: String,
    ink: Vec<(i8, i8, u8)>,
}
pub struct Closet {
    pieces: Vec<Piece>,
}
pub fn folder() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|dir| dir.join("roupas"))
}
impl Closet {
    pub fn built_in() -> Self {
        Self::parse(include_str!("../../../roupas/pecas.fox")).expect("sprites internos")
    }
    pub fn load() -> Option<Self> {
        use std::io::Read;
        let mut data = String::new();
        std::fs::File::open(folder()?.join("pecas.fox"))
            .ok()?
            .take(131073)
            .read_to_string(&mut data)
            .ok()?;
        if data.len() > 131072 {
            return None;
        }
        let mut next = Self::built_in();
        for piece in Self::parse(&data)?.pieces {
            if let Some(current) = next
                .pieces
                .iter_mut()
                .find(|old| old.slot == piece.slot && old.id == piece.id)
            {
                *current = piece;
            } else {
                next.pieces.push(piece)
            }
        }
        Some(next)
    }
    fn parse(text: &str) -> Option<Self> {
        let mut pieces: Vec<Piece> = vec![];
        let mut row = 0;
        for line in text
            .trim_start_matches('\u{feff}')
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if let Some(header) = line.strip_prefix('@') {
                let mut h = header.split_whitespace();
                let slot = match h.next()? {
                    "cabeca" => 0,
                    "rosto" => 1,
                    "pescoco" => 3,
                    "cauda" => 4,
                    _ => return None,
                };
                let id = h.next()?.parse::<u8>().ok()?;
                let x = h.next()?.parse::<i32>().ok()?;
                let y = h.next()?.parse::<i32>().ok()?;
                let color = h.next()?.parse::<usize>().ok()?;
                let name = h.collect::<Vec<_>>().join(" ");
                if id == 0
                    || x.unsigned_abs() > 47
                    || y.unsigned_abs() > 47
                    || !(1..COLORS.len()).contains(&color)
                    || name.is_empty()
                    || name.chars().count() > 26
                    || pieces.iter().any(|p| p.id == id && p.slot == slot)
                {
                    return None;
                }
                pieces.push(Piece {
                    slot,
                    id,
                    x,
                    y,
                    color,
                    name,
                    ink: vec![],
                });
                row = 0;
            } else {
                if row >= 48 || line.len() > 48 {
                    return None;
                }
                let piece = pieces.last_mut()?;
                for (x, c) in line.bytes().enumerate() {
                    if c == b'.' {
                        continue;
                    }
                    if !b"#hmdwsyr".contains(&c) {
                        return None;
                    }
                    piece.ink.push((x as i8, row, c));
                }
                row += 1;
            }
        }
        if pieces.is_empty() || pieces.iter().any(|p| p.ink.is_empty()) {
            return None;
        }
        Some(Self { pieces })
    }
    pub fn options(&self, slot: usize) -> Vec<(u8, &str)> {
        if slot == 2 {
            return SHIRTS
                .iter()
                .enumerate()
                .map(|(i, &s)| (i as u8, s))
                .collect();
        }
        let mut out = vec![(0, "Nenhum")];
        out.extend(
            self.pieces
                .iter()
                .filter(|p| p.slot == slot)
                .map(|p| (p.id, p.name.as_str())),
        );
        out
    }
    pub fn render(&self, look: Look, f: usize) -> [[u8; 4]; 2304] {
        let mut buf = std::array::from_fn(|i| pixel(f, i % 48, i / 48));
        let (x, y) = nose(f);
        let side = matches!(f,29..=36|38..=42);
        let curled = matches!(f, 11..=16);
        let (tx, ty) = match f {
            8..=9 => (39, 33 + (f as i32 - 8) * 2),
            10 => (39, 36),
            11..=12 => (37, 40),
            13..=16 => (33, 41),
            29..=36 => (40, [26, 26, 27, 26, 26, 25, 24, 25][f - 29]),
            38..=42 => (40, 26 - (f as i32 - 38)),
            43..=47 => (39 - [0, 1, 2, 1, 0][f - 43], 32),
            _ => (39, 32),
        };
        let neck = if curled {
            (x + 5, (y + 6).min(40))
        } else if side {
            (x + 1, y + 7)
        } else {
            (x, y + 7)
        };
        let anchors = [(x, y - 23), (x, y - 3), (0, 0), neck, (tx, ty)];
        let slots = look.slots();
        if let Some(&tone) = [0, 1, 4, 7, 4, 5, 6, 9, 6, 5, 1, 4, 2]
            .get(look.shirt as usize)
            .filter(|&&t| t > 0)
        {
            let shade = select(look.tones[2], tone);
            for j in 15..44i32 {
                for i in 5..38i32 {
                    let cell = &mut buf[(j * 48 + i) as usize];
                    let (u, v, width) = if side {
                        let left = 10 + (32 - j).max(0);
                        if i < left
                            || i > 36
                            || j > 37 + (y - 24).clamp(-1, 1)
                            || (j < y + 7 && i < x + 14 - (j - y - 3).max(0))
                        {
                            continue;
                        }
                        (i - 25, j - 27, 11)
                    } else if curled {
                        if i < x + 9 || i > 36 || j < 28 || j > 37 {
                            continue;
                        }
                        (i - 32, j - 27, 5)
                    } else {
                        let center = if f == 37 { 19 } else { x };
                        if j < y + 7 || j > 39 || (i - center).abs() > 9 {
                            continue;
                        }
                        (i - center, j - y - 7, 9)
                    };
                    let orange = matches!(
                        *cell,
                        [255, 121, 12, 255] | [236, 81, 13, 255] | [196, 56, 18, 255]
                    );
                    let bib = !side
                        && !curled
                        && v > 0
                        && matches!(*cell, [255, 239, 193, 255] | [229, 154, 134, 255]);
                    if !orange && !bib {
                        continue;
                    }
                    if !side && !curled && v > 5 && u.abs() >= 8 {
                        continue;
                    }
                    if side && i > 34 && (j < 25 || j > 35) {
                        continue;
                    }
                    let mut c = if u.abs() >= width - 1 || v >= 9 {
                        b'd'
                    } else if u < -3 {
                        b'h'
                    } else {
                        b'm'
                    };
                    match look.shirt {
                        1 => {
                            if v == 2 || v == 7 {
                                c = b'w'
                            } else if v == 4 && u % 3 == 0 {
                                c = b'h'
                            }
                        }
                        2 => {
                            if v.rem_euclid(4) < 2 {
                                c = b'w'
                            }
                        }
                        3 => {
                            if u.abs() <= 2 {
                                c = b'w'
                            } else if u.abs() == 3 {
                                c = b'#'
                            } else if v == 6 && u.abs() < 8 {
                                c = b'd'
                            }
                        }
                        4 => {
                            if v < 4 && !(4..=5).contains(&u.abs()) {
                                c = b's'
                            } else if v == 4 && u.abs() == 4 {
                                c = b'y'
                            } else if v >= 6 && v <= 8 && u.abs() < 4 {
                                c = b'h'
                            }
                        }
                        5 => {
                            if u == 0 {
                                c = if v % 3 == 1 { b'y' } else { b'#' }
                            } else if u.abs() == 1 {
                                c = b'd'
                            } else if v < 3 && u.abs() < 4 - v {
                                c = b'w'
                            }
                        }
                        6 => {
                            if (u.abs() <= 1 && (2..=7).contains(&v))
                                || (v == 4 && u.abs() <= 3)
                                || (v == 6 && u.abs() == 2)
                            {
                                c = b'y'
                            }
                        }
                        7 => {
                            if u.abs() == 3 && matches!(v, 2 | 5 | 8) {
                                c = b'#'
                            } else if u == 1 {
                                c = b'd'
                            }
                        }
                        8 => {
                            if (6..=7).contains(&v) {
                                c = if u.abs() <= 1 { b'y' } else { b'r' }
                            } else if u.abs() < 3 {
                                c = b'w'
                            } else if u.abs() == 3 || (u.abs() == 5 && v == 3) {
                                c = b'y'
                            }
                        }
                        9 => {
                            if v >= 1 && v <= 7 && u.abs() <= 6 {
                                c = if u % 2 == 0
                                    && v >= [4, 2, 5, 1, 4, 3, 5][((u + 6) / 2) as usize]
                                {
                                    if v < 4 { b'y' } else { b'h' }
                                } else {
                                    b'#'
                                };
                            }
                        }
                        10 => {
                            if u.abs() == 4 && (0..=4).contains(&v) {
                                c = b'w'
                            } else if (6..=8).contains(&v) && u.abs() <= 5 {
                                c = if v == 6 { b'd' } else { b'm' }
                            } else if u.abs() >= 7 && v == 6 {
                                c = b'w'
                            }
                        }
                        11 => {
                            if (u.abs() - v / 2).abs() == 1 || v == 8 {
                                c = b'y'
                            } else if u.abs() <= v / 2 {
                                c = b'd'
                            } else if v == 4 && u.abs() == 6 {
                                c = b'w'
                            }
                        }
                        12 => {
                            if u.abs() <= 5 && (2..=7).contains(&v) {
                                c = if v == 2 || v == 7 || u.abs() == 5 {
                                    b'd'
                                } else if u == -3 {
                                    b'r'
                                } else if u == 0 || u == 3 {
                                    b'y'
                                } else {
                                    b'#'
                                };
                            } else if u.abs() == 7 {
                                c = b'h'
                            }
                        }
                        _ => {}
                    }
                    if !side && !curled && (j == 39 || u.abs() == 9) {
                        c = b'd'
                    }
                    if side && (i == 36 || j == 37 + (y - 24).clamp(-1, 1)) {
                        c = b'd'
                    }
                    *cell = ink(c, shade);
                }
            }
        }
        for slot in [4, 3, 1, 0] {
            if slot == 4 && f == 48 {
                continue;
            }
            let Some(piece) = self
                .pieces
                .iter()
                .find(|p| p.slot == slot && p.id == slots[slot])
            else {
                continue;
            };
            let (ax, ay) = anchors[slot];
            let tone = select(look.tones[slot], piece.color);
            for &(i, j, c) in &piece.ink {
                let mut u = i as i32 + piece.x;
                let mut v = j as i32 + piece.y;
                if slot == 3 && (curled || f >= 40 && f <= 42) {
                    u = u * 2 / 3;
                    v = v * 2 / 3;
                    if curled && (u < 0 || v > 2) {
                        continue;
                    }
                }
                let (xx, yy) = (ax + u, ay + v);
                if (0..48).contains(&xx) && (0..48).contains(&yy) {
                    buf[(yy * 48 + xx) as usize] = ink(c, tone);
                }
            }
        }
        buf
    }
}
fn select(c: u8, default: usize) -> usize {
    if c > 0 && (c as usize) < COLORS.len() {
        c as usize
    } else {
        default
    }
}
fn ink(c: u8, t: usize) -> [u8; 4] {
    let [hi, mid, lo] = COLORS[t];
    let rgb = match c {
        b'h' => hi,
        b'm' => mid,
        b'd' => lo,
        b'w' => 0xfff9de,
        b's' => 0xf5d5b1,
        b'r' => 0xd12f40,
        b'y' => 0xffc247,
        _ => 0x210f26,
    };
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]
}
fn nose(f: usize) -> (i32, i32) {
    match f {
        29..=36 => (16, 24 + [0, 1, 0, -1][(f - 29) % 4]),
        37 => (16, 25),
        48 => (24, 24),
        38..=42 => {
            let n = f as i32 - 37;
            (17 - n / 3, 25 + 2 * n)
        }
        43..=47 => (19, 23 + [0, 1, 2, 1, 0][f - 43]),
        8..=12 => {
            let n = f as i32 - 7;
            (19 - n / 3, 23 + 2 * n)
        }
        13..=16 => (17, 35 + i32::from(f == 14)),
        _ => (19, 23),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::ui::motion::Preferences;
    #[test]
    fn all_layers_follow_all_poses() {
        let closet = Closet::built_in();
        let base = Look::default();
        for frame in [0].into_iter().chain(8..=16).chain(20..=49) {
            let original = closet.render(base, frame);
            for (i, p) in original.iter().enumerate() {
                assert_eq!(*p, pixel(frame, i % 48, i / 48));
            }
            for slot in 0..5 {
                for (id, name) in closet.options(slot).into_iter().skip(1) {
                    let mut item = base;
                    item.set(slot, id);
                    let sprite = closet.render(item, frame);
                    let changed = sprite.iter().zip(&original).filter(|(a, b)| a != b).count();
                    if frame == 48 && slot == 4 {
                        assert_eq!(changed, 0)
                    } else {
                        assert!(changed >= 3, "{name} frame {frame}: {changed}");
                    }
                }
            }
            for (_, look) in SETS {
                assert!(
                    closet
                        .render(look, frame)
                        .iter()
                        .all(|p| p[3] == 0 || p[3] == 255)
                );
            }
        }
    }
    #[test]
    fn old_hat_and_new_layers_persist() {
        let mut p: Preferences = serde_json::from_str(r#"{"hat":2,"locked":true}"#).unwrap();
        assert_eq!(p.look.hat, 2);
        assert!(p.locked);
        p.look = SETS[1].1;
        let read: Preferences = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        assert_eq!(read.look, p.look);
        assert!(read.locked);
    }
    #[test]
    fn rejects_malformed_sprites() {
        for s in [
            "",
            "@rosto 2 0 0 2 Teste\n....",
            "@cauda 33 -7 3 8 Nova\n!!!",
            "@cabeca 1 -1 0 88 Teste\nhhh",
            "@rosto 3 0 0 1 Teste\nhhh\n@rosto 3 0 0 1 Teste\nwww",
        ] {
            assert!(Closet::parse(s).is_none());
        }
        assert!(Closet::parse("@cabeca 31 1 3 3 Lua\n.hh.\nhh..").is_some());
    }
}
