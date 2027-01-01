use egui::*;
pub(super) fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub(super) struct Canvas {
    pub p: Painter,
    pub origin: Pos2,
    pub s: f32,
}
impl Canvas {
    pub fn box_at(&self, x: f32, y: f32, w: f32, h: f32, c: u32) {
        let a = (self.origin + vec2(x, y) * self.s).round();
        let b = (self.origin + vec2(x + w, y + h) * self.s).round();
        self.p.rect_filled(Rect::from_min_max(a, b), 0, rgb(c));
    }
    fn sprite(&self, x: f32, y: f32, rows: &[&str], s: f32) {
        for (j, row) in rows.iter().enumerate() {
            for (i, t) in row.bytes().enumerate() {
                let c = match t {
                    b'#' => 0x311e37,
                    b'd' => 0x623751,
                    b'm' => 0x995858,
                    b'b' => 0xc37a58,
                    b'y' => 0xffbf60,
                    b'w' => 0xffebbe,
                    b'c' => 0x73d6cf,
                    b't' => 0x397b85,
                    b'g' => 0x65965a,
                    b'l' => 0xb9da79,
                    b'p' => 0xb38ed9,
                    b'r' => 0xe65c6e,
                    b'u' => 0x454269,
                    _ => continue,
                };
                self.box_at(x + i as f32 * s, y + j as f32 * s, s, s, c);
            }
        }
    }
    pub fn room(&self, theme: usize, lit: bool, period: usize, garland: bool) {
        let (wall, shadow, wood, light, board, groove) = [
            (0xefbd8e, 0xd89473, 0x754044, 0xf3b470, 0xce8359, 0x98554c),
            (0xcbb1df, 0x9676aa, 0x543c65, 0xdbacac, 0xac7680, 0x794d69),
            (0xb4c8a1, 0x819e80, 0x38565a, 0xeac284, 0xb6885f, 0x795656),
        ][theme];
        let q = |x: i32, y: i32, w: i32, h: i32, c| {
            self.box_at(x as f32, y as f32, w as f32, h as f32, c)
        };
        q(0, 0, 400, 188, wall);
        for i in 0..40 {
            q(i * 10, 0, 1, 78, shadow);
            q(i * 10 + 1, 0, 1, 78, light);
        }
        q(0, 58, 400, 24, wood);
        for i in 0..40 {
            q(i * 10 + 1, 62, 9, 15, groove);
            q(i * 10 + 2, 62, 1, 15, board);
        }
        q(0, 57, 400, 2, light);
        q(0, 59, 400, 2, groove);
        for j in 0..10 {
            let y = 80 + j * 12;
            q(0, y, 400, 12, groove);
            for i in -1..8 {
                let x = i * 56 + (j * 29) % 56;
                q(x, y + 1, 55, 11, board);
                q(x, y + 1, 55, 1, light);
                q(x + 3, y + 4, 1, 1, groove);
                q(x + 51, y + 4, 1, 1, groove);
                let grain = (i * 17 + j * 31).rem_euclid(38);
                q(x + 6 + grain, y + 7, 8, 1, groove);
                q(x + 4 + grain, y + 8, 6, 1, light);
            }
        }
        for x in [0, 386] {
            q(x, 0, 14, 81, wood);
            q(x + 3, 2, 8, 75, groove);
            q(x + 3, 10, 2, 62, board);
        }
        q(0, 0, 400, 9, wood);
        q(0, 2, 400, 4, groove);
        q(0, 8, 400, 1, light);
        for x in [14, 369] {
            for i in 0..5 {
                q(
                    x + if x > 200 { i * 3 } else { 0 },
                    9 + i * 3,
                    17 - i * 3,
                    3,
                    wood,
                );
            }
        }
        // Recessed picture window
        q(138, 10, 124, 61, shadow);
        q(140, 10, 120, 58, wood);
        q(143, 12, 114, 54, light);
        q(
            146,
            14,
            108,
            50,
            [0x99dadc, 0x78c6ef, 0xf5a489, 0x24244d][period],
        );
        for i in 0..5 {
            q(
                146,
                39 + i * 5,
                108,
                5,
                [0xb0dfd1, 0xa1dbed, 0xfbc98f, 0x534877][period],
            );
        }
        q(221, 19, 10, 14, 0xffedb0);
        q(219, 21, 14, 10, 0xffedb0);
        if period == 3 {
            q(218, 18, 10, 12, 0x24244d);
            for i in 0..12 {
                q(150 + i * 9, 17 + i * 13 % 21, 1, 1, 0xfff6c4);
            }
        } else {
            for (x, y) in [(155, 23), (189, 31), (234, 27)] {
                q(x, y, 14, 3, 0xffead4);
                q(x + 4, y - 3, 6, 3, 0xffead4);
            }
        }
        for i in 0..54 {
            let y = 35 + ((i - 13i32).abs() + 3).min((i - 41i32).abs()) / 2;
            q(146 + i * 2, y, 2, 64 - y, 0x73769d);
            let y = 45 + (i - 26i32).abs() / 4;
            q(146 + i * 2, y, 2, 64 - y, 0x436d78);
        }
        for (x, y) in [
            (152, 32),
            (161, 39),
            (172, 47),
            (212, 44),
            (230, 40),
            (244, 31),
        ] {
            q(x, y, 2, 64 - y, 0x243e51);
            for j in 0..6 {
                q(x - j, y + 3 * j, 2 * j + 2, 4, 0x28535a);
            }
        }
        for x in [177, 220] {
            q(x, 14, 3, 50, wood);
            q(x, 14, 1, 50, light);
        }
        q(146, 35, 108, 2, wood);
        q(135, 64, 130, 4, wood);
        q(135, 64, 130, 1, light);
        if garland {
            for start in [24, 271] {
                for i in 0..21 {
                    let y = 11 + (100 - (10 - i) * (10 - i)) / 8;
                    q(start + i * 5, y, 5, 1, wood);
                    if i % 3 == 1 {
                        for j in 0..4 {
                            q(
                                start + i * 5 + j,
                                y + 1 + j * 2,
                                7 - 2 * j,
                                2,
                                [0xc54162, 0x34968a, 0xffde86][(i / 3) as usize % 3],
                            );
                        }
                    }
                }
            }
        }
        if !lit {
            self.p.rect_filled(
                Rect::from_min_size(self.origin, vec2(400., 188.) * self.s),
                0,
                Color32::from_rgba_unmultiplied(30, 20, 72, 115),
            );
        }
    }
    pub fn item(&self, id: usize, pt: Vec2, t: Option<f32>) {
        let rows = design(id);
        let size = dimensions(id);
        let mut x = pt.x - size.x / 2.;
        let y = pt.y - size.y;
        if let Some(time) = t {
            if id == 3 {
                x += (time * 4.).sin() * 9.;
            }
            let mark: &[&str] = match id {
                0 => &["www", "..w", ".w.", "w..", "www"],
                1 => &["www.www", "wyywyww", "wwwwwww", "...w..."],
                2 => &[".c.", "ccc", "ctc", ".t."],
                5 => &[".yyy", ".y.y", "yy.y", "..yy"],
                6 => &[".w.w", "w.w.", ".w.w"],
                _ => &["..y..", "..w..", "ywwwy", "..w..", "..y.."],
            };
            self.sprite(pt.x - 5., y - 7. - (time * 4.).sin().abs() * 6., mark, 1.5);
        }
        if !matches!(id, 8 | 11 | 15) {
            self.box_at(x + 1., pt.y - 2., size.x, 3., 0x77434a);
        }
        self.sprite(x, y, rows, unit(id));
    }
}
fn unit(i: usize) -> f32 {
    match i {
        0 | 5 | 7 | 10 => 3.,
        8 => 4.,
        3 | 6 | 13 => 2.,
        _ => 2.6,
    }
}
pub fn dimensions(i: usize) -> Vec2 {
    let rows = design(i);
    vec2(
        rows.iter().map(|s| s.len()).max().unwrap() as f32,
        rows.len() as f32,
    ) * unit(i)
}
fn design(i: usize) -> &'static [&'static str] {
    match i {
        0 => &[
            ".######.................",
            "#bbyybb#................",
            "#bywwyb#................",
            "#bbwwbb###########......",
            "#bm##wwwwwwdddddmm##....",
            "#bm#wwwwwwwwcccccttt#...",
            "#bm#wwwwwwwctttcttctt##.",
            "#bm#wwwwwwctwtcttctwtt#.",
            "#bm#yyyyyctttttctttttt#.",
            "#bm#mmmmcttctwtttctwtt#.",
            "#bm#wwwwcccccccccccccc#.",
            "#bbbbbbbbbbbbbbbbbbbbbb#",
            "#bmmmyymmmmmmmmmyymmmmb#",
            "########################",
            ".#md#..............#md#.",
            ".###................###.",
        ],
        1 => &[
            "..###########..",
            ".#bbbyyyybbbb#.",
            "###############",
            "#b#rwwc#y.pp#b#",
            "#b#rwwcpywpp#b#",
            "#b#rwmcpyrpp#b#",
            "#b#rwwcpywpp#b#",
            "#bbbbbbbbbbbbb#",
            "#m###########m#",
            "#b#wwwww.ggg#b#",
            "#b#pppppgglg#b#",
            "#b#rrrrr.bb.#b#",
            "#bbbbbbbbbbbbb#",
            "#bmmmmy#ymmmbb#",
            "###############",
        ],
        2 => &[
            ".....ll..gg....",
            "...lggl.ggl..ll",
            "ll..glg.gl.llg.",
            ".glgglg.ggllg..",
            "...g.glgggg..gg",
            "..lglggg.gglgl.",
            ".glg..gggg.lggl",
            "g....gggg....gg",
            "...#########...",
            "...#wwwwwwm#...",
            "...#crrrrrc#...",
            "....#cwwwc#....",
            "....#wwwwm#....",
            ".....#####.....",
        ],
        3 => &[
            "...#####...",
            "..#rrrww#..",
            ".#rrwrwww#.",
            "#rwwrrwwww#",
            "#wrrrwwrrr#",
            "#rrwwrrrrr#",
            "#wwwrrrrww#",
            "#rrrwwwwtt#",
            ".#wwwwttt#.",
            "..#ttttt#..",
            "...#####...",
        ],
        4 => &[
            "...........###",
            ".........##yc#",
            ".......##ppy##",
            ".....##yppp#..",
            "...##uuypp#...",
            "..#yuuuy##....",
            "##cuuu##......",
            "#cyuu##.......",
            "###.##........",
            "....#b#.......",
            "...#b#b#......",
            "..#b#.#b#.....",
            ".#b#...#b#....",
            "###.....###...",
        ],
        5 => &[
            "....##....##......",
            "...#ww####ww#.....",
            "...#wwwwwwww#.....",
            "##################",
            "#bmmmmmmmmmmmmmmd#",
            "#md##yyyyyyyy##dm#",
            "#md############dm#",
            "#w#w#ww#w#w#ww#w##",
            "#wwwwwwwwwwwwwwww#",
            "#bmmmmmmmmmmmmmmb#",
            "##################",
            ".#md#..yyy...#md#.",
            ".#md#........#md#.",
            ".####........####.",
        ],
        6 => &[
            "....w..w....",
            "...w..w.....",
            "....w..w....",
            "..#######...",
            "..#rrrrr###.",
            "..#rwwwr#.#.",
            "..#rrwrr###.",
            "...#ddd#....",
            ".##########.",
            "#bbbbbbbbbb#",
            ".##########.",
        ],
        7 => &[
            "..###########..",
            ".#pprrrrrrrpp#.",
            "#ppyywywywyypp#",
            "#uu#########uu#",
            "#pu#ttttttt#up#",
            "#pu#tcctcct#up#",
            "#pu#tccwccu#up#",
            "#pu#utccctu#up#",
            "#pu#uutctuu#up#",
            "#uu#########uu#",
            ".#prppppppppp#.",
            "#pp#uuuuuyyrpp#",
            "###############",
            ".#upcccccccpu#.",
            ".#upuu###uupu#.",
            ".#upuu#y#uupu#.",
            ".#upuu###uupu#.",
            ".#############.",
        ],
        8 => &[
            "..ddddddddddddd..",
            ".dyyyyyyyyyyyyyd.",
            "dyrmmmmmmmmmmmyyd",
            "dymmyymmyymmyymyd",
            "dyymmyyyyyyymmyyd",
            "dymmyymmyymmyymyd",
            "dyrmmmmmmmmmmmyyd",
            ".dyyyyyyyyyyyyyd.",
            "..ddddddddddddd..",
        ],
        9 => &[
            ".....###.....",
            "....#yyy#....",
            "...#yywwy#...",
            "...#ywwwy#...",
            "..#yywwwyy#..",
            "..#ywwwwwy#..",
            ".#yywwwwwyy#.",
            "#############",
            "......b......",
            "......b......",
            "......b......",
            "......b......",
            "......b......",
            "......b......",
            "......m......",
            "....#####....",
            "...#bbbbb#...",
            "...#######...",
        ],
        10 => &[
            "..#################..",
            ".#rrrrrrrrrrrrrrrrr#.",
            ".#rwwwwrrrdrrpppprr#.",
            ".#rwyywrrrdrrpyyprr#.",
            "###wwwwrrrdrrppppp###",
            "#wr###############rw#",
            "#rr#rrrrrrdrrrrrr#rr#",
            "#rm#mmmmmmmmmmmmm#mr#",
            "#mmdddddddddddddddmm#",
            "#####################",
            ".##...............##.",
        ],
        11 => &[
            "#################",
            "#byyyyyyyyyyyyyb#",
            "#yccccccccccwwcy#",
            "#yccccccccccwwcy#",
            "#ycccwwccccccccy#",
            "#yccwppwcccwwccy#",
            "#ycwppppwcwppwcy#",
            "#ypppppppwpppppy#",
            "#ygggggggggggggy#",
            "#byyyyyyyyyyyyyb#",
            "#################",
        ],
        12 => &[
            "###############",
            "#wwccccccccccc#",
            "#wccccccccccwc#",
            "#cccttccwccccc#",
            "#cctyyytccggcc#",
            "#ctyyyyytccgcc#",
            "#cctrrrtccglgc#",
            "#cltttccclgggc#",
            "#yyyyyyyyyyyyy#",
            "###############",
            "#mmmmmm#mmmmmm#",
            "#bbbybb#bbybbb#",
            "###############",
        ],
        13 => &[
            ".....rr....",
            "....ryrr...",
            ".....gg....",
            "....glgg...",
            "..g.glgg.g.",
            "..glglgglg.",
            "..ggglgggg.",
            "....glgg...",
            "..#######..",
            "..#bbbbm#..",
            "...#mmm#...",
            "....###....",
        ],
        14 => &[
            "..#############..",
            ".#bbbbbbbbbbbbb#.",
            "#byyyyyyyyyyyyyb#",
            "#bbbbbbbbbbbbbbb#",
            "#################",
            ".#bm#.......#bm#.",
            ".#bm#.......#bm#.",
            ".#bm#.......#bm#.",
            ".####.......####.",
        ],
        _ => &[
            "...#####...",
            "..#byyyb#..",
            ".#ywwwwwy#.",
            "#bwww#wwwb#",
            "#ywww#wwwy#",
            "#ywww###wy#",
            "#ywwwwwwwy#",
            "#bwwwwwwwb#",
            ".#ywwwwwy#.",
            "..#byyyb#..",
            "...#####...",
        ],
    }
}
