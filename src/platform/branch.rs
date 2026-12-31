use super::*;
use winit::platform::windows::WindowAttributesExtWindows;
type Point = PhysicalPosition<i32>;
#[derive(Default)]
pub(super) struct Branch {
    display: Option<(Window, u8, Point)>,
    restore: Option<Point>,
    pub toys: super::toys::Display,
    pub drag: bool,
}
fn wood(x: i32, y: i32) -> [u8; 4] {
    let y = y - (x / 18).min(2);
    let mut col = match y {
        4 if x < 69 => 0x452537,
        5 if x < 70 => 0xffc078,
        6..=7 if x < 71 => 0xbb6942,
        8..=9 if x < 69 => {
            if (x + y * 4) % 23 < 8 {
                0x773a36
            } else {
                0x994934
            }
        }
        10..=15 if x < (14 - y) * 3 + 58 => 0x693138,
        16..=23 if x < (24 - y) * 3 => 0x452537,
        _ => 0,
    };
    for (a, b) in [(5, 3), (14, 2), (60, 3), (65, 1), (70, 3)] {
        let d = (x - a) * (x - a) + 2 * (y - b) * (y - b);
        if d < 13 {
            col = if y < b {
                0xb9dc75
            } else if y == b {
                0x73a458
            } else {
                0x356348
            };
        }
    }
    [
        col as u8,
        (col >> 8) as u8,
        (col >> 16) as u8,
        if col == 0 { 0 } else { 255 },
    ]
}
impl Branch {
    pub fn sync(&mut self, events: &ActiveEventLoop, w: &Window, pet: &mut Pet) -> Result<()> {
        let Some(m) = w.current_monitor() else {
            return Ok(());
        };
        let origin = m.position();
        let size = m.size();
        let scale = m.scale_factor();
        let px = |n: f64| (n * scale).round() as i32;
        let pos = w.outer_position()?;
        if let Some(room) = pet.playroom.as_ref()
            && room.jump.is_some()
        {
            let home = *self.restore.get_or_insert(pos);
            let y = (home.y - px(room.lift as f64)).max(origin.y.min(home.y));
            let dest = Point::new(home.x, y);
            if dest != pos {
                w.set_outer_position(dest);
            }
            return Ok(());
        }
        if let Some(room) = pet.playroom.as_mut()
            && let Some(game) = room.game.as_mut()
        {
            let home = *self.restore.get_or_insert(pos);
            if let Err(e) = self.toys.sync(events, w, home, game) {
                pet.playroom = None;
                pet.wardrobe = false;
                self.toys = Default::default();
                w.request_redraw();
                return Err(e);
            }
            return Ok(());
        }
        self.toys.clear();
        if pet.wardrobe && (self.restore.is_none() || pet.playroom.is_some()) {
            self.restore.get_or_insert(pos);
            let fit = |x: i32, start: i32, len: u32, win: u32| {
                x.clamp(start, start + len.saturating_sub(win) as i32)
            };
            let fit_pos = Point::new(
                fit(pos.x, origin.x, size.width, w.inner_size().width),
                fit(pos.y, origin.y, size.height, w.inner_size().height),
            );
            if fit_pos != pos {
                w.set_outer_position(fit_pos);
            }
        } else if !pet.wardrobe
            && let Some(old) = self.restore.take()
        {
            w.set_outer_position(old);
        }
        let corner = pet.corner();
        if !(1..=4).contains(&corner) {
            self.display = None;
            if self.drag {
                pet.dropped();
            }
            self.drag = false;
            return Ok(());
        }
        let right = corner % 2 == 0;
        if self
            .display
            .as_ref()
            .is_none_or(|(_, old, _)| *old != corner)
        {
            let x = origin.x
                + if right {
                    size.width as i32 - px(216.)
                } else {
                    0
                };
            let y = origin.y
                + if corner <= 2 {
                    px(130.)
                } else {
                    size.height as i32 - px(142.)
                };
            let branch = events.create_window(
                Window::default_attributes()
                    .with_title("Galho da Fox")
                    .with_skip_taskbar(true)
                    .with_active(false)
                    .with_visible(false)
                    .with_decorations(false)
                    .with_resizable(false)
                    .with_window_level(WindowLevel::AlwaysOnTop)
                    .with_position(Point::new(x, y))
                    .with_inner_size(winit::dpi::PhysicalSize::new(
                        px(216.) as u32,
                        px(78.) as u32,
                    )),
            )?;
            branch.set_cursor_hittest(false)?;
            let dim = branch.inner_size();
            let mut surface = Surface::new([dim.width as usize, dim.height as usize])?;
            for (i, p) in surface.pixels().iter_mut().enumerate() {
                let u = (i as u32 % dim.width) * 72 / dim.width;
                let v = (i as u32 / dim.width) * 26 / dim.height;
                *p = wood(if right { 71 - u } else { u } as i32, v as i32);
            }
            surface.show(&branch)?;
            branch.set_visible(true);
            let target = Point::new(x + px(108.), y + px(18.));
            self.display = Some((branch, corner, target));
        }
        if let Some((_, _, target)) = &self.display
            && self.drag
            && !pet.wardrobe
        {
            // SAFETY: this reads only the current left mouse button state after a pet drag.
            if unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(1) } >= 0
            {
                self.drag = false;
                let dest = Point::new(
                    target.x - w.inner_size().width as i32 + px(74.),
                    target.y - px(144.),
                );
                if (pos.x - dest.x).abs() <= px(106.) && (pos.y - dest.y).abs() <= px(93.) {
                    w.set_outer_position(dest);
                    pet.perched = true;
                }
                pet.dropped();
                w.request_redraw();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[test]
#[ignore = "abre janelas de teste no Windows"]
fn corners() {
    use winit::platform::windows::EventLoopBuilderExtWindows;
    struct Check(bool);
    impl ApplicationHandler for Check {
        fn resumed(&mut self, events: &ActiveEventLoop) {
            let w = events
                .create_window(
                    Window::default_attributes()
                        .with_visible(false)
                        .with_decorations(false)
                        .with_inner_size(LogicalSize::new(414., 166.)),
                )
                .unwrap();
            let mut branch = Branch::default();
            for corner in 1..=4 {
                let mut data = Data::default();
                data.animation.corner = corner;
                let mut app = Pet::new(&Context::default(), data);
                branch.sync(events, &w, &mut app).unwrap();
                let target = branch.display.as_ref().unwrap().2;
                let scale = w.scale_factor();
                w.set_outer_position(Point::new(
                    target.x - (336. * scale) as i32,
                    target.y - (135. * scale) as i32,
                ));
                branch.drag = true;
                branch.sync(events, &w, &mut app).unwrap();
                assert!(app.perched);
            }
            let mut app = Pet::new(&Context::default(), Default::default());
            let home = w.outer_position().unwrap();
            use crate::app::play::{Game, Room, Toy};
            for toy in [
                Toy::Ball,
                Toy::Bubbles,
                Toy::Feather,
                Toy::Treat,
                Toy::Butterfly,
            ] {
                app.wardrobe = true;
                app.playroom = Some(Room {
                    game: Some(Game::new(toy)),
                    ..Default::default()
                });
                for _ in 0..8 {
                    branch.sync(events, &w, &mut app).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
                assert_ne!(w.outer_position().unwrap(), home);
                app.wardrobe = false;
                app.playroom = None;
                branch.sync(events, &w, &mut app).unwrap();
                assert_eq!(w.outer_position().unwrap(), home);
            }
            let m = w.current_monitor().unwrap();
            let base = Point::new(m.position().x + 100, m.position().y + 180);
            w.set_outer_position(base);
            app.wardrobe = true;
            app.playroom = Some(Room {
                jump: Some(Instant::now()),
                lift: 56.,
                game: None,
            });
            branch.sync(events, &w, &mut app).unwrap();
            assert!(w.outer_position().unwrap().y < base.y);
            app.playroom = None;
            app.wardrobe = false;
            branch.sync(events, &w, &mut app).unwrap();
            assert_eq!(w.outer_position().unwrap(), base);
            self.0 = true;
            events.exit();
        }
        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    }
    let mut check = Check(false);
    EventLoop::builder()
        .with_any_thread(true)
        .build()
        .unwrap()
        .run_app(&mut check)
        .unwrap();
    assert!(check.0);
}
