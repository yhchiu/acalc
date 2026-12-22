//! Desktop preferences and native window capabilities.
#[cfg(any(windows, test))]
mod windows;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::start;

#[cfg(target_os = "linux")]
pub fn supports_always_on_top(
    display: &impl egui_winit::winit::raw_window_handle::HasDisplayHandle,
) -> bool {
    use egui_winit::winit::raw_window_handle::RawDisplayHandle;
    // winit ignores window levels on native Wayland. XWayland uses X11.
    matches!(
        display.display_handle().map(|handle| handle.as_raw()),
        Ok(RawDisplayHandle::Xlib(_) | RawDisplayHandle::Xcb(_))
    )
}

#[cfg(not(target_os = "linux"))]
pub fn supports_always_on_top<T>(_: &T) -> bool {
    true
}

#[cfg(not(target_os = "linux"))]
pub fn start() -> impl FnOnce() -> crate::typography::Desktop {
    #[cfg(windows)]
    let sizes = windows::detect();
    #[cfg(not(windows))]
    let sizes = crate::typography::Desktop::resolve(None, None);
    move || sizes
}
