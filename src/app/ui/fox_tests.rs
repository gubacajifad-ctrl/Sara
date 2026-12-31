use super::*;
use crate::app::ui::motion::GROUPS;
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use std::collections::BTreeSet;

#[test]
fn render_every_activity() {
    use std::io::Write;
    let ctx = Context::default();
    let mut fox = Fox::new(&ctx);
    let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false);
    let mut pixels = vec![[0u8; 4]; 414 * 166];
    let mut file = std::env::var_os("SARA_SPRITE_DEMO")
        .map(|_| std::io::BufWriter::new(std::fs::File::create("target/fox_demo.raw").unwrap()));
    let mut count = 0;
    let mut total = Duration::ZERO;
    for hat in 0..=2 {
        fox.dress(
            &ctx,
            Look {
                hat,
                ..Default::default()
            },
        );
        for &(_, items) in GROUPS {
            for &(action, label) in items {
                let mut hashes = BTreeSet::new();
                for ms in (0..action.length()).step_by(80) {
                    let pose = action.pose(ms);
                    assert!(pose.delay > 0 && pose.frame < 49);
                    let start = Instant::now();
                    let out = ctx.run_ui(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(414., 166.))),
                            ..Default::default()
                        },
                        |ui| {
                            fox.paint(ui, pos2(300., 83.), 136., pose);
                        },
                    );
                    let shapes = ctx.tessellate(out.shapes, out.pixels_per_point);
                    pixels.fill([0; 4]);
                    renderer.render(
                        &mut BufferMutRef::new(&mut pixels, 414, 166),
                        &shapes,
                        &out.textures_delta,
                        out.pixels_per_point,
                    );
                    total += start.elapsed();
                    count += 1;
                    let visible = pixels.iter().filter(|p| p[3] > 0).count();
                    assert!(visible > 3500, "{label} {ms} {visible}");
                    let mut hasher = std::collections::hash_map::DefaultHasher::new();
                    use std::hash::{Hash, Hasher};
                    pixels.hash(&mut hasher);
                    hashes.insert(hasher.finish());
                    if let Some(f) = &mut file {
                        writeln!(f, "{hat}{label}").unwrap();
                        f.write_all(pixels.as_flattened()).unwrap();
                    }
                }
                assert!(hashes.len() > 1, "{label}");
            }
        }
    }
    println!(
        "{count} frames, {:?}/frame, {} bytes RGBA",
        total / count,
        WIDTH * SIDE * ROWS * 4
    );
}

#[test]

