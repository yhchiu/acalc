//! Optional desktop hints. Never launch a helper or poll after startup.
mod gsettings;
mod xsettings;

use crate::typography::{Desktop, Size};
use std::{env, fs::File, io::Read, path::Path, sync::mpsc, thread, time::Duration};

const LIMIT: usize = 64 * 1024;
type Sizes = (Option<Size>, Option<Size>);

// Let the CPU backend open its own display first. This avoids resetting
// a server that loses the last client after a short XSETTINGS query.
pub fn start() -> impl FnOnce() -> Desktop {
    detect
}

fn detect() -> Desktop {
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let x11 = env::var_os("DISPLAY").is_some()
        && env::var_os("WAYLAND_DISPLAY").is_none()
        && env::var_os("WAYLAND_SOCKET").is_none()
        && env::var("XDG_SESSION_TYPE").as_deref() != Ok("wayland");
    let source = desktop
        .split(':')
        .find_map(|name| match name.to_ascii_lowercase().as_str() {
            "gnome" => Some(Source::Gnome),
            "kde" | "plasma" => Some(Source::Kde),
            _ => None,
        });
    if source.is_none() && !x11 {
        return Desktop::resolve(None, None);
    }
    bounded(move || {
        choose(
            source,
            x11,
            gsettings::read,
            || {
                crate::appearance::config_root()
                    .map(|root| kde(&root))
                    .unwrap_or_default()
            },
            xsettings::read,
        )
    })
    .unwrap_or_else(|| Desktop::resolve(None, None))
}

// A stale display socket, network home or service must not block startup.
fn bounded(read: impl FnOnce() -> Desktop + Send + 'static) -> Option<Desktop> {
    let deadline = std::time::Instant::now() + Duration::from_millis(20);
    let (send, recv) = mpsc::sync_channel(1);
    let _ = thread::Builder::new()
        .name("desktop-size".into())
        .spawn(move || {
            let _ = send.send(read());
        });
    recv.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
        .ok()
}

#[derive(Clone, Copy)]
enum Source {
    Gnome,
    Kde,
}

fn choose(
    source: Option<Source>,
    x11: bool,
    gnome: impl FnOnce() -> Option<Size>,
    kde: impl FnOnce() -> Sizes,
    xsettings: impl FnOnce() -> Option<Size>,
) -> Desktop {
    let (mut body, menu) = match source {
        Some(Source::Gnome) => (gnome(), None),
        Some(Source::Kde) => kde(),
        None => (None, None),
    };
    if x11 && body.and_then(|s| s.logical(None)).is_none() {
        body = xsettings();
    }
    Desktop::resolve(body, menu)
}

// Pango sizes are points unless explicitly suffixed with px. Only the
// final component is a size, family names may contain spaces and digits.
fn pango(name: &str, scale: Option<f32>) -> Option<Size> {
    if name.len() > 1024 {
        return None;
    }
    let (family, number) = name.trim().rsplit_once(char::is_whitespace)?;
    if family.trim().is_empty() {
        return None;
    }
    let size = if let Some(px) = number.strip_suffix("px") {
        Size::Logical(px.parse().ok()?)
    } else {
        Size::Points(number.strip_suffix("pt").unwrap_or(number).parse().ok()?)
    };
    let extra = scale.filter(|s| s.is_finite() && *s > 0.);
    size.logical(extra).map(Size::Logical)
}

fn qt(value: &str) -> Option<Size> {
    let mut fields = value.split(',').map(str::trim);
    if fields.next()?.is_empty() {
        return None;
    }
    let pt = fields.next()?.parse::<f32>().ok()?;
    let pixels = fields.next()?.parse::<i32>().ok()?;
    match (pt, pixels) {
        (p, -1) if p > 0. => Some(Size::Points(p)),
        (-1., px) if px > 0 => Some(Size::Logical(px as f32)),
        _ => None,
    }
}

