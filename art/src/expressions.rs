//! From the repository root: rustc --edition 2024 art/src/expressions.rs -o target/expressions.exe
#![allow(dead_code)]
include!("pixels.rs");

fn gaze(direction: i32) -> Tile {
    let mut t = frame(0, 0, 0, 0, 0, 0, false);
    for x in [11, 23] {
        t.stamp(x, 18, 1, &[".###.", "#bbb#", "#bbb#", "#bbb#", ".###."]);
        t.dot(x + 1 + direction % 3, 19 + direction / 3, b'W');
    }
    t
}
fn leg(layer: &mut Tile, x: i32, phase: usize, near: bool, back: bool) {
    // Four grounded beats followed by lift, passing and heel strike.
    let reach = [-4, -2, 0, 2, 4, 2, 0, -3][phase];
    let lift = [0, 0, 0, 0, 0, 2, 4, 2][phase];
    let knee = if back { -2 } else { 1 };
    let fur = if near { b'o' } else { b'd' };
    for row in 0..=11 - lift {
        let bend = if row < 5 {
            row * knee / 5
        } else {
            (11 - lift - row) * knee / (6 - lift)
        };
        let cx = x + reach * row / (11 - lift) + bend;
        let r = if row < 5 { 3 } else { 2 };
        layer.line(
            cx - r,
            34 + row,
            cx + r,
            if row >= 8 - lift { b'b' } else { fur },
        );
    }
    layer.stamp(x + reach - 3, 44 - lift, 1, &[".bbbb", "bcbcb"]);
}
fn walking(phase: usize, stretch: i32) -> Tile {
    let mut t = Tile::new();
    let mut fur = Tile::new();
    let bob = if stretch > 0 {
        0
    } else {
        [0, 1, 0, -1][phase % 4]
    };
    let flick = [0, 1, 2, 1, 0, -1, -2, -1][phase];
    // Plume arcs up behind the hips. The cream tip trails the gait.
    for n in 0..19 {
        let x = 30 + n * 14 / 18;
        let y = 33 - n * n / 21 + flick * n / 18 - stretch * n / 22;
        let r = [2, 3, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 4, 4, 3, 2, 1][n as usize];
        for dy in -r..=r {
            for dx in -r..=r {
                if x + dx > 46 || dx * dx + dy * dy > r * r {
                    continue;
                }
                let c = if n >= 15 && dy < 2 + (dx.abs() % 3) {
                    b'y'
                } else if dy >= r - 2 {
                    b'r'
                } else if dx < 0 {
                    b'f'
                } else {
                    b'o'
                };
                fur.dot(x + dx, y + dy, c);
            }
        }
    }
    t.add(fur);
    let mut legs = Tile::new();
    leg(&mut legs, 30, (phase + 2) % 8, false, true);
    if stretch == 0 {
        leg(&mut legs, 15, (phase + 4) % 8, false, false);
    }
    t.add(legs);
    let mut torso = Tile::new();
    for x in 10..=36 {
        let top = 23 + bob + ((x - 24) * (x - 24) / 32) + stretch * (31 - x) / 10;
        let bottom = 39 + bob - ((x - 24) * (x - 24) / 44) + stretch * (31 - x) / 16;
        for y in top..=bottom {
            let c = if x < 20 && y >= bottom - 6 + (x % 3) {
                b'y'
            } else if y >= bottom - 2 {
                b'r'
            } else if y == top {
                b'f'
            } else {
                b'o'
            };
            torso.dot(x, y, c);
        }
    }
    leg(&mut torso, 30, (phase + 6) % 8, true, true);
    if stretch == 0 {
        leg(&mut torso, 16, phase, true, false);
    } else {
        for x in [12, 19] {
            for n in 0..=9 {
                let cx = x - (n * stretch / 5);
                torso.line(cx - 2, 36 + n, cx + 2, if n >= 7 { b'b' } else { b'o' });
                if n == 9 {
                    torso.line(cx - 3, 45, cx + 1, b'b');
                }
            }
        }
    }
    t.add(torso);
    if stretch > 0 {
        face(
            &mut t,
            17 - stretch / 3,
            4 + stretch * 2,
            stretch / 2,
            if stretch > 2 { 3 } else { 1 },
            0,
            false,
        );
    } else {
        face(&mut t, 16, 3 + bob, 0, 0, 0, false);
    }
    t
}
fn main() {
    let mut tiles: Vec<_> = (0..9).map(gaze).collect();
    for i in 0..8 {
        tiles.push(walking(i, 0));
    }
    let mut turn = Tile::new();
    tail(&mut turn, -1, 0);
    body(&mut turn, 0);
    face(&mut turn, 16, 4, 0, 0, 0, false);
    tiles.push(turn);
    for n in 1..=5 {
        tiles.push(walking(0, n));
    }
    for i in 0..5 {
        let mut t = frame(
            0,
            [0, -1, -2, -1, 0][i],
            [0, 1, 2, 1, 0][i],
            4,
            [0, 1, 2, 1, 0][i],
            0,
            false,
        );
        let y = 15 - i as i32 * 3;
        t.stamp(
            34,
            y,
            1,
            &[
                ".mm.mm.", "mWmmmmm", "mmmmmmm", ".mmmmm.", "..mmm..", "...m...",
            ],
        );
        tiles.push(t);
    }
    // Centered stance for the foot pivot before reversing direction.
    let mut front = Tile::new();
    let mut chest = Tile::new();
    body(&mut chest, 0);
    for y in 0..48 {
        for x in 0..43 {
            front.0[y * 48 + x + 5] = chest.0[y * 48 + x];
        }
    }
    face(&mut front, 24, 3, 0, 0, 0, false);
    tiles.push(front);
    assert_eq!(tiles.len(), 29);
    std::fs::write(
        "assets/expressions.idx",
        tiles.iter().flat_map(|s| s.0).collect::<Vec<_>>(),
    )
    .unwrap();
}
