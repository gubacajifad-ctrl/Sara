use super::*;
use crate::app::play::{Game, Toy};
use egui::vec2;
use windows_sys::Win32::{
    Foundation::POINT,
    UI::{Input::KeyboardAndMouse::GetAsyncKeyState, WindowsAndMessaging::GetCursorPos},
};
use winit::platform::windows::WindowAttributesExtWindows;
type Point = PhysicalPosition<i32>;
#[derive(Default)]
pub(super) struct Display {
    sprites: Vec<Window>,
    last: Option<Instant>,
    folded: bool,
    scale: f32,
}
impl Display {
    fn draw(sprite: &Window, game: &Game) -> Result<()> {
        let dim = sprite.inner_size();
        let mut surface = Surface::new([dim.width as usize, dim.height as usize])?;
        let rows = if game.folded() {
            [
                "........", "..p..p..", "..pyyp..", "..byyb..", "..pyyp..", "..byyb..", "........",
                "........",
            ]
        } else {
            game.toy.pixels()
        };
        for (j, p) in surface.pixels().iter_mut().enumerate() {
            let x = (j as u32 % dim.width) * 8 / dim.width;
            let y = (j as u32 / dim.width) * 8 / dim.height;
            let [r, g, b, a] = Toy::color(rows[y as usize].as_bytes()[x as usize]).to_array();
            *p = [b, g, r, a];
        }
        surface.show(sprite)?;
        Ok(())
    }
    pub fn clear(&mut self) {
        self.sprites.clear();
        self.last = None;
    }
    pub fn event(&mut self, id: WindowId, event: &WindowEvent, pet: &mut Pet, w: &Window) {
        if let Some(i) = self.sprites.iter().position(|s| s.id() == id)
            && let Some(game) = pet.playroom.as_mut().and_then(|r| r.game.as_mut())
        {
            match event {
                WindowEvent::MouseInput {
                    state: winit::event::ElementState::Pressed,
                    button: winit::event::MouseButton::Left,
                    ..
                } => game.press(i),
                WindowEvent::KeyboardInput { event, .. }
                    if event.logical_key
                        == winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape) =>
                {
                    pet.playroom = None;
                    pet.wardrobe = false;
                }
                _ => return,
            }
            w.request_redraw();
        }
    }
    pub fn sync(
        &mut self,
        events: &ActiveEventLoop,
        w: &Window,
        home: Point,
        game: &mut Game,
    ) -> Result<()> {
        let s = w.scale_factor() as f32;
        let px = |x: f32| (x * s).round() as i32;
        let anchor = Point::new(
            home.x + w.inner_size().width as i32 - px(74.),
            home.y + px(83.),
        );
        let area = super::travel::work_area(anchor);
        let local = |x, y| vec2((x - area.left) as f32, (y - area.top) as f32) / s;
        let size = local(area.right, area.bottom);
        anyhow::ensure!(
            size.x >= 150. && size.y >= 166.,
            "Área de trabalho indisponível"
        );
        game.layout(size, local(anchor.x, anchor.y));
        let mut pt = POINT { x: 0, y: 0 };
        // SAFETY: read the pointer only during play, with storage for one POINT.
        let ok = unsafe { GetCursorPos(&mut pt) };
        let cursor = if ok != 0 {
            local(pt.x, pt.y)
        } else {
            game.items[0]
        };
        let now = Instant::now();
        let dt = self
            .last
            .map_or(0., |last| now.duration_since(last).as_secs_f32().min(0.05));
        if dt >= 0.008 || self.last.is_none() {
            self.last = Some(now);
            // SAFETY: only check the button that started the throw.
            let down = game.dragging && unsafe { GetAsyncKeyState(1) } < 0;
            game.tick(dt, cursor, down);
        }
        let pos = Point::new(
            area.left + px(game.fox.x) - w.inner_size().width as i32 + px(74.),
            area.top + px(game.fox.y) - px(83.),
        );
        if pos != w.outer_position()? {
            w.set_outer_position(pos);
        }
        if self.scale != s {
            self.sprites.clear();
            self.scale = s;
        }
        let n = if !game.visible() {
            0
        } else if game.toy == Toy::Bubbles {
            4
        } else {
            1
        };
        self.sprites.truncate(n);
        let side = px(40.) as u32;
        for (i, v) in game.items.iter().take(n).enumerate() {
            let at = Point::new(area.left + px(v.x - 20.), area.top + px(v.y - 20.));
            if let Some(sprite) = self.sprites.get(i) {
                if game.folded() != self.folded {
                    Self::draw(sprite, game)?;
                    self.folded = game.folded();
                }
                if sprite.outer_position()? != at {
                    sprite.set_outer_position(at);
                }
                continue;
            }
            let sprite = events.create_window(
                Window::default_attributes()
                    .with_title("Brinquedo da Fox")
                    .with_skip_taskbar(true)
                    .with_active(false)
                    .with_visible(false)
                    .with_decorations(false)
                    .with_resizable(false)
                    .with_window_level(WindowLevel::AlwaysOnTop)
                    .with_position(at)
                    .with_inner_size(winit::dpi::PhysicalSize::new(side, side)),
            )?;
            if game.toy == Toy::Feather {
                sprite.set_cursor_hittest(false)?;
            }
            Self::draw(&sprite, game)?;
            self.folded = game.folded();
            sprite.set_visible(true);
            self.sprites.push(sprite);
        }
        Ok(())
    }
}
