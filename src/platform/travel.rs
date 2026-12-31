use super::*;
use std::time::Duration;
use windows_sys::Win32::{
    Foundation::{BOOL, HWND, LPARAM, POINT, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint},
    UI::WindowsAndMessaging::*,
};
type Point = PhysicalPosition<i32>;

pub(super) fn work_area(p: Point) -> RECT {
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    // SAFETY: the monitor is selected from a screen coordinate and info is initialized.
    unsafe {
        let m = MonitorFromPoint(POINT { x: p.x, y: p.y }, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(m, &mut info);
    }
    info.rcWork
}
fn bounds(hwnd: HWND) -> Option<RECT> {
    let mut pid = 0;
    let mut r = RECT {
        left: 0,
        right: 0,
        top: 0,
        bottom: 0,
    };
    // SAFETY: handles come from Windows. Revalidate each time as another app may exit.
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0
            || pid == std::process::id()
            || IsWindowVisible(hwnd) == 0
            || IsIconic(hwnd) != 0
            || IsZoomed(hwnd) != 0
            || GetWindowRect(hwnd, &mut r) == 0
        {
            return None;
        }
    }
    (r.right - r.left >= 160 && r.bottom - r.top >= 90).then_some(r)
}
struct Probe {
    foot: Point,
    limit: i32,
    found: Option<(usize, i32)>,
}
unsafe extern "system" fn visit(hwnd: HWND, param: LPARAM) -> BOOL {
    // SAFETY: EnumWindows is synchronous and receives the live probe from attach().
    let p = unsafe { &mut *(param as *mut Probe) };
    if let Some(r) = bounds(hwnd)
        && p.foot.x >= r.left
        && p.foot.x < r.right
    {
        if (p.foot.y - r.top).abs() <= p.limit {
            p.found = Some((hwnd as usize, p.foot.x - r.left));
            return 0;
        }
        if p.foot.y >= r.top && p.foot.y < r.bottom {
            return 0;
        }
    }
    1
}
fn attach(foot: Point, limit: i32) -> Option<(usize, i32)> {
    let mut p = Probe {
        foot,
        limit,
        found: None,
    };
    unsafe {
        EnumWindows(Some(visit), (&mut p as *mut Probe) as LPARAM);
    }
    p.found
}
#[derive(Default)]
pub(super) struct Travel {
    edge: Option<(usize, i32)>,
    next: Option<Instant>,
    remainder: egui::Vec2,
    dragging: bool,
    small: bool,
    chat_at: Option<Point>,
}
fn clamp_to(v: i32, lo: i32, hi: i32) -> i32 {
    v.clamp(lo, hi.max(lo))
}
fn on_edge(r: RECT, area: RECT, margin: i32, height: i32, offset: i32) -> Option<i32> {
    let left = r.left.max(area.left) + margin;
    let right = r.right.min(area.right) - margin;
    if left >= right || r.top < area.top + height || r.top > area.bottom {
        return None;
    }
    Some((r.left + offset).clamp(left, right))
}
impl Travel {
    pub fn start_drag(&mut self, pet: &Pet) {
        if pet.is_pet() {
            self.dragging = true;
            self.edge = None;
        }
    }
    pub fn sync(&mut self, w: &Window, pet: &mut Pet) -> Option<Instant> {
        let now = Instant::now();
        let pos = w.outer_position().ok()?;
        let scale = w.scale_factor() as f32;
        let px = |v: f32| (v * scale).round() as i32;
        let size = w.inner_size();
        let dx = size.width as i32 - px(74.);
        let dy = px(144.);
        let step = pet.step();
        if pet.floating() {
            if !self.small && w.fullscreen().is_none() && size.height as i32 > px(230.) {
                let at = self.chat_at.unwrap_or(Point::new(pos.x, pos.y - px(165.)));
                let r = work_area(Point::new(at.x + px(220.), at.y + px(240.)));
                let dest = Point::new(
                    clamp_to(at.x, r.left, r.right - size.width as i32),
                    clamp_to(at.y, r.top, r.bottom - size.height as i32),
                );
                w.set_outer_position(dest);
                self.small = true;
                self.chat_at = Some(dest);
            } else if self.small {
                self.chat_at = Some(pos);
            }
            return None;
        }
        self.small = false;
        if !pet.is_pet() {
            return None;
        }
        self.chat_at = None;
        if !pet.window_edges() {
            self.edge = None;
        }
        let foot = Point::new(pos.x + dx, pos.y + dy);
        if self.dragging {
            if unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(1) } < 0 {
                return Some(now + Duration::from_millis(50));
            }
            self.dragging = false;
            if pet.window_edges() {
                self.edge = attach(foot, px(44.));
            }
            self.next = None;
        }
        if !pet.has_bubble()
            && step == egui::Vec2::ZERO
            && (self.edge.is_none() || self.next.is_some_and(|at| now < at))
        {
            return self.next.filter(|_| self.edge.is_some());
        }
        let delta = step * scale + self.remainder;
        let d = delta.round();
        self.remainder = delta - d;
        let mut dest = Point::new(pos.x + d.x as i32, pos.y + d.y as i32);
        let area = work_area(foot);
        self.next = None;
        if let Some((handle, offset)) = self.edge {
            self.edge = None;
            if let Some(r) = bounds(handle as HWND) {
                let edge_area = work_area(Point::new(r.left + offset, r.top));
                let x = r.left + offset + d.x as i32;
                if let Some(fitted) = on_edge(r, edge_area, px(68.), dy, offset + d.x as i32) {
                    pet.turn((fitted - x) as f32 * d.x < 0., false);
                    self.edge = Some((handle, fitted - r.left));
                    dest = Point::new(fitted - dx, r.top - dy + px(6.));
                    self.next = Some(now + Duration::from_millis(100));
                }
            }
        }
        if self.edge.is_none() && step != egui::Vec2::ZERO {
            let x = clamp_to(
                dest.x,
                area.left + px(70.) - dx,
                area.right - size.width as i32,
            );
            let y = clamp_to(dest.y, area.top, area.bottom - size.height as i32);
            pet.turn(
                (x - dest.x) as f32 * d.x < 0.,
                (y - dest.y) as f32 * d.y < 0.,
            );
            dest = Point::new(x, y);
        }
        if pet.has_bubble() && dest.x < area.left && !pet.perched {
            dest.x = area.left;
            self.edge = None;
        }
        if dest != pos {
            w.set_outer_position(dest);
        }
        self.next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_resizes_and_releases() {
        let area = RECT {
            left: -1600,
            top: 0,
            right: 0,
            bottom: 840,
        };
        let mut host = RECT {
            left: -920,
            right: -200,
            top: 250,
            bottom: 610,
        };
        assert_eq!(on_edge(host, area, 68, 144, 300), Some(-620));
        host.left += 120;
        assert_eq!(on_edge(host, area, 68, 144, 300), Some(-500));
        host.right = -530;
        assert_eq!(on_edge(host, area, 68, 144, 300), Some(-598));
        assert_eq!(on_edge(host, area, 68, 144, -1), Some(-732));
        host.top = 100;
        assert_eq!(on_edge(host, area, 68, 144, 0), None);
        host.top = 200;
        host.right = -700;
        assert_eq!(on_edge(host, area, 68, 144, 0), None);
    }
}
