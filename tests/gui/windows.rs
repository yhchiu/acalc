use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::time::Duration;

use image::RgbImage;
use windows_sys::core::w;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    RedrawWindow, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    RDW_INVALIDATE, RDW_UPDATENOW, SRCCOPY,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_0, VK_1, VK_2, VK_3,
    VK_ADD, VK_C, VK_CONTROL, VK_F12, VK_F8, VK_F9, VK_HOME, VK_MENU, VK_OEM_PLUS, VK_RETURN,
    VK_TAB,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetClientRect, GetForegroundWindow, GetSystemMetrics, GetWindowLongW,
    GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW,
    SetForegroundWindow, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SM_CXSCREEN, SM_CYSCREEN,
    SWP_NOMOVE, SWP_NOSIZE, WM_CLOSE, WS_EX_TOOLWINDOW,
};

pub struct Window(HWND);

#[test]
#[ignore = "requires an isolated Windows desktop"]
fn capture_recovers_from_a_nonactivating_overlay() {
    use windows_sys::Win32::Graphics::Gdi::UpdateWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetWindowRect, SWP_NOACTIVATE, SWP_SHOWWINDOW,
        WS_EX_NOACTIVATE, WS_EX_TOPMOST, WS_POPUP,
    };

    struct Overlay(HWND);
    impl Drop for Overlay {
        fn drop(&mut self) {
            // SAFETY: This test thread created the control and owns it until drop.
            unsafe { DestroyWindow(self.0) };
        }
    }

    let profile = super::Profile::new("covered");
    let (mut app, window) = super::launch(&profile);
    app.until("the initial keypad", 5, || {
        window.capture().filter(super::keypad)
    });
    let mut rect = RECT::default();
    // SAFETY: The built-in static control needs no parent or application data.
    // Show it above the already focused calculator without activating it.
    let overlay = unsafe {
        assert_ne!(GetWindowRect(window.0, &mut rect), 0);
        let handle = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            w!("STATIC"),
            null(),
            WS_POPUP,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        assert!(!handle.is_null());
        let overlay = Overlay(handle);
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE;
        assert_ne!(SetWindowPos(handle, HWND_TOPMOST, 0, 0, 0, 0, flags), 0);
        UpdateWindow(handle);
        assert_eq!(GetForegroundWindow(), window.0);
        overlay
    };
    app.until("the uncovered keypad", 5, || {
        window.capture().filter(super::keypad)
    });
    drop(overlay);
    app.close(&window);
}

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

    pub fn title(&self) -> Option<String> {
        let mut text = [0u16; 256];
        // SAFETY: a writable UTF-16 buffer with room for the terminator.
        let len = unsafe { GetWindowTextW(self.0, text.as_mut_ptr(), text.len() as i32) };
        (len > 0).then(|| String::from_utf16_lossy(&text[..len as usize]))
    }

    pub fn capture(&self) -> Option<RgbImage> {
        let mut rect = RECT::default();
        // SAFETY: Copy the client area into a compatible bitmap. Deselect the
        // bitmap before reading it, and release all the GDI handles we own.
        unsafe {
            // A topmost window can cover the calculator without taking focus.
            // Raise it at capture time and refresh the visible client pixels.
            let flags = SWP_NOMOVE | SWP_NOSIZE;
            if SetWindowPos(self.0, HWND_TOPMOST, 0, 0, 0, 0, flags) == 0
                || !self.focus()
                || RedrawWindow(self.0, null(), null_mut(), RDW_INVALIDATE | RDW_UPDATENOW) == 0
            {
                return None;
            }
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

    pub fn start_sum(&self) {
        arboard::Clipboard::new().unwrap().clear().unwrap();
        for key in [VK_1, VK_2, VK_ADD] {
            self.press(&[key]);
        }
    }

    pub fn tab_and_enter(&self, counts: [usize; 3]) {
        for tabs in counts {
            for _ in 0..tabs {
                self.press(&[VK_TAB]);
            }
            self.press(&[VK_RETURN]);
        }
    }

    pub fn finish_sum(&self) {
        // On the runner's US layout VK_OEM_PLUS without Shift produces '='.
        for key in [VK_3, VK_0, VK_OEM_PLUS] {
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
    // Even a focused window can return pixels from the runner console.
    let image = find(pid)?.capture()?;
    if !super::keypad(&image) {
        eprintln!(
            "Skipping unrecognized Windows screenshot ({}x{}, painted={}, equals key={})",
            image.width(),
            image.height(),
            super::frame::painted(&image),
            super::frame::equals_key(&image)
        );
        return None;
    }
    Some(image)
}

#[test]
fn missing_calculator_has_no_desktop_screenshot() {
    // This test process does not own the calculator's top-level window.
    assert!(failure_image(std::process::id()).is_none());
}

#[test]
fn winit_event_target_is_not_the_calculator_window() {
    use egui_winit::winit::{event_loop::EventLoop, platform::windows::EventLoopBuilderExtWindows};

    // Reproduce startup after winit creates its event target but before the first frame.
    let _event_loop = EventLoop::builder()
        .with_any_thread(true)
        .with_dpi_aware(false)
        .build()
        .unwrap();
    assert!(find(std::process::id()).is_none());
}

pub fn find(pid: u32) -> Option<Window> {
    let mut window = null_mut();
    loop {
        let mut owner = 0;
        // SAFETY: Enumerate top-level windows by owner PID. The only output pointer
        // refers to the local process ID, and we never dereference a window handle.
        unsafe {
            window = FindWindowExW(null_mut(), window, null(), null());
            if window.is_null() {
                return None;
            }
            GetWindowThreadProcessId(window, &mut owner);
            // Winit marks its event target visible to receive WM_PAINT before
            // the calculator is shown. Skip this tool window in any Z order.
            if owner == pid
                && IsWindowVisible(window) != 0
                && IsIconic(window) == 0
                && GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0
            {
                return Some(Window(window));
            }
        }
    }
}