fn real_events_and_controls() {
    for (point, act, button) in [
        (pos2(339., 84.), Some(Act::Pet), PointerButton::Secondary),
        (pos2(380., 106.), Some(Act::Sleep), PointerButton::Secondary),
        (pos2(339., 84.), None, PointerButton::Primary),
    ] {
        use crate::app::{Pet, data::Data};
        let ctx = Context::default();
        let mut app = Pet::new(&ctx, Data::default());
        let render = |app: &mut Pet, events: Vec<Event>| {
            let _ = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(414., 166.))),
                    events,
                    ..Default::default()
                },
                |ui| app.mini(ui),
            );
        };
        render(&mut app, vec![]);

        for n in 0..2 {
            for pressed in [true, false] {
                render(
                    &mut app,
                    vec![
                        Event::PointerMoved(point),
                        Event::PointerButton {
                            pos: point,
                            button,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
            }
            if n == 0 {
                assert_eq!(app.pending_click.unwrap().1, act);
                assert!(app.mic.is_none())
            } else {
                if button == PointerButton::Secondary {
                    assert!(app.wardrobe && app.pending_click.is_none() && app.mic.is_none());
                    render(&mut app, vec![]);
                } else {
                    assert!(app.full && app.floating())
                }
            }
        }
    }
}
#[test]
fn fixed_eyes() {
    for f in 20..29 {
        for y in 0..48 {
            for x in 0..48 {
                if pixel(f, x, y) != pixel(24, x, y) {
                    assert!(
                        (19..22).contains(&y) && ((12..15).contains(&x) || (24..27).contains(&x))
                    );
                }
            }
        }
    }
    let mut gaze = GazeTarget::default();
    assert!(gaze.update(90., 0.));
    assert_eq!(gaze.frame(), 25);
    assert!(!gaze.update(90., 35.));
    assert!(gaze.update(1., -1.));
    assert_eq!(gaze.frame(), 24);
}
#[test]
fn walks() {
    let mut p: Preferences = serde_json::from_str(r#"{"disabled":["Peek","Run"]}"#).unwrap();
    assert!(p.edges && !p.locked);
    let count = |p: &Preferences| {
        let mut m = Motion::seeded(234);
        let mut walks = 0;
        let mut history = Vec::new();
        for t in (0..10800000).step_by(500) {
            let old = m.current;
            m.sample(t, p, false, false, 24);
            if old != m.current && m.current == Some(Act::Walk) {
                history.push(t);
                if history.len() > 3 {
                    assert!(t - history[history.len() - 4] > 1_800_000);
                }
                walks += 1;
            }
        }
        walks
    };
    p.disabled.insert(Act::Sleep);
    let natural = count(&p);
    assert!(natural > 2);
    p.frequency = 3;
    assert!(count(&p) > natural);
    p.locked = true;
    assert_eq!(count(&p), 0);
    let mut m = Motion::seeded(4);
    let mut reopened = Motion::seeded(90);
    p.locked = false;
    reopened.restore_walk(610_000);
    reopened.sample(600_000, &p, false, false, 24);
    assert_ne!(reopened.current, Some(Act::Walk));
    p.locked = false;
    m.sample(12500, &p, false, false, 24);
    assert_eq!(m.current, Some(Act::Walk));
    m.sample(12540, &p, false, true, 24);
    assert_ne!(m.current, Some(Act::Walk));
}
#[test]
fn wardrobe_layout() {
    let ctx = Context::default();
    crate::app::ui::style(&ctx);
    let mut app = crate::app::Pet::new(&ctx, Default::default());
    app.wardrobe = true;
    let mut renderer = EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false);
    let mut pixels = vec![[0u8; 4]; 414 * 166];
    for h in 0..3 {
        app.data.animation.look.hat = h;
        app.fox.dress(&ctx, app.data.animation.look);
        let out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(414., 166.))),
                ..Default::default()
            },
            |ui| app.mini(ui),
        );
        let shapes = ctx.tessellate(out.shapes, out.pixels_per_point);
        renderer.render(
            &mut BufferMutRef::new(&mut pixels, 414, 166),
            &shapes,
            &out.textures_delta,
            out.pixels_per_point,
        );
        assert!(pixels.iter().filter(|p| p[3] > 0).count() > 60000);
    }
    if std::env::var_os("SARA_SPRITE_DEMO").is_some() {
        std::fs::write("target/wardrobe.raw", pixels.as_flattened()).unwrap();
    }
}

#[test]
fn nap_and_branch_share_sprites() {
    let mut floor = Motion::seeded(31);
    let mut branch = Motion::seeded(11);
    let mut p = Preferences::default();
    let mut frames = BTreeSet::new();
    for ms in (0..5000).step_by(50) {
        let a = floor.sample(60000 + ms, &p, false, false, 24);
        let b = branch.perch(ms, &p);
        assert_eq!(a.frame, b.frame);
        frames.insert(a.frame);
    }
    assert_eq!(frames, (8..=16).collect());
    assert_eq!(floor.sample(105000, &p, false, false, 24).frame, 37);
    assert!((13..=16).contains(&branch.perch(105000, &p).frame));
    p.disabled.insert(Act::Sleep);
    assert_eq!(branch.perch(105400, &p).frame, 13);
    assert_eq!(floor.sample(200000, &p, true, false, 24).frame, 24);
}

#[test]
fn custom_nap_and_wake() {
    let mut p = Preferences {
        sleep_seconds: 240,
        ..Default::default()
    };
    let mut m = Motion::seeded(10);
    for t in 0..240 {
        m.sample(t * 1000, &p, false, false, 24);
        assert_ne!(m.current, Some(Act::Sleep));
    }
    m.sample(240000, &p, false, false, 24);
    assert_eq!(m.current, Some(Act::Sleep));
    m.sample(285000, &p, false, false, 24);
    assert_eq!(m.current, Some(Act::Stretch));
    m.perch(300000, &p);
    m.wake(310000, &p);
    assert_eq!(m.current, Some(Act::Stretch));
    p.disabled.insert(Act::Stretch);
    m.wake(320000, &p);
    assert_eq!(m.current, None);
}

#[test]
fn atlas_roundtrip() {
    for frame in [0].into_iter().chain(8..=16).chain(20..=48) {
        assert!(atlas_slot(frame) < ROWS * 5);
        assert_eq!(atlas_frame(atlas_slot(frame)), frame);
    }
}
#[test]
fn right_click_gestures() {
    let ctx = Context::default();
    let mut app = crate::app::Pet::new(&ctx, Default::default());
    for a in [Act::Pet, Act::Sleep] {
        app.pending_click = Some((Instant::now(), Some(a)));
        let _ = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(414., 166.))),
                ..Default::default()
            },
            |ui| app.mini(ui),
        );
        assert_eq!(app.fox.motion.current, Some(a));
        assert!(app.mic.is_none());
    }
}
