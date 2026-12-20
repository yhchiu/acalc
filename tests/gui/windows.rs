use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::time::Duration;

use image::RgbImage;
use windows_sys::core::w;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_0, VK_1, VK_2, VK_3,
    VK_ADD, VK_C, VK_CONTROL, VK_F12, VK_F8, VK_F9, VK_HOME, VK_MENU, VK_OEM_PLUS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetClientRect, GetForegroundWindow, GetSystemMetrics, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, PostMessageW, SetForegroundWindow, SetWindowPos, HWND_TOPMOST,
    SM_CXSCREEN, SM_CYSCREEN, SWP_NOMOVE, SWP_NOSIZE, WM_CLOSE,
};

pub struct Window(HWND);

#[test]
fn explorer_can_extract_both_icon_sizes_from_the_executable() {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ExtractIconExW;
    use windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon;

    let path: Vec<u16> = super::executable().encode_wide().chain([0]).collect();
    let mut large = null_mut();
    let mut small = null_mut();
    // SAFETY: The path is null terminated and both output slots remain
    // valid during the call. Each returned icon belongs to the caller.
    unsafe {
        ExtractIconExW(path.as_ptr(), 0, &mut large, &mut small, 1);
        for icon in [large, small] {
            if !icon.is_null() {
                DestroyIcon(icon);
            }
        }
    }
    assert!(!large.is_null(), "missing large executable icon");
    assert!(!small.is_null(), "missing small executable icon");
}

impl Window {
    pub fn close(&self) {
        // SAFETY: WM_CLOSE takes no pointer arguments.
        assert_ne!(unsafe { PostMessageW(self.0, WM_CLOSE, 0, 0) }, 0);
    }

    pub fn capture(&self) -> Option<RgbImage> {
        // BitBlt reads visible pixels. A runner console can cover the first
        // frame before the test sends any input. Wait for our own window.
        if !self.focus() {
            return None;
        }
        let mut rect = RECT::default();
        // SAFETY: Copy the client area into a compatible bitmap. Deselect the
        // bitmap before reading it, and release all the GDI handles we own.
        unsafe {
            if GetClientRect(self.0, &mut rect) == 0 || rect.right <= 0 || rect.bottom <= 0 {
                return None;
            }
            let (w, h) = (rect.right, rect.bottom);
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bytes = vec![0u8; w as usize * h as usize * 4];
            let source = GetDC(self.0);
            if source.is_null() {
                return None;
            }
            let copy = CreateCompatibleDC(source);
            let bitmap = CreateCompatibleBitmap(source, w, h);
            let mut rows = 0;
            if !copy.is_null() && !bitmap.is_null() {
                let previous = SelectObject(copy, bitmap);
                let copied = BitBlt(copy, 0, 0, w, h, source, 0, 0, SRCCOPY);
                SelectObject(copy, previous);
                if copied != 0 {
                    rows = GetDIBits(
                        copy,
                        bitmap,
                        0,
                        h as u32,
                        bytes.as_mut_ptr().cast(),
                        &mut info,
                        DIB_RGB_COLORS,
                    );
                }
            }
            DeleteObject(bitmap);
            DeleteDC(copy);
            ReleaseDC(self.0, source);
            (rows == h && GetForegroundWindow() == self.0)
                .then(|| super::frame::from_bgrx(w as u32, h as u32, &bytes))
        }
    }

    fn press(&self, keys: &[u16]) {
        let events: Vec<_> = keys
            .iter()
            .map(|key| (key, 0))
            .chain(keys.iter().rev().map(|key| (key, KEYEVENTF_KEYUP)))
            .map(|(&key, flags)| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: key,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            })
            .collect();
        assert!(self.focus(), "Calculator lost focus");
        // SAFETY: Send only to the focused test window, with a live array of INPUTs.
        unsafe {
            assert_eq!(
                SendInput(
                    events.len() as u32,
                    events.as_ptr(),
                    size_of::<INPUT>() as i32
                ),
                events.len() as u32
            );
        }
        std::thread::sleep(Duration::from_millis(80));
    }

    fn focus(&self) -> bool {
        // SAFETY: This uses the top-level window found for our child.
        unsafe {
            if GetForegroundWindow() != self.0 {
                SetForegroundWindow(self.0);
            }
            GetForegroundWindow() == self.0
        }
    }

    pub fn screen(&self) -> (u32, u32) {
        // SAFETY: both metrics are value queries on the primary display.
        unsafe {
            (
                GetSystemMetrics(SM_CXSCREEN) as u32,
                GetSystemMetrics(SM_CYSCREEN) as u32,
            )
        }
    }

    pub fn binary_minus_one(&self) {
        for key in [VK_F12, VK_1, VK_F9, VK_F8, VK_HOME] {
            self.press(&[key]);
        }
    }

    pub fn reset_zoom(&self) {
        self.press(&[VK_CONTROL, VK_0]);
    }

    pub fn calculate(&self) {
        arboard::Clipboard::new().unwrap().clear().unwrap();
        // On the runner's US layout VK_OEM_PLUS without Shift produces '='.
        for key in [VK_1, VK_2, VK_ADD, VK_3, VK_0, VK_OEM_PLUS] {
            self.press(&[key]);
        }
    }

    pub fn copy(&self) {
        self.press(&[VK_CONTROL, VK_C]);
    }

    pub fn clipboard(&self) -> Option<String> {
        arboard::Clipboard::new().ok()?.get_text().ok()
    }

    pub fn programmer_mode(&self) {
        self.press(&[VK_MENU, VK_3]);
    }
}

pub fn failure_image(pid: u32) -> Option<RgbImage> {
    // Never upload the runner desktop when the calculator cannot be found.
    find(pid)?.capture()
}

#[test]
fn missing_calculator_has_no_desktop_screenshot() {
    // This test process does not own the calculator's top-level window.
    assert!(failure_image(std::process::id()).is_none());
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
            if owner == pid && IsWindowVisible(window) != 0 && IsIconic(window) == 0 {
                // Keep only the test child above other windows for its lifetime.
                if SetWindowPos(window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) != 0 {
                    return Some(Window(window));
                }
                return None;
            }
        }
    }
}
