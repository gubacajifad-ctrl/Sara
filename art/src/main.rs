//! Run from the project root. Artwork is drawn in integer pixel coordinates.
mod installer;
use std::{borrow::Cow, fs::File};
const N: usize = 48;
const COLORS: [u32; 17] = [
    0x191828, 0x210f26, 0x532228, 0x8e3224, 0xc43812, 0xec510d, 0xff790c, 0xffac1d, 0xffdf99,
    0xffefc1, 0xe59a86, 0xbb6867, 0xffffff, 0xff9960, 0xff7182, 0xaadfff, 0x68adff,
];
const KEY: &[u8] = b".#bcdrofgyspWhmza";
#[derive(Clone)]
struct Tile([u8; N * N]);
impl Tile {
    fn new() -> Self {
        Self([0; N * N])
    }
    fn dot(&mut self, x: i32, y: i32, c: u8) {
        if (0..48).contains(&x) && (0..48).contains(&y) {
            self.0[(y * 48 + x) as usize] = KEY.iter().position(|k| *k == c).unwrap() as u8
        }
    }
    fn stamp(&mut self, x: i32, y: i32, flip: i32, lines: &[&str]) {
        for (j, row) in lines.iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                if c != b'.' {
                    self.dot(x + flip * i as i32, y + j as i32, c)
                }
            }
        }
    }
    fn line(&mut self, x: i32, y: i32, end: i32, c: u8) {
        for i in x..=end {
            self.dot(i, y, c)
        }
    }
    fn add(&mut self, layer: Self) {
        for i in 0..N * N {
            if layer.0[i] > 0 {
                self.0[i] = layer.0[i];
            } else if [i.wrapping_sub(N), i + N, i.wrapping_sub(1), i + 1]
                .into_iter()
                .any(|j| layer.0.get(j).is_some_and(|v| *v > 0))
            {
                self.0[i] = 1;
            }
        }
    }
}
fn face(t: &mut Tile, x: i32, y: i32, fold: i32, eye: u8, ear: i32, mouth: bool) {
    let mut h = Tile::new();
    // Ears taper into the cheeks. The two ears can flick independently.
    for sign in [1, -1] {
        let e = (fold + if sign == 1 { ear } else { 0 }).min(4);
        let rows = [
            "bb",
            "bbbb",
            "bbbbbb",
            "bbbbboo",
            "byybbboo",
            "byyybrooo",
            "byyyysrooo",
            "oyyyyysdooo",
            "oyyyyyssdoo",
            "oyyysssddoo",
            "oyyysdddooo",
            "oyyyysdoooo",
            "royysroooo",
            "rogsroooo",
            "rdrooooo",
        ];
        for (j, row) in rows.iter().enumerate() {
            let u = j as i32;
            let v = u + (14 - u) * e / 13;
            let shift = e * (14 - u) / 14;
            h.stamp(
                x + sign * (-12 - shift + (u < 1) as i32),
                y + v,
                sign,
                &[row],
            );
        }
    }
    for (j, &w) in [
        2, 4, 6, 8, 9, 10, 10, 10, 10, 11, 12, 13, 14, 13, 12, 11, 12, 10, 8, 6, 3,
    ]
    .iter()
    .enumerate()
    {
        let v = y + 7 + j as i32;
        h.line(x - w, v, x + w, b'o');
        if j < 12 {
            h.line(x + w - (j > 7) as i32, v, x + w, b'r');
            if j < 8 {
                h.line(x - w, v, x - w + 1, b'f')
            }
        }
        if j >= 12 {
            let a = [9, 8, 6, 0, 0, 0, 0, 0, 0][j - 12];
            for sign in [1, -1] {
                for k in a..=w {
                    h.dot(
                        x + sign * k,
                        v,
                        if (j >= 16 && k > w - 2 && sign == 1) || j == 20 {
                            b's'
                        } else if k == w {
                            b'g'
                        } else {
                            b'y'
                        },
                    );
                }
            }
        }
    }
    for sign in [1, -1] {
        let a = x - 7 * sign;
        match eye {
            0 => h.stamp(a, y + 16, sign, &[".##.", "#W##", "####", "####", ".##."]),
            1 => h.stamp(a, y + 18, sign, &["####", "#W##", ".##."]),
            2 => h.stamp(a, y + 19, sign, &["####"]),
            3 => h.stamp(a - sign, y + 18, sign, &["#...#", ".###."]),
            _ => h.stamp(a - sign, y + 18, sign, &[".###.", "#...#"]),
        }
        h.stamp(x - 10 * sign, y + 20, sign, &["hhh"]);
    }
    h.stamp(x - 3, y + 20, 1, &["..###..", "..#b#..", "...#..."]);
    if mouth {
        h.stamp(x - 2, y + 23, 1, &["#####", ".#m#.", "..#.."])
    } else {
        h.stamp(x - 3, y + 22, 1, &["#..#..#", ".##.##."])
    }
    t.add(h);
}
fn body(t: &mut Tile, q: i32) {
    let mut b = Tile::new();
    let blend = |a: i32, b: i32| a + (b - a) * q / 6;
    for (j, &w) in [
        5, 7, 8, 8, 8, 8, 9, 9, 9, 9, 9, 10, 11, 11, 11, 11, 10, 9, 8,
    ]
    .iter()
    .enumerate()
    {
        let y = blend(26 + j as i32, 27 + j as i32);
        let x = blend(19, 26);
        let r = blend(
            w,
            [
                5, 8, 10, 11, 12, 13, 13, 14, 14, 14, 14, 14, 14, 14, 13, 12, 11, 10, 8,
            ][j],
        );
        b.line(x - r, y, x + r, b'o');
        b.line(x + r - 2, y, x + r, b'r');
        if j > 14 {
            b.line(x - r + 2, y, x + r - 1, b'd');
        }
        if j < 12 {
            let a = 8 - (j as i32 * 2 / 3);
            b.line(x - a, y, x + a, b'y');
            b.line(x + a - 1, y, x + a, b's');
            if j < 5 {
                b.line(x - a, y, x + a, if j == 4 { b's' } else { b'p' });
            }
        }
    }
    t.add(b);
    for sign in [1, -1] {
        let mut foot = Tile::new();
        let x = 19 - 3 * sign + if sign == 1 { -q } else { -q / 2 };
        let y = 45 - q / 4;
        for row in 0..(9 - q) {
            let r = if row > 4 { 2 } else { 1 };
            foot.line(x - r, y - row, x + 2, b'o');
            if row <= 4 {
                foot.line(x - 1, y - row, x + 2, b'b');
            }
        }
        foot.stamp(x - 2, y - 3, 1, &[".bbbb", ".bbbb", ".cbcb", ".bbbb"]);
        t.add(foot);
        if q <= 2 {
            let v = y - (9 - q);
            for k in -1..=1 {
                t.line(x - 2, v + k, x + 2, b'o');
            }
            t.line(x - 3, v, x - 3, b'r');
            t.line(x + 3, v, x + 3, b'r');
            t.dot(x - 2, v + 4, b'b');
            t.dot(x + 1, v + 4, b'b');
        }
    }
}
fn tail(t: &mut Tile, sway: i32, q: i32) {
    let mut a = Tile::new();
    // Each section has a hand-placed left and right edge, and a broken cream tip.
    for (j, &(l, r)) in [
        (40, 43),
        (38, 44),
        (36, 44),
        (35, 43),
        (34, 43),
        (33, 43),
        (33, 43),
        (32, 43),
        (32, 44),
        (31, 44),
        (31, 44),
        (30, 45),
        (30, 45),
        (30, 45),
        (30, 44),
        (29, 44),
        (28, 43),
        (27, 42),
        (26, 41),
        (25, 39),
        (24, 37),
        (23, 34),
    ]
    .iter()
    .enumerate()
    {
        let k = j as i32;
        let dx = (sway * (22 - k)) / 20;
        let y = 23 + k + (22 - k) * q / 14;
        if q >= 2 && y >= 36 {
            continue;
        }
        if q >= 3 && y < 30 + q {
            continue;
        }
        for x in l..=r {
            let cream =
                [12, 10, 9, 8, 7, 9, 10, 9, 11, 13, 10, 9, 8, 7, 6][(x - 31).clamp(0, 14) as usize];
            let c = if k < cream && q < 3 {
                if x >= r - 1 && k > 2 { b's' } else { b'y' }
            } else if k > 17 || x > r - 3 {
                b'd'
            } else if k > 15 {
                b'r'
            } else {
                b'o'
            };
            a.dot(x + dx, y, c);
        }
    }
    t.add(a);
}
fn wrap(t: &mut Tile, q: i32) {
    let mut a = Tile::new();
    for (j, &(l, r)) in [
        (36, 42),
        (33, 43),
        (28, 44),
        (24, 44),
        (21, 43),
        (18, 43),
        (17, 42),
        (19, 41),
        (21, 39),
        (23, 37),
        (26, 34),
    ]
    .iter()
    .enumerate()
    {
        let y = 36 + j as i32;
        for x in l..=r {
            let xx = x + (6 - q) * (44 - x) / 6;
            let c = if x < 29 + [0, 0, -1, 0, -2, 1, 0, -2, 0, 1, 1][j] {
                if j >= 8 { b's' } else { b'y' }
            } else if j >= 8 || x >= r - 1 {
                b'd'
            } else if j >= 6 {
                b'r'
            } else {
                b'o'
            };
            a.dot(xx, y, c)
        }
    }
    t.add(a);
}
fn frame(q: i32, sway: i32, bob: i32, eye: u8, ear: i32, z: i32, mouth: bool) -> Tile {
    let mut t = Tile::new();
    if q < 5 {
        tail(&mut t, sway, q);
    }
    body(&mut t, q);
    face(
        &mut t,
        19 - q / 3,
        2 + 2 * q + bob,
        (q * 2 / 3).min(4),
        eye,
        ear,
        mouth,
    );
    if q >= 2 {
        wrap(&mut t, q)
    }
    if z > 0 {
        let off = z - 1;
        t.stamp(
            32 + off,
            15 - off * 2,
            1,
            &["zzz", "..z", ".z.", "z..", "zzz"],
        );
        if z > 1 {
            t.stamp(
                37 + off,
                9 - off * 2,
                1,
                &["zzzz", "...z", "..z.", ".z..", "z...", "zzzz"],
            );
        }
    }
    t
}
fn main() {
    let sprites = [
        frame(0, 0, 0, 0, 0, 0, false),
        frame(0, -1, 0, 0, 0, 0, false),
        frame(0, -2, 1, 0, 0, 0, false),
        frame(0, 1, 0, 0, 0, 0, false),
        frame(0, 0, 0, 1, 0, 0, false),
        frame(0, 0, 0, 2, 0, 0, false),
        frame(0, 0, 0, 0, 2, 0, false),
        frame(0, 0, -1, 4, 0, 0, true),
        frame(1, 0, 0, 1, 0, 0, false),
        frame(2, 0, 0, 1, 0, 0, false),
        frame(3, 0, 0, 2, 0, 0, false),
        frame(4, 0, 0, 3, 0, 0, false),
        frame(5, 0, 0, 3, 0, 0, false),
        frame(6, 0, 0, 3, 0, 0, false),
        frame(6, 0, 1, 3, 0, 1, false),
        frame(6, 0, 0, 3, 0, 2, false),
        frame(6, 0, 0, 3, 0, 3, false),
        frame(0, 1, -1, 0, 0, 0, true),
        frame(0, -1, 0, 0, 1, 0, true),
        frame(0, 0, 0, 4, 0, 0, false),
    ];
    installer::draw(&sprites[0]);
    let palette: Vec<u8> = COLORS
        .iter()
        .flat_map(|c| c.to_be_bytes().into_iter().skip(1))
        .collect();
    let mut atlas = Vec::new();
    for row in sprites.chunks(5) {
        for y in 0..N {
            for s in row {
                atlas.extend_from_slice(&s.0[y * N..y * N + N]);
            }
        }
    }
    let mut data = vec![0, 0, 0, 0];
    for rgb in palette[3..].chunks_exact(3) {
        data.extend_from_slice(rgb);
        data.push(255);
    }
    data.extend_from_slice(&atlas);
    std::fs::write("assets/fox.idx", data).unwrap();
    let mut enc = png::Encoder::new(File::create("assets/fox.png").unwrap(), 240, 192);
    enc.set_color(png::ColorType::Indexed);
    enc.set_palette(palette.clone());
    enc.set_trns(vec![0]);
    enc.write_header()
        .unwrap()
        .write_image_data(&atlas)
        .unwrap();
    let mut gif =
        gif::Encoder::new(File::create("assets/sara.gif").unwrap(), 288, 288, &palette).unwrap();
    gif.set_repeat(gif::Repeat::Infinite).unwrap();
    for (i, delay) in [
        (0, 60),
        (1, 22),
        (2, 28),
        (1, 20),
        (0, 20),
        (4, 6),
        (5, 9),
        (4, 6),
        (0, 40),
        (6, 13),
        (0, 25),
        (3, 28),
        (0, 40),
        (8, 24),
        (9, 13),
        (10, 12),
        (11, 11),
        (12, 12),
        (13, 42),
        (14, 68),
        (15, 65),
        (16, 60),
        (13, 48),
        (14, 68),
        (15, 65),
        (16, 60),
        (13, 28),
        (12, 7),
        (11, 7),
        (10, 7),
        (9, 7),
        (8, 8),
        (7, 24),
        (19, 15),
        (0, 30),
    ] {
        let mut pixels = vec![0; 288 * 288];
        for y in 0..288 {
            for x in 0..288 {
                pixels[y * 288 + x] = sprites[i].0[y / 6 * N + x / 6];
            }
        }
        gif.write_frame(&gif::Frame {
            width: 288,
            height: 288,
            delay,
            buffer: Cow::Owned(pixels),
            ..Default::default()
        })
        .unwrap();
    }
}
