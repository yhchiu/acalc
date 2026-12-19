use crate::typography::{Desktop, Size};

// lfHeight < 0 measures the character. Positive heights include an
// unknown internal leading, so reject just that field.
fn resolve(
    modern: Option<impl FnOnce() -> Option<(i32, i32)>>,
    legacy: impl FnOnce() -> Option<(i32, i32, u32)>,
) -> Desktop {
    let (body, menu, dpi) = modern
        .and_then(|read| read())
        .map(|(g, m)| (g, m, 96))
        .or_else(legacy)
        .unwrap_or_default();
    let height = |v: i32| {
        (v < 0).then_some(Size::Physical {
            pixels: v.unsigned_abs() as f32,
            dpi: dpi as f32,
        })
    };
    Desktop::resolve(height(body), height(menu))
}

#[cfg(windows)]
pub fn detect() -> Desktop {
    resolve(native::for_dpi(), native::legacy)
}

#[cfg(windows)]
mod native {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use windows_sys::{
        core::w,
        Win32::{
            Graphics::Gdi::{GetDC, GetDeviceCaps, ReleaseDC, LOGPIXELSY},
            System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
            UI::WindowsAndMessaging::{
                SystemParametersInfoW, NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS,
            },
        },
    };

    fn metrics(query: impl FnOnce(u32, *mut c_void) -> i32) -> Option<(i32, i32)> {
        let mut data = NONCLIENTMETRICSW {
            cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        if query(data.cbSize, (&raw mut data).cast()) == 0 {
            return None;
        }
        Some((data.lfMessageFont.lfHeight, data.lfMenuFont.lfHeight))
    }

    pub fn for_dpi() -> Option<impl FnOnce() -> Option<(i32, i32)>> {
        type Query = unsafe extern "system" fn(u32, u32, *mut c_void, u32, u32) -> i32;
        // user32 is already linked. Resolving this optional export at runtime
        // keeps Windows 7 able to load the executable.
        let query = unsafe {
            let module = GetModuleHandleW(w!("user32.dll"));
            if module.is_null() {
                return None;
            }
            let proc = GetProcAddress(module, c"SystemParametersInfoForDpi".as_ptr().cast())?;
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Query>(proc)
        };
        Some(move || {
            metrics(|size, data| unsafe { query(SPI_GETNONCLIENTMETRICS, size, data, 0, 96) })
        })
    }

    pub fn legacy() -> Option<(i32, i32, u32)> {
        // Query and measure in the same thread DPI context before winit
        // negotiates per-monitor awareness. Never reuse the window's scale.
        let (g, m) = metrics(|size, data| unsafe {
            SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, size, data, 0)
        })?;
        let dpi = unsafe {
            let dc = GetDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let dpi = GetDeviceCaps(dc, LOGPIXELSY as i32);
            ReleaseDC(null_mut(), dc);
            dpi
        };
        Some((g, m, dpi.try_into().ok()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefer_96_dpi_and_validate_fields_independently() {
        for (g, m, general, menu) in [
            (-12, -16, 12., 16.),
            (14, -13, 14., 13.),
            (-16, 0, 16., 16.),
            (i32::MIN, 16, 14., 14.),
        ] {
            assert_eq!(
                resolve(Some(|| Some((g, m))), || panic!("unexpected fallback")),
                Desktop { general, menu }
            );
        }
    }

    #[test]
    fn missing_and_failed_exports_use_the_source_dpi() {
        for dpi in [96, 120, 144, 192] {
            let legacy = || Some((-(dpi as i32 / 8), -(dpi as i32 / 6), dpi));
            let expected = Desktop {
                general: 12.,
                menu: 16.,
            };
            assert_eq!(resolve(None::<fn() -> _>, legacy), expected);
            assert_eq!(resolve(Some(|| None), legacy), expected);
        }
        assert_eq!(
            resolve(Some(|| None), || None),
            Desktop::resolve(None, None)
        );
        assert_eq!(
            resolve(Some(|| None), || Some((-12, -16, 0))),
            Desktop::resolve(None, None)
        );
    }

    #[cfg(windows)]
    #[test]
    fn desktop_apis_return_nonclient_metrics() {
        let legacy = native::legacy().expect("SPI_GETNONCLIENTMETRICS");
        assert!(legacy.2 > 0);
        let modern = native::for_dpi().and_then(|read| read());
        eprintln!("Message and menu heights at system DPI {legacy:?} and 96 DPI {modern:?}");
        let sizes = detect();
        assert!(sizes.general > 0. && sizes.menu > 0.);
    }
}
