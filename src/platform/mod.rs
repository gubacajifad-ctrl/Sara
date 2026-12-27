mod surface;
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
    ctx: Context,
    app: Pet,
    window: Option<Window>,
    input: egui_winit::State,
    renderer: EguiSoftwareRender,
    surface: Option<Surface>,
    next: Option<Instant>,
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
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(w) = &self.window else { return };
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => events.exit(),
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
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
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
        events.set_control_flow(self.next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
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
        app: Pet::new(&ctx, data),
        ctx,
        input,
        window: None,
        renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false),
        surface: None,
        next: None,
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