fn kde(root: &Path) -> Sizes {
    let Ok(file) = File::open(root.join("kdeglobals")) else {
        return (None, None);
    };
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= LIMIT as u64)
    {
        return (None, None);
    }
    let mut input = String::new();
    if file
        .take(LIMIT as u64 + 1)
        .read_to_string(&mut input)
        .is_err()
        || input.len() > LIMIT
    {
        return (None, None);
    }
    let (mut general, mut menu) = (None, None);
    let mut section = false;
    for line in input.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line == "[General]";
            continue;
        }
        if section {
            if let Some((key, value)) = line.split_once('=') {
                match key.trim() {
                    "font" => general = qt(value),
                    "menuFont" => menu = qt(value),
                    _ => {}
                }
            }
        }
    }
    (general, menu)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, process::Command};
    use Size::*;

    #[test]
    fn pango_and_qt_units() {
        for (text, factor, expected) in [
            ("Test Family 2 Regular 10.5", None, 14.),
            ("Test 12px", Some(1.25), 15.),
            ("Test 9pt", Some(1.25), 15.),
            ("Test 12px", Some(f32::NAN), 12.),
        ] {
            assert_eq!(
                pango(text, factor).and_then(|v| v.logical(None)),
                Some(expected)
            );
        }
        for text in [
            "",
            "14",
            "Family 12em",
            "Family -1px",
            "Family NaN",
            "Family inf",
        ] {
            assert!(pango(text, None).is_none());
        }
        for text in ["Family,10.5,-1,5,50", "Family,-1,14,5,50"] {
            assert_eq!(qt(text).and_then(|v| v.logical(None)), Some(14.));
        }
        for text in ["Family,10,12", "Family", "Test,-1,-1", "Test,-1,0"] {
            assert!(qt(text).is_none());
        }
    }

    #[test]
    fn isolated_kde_settings_and_source_priority() {
        let root = env::temp_dir().join(format!("acalc-kde-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("kdeglobals");
        fs::write(&path,"[General]\nfont=Test Family 2,9,-1,5,50\nmenuFont=Test,-1,16,5,50\n[Other]\nfont=Other,22,-1").unwrap();
        let gnome = || Some(Logical(15.));
        let plasma = || kde(&root);
        let no_x = || panic!("unexpected X11 read");
        assert_eq!(
            choose(Some(Source::Kde), true, gnome, plasma, no_x),
            Desktop {
                general: 12.,
                menu: 16.
            }
        );
        assert_eq!(
            choose(Some(Source::Gnome), true, gnome, plasma, no_x),
            Desktop {
                general: 15.,
                menu: 15.
            }
        );
        assert_eq!(
            choose(None, false, gnome, plasma, no_x),
            Desktop {
                general: 14.,
                menu: 14.
            }
        );
        fs::write(&path, "[General]\nfont=invalid\nmenuFont=Test,-1,13").unwrap();
        assert_eq!(
            choose(Some(Source::Kde), false, gnome, plasma, no_x),
            Desktop {
                general: 14.,
                menu: 13.
            }
        );
        assert_eq!(
            choose(Some(Source::Kde), true, gnome, plasma, || Some(Logical(
                16.
            ))),
            Desktop {
                general: 16.,
                menu: 13.
            }
        );
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn an_unresponsive_source_cannot_block_startup() {
        let (send, recv) = mpsc::channel();
        let result = bounded(move || {
            let _ = recv.recv_timeout(Duration::from_secs(2));
            Desktop {
                general: 20.,
                menu: 20.,
            }
        });
        let _ = send.send(());
        assert_eq!(result, None);
    }

    #[test]
    fn gnome_memory_backend() {
        // GIO caches its default schema source. Give the fixture a fresh
        // process instead of changing environment variables across tests.
        if env::var_os("ACALC_TEST_GSETTINGS_CHILD").is_some() {
            assert_eq!(gsettings::read().and_then(|s| s.logical(None)), Some(15.));
            assert_eq!(
                detect(),
                Desktop {
                    general: 15.,
                    menu: 15.
                }
            );
            return;
        }
        let root = env::temp_dir().join(format!("acalc-gnome-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::write(
            root.join("test.gschema.xml"),
            r#"<schemalist>
          <schema id="org.gnome.desktop.interface" path="/org/gnome/desktop/interface/">
            <key name="font-name" type="s"><default>'Test Family 2 12px'</default></key>
            <key name="text-scaling-factor" type="d"><default>1.25</default></key>
          </schema>
        </schemalist>"#,
        )
        .unwrap();
        let result = Command::new("glib-compile-schemas")
            .arg("--strict")
            .arg(&root)
            .status();
        let ok = match result {
            Ok(status) => {
                status.success()
                    && Command::new(env::current_exe().unwrap())
                        .args(["--exact", "desktop::linux::tests::gnome_memory_backend"])
                        .env("ACALC_TEST_GSETTINGS_CHILD", "1")
                        .env("GSETTINGS_BACKEND", "memory")
                        .env("XDG_CURRENT_DESKTOP", "example:GNOME")
                        .env("GSETTINGS_SCHEMA_DIR", &root)
                        .env("WAYLAND_DISPLAY", "test-wayland")
                        .status()
                        .unwrap()
                        .success()
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                eprintln!("Skipping GIO fixture without glib-compile-schemas");
                true
            }
            Err(e) => panic!("{e}"),
        };
        fs::remove_dir_all(root).unwrap();
        assert!(ok);
    }
}
