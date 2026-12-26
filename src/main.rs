//! Native window. Heavy work waits until after the first frame.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod appearance;
mod appearance_ui;
mod desktop;
mod display;
mod fonts;
mod i18n;
mod layout;
#[cfg(any(windows, target_os = "linux", feature = "software-render"))]
mod software;
mod sound;
mod system_locale;
mod theme;
mod typography;

use std::time::Instant;

use eframe::egui;

fn window_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/acalc.png"))
        .expect("invalid embedded acalc icon")
}

fn main() -> eframe::Result<()> {
    let started = Instant::now();
    let sizes = desktop::start();
    // Only the standard keypad is built here. Other modes stay unloaded.
    let session = acalc::engine::session::Session::new();
    let mode = acalc::engine::keymap::Mode::Standard;
    let panel = acalc::engine::keymap::Panel::None;
    let preferences = appearance::Preferences::load();
    let appearance = preferences.appearance;
    let locale = preferences.language.resolve(system_locale::preferred);
    let configure = |scale: f32| {
        let typo = typography::Typography {
            prefs: appearance,
            desktop: sizes(),
        };
        if std::env::var_os("ACALC_TRACE_STARTUP").is_some() {
            eprintln!(
                "ACALC_TEXT_GENERAL={} ACALC_TEXT_MENU={}",
                typo.desktop.general, typo.desktop.menu
            );
        }
        let size = typo.window_size(mode, panel);
        let minimum = typo.min_window_size(mode, panel);
        let viewport = egui::ViewportBuilder::default()
            .with_title(locale.text().menu.title)
            .with_app_id("acalc")
            .with_inner_size(size * scale)
            .with_min_inner_size(minimum * scale)
            .with_resizable(true)
            .with_icon(window_icon());
        (viewport, typo.desktop)
    };
    #[cfg(any(windows, target_os = "linux", feature = "software-render"))]
    if software::requested() {
        return software::run(|ctx, supports_always_on_top| {
            let (viewport, desktop) = configure(1.);
            trace_context(started, "software");
            (
                viewport,
                app::CalculatorApp::start(
                    ctx,
                    session,
                    started,
                    desktop,
                    preferences,
                    locale,
                    supports_always_on_top,
                ),
            )
        });
    }
    // eframe creates its native window before the app configures egui's zoom.
    // The software path creates it afterwards and egui-winit scales it for us.
    let (viewport, desktop) = configure(appearance.zoom_factor());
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
            Ok(Box::new(app::CalculatorApp::start(
                &cc.egui_ctx,
                session,
                started,
                desktop,
                preferences,
                locale,
                desktop::supports_always_on_top(cc),
            )))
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

#[test]
fn embedded_window_icon_has_a_transparent_background() {
    let icon = window_icon();
    assert_eq!((icon.width, icon.height), (256, 256));
    let alpha = |x: usize, y: usize| icon.rgba[4 * (y * icon.width as usize + x) + 3];
    assert_eq!(alpha(0, 0), 0);
    assert_eq!(alpha(128, 128), 255);
}
