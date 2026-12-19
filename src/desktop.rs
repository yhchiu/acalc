//! Read size preferences once, before either backend constructs a window.
#[cfg(any(windows, test))]
mod windows;

#[cfg(windows)]
pub use windows::detect;

#[cfg(not(windows))]
pub fn detect() -> crate::typography::Desktop {
    crate::typography::Desktop::resolve(None, None)
}
