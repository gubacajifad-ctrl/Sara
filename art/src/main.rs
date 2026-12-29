//! Run from the project root. Artwork is drawn in integer pixel coordinates.
mod installer;
use std::{borrow::Cow, fs::File};
include!("pixels.rs");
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
