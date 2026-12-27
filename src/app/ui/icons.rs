//! Shared 24-point grid. No symbol fonts or bitmap atlas.
use egui::*;

#[derive(Copy, Clone, PartialEq)]
pub(super) enum Icon {
    None,
    Compose,
    Plus,
    History,
    Tasks,
    Folder,
    Settings,
    Chat,
    Sidebar,
    Collapse,
    Trash,
    Attach,
    Send,
    Stop,
    Mic,
    User,
    Plug,
    Layers,
    Monitor,
    Back,
    Search,
    Refresh,
    Up,
    Down,
}

impl Icon {
    pub(super) fn draw(self, p: &Painter, center: Pos2, size: f32, ink: Color32) {
        use Icon::*;
        let scale = size / 24.;
        let pt = |x: f32, y: f32| center + vec2(x - 12., y - 12.) * scale;
        let stroke = Stroke::new((1.95 * scale).max(1.35), ink);
        let path = |points: &[(f32, f32)]| {
            let v = points.iter().map(|&(x, y)| pt(x, y)).collect();
            p.add(Shape::line(v, stroke));
            for &(x, y) in [points.first().unwrap(), points.last().unwrap()] {
                p.circle_filled(pt(x, y), stroke.width * 0.5, ink);
            }
        };
        let outline = |x, y, w, h, r: f32| {
            p.rect_stroke(
                Rect::from_min_size(pt(x, y), vec2(w, h) * scale),
                r * scale,
                stroke,
                StrokeKind::Middle,
            );
        };
        let circle = |x, y, r| {
            p.circle_stroke(pt(x, y), r * scale, stroke);
        };
        let arc = |x: f32, y: f32, r: f32, a: f32, b: f32| {
            let points: Vec<_> = (0..=32)
                .map(|i| {
                    let t = (a + (b - a) * i as f32 / 32.).to_radians();
                    (x + r * t.cos(), y + r * t.sin())
                })
                .collect();
            path(&points);
        };
        match self {
            None => (),
            Plus => {
                path(&[(4., 12.), (20., 12.)]);
                path(&[(12., 4.), (12., 20.)]);
            }
            Compose => {
                path(&[
                    (11., 4.),
                    (6., 4.),
                    (4., 4.7),
                    (3., 7.),
                    (3., 18.),
                    (4., 20.),
                    (6., 21.),
                    (17., 21.),
                    (19., 20.),
                    (20., 18.),
                    (20., 13.),
                ]);
                path(&[
                    (9., 15.),
                    (10., 11.),
                    (18.5, 2.5),
                    (19.5, 2.4),
                    (22., 5.),
                    (21.8, 6.),
                    (13., 14.5),
                    (9., 15.),
                ]);
            }
            History => {
                arc(12., 12., 9., -150., 155.);
                path(&[(3., 3.), (3., 8.), (8., 8.)]);
                path(&[(12., 7.), (12., 12.), (15.5, 14.)]);
            }
            Tasks => {
                outline(4., 4., 16., 17., 3.);
                p.rect_filled(
                    Rect::from_center_size(pt(12., 4.), vec2(8., 4.) * scale),
                    2.,
                    ink,
                );
                path(&[(8., 13.), (11., 16.), (16.5, 10.)]);
            }
            Folder => {
                path(&[
                    (5., 20.),
                    (3., 19.),
                    (2., 17.),
                    (2., 6.),
                    (3., 4.5),
                    (4.5, 4.),
                    (9., 4.),
                    (12., 7.),
                    (20., 7.),
                    (22., 9.),
                    (22., 18.),
                    (20., 20.),
                    (5., 20.),
                ]);
                path(&[(2., 10.), (21., 10.)]);
            }
            Settings => {
                circle(12., 12., 3.3);
                let points = (0..=32)
                    .map(|i| {
                        let a = (i as f32 - 0.5) * std::f32::consts::TAU / 32.;
                        let r = if i % 4 < 2 { 10. } else { 8. };
                        (12. + a.cos() * r, 12. + a.sin() * r)
                    })
                    .collect::<Vec<_>>();
                path(&points);
            }
            Chat => {
                path(&[
                    (4., 16.),
                    (3., 14.),
                    (3., 7.),
                    (4., 5.),
                    (6., 4.),
                    (18., 4.),
                    (20., 5.),
                    (21., 7.),
                    (21., 15.),
                    (20., 17.),
                    (18., 18.),
                    (9., 18.),
                    (4., 21.),
                    (4., 16.),
                ]);
                path(&[(8., 10.5), (16., 10.5)]);
            }
            Sidebar => {
                outline(2., 4., 20., 16., 3.);
                path(&[(9., 5.), (9., 19.)]);
            }
            Collapse => {
                path(&[(21., 3.), (14., 10.), (20., 10.)]);
                path(&[(14., 10.), (14., 4.)]);
                path(&[(3., 21.), (10., 14.), (4., 14.)]);
                path(&[(10., 14.), (10., 20.)]);
            }
            Trash => {
                path(&[(3., 6.), (21., 6.)]);
                path(&[(9., 5.), (10., 2.8), (14., 2.8), (15., 5.)]);
                path(&[
                    (5., 6.),
                    (6., 20.),
                    (7., 21.),
                    (17., 21.),
                    (18., 20.),
                    (19., 6.),
                ]);
                for x in [10., 14.] {
                    path(&[(x, 10.), (x, 17.)]);
                }
            }
            Attach => {
                path(&[
                    (9., 12.),
                    (15., 6.),
                    (17., 6.),
                    (18., 7.),
                    (18., 9.),
                    (9., 18.),
                    (6., 18.),
                    (4., 16.),
                    (4., 13.),
                    (14., 3.),
                    (18., 2.),
                    (22., 6.),
                    (22., 10.),
                    (11., 21.),
                    (6., 22.),
                    (2., 19.),
                ]);
            }
            Send => {
                path(&[(4.5, 12.), (12., 4.5), (19.5, 12.)]);
                path(&[(12., 5.), (12., 20.)]);
            }
            Stop => {
                p.rect_filled(
                    Rect::from_center_size(center, Vec2::splat(14. * scale)),
                    3.,
                    Color32::from_rgb(255, 125, 136),
                );
            }
            Mic => {
                outline(8.5, 2., 7., 13., 3.5);
                arc(12., 11., 7.5, 0., 180.);
                path(&[(12., 18.5), (12., 22.)]);
            }
            User => {
                circle(12., 7., 4.);
                arc(12., 21., 8., 185., 355.);
            }
            Plug => {
                path(&[(8., 7.), (8., 2.)]);
                path(&[(16., 7.), (16., 2.)]);
                path(&[(4., 7.), (20., 7.)]);
                path(&[
                    (6., 7.),
                    (6., 12.),
                    (7., 15.),
                    (10., 17.),
                    (14., 17.),
                    (17., 15.),
                    (18., 12.),
                    (18., 7.),
                ]);
                path(&[(12., 17.), (12., 22.)]);
            }
            Layers => {
                path(&[(2., 7.), (12., 2.), (22., 7.), (12., 12.), (2., 7.)]);
                for y in [12., 17.] {
                    path(&[(2., y), (12., y + 5.), (22., y)]);
                }
            }
            Monitor => {
                outline(2., 3., 20., 14., 3.);
                path(&[(12., 17.), (12., 21.)]);
                path(&[(7., 21.), (17., 21.)]);
            }
            Back => {
                path(&[(11., 4.5), (3.5, 12.), (11., 19.5)]);
                path(&[(4., 12.), (21., 12.)]);
            }
            Search => {
                circle(10., 10., 7.);
                path(&[(15., 15.), (21., 21.)]);
            }
            Refresh => {
                arc(12., 12., 8.5, -40., 285.);
                path(&[(20., 3.), (20., 9.), (14., 9.)]);
            }
            Up => path(&[(5., 15.), (12., 8.), (19., 15.)]),
            Down => path(&[(5., 9.), (12., 16.), (19., 9.)]),
        }
    }
}
