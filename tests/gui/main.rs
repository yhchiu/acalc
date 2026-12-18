#![cfg(any(windows, target_os = "linux"))]

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod desktop;
#[cfg(windows)]
#[path = "windows.rs"]
mod desktop;
mod frame;

use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use image::RgbImage;

struct App(Child);

fn save(name: &str, image: &RgbImage) {
    if let Some(dir) = std::env::var_os("ACALC_SCREENSHOTS") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        image.save(dir.join(format!("{name}.png"))).unwrap();
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if std::thread::panicking() && std::env::var_os("ACALC_SCREENSHOTS").is_some() {
            // Collect evidence before cleanup without masking the original failure.
            let _ = std::panic::catch_unwind(|| {
                if let Some(image) = desktop::failure_image(self.0.id()) {
                    save("failure", &image);
                }
            });
        }
        // Reap only the child we started, including on a failed assertion.
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

impl App {
    fn until<T>(&mut self, step: &str, seconds: u64, mut check: impl FnMut() -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(seconds);
        loop {
            if let Some(status) = self.0.try_wait().unwrap() {
                panic!("Calculator exited with {status} while waiting for {step}");
            }
            let result = check();
            assert!(
                Instant::now() < deadline,
                "Timed out after {seconds}s waiting for {step}"
            );
            if let Some(value) = result {
                return value;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn close(mut self, window: &desktop::Window) {
        window.close();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = self.0.try_wait().unwrap() {
                assert!(status.success(), "Calculator exited with {status}");
                return;
            }
            assert!(
                Instant::now() < deadline,
                "Calculator did not exit on close"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

fn launch() -> (App, desktop::Window) {
    let exe =
        std::env::var_os("ACALC_TEST_BINARY").unwrap_or_else(|| env!("CARGO_BIN_EXE_acalc").into());
    let mut app = App(Command::new(&exe)
        .env_remove("ACALC_RENDERER")
        .spawn()
        .unwrap_or_else(|err| panic!("Cannot launch {exe:?}: {err}")));
    let pid = app.0.id();
    let window = app.until("a visible Calculator window", 10, || desktop::find(pid));
    (app, window)
}

#[test]
#[cfg_attr(
    target_os = "linux",
    ignore = "run under scripts/with-linux-display.sh"
)]
fn default_renderer_shows_the_window_without_user_input() {
    let (app, window) = launch();
    app.close(&window);
}

#[test]
#[ignore = "requires a packaged acalc executable and an isolated desktop"]
fn release_gui_smoke() {
    assert!(
        std::env::var_os("ACALC_TEST_BINARY").is_some(),
        "Set ACALC_TEST_BINARY to the packaged release"
    );
    let (mut app, window) = launch();
    let initial = app.until("the standard keypad", 5, || {
        window.capture().filter(frame::painted)
    });
    save("standard", &initial);

    window.calculate();
    window.copy();
    app.until("Ctrl+C to copy 42", 5, || {
        (window.clipboard().as_deref() == Some("42")).then_some(())
    });
    let answer = app.until("a painted window after calculation", 5, || {
        window.capture().filter(frame::painted)
    });
    save("answer", &answer);

    window.programmer_mode();
    let programmer = app.until("the wider, fully painted programmer keypad", 5, || {
        window.capture().filter(|image| {
            image.width() > initial.width() * 3 / 2
                && image.height() > initial.height()
                && frame::painted(image)
        })
    });
    save("programmer", &programmer);
    window.copy();
    app.until("Programmer to reset to 0 after Alt+3", 5, || {
        (window.clipboard().as_deref() == Some("0")).then_some(())
    });
    app.close(&window);
}
