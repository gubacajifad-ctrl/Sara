use super::{COLORS, N, Tile};
use std::fs::write;
fn word(buf: &mut Vec<u8>, v: usize) {
    buf.extend((v as u16).to_le_bytes())
}
fn dword(buf: &mut Vec<u8>, v: usize) {
    buf.extend((v as u32).to_le_bytes())
}
fn dib(w: usize, h: usize, bits: usize) -> Vec<u8> {
    let mut buf = Vec::new();
    for i in [40, w, h] {
        dword(&mut buf, i)
    }
    word(&mut buf, 1);
    word(&mut buf, bits);
    buf.resize(40, 0);
    buf
}
fn icon(fox: &Tile) {
    let sizes = [16, 24, 32, 48, 64, 96, 128, 256];
    let mut ico = vec![0, 0, 1, 0];
    word(&mut ico, sizes.len());
    let mut data = Vec::new();
    for size in sizes {
        let mut img = dib(size, size * 2, 32);
        let stride = size.div_ceil(32) * 4;
        let mut mask = vec![0; stride * size];
        for j in 0..size {
            for i in 0..size {
                let x = (2 * i + 1) * N / (2 * size);
                let y = N - 1 - (2 * j + 1) * N / (2 * size);
                let c = fox.0[y * N + x] as usize;
                if c == 0 {
                    mask[j * stride + i / 8] |= 128 >> (i % 8);
                }
                dword(
                    &mut img,
                    if c == 0 {
                        0
                    } else {
                        (COLORS[c] | 0xff000000) as usize
                    },
                );
            }
        }
        img.extend(mask);
        ico.extend([size as u8, size as u8, 0, 0]);
        word(&mut ico, 1);
        word(&mut ico, 32);
        dword(&mut ico, img.len());
        dword(&mut ico, 6 + 16 * sizes.len() + data.len());
        data.extend(img);
    }
    ico.extend(data);
    write("packaging/Sara.ico", ico).unwrap();
}

fn bmp(name: &str, w: usize, h: usize, pixels: &[u32]) {
    let bytes = 54 + w * h * 3;
    let mut b = b"BM".to_vec();
    dword(&mut b, bytes);
    dword(&mut b, 0);
    dword(&mut b, 54);
    b.extend(dib(w, h, 24));
    for row in pixels.chunks(w).rev() {
        for color in row {
            b.extend(&color.to_le_bytes()[..3])
        }
    }
    write(name, b).unwrap();
}
pub fn draw(fox: &Tile) {
    icon(fox);
    let mut canvas = vec![0u32; 164 * 314];
    let mut put = |x: i32, y: i32, c: u32| {
        if (0..164).contains(&x) && (0..314).contains(&y) {
            canvas[(y * 164 + x) as usize] = c
        }
    };
    for y in 0..314 {
        for x in 0i32..164 {
            let t = (y as f32 / 184.).min(1.).powf(2.);
            let c = (((20. + t * 103.) as u32) << 16)
                | (((16. + t * 49.) as u32) << 8)
                | (41. + t * 91.) as u32;
            put(x, y, c)
        }
    }
    let mut seed = 103u32;
    for _ in 0..180 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let (x, y) = ((seed % 164) as i32, ((seed >> 9) % 160) as i32);
        put(
            x,
            y,
            [0x716486, 0x534872, 0x514278, 0x9f88ae][seed as usize % 4],
        )
    }
    for (x, y, r) in [
        (20, 73, 3),
        (121, 48, 4),
        (144, 112, 2),
        (49, 29, 2),
        (80, 64, 1),
        (32, 121, 1),
        (138, 18, 1),
    ] {
        for d in -r..=r {
            put(x, y + d, 0xffb763);
            put(x + d, y, 0xffb763);
        }
        put(x, y, 0xfff0bc)
    }
    for (base, hue, period) in [
        (158, 0x513974, 34),
        (174, 0x382957, 27),
        (194, 0x241c43, 20),
    ] {
        for x in 0i32..164 {
            let ridge = base + ((x + base) % (period * 2) - period).abs() / 2;
            for y in ridge..222 {
                put(x, y, hue)
            }
        }
    }
    for (x, y, h) in [
        (2, 138, 72),
        (16, 155, 58),
        (30, 172, 47),
        (159, 136, 80),
        (144, 160, 51),
        (134, 175, 48),
    ] {
        for a in 0..h {
            let half = a / 6 + (a % 10) / 3;
            for dx in -half..=half {
                put(x + dx, y + a, 0x17132f)
            }
        }
    }
    for x in 0i32..164 {
        let edge = 205 + ((x - 82) * (x - 82)) / 530;
        for y in edge..314 {
            put(
                x,
                y,
                if y < edge + 2 {
                    0x594064
                } else if y < edge + 6 {
                    0x342343
                } else {
                    0x15122a
                },
            )
        }
    }
    for x in 0..N {
        for y in 0..N {
            let c = fox.0[y * N + x] as usize;
            if c != 0 {
                for a in 0..2 {
                    for b in 0..2 {
                        put(34 + x as i32 * 2 + a, 114 + y as i32 * 2 + b, COLORS[c]);
                    }
                }
            }
        }
    }
    for (x, y) in [
        (32, 199),
        (18, 222),
        (145, 211),
        (129, 226),
        (50, 218),
        (113, 214),
    ] {
        put(x, y, 0xffaf69);
        put(x + 1, y, 0xffaf69);
    }
    // Pixel wordmark.
    for (j, row) in [
        "01111..................",
        "10000..................",
        "10000..01110.10110.01110",
        "01110.....01.11000....01",
        "00001..01111.10000.01111",
        "00001..10001.10000.10001",
        "11110..01111.10000.01111",
    ]
    .iter()
    .enumerate()
    {
        for (i, c) in row.bytes().enumerate() {
            if c == b'1' {
                for a in 0..3 {
                    for b in 0..3 {
                        put(46 + i as i32 * 3 + a, 250 + j as i32 * 3 + b, 0xfff0d6)
                    }
                }
            }
        }
    }
    for i in -3i32..=3 {
        for j in -3i32..=3 {
            if i.abs() + j.abs() <= 3 {
                put(33 + i, 261 + j, 0xff984f);
                put(131 + i, 261 + j, 0xff984f)
            }
        }
    }
    let mut big = Vec::new();
    for y in 0..628 {
        for x in 0..328 {
            big.push(canvas[(y / 2) * 164 + x / 2])
        }
    }
    bmp("packaging/sky.bmp", 328, 628, &big);
    let small: Vec<_> = fox
        .0
        .iter()
        .map(|&i| if i == 0 { 0xffffff } else { COLORS[i as usize] })
        .collect();
    bmp("packaging/fox.bmp", N, N, &small);
}
