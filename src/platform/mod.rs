mod branch;
mod drag;
mod surface;
mod toys;
mod travel;
use crate::app::{MINI, Pet, data::Data};
use anyhow::Result;
use egui::{Context, ViewportId};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use std::time::Instant;
use surface::Surface;
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId, WindowLevel},
};

struct Desktop {
    grab: Option<drag::Grab>,
    branch: branch::Branch,
    travel: travel::Travel,
    ctx: Context,
    app: Pet,
    window: Option<Window>,
    input: egui_winit::State,
    renderer: EguiSoftwareRender,
    surface: Option<Surface>,
    next: Option<Instant>,
    cursor_check: Instant,
    cursor_idle: u8,
    typing: bool,
    last_cursor: Option<(i32, i32)>,
    error: Option<anyhow::Error>,
}
impl Desktop {
    fn redraw(&mut self) -> Result<()> {
        let Some(window) = &self.window else {
            return Ok(());
        };
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 || window.is_minimized() == Some(true) {
            return Ok(());
        }
        let [w, h] = [size.width as usize, size.height as usize];
        if self.surface.as_ref().map(|s| s.size) != Some([w, h]) {
            self.surface = None;
            self.surface = Some(Surface::new([w, h])?);
        }
        let mut raw = self.input.take_egui_input(window);
        let info = raw.viewports.entry(ViewportId::ROOT).or_default();
        egui_winit::update_viewport_info(info, &self.ctx, window, false);
        let mut info = info.clone();
        let mut out = self.ctx.run_ui(raw, |root| self.app.update(root));
        self.input
            .handle_platform_output(window, out.platform_output);
        let meshes = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        if let Some(surface) = &mut self.surface {
            let pixels = surface.pixels();
            pixels.fill([0; 4]);
            self.renderer.render(
                &mut BufferMutRef::new(pixels, w, h),
                &meshes,
                &out.textures_delta,
                out.pixels_per_point,
            );
            surface.show(window)?;
        }
        self.next = None;
        if let Some(view) = out.viewport_output.remove(&ViewportId::ROOT) {
            self.next = Instant::now().checked_add(view.repaint_delay);
            let changed = !view.commands.is_empty();
            egui_winit::process_viewport_commands(
                &self.ctx,
                &mut info,
                view.commands,
                window,
                &mut Vec::new(),
            );
            if changed {
                window.request_redraw()
            }
        }
        Ok(())
    }
    fn open(&mut self, events: &ActiveEventLoop) -> Result<()> {
        let window = events.create_window(
            Window::default_attributes()
                .with_title("Sara")
                .with_window_icon(crate::app::window_icon())
                .with_visible(false)
                .with_decorations(false)
                .with_resizable(false)
                .with_window_level(WindowLevel::AlwaysOnTop)
                .with_inner_size(LogicalSize::new(MINI[0], MINI[1])),
        )?;
        if let Some(monitor) = window.current_monitor() {
            let pos = monitor.position();
            let screen = monitor.size();
            let win = window.outer_size();
            window.set_outer_position(PhysicalPosition::new(
                pos.x + (screen.width as i32 - win.width as i32) / 2,
                pos.y + (screen.height as i32 - win.height as i32) / 2,
            ));
        }
        self.window = Some(window);
        self.redraw()?;
        if let Some(window) = &self.window {
            window.set_visible(true);
            window.request_redraw();
        }
        Ok(())
    }
}
impl ApplicationHandler<()> for Desktop {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.app.finished() {
            events.exit();
            return;
        }
        if self.window.is_none()
            && let Err(e) = self.open(events)
        {
            self.error = Some(e);
            events.exit()
        }
    }
    fn user_event(&mut self, _: &ActiveEventLoop, (): ()) {
        if let Some(w) = &self.window {
            w.request_redraw()
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(w) = &self.window else { return };
        if id != w.id() {
            self.branch.toys.event(id, &event, &mut self.app, w);
            return;
        }
        self.pet_pointer(&event);
        let w = self.window.as_ref().unwrap();
        match event {
            WindowEvent::CloseRequested => {
                if let Err(e) = self.app.save_session() {
                    eprintln!("Falha ao salvar a sessão: {e}");
                }
                events.exit()
            }
            WindowEvent::Destroyed => events.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw() {
                    self.error = Some(e);
                    events.exit();
                }
            }
            _ => {
                let response = self.input.on_window_event(w, &event);
                if response.repaint || matches!(event, WindowEvent::Resized(_)) {
                    w.request_redraw()
                }
            }
        }
    }
    fn device_event(
        &mut self,
        _: &ActiveEventLoop,
        _: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        if self.typing
            && matches!(
                event,
                winit::event::DeviceEvent::Key(winit::event::RawKeyEvent {
                    state: winit::event::ElementState::Pressed,
                    ..
                })
            )
            && self.app.tap()
        {
            self.ctx.request_repaint();
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let typing = self.app.typing();
        if typing != self.typing {
            use winit::event_loop::DeviceEvents;
            events.listen_device_events(if typing {
                DeviceEvents::Always
            } else {
                DeviceEvents::WhenFocused
            });
            self.typing = typing;
        }
        if self.app.finished() {
            events.exit();
            return;
        }
        if let Some(at) = self.next
            && at <= Instant::now()
        {
            self.next = None;
            if let Some(w) = &self.window {
                w.request_redraw()
            }
        }
        let mut next = self.next;
        if self.grab.is_some() {
            self.poll_pet_drag();
        }
        if self.grab.is_some() {
            let poll = Instant::now() + std::time::Duration::from_millis(12);
            next = Some(next.map_or(poll, |t| t.min(poll)));
        } else if let Some(w) = &self.window {
            if let Err(err) = self.branch.sync(events, w, &mut self.app) {
                eprintln!("Galho: {err}");
            }
            if let Some(at) = self.travel.sync(w, &mut self.app) {
                next = Some(next.map_or(at, |t| t.min(at)));
            }
            if self.branch.drag {
                let poll = Instant::now() + std::time::Duration::from_millis(50);
                next = Some(next.map_or(poll, |t| t.min(poll)));
            }
        }
        if self.app.tracking() {
            let now = Instant::now();
            if now >= self.cursor_check {
                self.cursor_check = now + std::time::Duration::from_millis(85);
                if let Some(window) = &self.window
                    && let Ok(origin) = window.outer_position()
                {
                    let mut pt = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
                    // SAFETY: GetCursorPos receives writable storage for one POINT.
                    if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt) }
                        != 0
                    {
                        // Slow down only after a second without pointer movement.
                        let cursor = Some((pt.x, pt.y));
                        self.cursor_idle = if cursor == self.last_cursor {
                            self.cursor_idle.saturating_add(1)
                        } else {
                            0
                        };
                        self.last_cursor = cursor;
                        if self.cursor_idle >= 12 {
                            self.cursor_check = now + std::time::Duration::from_millis(250);
                        }
                        let scale = window.scale_factor() as f32;
                        let dx = (pt.x - origin.x - window.inner_size().width as i32) as f32
                            / scale
                            + 74.;
                        let dy = (pt.y - origin.y) as f32 / scale - 83.;
                        if self.app.gaze(dx, dy) {
                            window.request_redraw();
                        }
                    }
                }
            }
            next = Some(next.map_or(self.cursor_check, |t| t.min(self.cursor_check)));
        }
        events.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}
