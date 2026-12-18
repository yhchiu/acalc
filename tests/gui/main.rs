#![cfg(any(windows, target_os = "linux"))]

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod desktop;
#[cfg(windows)]
#[path = "windows.rs"]
mod desktop;

use std::process::{Child, Command};
use std::time::{Duration, Instant};

struct App(Child);

impl Drop for App {
    fn drop(&mut self) {
        // Reap only the child we started, including on a failed assertion.
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

impl App {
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
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut app = App(Command::new(&exe)
        .env_remove("ACALC_RENDERER")
        .spawn()
        .unwrap_or_else(|err| panic!("Cannot launch {exe:?}: {err}")));
    loop {
        if let Some(status) = app.0.try_wait().unwrap() {
            panic!("Calculator exited during startup: {status}");
        }
        let window = desktop::find(app.0.id());
        assert!(
            Instant::now() < deadline,
            "Calculator did not show its window within 10 seconds"
        );
        if let Some(window) = window {
            return (app, window);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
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
