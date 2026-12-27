use egui::*;
const HALO: f32 = 1.42;
pub fn texture(ctx: &Context) -> TextureHandle {
    let n = 256;
    let mut img = ColorImage::filled([n, n], Color32::TRANSPARENT);
    for j in 0..n {
        for i in 0..n {
            let x = (i as f32 - 127.5) * HALO / 127.5;
            let y = (j as f32 - 127.5) * HALO / 127.5;
            let r = x.hypot(y);
            let [red, green, blue, alpha] = pixel(x, y, r);
            img[(i, j)] = Color32::from_rgba_unmultiplied(red, green, blue, alpha);
        }
    }
    ctx.load_texture("Sara", img, TextureOptions::LINEAR)
}
pub fn paint(ui: &Ui, texture: &TextureHandle, c: Pos2, r: f32, listening: bool) {
    let p = ui.painter();
    let t = ui.input(|i| i.time) as f32;
    p.image(
        texture.id(),
        Rect::from_center_size(c, Vec2::splat(2. * r * HALO)),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
    if listening {
        for i in -2..=2 {
            let x = i as f32;
            let h = r * (0.13 + 0.19 * (t * 6. + x).sin().abs()) * (1. - x.abs() * 0.19);
            let a = c + vec2(x * r * 0.25, 0.);
            p.line_segment(
                [a - vec2(0., h), a + vec2(0., h)],
                Stroke::new(r * 0.105, Color32::WHITE),
            );
        }
    } else {
        for side in [-1., 1.] {
            let pos = c + vec2(r * side * 0.285, r * 0.035);
            p.rect_filled(
                Rect::from_center_size(pos, vec2(r * 0.142, r * 0.336)),
                r * 0.071,
                Color32::WHITE,
            );
        }
    }
}

fn pixel(x: f32, y: f32, r: f32) -> [u8; 4] {
    if r > 1. {
        let fade = ((HALO - r) / (HALO - 1.)).max(0.);
        return [28, 117, 255, (110. * fade * fade) as u8];
    }
    let z = (1. - r * r).sqrt();
    let light = (-0.42 * x - 0.79 * y + 0.44 * z).max(0.);
    let rim = (1. - z).powf(2.2);
    let glow = (-((x - 0.21).powi(2) * 3. + (y - 0.77).powi(2) * 28.)).exp();
    let shine = (-((x + 0.38).powi(2) * 19. + (y + 0.72 - x * 0.32).powi(2) * 85.)).exp();
    let spec = shine * 155. + rim * 148.;
    [
        (14. + light * 27. + spec + glow * 16.) as u8,
        (43. + light * 120. + glow * 151. + spec) as u8,
        (177. + light * 91. + glow * 103. + spec) as u8,
        255,
    ]
}

pub(crate) fn window_icon() -> Option<winit::window::Icon> {
    let mut bytes = Vec::with_capacity(64 * 64 * 4);
    for row in 0..64 {
        for col in 0..64 {
            let x = (col as f32 - 31.5) / 30.;
            let y = (row as f32 - 31.5) / 30.;
            let eye = (x.abs() - 0.28).hypot(((y - 0.03).abs() - 0.10).max(0.));
            bytes.extend(if eye < 0.085 {
                [255; 4]
            } else {
                pixel(x, y, x.hypot(y))
            });
        }
    }
    winit::window::Icon::from_rgba(bytes, 64, 64).ok()
}
