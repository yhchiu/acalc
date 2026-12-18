//! Native window. Heavy work waits until after the first frame.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod appearance;
mod layout;
#[cfg(any(windows, target_os = "linux", feature = "software-render"))]
mod software;
mod theme;

use std::time::Instant;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let started = Instant::now();
    // Only the standard keypad is built here. Other modes stay unloaded.
    let session = acalc::engine::session::Session::new();
    let mode = acalc::engine::keymap::Mode::Standard;
    let panel = acalc::engine::keymap::Panel::None;
    let viewport = egui::ViewportBuilder::default()
        .with_title("Calculator")
        .with_inner_size(layout::window_size(mode, panel))
        .with_min_inner_size(layout::min_window_size(mode, panel))
        .with_resizable(true)
        .with_icon(egui::IconData::default());
    #[cfg(any(windows, target_os = "linux", feature = "software-render"))]
    if software::requested() {
        return software::run(viewport, |ctx| {
            trace_context(started, "software");
            ctx.set_visuals(app::visuals());
            app::CalculatorApp::new(session, started)
        });
    }
    let options = eframe::NativeOptions {
        viewport,
        vsync: true,
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        hardware_acceleration: eframe::HardwareAcceleration::Preferred,
        renderer: eframe::Renderer::Glow,
        persist_window: false,
        persistence_path: None,
        dithering: false,
        centered: true,
        ..Default::default()
    };
    let result = eframe::run_native(
        "Calculator",
        options,
        Box::new(move |cc| {
            trace_context(started, "opengl");
            cc.egui_ctx.set_visuals(app::visuals());
            Ok(Box::new(app::CalculatorApp::new(session, started)))
        }),
    );
    // Even an explicit OpenGL request can fail on an older driver.
    #[cfg(any(windows, target_os = "linux", feature = "software-render"))]
    if let Err(err) = result {
        if software::should_fall_back(&err) {
            return software::relaunch(err);
        }
        return Err(err);
    }
    result
}

fn trace_context(started: Instant, renderer: &str) {
    if std::env::var_os("ACALC_TRACE_STARTUP").is_some() {
        eprintln!("ACALC_RENDERER={renderer}");
        eprintln!(
            "ACALC_CONTEXT_MS={:.3}",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
}
