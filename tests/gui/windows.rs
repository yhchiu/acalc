use std::ptr::{null, null_mut};

use windows_sys::core::w;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
};

pub struct Window(HWND);

impl Window {
    pub fn close(&self) {
        // SAFETY: WM_CLOSE takes no pointer arguments.
        assert_ne!(unsafe { PostMessageW(self.0, WM_CLOSE, 0, 0) }, 0);
    }
}

pub fn find(pid: u32) -> Option<Window> {
    let mut window = null_mut();
    loop {
        let mut owner = 0;
        // SAFETY: Enumerate top-level windows by title. The only output pointer
        // refers to the local process ID, and we never dereference a window handle.
        unsafe {
            window = FindWindowExW(null_mut(), window, null(), w!("Calculator"));
            if window.is_null() {
                return None;
            }
            GetWindowThreadProcessId(window, &mut owner);
            if owner == pid && IsWindowVisible(window) != 0 {
                return Some(Window(window));
            }
        }
    }
}
