//! Read UI preferences on demand without touching the numeric locale.

#[cfg(target_os = "linux")]
pub fn preferred() -> Vec<String> {
    linux_preference(|key| std::env::var_os(key))
        .into_iter()
        .collect()
}

#[cfg(any(test, target_os = "linux"))]
fn linux_preference(mut get: impl FnMut(&str) -> Option<std::ffi::OsString>) -> Option<String> {
    // A present but unsupported higher priority value (including C or
    // POSIX) masks lower priorities. So does a non-Unicode value.
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(&mut get)
        .find(|v| !v.is_empty())?
        .into_string()
        .ok()
}

#[cfg(windows)]
pub fn preferred() -> Vec<String> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let mut count = 0;
    let mut len = 0;
    // SAFETY: a null buffer requests the required UTF-16 length, including
    // the final two NULs. The second call receives that many writable units.
    unsafe {
        if GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            std::ptr::null_mut(),
            &mut len,
        ) == 0
            || len < 2
        {
            return Vec::new();
        }
        let mut buf = vec![0; len as usize];
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buf.as_mut_ptr(), &mut len)
            == 0
        {
            return Vec::new();
        }
        windows_names(&buf[..len as usize])
    }
}

#[cfg(any(test, windows))]
fn windows_names(buf: &[u16]) -> Vec<String> {
    buf.split(|&c| c == 0)
        .take_while(|s| !s.is_empty())
        .filter_map(|s| String::from_utf16(s).ok())
        .collect()
}

#[cfg(target_os = "macos")]
pub fn preferred() -> Vec<String> {
    use core_foundation::{array::CFArray, base::TCFType, string::CFString};
    use core_foundation_sys::locale::CFLocaleCopyPreferredLanguages;
    // SAFETY: Copy returns an owned array of CFString values in preference
    // order. The wrapper releases it once the strings have been copied.
    let languages = unsafe {
        let raw = CFLocaleCopyPreferredLanguages();
        if raw.is_null() {
            return Vec::new();
        }
        CFArray::<CFString>::wrap_under_create_rule(raw)
    };
    languages.iter().map(|value| value.to_string()).collect()
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn preferred() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Language, Locale};
    #[test]
    fn first_nonempty_linux_variable_is_authoritative() {
        for (all, messages, lang, expected) in [
            ("C", "ja", "ko", Locale::En),
            ("POSIX", "ja", "ko", Locale::En),
            ("fr", "ko", "zh_TW", Locale::En),
            ("zh_Hans_TW", "ja", "en", Locale::ZhCn),
            ("", "ja_JP.UTF-8", "ko", Locale::Ja),
            ("", "", "ko_KR", Locale::Ko),
            ("", "", "", Locale::En),
        ] {
            assert_eq!(
                Language::Auto.resolve(|| linux_preference(|key| Some(
                    match key {
                        "LC_ALL" => all,
                        "LC_MESSAGES" => messages,
                        "LANG" => lang,
                        _ => unreachable!(),
                    }
                    .into()
                ))),
                expected
            );
        }
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            assert!(linux_preference(|key| Some(if key == "LC_ALL" {
                std::ffi::OsString::from_vec(vec![255])
            } else {
                "ja".into()
            }))
            .is_none());
        }
    }

    #[test]
    fn invalid_entries_are_skipped_without_reordering() {
        let mut buf = vec![0xd800, 0];
        buf.extend("fr-FR\0zh-Hant-CN\0ko\0\0ja".encode_utf16());
        assert_eq!(windows_names(&buf), ["fr-FR", "zh-Hant-CN", "ko"]);
        assert_eq!(Language::Auto.resolve(|| windows_names(&buf)), Locale::ZhTw);
        assert_eq!(Language::Auto.resolve(|| windows_names(&[])), Locale::En);
        assert_eq!(Language::Manual(Locale::Ja).resolve(preferred), Locale::Ja);
    }
}
