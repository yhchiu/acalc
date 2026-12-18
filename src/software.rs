//! Software rendering fallback for machines without OpenGL 2.0.
//!
//! Windows virtual machines, Remote Desktop sessions and servers without a
//! display driver often expose only Microsoft's OpenGL 1.1, which `egui_glow`
//! cannot use. acalc still tries OpenGL first, so machines with a real driver
//! keep the fast path and pay nothing for this module. When OpenGL fails, the
//! process starts itself again with `ACALC_RENDERER=software`, and that copy
//! draws with [`acalc::raster`] into a plain window buffer (GDI on Windows).
//! A restart is needed because winit allows one event loop per process.
//!
//! Setting `ACALC_RENDERER=software` skips the OpenGL attempt entirely.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use acalc::raster::{Painter, Target};
use eframe::egui::{self, ViewportBuilder, ViewportId, ViewportInfo};
use egui_winit::winit;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::app::CalculatorApp;

const ENV: &str = "ACALC_RENDERER";

/// True when this process should skip OpenGL and draw in software.
pub fn requested() -> bool {
    std::env::var_os(ENV).is_some_and(|v| v == "software")
}

/// True when `err` means OpenGL itself is unusable on this machine.
pub fn should_fall_back(err: &eframe::Error) -> bool {
    matches!(
        err,
        eframe::Error::OpenGL(_) | eframe::Error::Glutin(_) | eframe::Error::NoGlutinConfigs(..)
    )
}

/// Starts this program again in software mode. Returns `err` if that fails.
pub fn relaunch(err: eframe::Error) -> eframe::Result<()> {
    let Ok(exe) = std::env::current_exe() else {
        return Err(err);
    };
    let spawned = std::process::Command::new(exe)
        .args(std::env::args_os().skip(1))
        .env(ENV, "software")
        .spawn();
    match spawned {
        Ok(_) => Ok(()),
        Err(_) => Err(err),
    }
}

/// Runs the calculator with the software renderer.
pub fn run(
    viewport: ViewportBuilder,
    make_app: impl FnOnce(&egui::Context) -> CalculatorApp,
) -> eframe::Result<()> {
    let event_loop = EventLoop::new().map_err(eframe::Error::WinitEventLoop)?;
    let ctx = egui::Context::default();
    let app = make_app(&ctx);
    let mut runner = Runner {
        ctx,
        app,
        viewport: viewport.with_visible(false),
        window: None,
        painter: Painter::new(),
        info: ViewportInfo::default(),
        repaint_at: None,
        shown: false,
        error: None,
    };
    event_loop
        .run_app(&mut runner)
        .map_err(eframe::Error::WinitEventLoop)?;
    match runner.error {
        Some(err) => Err(eframe::Error::AppCreation(err.into())),
        None => Ok(()),
    }
}

struct Screen {
    window: Rc<Window>,
    state: egui_winit::State,
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
}

struct Runner {
    ctx: egui::Context,
    app: CalculatorApp,
    viewport: ViewportBuilder,
    window: Option<Screen>,
    painter: Painter,
    info: ViewportInfo,
    repaint_at: Option<Instant>,
    shown: bool,
    error: Option<String>,
}

impl Runner {
    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        let mut builder = self.viewport.clone();
        // Center like eframe does with `NativeOptions::centered`.
        if let (Some(size), Some(monitor)) = (
            builder.inner_size,
            event_loop
                .primary_monitor()
                .or_else(|| event_loop.available_monitors().next()),
        ) {
            let screen = monitor.size().to_logical::<f32>(monitor.scale_factor());
            if screen.width > 0.0 && screen.height > 0.0 {
                builder = builder.with_position([
                    ((screen.width - size.x) / 2.0).max(0.0),
                    ((screen.height - size.y) / 2.0).max(0.0),
                ]);
            }
        }
        let window = egui_winit::create_window(&self.ctx, event_loop, &builder)
            .map_err(|e| e.to_string())?;
        let window = Rc::new(window);
        let context = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface =
            softbuffer::Surface::new(&context, window.clone()).map_err(|e| e.to_string())?;
        let state = egui_winit::State::new(
            self.ctx.clone(),
            ViewportId::ROOT,
            event_loop,
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        egui_winit::update_viewport_info(&mut self.info, &self.ctx, &window, true);
        window.request_redraw();
        self.window = Some(Screen {
            window,
            state,
            surface,
        });
        Ok(())
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(w) = self.window.as_mut() else {
            return;
        };
        egui_winit::update_viewport_info(&mut self.info, &self.ctx, &w.window, false);
        let mut input = w.state.take_egui_input(&w.window);
        input.viewports.insert(ViewportId::ROOT, self.info.clone());
        let app = &mut self.app;
        let output = self.ctx.run(input, |ctx| app.show(ctx));
        w.state
            .handle_platform_output(&w.window, output.platform_output);

        let size = w.window.inner_size();
        if let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        {
            let primitives = self.ctx.tessellate(output.shapes, output.pixels_per_point);
            let clear = self.ctx.style().visuals.panel_fill;
            if w.surface.resize(width, height).is_ok() {
                if let Ok(mut buffer) = w.surface.buffer_mut() {
                    let mut target = Target {
                        pixels: &mut buffer,
                        width: size.width as usize,
                        height: size.height as usize,
                    };
                    self.painter.paint(
                        &mut target,
                        output.pixels_per_point,
                        clear,
                        &primitives,
                        &output.textures_delta,
                    );
                    let _ = buffer.present();
                }
            }
        }
        if !self.shown {
            self.shown = true;
            w.window.set_visible(true);
        }

        let mut repaint = None;
        for (id, viewport) in output.viewport_output {
            if id != ViewportId::ROOT {
                continue;
            }
            let mut actions = Default::default();
            egui_winit::process_viewport_commands(
                &self.ctx,
                &mut self.info,
                viewport.commands,
                &w.window,
                &mut actions,
            );
            repaint = Some(viewport.repaint_delay);
        }
        let close = self
            .info
            .events
            .drain(..)
            .any(|e| matches!(e, egui::ViewportEvent::Close));
        if close {
            event_loop.exit();
            return;
        }
        match repaint {
            Some(delay) if delay.is_zero() => w.window.request_redraw(),
            Some(delay) if delay < Duration::from_secs(60 * 60 * 24) => {
                self.repaint_at = Some(Instant::now() + delay);
            }
            _ => {}
        }
    }
}

impl ApplicationHandler for Runner {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            if let Err(err) = self.open(event_loop) {
                self.error = Some(format!("cannot open the software-rendered window: {err}"));
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            WindowEvent::CloseRequested => event_loop.exit(),
            event => {
                let Some(w) = self.window.as_mut() else {
                    return;
                };
                let response = w.state.on_window_event(&w.window, &event);
                if response.repaint || matches!(event, WindowEvent::Resized(_)) {
                    w.window.request_redraw();
                }
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        match self.repaint_at {
            Some(at) if Instant::now() >= at => {
                self.repaint_at = None;
                if let Some(w) = &self.window {
                    w.window.request_redraw();
                }
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            Some(at) => event_loop.set_control_flow(ControlFlow::WaitUntil(at)),
            None => event_loop.set_control_flow(ControlFlow::Wait),
        }
    }
}
