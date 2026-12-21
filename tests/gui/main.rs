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
                    let thread = std::thread::current();
                    let case = thread.name().unwrap_or("gui").replace("::", "-");
                    save(&format!("failure-{case}"), &image);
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
            if Instant::now() >= deadline {
                let status = self.0.try_wait().unwrap();
                panic!("Timed out after {seconds}s waiting for {step}, process status {status:?} (None means running)");
            }
            if let Some(value) = result {
                return value;
            }
            let interval = if std::env::var_os("ACALC_MEASURE").is_some() {
                1
            } else {
                50
            };
            std::thread::sleep(Duration::from_millis(interval));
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

fn keypad(image: &RgbImage) -> bool {
    frame::painted(image) && frame::equals_key(image)
}

fn executable() -> std::ffi::OsString {
    std::env::var_os("ACALC_TEST_BINARY").unwrap_or_else(|| env!("CARGO_BIN_EXE_acalc").into())
}

fn launch(profile: &Profile) -> (App, desktop::Window) {
    launch_as(
        profile,
        "C",
        if cfg!(windows) {
            None
        } else {
            Some("Calculator")
        },
    )
}

const TITLES: [(&str, &str); 5] = [
    ("en", "Calculator"),
    ("zh-TW", "小算盤"),
    ("zh-CN", "计算器"),
    ("ja", "電卓"),
    ("ko", "계산기"),
];