pub fn run(data: Data) -> Result<()> {
    #[cfg(not(test))]
    let events = EventLoop::new()?;
    #[cfg(test)]
    let events = {
        use winit::platform::windows::EventLoopBuilderExtWindows;
        EventLoop::builder().with_any_thread(true).build()?
    };
    let proxy = events.create_proxy();
    let ctx = Context::default();
    let ui_thread = std::thread::current().id();
    // UI deadlines come from ViewportOutput. Only a worker completing a job
    // needs to wake the event loop from another thread.
    ctx.set_request_repaint_callback(move |_| {
        if std::thread::current().id() != ui_thread {
            let _ = proxy.send_event(());
        }
    });
    let input = egui_winit::State::new(
        ctx.clone(),
        ViewportId::ROOT,
        &events,
        None,
        None,
        Some(2048),
    );
    let mut desktop = Desktop {
        grab: None,
        branch: Default::default(),
        travel: Default::default(),
        app: Pet::new(&ctx, data),
        ctx,
        input,
        window: None,
        renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false),
        surface: None,
        next: None,
        cursor_check: Instant::now(),
        cursor_idle: 0,
        typing: false,
        last_cursor: None,
        error: None,
    };
    #[cfg(test)]
    desktop.app.test_popup();
    events.run_app(&mut desktop)?;
    if let Some(e) = desktop.error {
        return Err(e);
    }
    Ok(())
}
