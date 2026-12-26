//! Per-user preferences. No window geometry or calculation data is saved.

use crate::i18n::Language;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub const FONT_RANGE: std::ops::RangeInclusive<u16> = 80..=150;
pub const ZOOM_LEVELS: [u16; 5] = [100, 125, 150, 175, 200];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Appearance {
    pub monospace: bool,
    pub keys: u16,
    pub result: u16,
    pub zoom: u16,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            monospace: false,
            keys: 100,
            result: 100,
            zoom: 100,
        }
    }
}

pub(crate) fn config_root() -> Option<PathBuf> {
    let dir = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    #[cfg(windows)]
    let root = dir("APPDATA")?;
    #[cfg(target_os = "macos")]
    let root = dir("HOME")?.join("Library/Application Support");
    #[cfg(not(any(windows, target_os = "macos")))]
    let root = dir("XDG_CONFIG_HOME").or_else(|| dir("HOME").map(|p| p.join(".config")))?;
    Some(root)
}

pub fn config_path() -> Option<PathBuf> {
    Some(config_root()?.join("acalc").join("appearance.ini"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopySettings {
    pub on_click: bool,
    pub on_equals: bool,
}

impl Default for CopySettings {
    fn default() -> Self {
        Self {
            on_click: true,
            on_equals: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub appearance: Appearance,
    pub language: Language,
    pub copy: CopySettings,
    pub always_on_top: bool,
    pub key_sounds: bool,
}
impl Preferences {
    pub fn load() -> Self {
        config_path()
            .and_then(|p| Self::read(&p).ok())
            .unwrap_or_default()
    }

    pub(crate) fn read(path: &Path) -> io::Result<Self> {
        let mut text = String::new();
        File::open(path)?.take(1024).read_to_string(&mut text)?;
        let mut prefs = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match (key.trim(), value.parse::<u16>()) {
                ("language", _) => prefs.language = Language::parse(value),
                ("copy_on_click", _) => {
                    if let Ok(enabled) = value.parse() {
                        prefs.copy.on_click = enabled;
                    }
                }
                ("copy_on_equals", _) => {
                    if let Ok(enabled) = value.parse() {
                        prefs.copy.on_equals = enabled;
                    }
                }
                ("always_on_top", _) => {
                    if let Ok(enabled) = value.parse() {
                        prefs.always_on_top = enabled;
                    }
                }
                ("key_sounds", _) => {
                    if let Ok(enabled) = value.parse() {
                        prefs.key_sounds = enabled;
                    }
                }
                ("font", _) => prefs.appearance.monospace = value == "monospace",
                ("keys", Ok(n)) if FONT_RANGE.contains(&n) => prefs.appearance.keys = n,
                ("result", Ok(n)) if FONT_RANGE.contains(&n) => prefs.appearance.result = n,
                ("zoom", Ok(n)) if ZOOM_LEVELS.contains(&n) => prefs.appearance.zoom = n,
                _ => {}
            }
        }
        Ok(prefs)
    }

    pub fn save(&self, path: Option<&Path>) -> io::Result<()> {
        let path = path.ok_or_else(|| io::Error::other("No configuration directory"))?;
        self.write(path)
    }

    fn write(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let font = if self.appearance.monospace {
            "monospace"
        } else {
            "default"
        };
        // Keep the last complete file readable if a write fails or another
        // instance starts while preferences are being saved.
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = File::create_new(&tmp)?;
        let result = writeln!(
            file,
            "font={font}\nkeys={}\nresult={}\nzoom={}\nlanguage={}\ncopy_on_click={}\ncopy_on_equals={}\nalways_on_top={}\nkey_sounds={}",
            self.appearance.keys,
            self.appearance.result,
            self.appearance.zoom,
            self.language.code(),
            self.copy.on_click,
            self.copy.on_equals,
            self.always_on_top,
            self.key_sounds
        );
        drop(file);
        let result = result.and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_full_preferences_and_recovers_from_invalid_values() {
        let dir = std::env::temp_dir().join(format!("acalc-settings-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("acalc").join("appearance.ini");
        assert!(Preferences::read(&path).is_err());
        let mut prefs = Preferences {
            language: Language::Auto,
            always_on_top: false,
            key_sounds: false,
            copy: CopySettings {
                on_click: true,
                on_equals: false,
            },
            appearance: Appearance {
                monospace: true,
                keys: 80,
                result: 150,
                zoom: 100,
            },
        };
        assert!(prefs.save(None).is_err());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let old = "font=monospace\nkeys=80\nresult=150\nzoom=100\n";
        fs::write(&path, old).unwrap();
        assert_eq!(Preferences::read(&path).unwrap(), prefs);
        assert_eq!(fs::read_to_string(&path).unwrap(), old);
        assert!(prefs.save(Some(&path.join("denied"))).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), old);
        prefs.copy.on_click = false;
        prefs.copy.on_equals = true;
        prefs.always_on_top = true;
        prefs.key_sounds = true;
        for language in
            std::iter::once(Language::Auto).chain(crate::i18n::Locale::ALL.map(Language::Manual))
        {
            prefs.language = language;
            for zoom in ZOOM_LEVELS {
                prefs.appearance.zoom = zoom;
                prefs.write(&path).unwrap();
                assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 9);
                assert_eq!(Preferences::read(&path).unwrap(), prefs);
            }
        }
        fs::write(
            &path,
            "font=unknown\nkeys=79\nresult=151\nzoom=110\nbad line\nlanguage=zh\ncopy_on_click=invalid\ncopy_on_equals=invalid\nalways_on_top=invalid\nkey_sounds=invalid",
        )
        .unwrap();
        assert_eq!(Preferences::read(&path).unwrap(), Preferences::default());
        fs::write(&path, "keys = 115\nresult=invalid\nzoom=200\nignored=1").unwrap();
        assert_eq!(
            Preferences::read(&path).unwrap().appearance,
            Appearance {
                keys: 115,
                zoom: 200,
                ..Default::default()
            }
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
