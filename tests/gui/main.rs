#![cfg(any(windows, target_os = "linux"))]

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod desktop;
#[cfg(windows)]
#[path = "windows.rs"]
mod desktop;
mod frame;

use std::fs;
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

// Do not read or change the desktop user's appearance preferences.
struct Profile(PathBuf);

impl Profile {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("acalc-{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn launch(profile: &Profile) -> (App, desktop::Window) {
    let exe =
        std::env::var_os("ACALC_TEST_BINARY").unwrap_or_else(|| env!("CARGO_BIN_EXE_acalc").into());
    let mut app = App(Command::new(&exe)
        .env_remove("ACALC_RENDERER")
        .env(
            if cfg!(windows) {
                "APPDATA"
            } else {
                "XDG_CONFIG_HOME"
            },
            &profile.0,
        )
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
    let profile = Profile::new("startup");
    let (app, window) = launch(&profile);
    app.close(&window);
}

#[test]
#[ignore = "requires a packaged acalc executable and an isolated desktop"]
fn release_gui_smoke() {
    assert!(
        std::env::var_os("ACALC_TEST_BINARY").is_some(),
        "Set ACALC_TEST_BINARY to the packaged release"
    );
    let profile = Profile::new("smoke");
    let (mut app, window) = launch(&profile);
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

#[test]
#[ignore = "requires a packaged acalc executable and an isolated desktop"]
fn release_appearance_survives_restart() {
    assert!(std::env::var_os("ACALC_TEST_BINARY").is_some());
    let profile = Profile::new("appearance");
    let dir = profile.0.join("acalc");
    fs::create_dir(&dir).unwrap();
    let path = dir.join("appearance.ini");
    fs::write(&path, "font=monospace\nkeys=150\nresult=150\nzoom=125\n").unwrap();

    let (mut app, window) = launch(&profile);
    let enlarged = app.until("the enlarged keypad", 5, || {
        window.capture().filter(frame::painted)
    });
    save("enlarged", &enlarged);
    window.reset_zoom();
    let reset = app.until("Ctrl+0 to restore the original zoom", 5, || {
        window.capture().filter(|image| {
            (image.width() * 5).abs_diff(enlarged.width() * 4) <= 10 && frame::painted(image)
        })
    });
    save("reset-zoom", &reset);
    app.close(&window);
    let contents = fs::read_to_string(path).unwrap();
    for setting in ["font=monospace", "keys=150", "result=150", "zoom=100"] {
        assert!(
            contents.lines().any(|line| line == setting),
            "Missing {setting}"
        );
    }

    let (mut app, window) = launch(&profile);
    let restored = app.until("saved size after restart", 5, || {
        window.capture().filter(|image| {
            image.width().abs_diff(reset.width()) <= 2
                && image.height().abs_diff(reset.height()) <= 2
                && frame::painted(image)
        })
    });
    save("restarted", &restored);
    app.close(&window);
}