fn launch_as(profile: &Profile, locale: &str, expected: Option<&str>) -> (App, desktop::Window) {
    let exe = executable();
    let mut cmd = Command::new(&exe);
    cmd.env("LC_ALL", locale);
    #[cfg(target_os = "linux")]
    cmd.env(
        "XDG_CURRENT_DESKTOP",
        if profile.0.join("kdeglobals").is_file() {
            "KDE"
        } else {
            ""
        },
    );
    let mut app = App(cmd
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
    let window = app.until("a visible window owned by the child", 10, || {
        desktop::find(pid)
    });
    let title = window.title().expect("missing native title");
    if let Some(expected) = expected {
        assert_eq!(title, expected);
    } else {
        assert!(
            TITLES.iter().any(|(_, name)| title == *name),
            "unexpected title {title}"
        );
    }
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
    let initial = app.until("the standard keypad", 5, || window.capture().filter(keypad));
    save("standard", &initial);

    window.calculate();
    window.copy();
    app.until("Ctrl+C to copy 42", 5, || {
        (window.clipboard().as_deref() == Some("42")).then_some(())
    });
    let answer = app.until("a painted window after calculation", 5, || {
        window.capture().filter(keypad)
    });
    save("answer", &answer);

    window.programmer_mode();
    let screen = window.screen();
    let programmer = app.until("the programmer keypad and both bit rows", 5, || {
        window.capture().filter(|image| {
            let grew = image.width() > initial.width() * 3 / 2 && image.height() > initial.height();
            let constrained = near_screen_limit(image, screen) && image.width() > initial.width();
            (grew || constrained) && keypad(image) && frame::bit_rows(image)
        })
    });
    save("programmer", &programmer);
    window.copy();
    app.until("Programmer to reset to 0 after Alt+3", 5, || {
        (window.clipboard().as_deref() == Some("0")).then_some(())
    });
    window.binary_minus_one();
    window.copy();
    let ones = "1".repeat(64);
    app.until("the complete Qword binary value after Home", 5, || {
        (window.clipboard().as_deref() == Some(ones.as_str())).then_some(())
    });
    let binary = app.until("painted binary display", 5, || {
        window.capture().filter(|image| {
            image.dimensions() == programmer.dimensions() && keypad(image) && frame::bit_rows(image)
        })
    });
    save("binary", &binary);
    app.close(&window);
}

// Reserve the same edge and title-bar allowances as the application, with
// room for the test desktop's DPI. A constrained window can be unchanged
// when both the requested and reset zoom exceed the available area.
fn near_screen_limit(image: &RgbImage, screen: (u32, u32)) -> bool {
    image.width() + 34 >= screen.0 || image.height() + 130 >= screen.1
}

#[test]
#[ignore = "requires a packaged acalc executable and an isolated desktop"]
fn release_appearance_survives_restart() {
    assert!(std::env::var_os("ACALC_TEST_BINARY").is_some());
    let profile = Profile::new("appearance");
    let dir = profile.0.join("acalc");
    fs::create_dir(&dir).unwrap();
    let path = dir.join("appearance.ini");
    let original = "font=monospace\nkeys=150\nresult=150\nzoom=125\n";
    fs::write(&path, original).unwrap();

    let (mut app, window) = launch(&profile);
    let enlarged = app.until("the enlarged keypad", 5, || window.capture().filter(keypad));
    save("enlarged", &enlarged);
    let screen = window.screen();
    assert!(enlarged.width() <= screen.0 && enlarged.height() <= screen.1);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    let limited = near_screen_limit(&enlarged, screen);
    if std::env::var_os("ACALC_TEST_SMALL_SCREEN").is_some() {
        assert!(limited);
        window.calculate();
        window.copy();
        app.until("42 with temporary zoom", 5, || {
            (window.clipboard().as_deref() == Some("42")).then_some(())
        });
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
    window.reset_zoom();
    let reset = app.until("Ctrl+0 to restore the original zoom", 5, || {
        window.capture().filter(|image| {
            let saved = fs::read_to_string(&path).is_ok_and(|s| s.lines().any(|l| l == "zoom=100"));
            let ratio = (image.width() * 5).abs_diff(enlarged.width() * 4) <= 10;
            let constrained =
                image.width() * 5 / 4 + 34 >= screen.0 || image.height() * 5 / 4 + 130 >= screen.1;
            let fitted = limited
                && constrained
                && image.width() <= enlarged.width() + 2
                && image.height() <= enlarged.height() + 2
                && image.width() * 5 + 10 >= enlarged.width() * 4;
            saved && (ratio || fitted) && keypad(image)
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
                && keypad(image)
        })
    });
    save("restarted", &restored);
    app.close(&window);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a packaged release and isolated display"]
fn release_picks_up_desktop_sizes_only_on_restart() {
    assert!(std::env::var_os("ACALC_TEST_BINARY").is_some());
    if std::env::var_os("ACALC_TEST_SMALL_SCREEN").is_some() {
        return;
    }
    let profile = Profile::new("desktop");
    let write = |body, menu| {
        fs::write(
            profile.0.join("kdeglobals"),
            format!("[General]\nfont=Test,-1,{body},5,50\nmenuFont=Test,-1,{menu},5,50\n"),
        )
        .unwrap()
    };
    let start = || {
        let (mut app, window) = launch(&profile);
        let image = app.until("a keypad with desktop settings", 5, || {
            window.capture().filter(keypad)
        });
        (app, window, image)
    };
    write(12, 12);
    let (app, window, small) = start();
    write(12, 18);
    window.calculate();
    assert_eq!(small.dimensions(), window.capture().unwrap().dimensions());
    app.close(&window);
    let (app, window, menu) = start();
    assert!(menu.height() > small.height());
    assert_eq!(menu.width(), small.width());
    app.close(&window);
    write(16, 18);
    let (app, window, larger) = start();
    assert!(larger.height() > menu.height());
    app.close(&window);
    assert!(!profile.0.join("acalc/appearance.ini").exists());
}

/// Opt in on an isolated X11 desktop. Report time to capture the first
/// frame that passes the keypad check, excluding the check itself.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires Xvfb and a packaged release"]
fn release_metrics() {
    if std::env::var_os("ACALC_MEASURE").is_none() {
        return;
    }
    assert!(
        std::env::var_os("ACALC_TEST_BINARY").is_some(),
        "Set ACALC_TEST_BINARY to the packaged release"
    );
    let profile = Profile::new("metrics");
    for sample in 0..=7 {
        let start = Instant::now();
        let (mut app, window) = launch(&profile);
        let elapsed = app.until("painted keypad", 5, || {
            let image = window.capture()?;
            let elapsed = start.elapsed();
            keypad(&image).then_some(elapsed)
        });
        std::thread::sleep(Duration::from_secs(1));
        let status = fs::read_to_string(format!("/proc/{}/status", app.0.id())).unwrap();
        let rss = status
            .lines()
            .find(|line| line.starts_with("VmRSS:"))
            .unwrap();
        eprintln!(
            "sample={sample} ms={:.2} {rss}",
            elapsed.as_secs_f64() * 1000.
        );
        app.close(&window);
    }
}
