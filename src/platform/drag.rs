// The layered desktop pet need not have keyboard focus. Track the grab point in
// screen space using winit's existing Win32 mouse capture, not a modal window drag.
use super::*;
use windows_sys::Win32::{
    Foundation::POINT,
    UI::{Input::KeyboardAndMouse::GetCapture, WindowsAndMessaging::GetCursorPos},
};
use winit::event::{ElementState, MouseButton};
type Point = PhysicalPosition<i32>;

pub(super) struct Grab {
    start: Point,
    relative: [f64; 2],
    active: bool,
}
fn cursor() -> Option<Point> {
    let mut pt = POINT { x: 0, y: 0 };
    // SAFETY: valid output buffer for a single screen position.
    (unsafe { GetCursorPos(&mut pt) } != 0).then_some(Point::new(pt.x, pt.y))
}
impl Grab {
    fn new(mouse: Point, origin: Point, width: u32, dpi: f64) -> Option<Self> {
        let x = (mouse.x - origin.x - width as i32) as f64 / dpi + 74.;
        let y = (mouse.y - origin.y) as f64 / dpi - 83.;
        if x.abs() > 67. || y.abs() > 67. {
            return None;
        }
        Some(Self {
            start: mouse,
            relative: [x, y],
            active: false,
        })
    }
    fn destination(&mut self, mouse: Point, width: u32, dpi: f64) -> Option<Point> {
        if !self.active
            && ((mouse.x - self.start.x) as f64).hypot((mouse.y - self.start.y) as f64) < 4. * dpi
        {
            return None;
        }
        self.active = true;
        Some(Point::new(
            mouse.x - width as i32 + ((74. - self.relative[0]) * dpi).round() as i32,
            mouse.y - ((83. + self.relative[1]) * dpi).round() as i32,
        ))
    }
}
impl Desktop {
    pub(super) fn pet_pointer(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state: ElementState::Pressed,
                ..
            } => {
                self.app.dragged_pet = false;
                if self.app.is_pet()
                    && let Some(w) = &self.window
                    && let Ok(pos) = w.outer_position()
                    && let Some(mouse) = cursor()
                {
                    self.grab = Grab::new(mouse, pos, w.inner_size().width, w.scale_factor());
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state: ElementState::Released,
                ..
            } => {
                self.move_grab();
                self.end_grab();
            }
            WindowEvent::Focused(false) => self.end_grab(),
            _ => {}
        }
    }
    pub(super) fn poll_pet_drag(&mut self) {
        // SAFETY: GetCapture is thread-local; winit releases capture on button up.
        if !self.app.is_pet() || unsafe { GetCapture() }.is_null() {
            self.end_grab();
            return;
        }
        self.move_grab();
    }
    fn move_grab(&mut self) {
        let (Some(g), Some(w)) = (&mut self.grab, &self.window) else {
            return;
        };
        if !self.app.is_pet() {
            return;
        }
        let active = g.active;
        if let Some(mouse) = cursor()
            && let Some(at) = g.destination(mouse, w.inner_size().width, w.scale_factor())
        {
            if !active {
                self.app.grab_pet();
                w.request_redraw();
            }
            if w.outer_position().ok() != Some(at) {
                w.set_outer_position(at);
            }
        }
    }
    fn end_grab(&mut self) {
        if self.grab.take().is_some_and(|g| g.active) && self.app.is_pet() {
            self.branch.drag = true;
            self.travel.start_drag(&self.app);
            if let Some(w) = &self.window {
                w.request_redraw();
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grab_follows_across_monitors_and_preserves_clicks() {
        let start = Point::new(500, 160);
        let mut g = Grab::new(start, Point::new(20, 40), 621, 1.5).unwrap();
        assert_eq!(g.destination(Point::new(502, 159), 621, 1.5), None);
        assert_eq!(
            g.destination(Point::new(200, 240), 621, 1.5),
            Some(Point::new(-280, 120))
        );
        assert_eq!(
            g.destination(Point::new(-100, 250), 414, 1.),
            Some(Point::new(-420, 170))
        );
        assert_eq!(g.destination(start, 621, 1.5), Some(Point::new(20, 40)));
        assert!(Grab::new(Point::new(25, 150), Point::new(20, 40), 621, 1.5).is_none());
    }
}
