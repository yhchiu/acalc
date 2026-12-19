//! Read size preferences once, before either backend constructs a window.
#[cfg(any(windows, test))]
mod windows;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::start;

#[cfg(not(target_os = "linux"))]
pub fn start() -> impl FnOnce() -> crate::typography::Desktop {
    #[cfg(windows)]
    let sizes = windows::detect();
    #[cfg(not(windows))]
    let sizes = crate::typography::Desktop::resolve(None, None);
    move || sizes
}
