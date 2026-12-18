#![cfg(windows)]

use std::process::Command;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::core::w;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowThreadProcessId, IsWindowVisible,
};

fn calculator_is_visible(pid: u32) -> bool {
    let mut window = null_mut();
    loop {
        let mut owner = 0;
        // SAFETY: Enumerate top-level windows by title. The only output pointer
        // refers to the local process ID, and we never dereference a window handle.
        unsafe {
            window = FindWindowExW(null_mut(), window, null(), w!("Calculator"));
            if window.is_null() {
                return false;
            }
            GetWindowThreadProcessId(window, &mut owner);
            if owner == pid && IsWindowVisible(window) != 0 {
                return true;
            }
        }
    }
}

#[test]
fn default_renderer_shows_the_window_without_user_input() {
    let mut app = Command::new(env!("CARGO_BIN_EXE_acalc"))
        .env_remove("ACALC_RENDERER")
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let visible = loop {
        if let Some(status) = app.try_wait().unwrap() {
            panic!("Calculator exited during startup: {status}");
        }
        if calculator_is_visible(app.id()) {
            break true;
        }
        if Instant::now() >= deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    app.kill().unwrap();
    app.wait().unwrap();
    assert!(
        visible,
        "Calculator did not show its window within 10 seconds"
    );
}
