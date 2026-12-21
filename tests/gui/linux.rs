use std::process::{Command, Output};

use image::RgbImage;
use serde_json::Value;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt, EventMask, ImageFormat};
use xkeysym::key;

pub enum Window {
    X11(u32),
    Wayland(u32),
}

fn command(program: &str, args: &[&str]) -> Output {
    Command::new("timeout")
        .args(["2s", program])
        .args(args)
        .output()
        .unwrap()
}

fn run(program: &str, args: &[&str]) -> Vec<u8> {
    let out = command(program, args);
    assert!(
        out.status.success(),
        "{program} {args:?} failed ({}): {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

fn sway_window(tree: &Value, pid: u32) -> Option<&Value> {
    if tree["pid"] == pid && tree["shell"] == "xdg_shell" && tree["visible"] == true {
        return Some(tree);
    }
    ["nodes", "floating_nodes"]
        .into_iter()
        .filter_map(|key| tree[key].as_array())
        .flatten()
        .find_map(|child| sway_window(child, pid))
}

fn sway_tree() -> Value {
    serde_json::from_slice(&run("swaymsg", &["-rt", "get_tree"])).unwrap()
}

#[test]
fn only_accepts_the_childs_visible_native_wayland_window() {
    let mut tree = serde_json::json!({
        "nodes": [{"floating_nodes": [{
            "name": "Calculator", "pid": 123, "visible": true, "shell": "xdg_shell"
        }]}]
    });
    assert!(sway_window(&tree, 123).is_some());
    assert!(sway_window(&tree, 456).is_none());
    tree["nodes"][0]["floating_nodes"][0]["name"] = "電卓".into();
    assert!(sway_window(&tree, 123).is_some());
    tree["nodes"][0]["floating_nodes"][0]["shell"] = "xwayland".into();
    assert!(sway_window(&tree, 123).is_none());
    tree["nodes"][0]["floating_nodes"][0]["shell"] = "xdg_shell".into();
    tree["nodes"][0]["floating_nodes"][0]["visible"] = false.into();
    assert!(sway_window(&tree, 123).is_none());
}

pub fn find(pid: u32) -> Option<Window> {
    match std::env::var("ACALC_TEST_DESKTOP").as_deref() {
        Ok("x11") => {
            let search = command(
                "xdotool",
                &[
                    "search",
                    "--all",
                    "--onlyvisible",
                    "--pid",
                    &pid.to_string(),
                ],
            );
            String::from_utf8(search.stdout)
                .unwrap()
                .lines()
                .next()
                .map(|id| Window::X11(id.parse().unwrap()))
        }
        Ok("wayland") => sway_window(&sway_tree(), pid).map(|_| Window::Wayland(pid)),
        _ => panic!("Run GUI tests under scripts/with-linux-display.sh x11 or wayland"),
    }
}

fn x11_image(window: Option<u32>) -> Option<RgbImage> {
    let (conn, screen) = x11rb::connect(None).ok()?;
    let id = window.unwrap_or(conn.setup().roots[screen].root);
    let geometry = conn.get_geometry(id).ok()?.reply().ok()?;
    let (w, h) = (geometry.width, geometry.height);
    let pixels = conn
        .get_image(ImageFormat::Z_PIXMAP, id, 0, 0, w, h, u32::MAX)
        .ok()?
        .reply()
        .ok()?;
    Some(super::frame::from_bgrx(w.into(), h.into(), &pixels.data))
}

// Newer XKB maps repeat F-key symbols at several levels. Looking up the
// name in xdotool can synthesize Alt+Fn. Send the unmodified keycode instead.
fn x11_function_keys() -> [String; 3] {
    let (conn, _) = x11rb::connect(None).unwrap();
    let first = conn.setup().min_keycode;
    let count = conn.setup().max_keycode - first + 1;
    let map = conn
        .get_keyboard_mapping(first, count)
        .unwrap()
        .reply()
        .unwrap();
    [key::F12, key::F9, key::F8].map(|symbol| {
        let offset = map
            .keysyms
            .chunks_exact(map.keysyms_per_keycode.into())
            .position(|levels| levels[0] == symbol)
            .unwrap_or_else(|| panic!("No unmodified X11 key for keysym {symbol:#x}"));
        (usize::from(first) + offset).to_string()
    })
}

pub fn failure_image(pid: u32) -> Option<RgbImage> {
    // The wrapper creates a private display, even if the app failed to map.
    if let Some(image) = find(pid).and_then(|window| window.capture()) {
        return Some(image);
    }
    if std::env::var("ACALC_TEST_DESKTOP").unwrap() == "x11" {
        x11_image(None)
    } else {
        image::load_from_memory(&run("grim", &["-"]))
            .ok()
            .map(|i| i.into_rgb8())
    }
}

impl Window {
    pub fn title(&self) -> Option<String> {
        match *self {
            Self::X11(id) => {
                let (conn, _) = x11rb::connect(None).ok()?;
                let atom = conn
                    .intern_atom(false, b"_NET_WM_NAME")
                    .ok()?
                    .reply()
                    .ok()?
                    .atom;
                let prop = conn
                    .get_property(
                        false,
                        id,
                        atom,
                        x11rb::protocol::xproto::AtomEnum::ANY,
                        0,
                        256,
                    )
                    .ok()?
                    .reply()
                    .ok()?;
                String::from_utf8(prop.value).ok()
            }
            Self::Wayland(pid) => Some(sway_window(&sway_tree(), pid)?["name"].as_str()?.into()),
        }
    }

    pub fn capture(&self) -> Option<RgbImage> {
        match *self {
            Self::X11(id) => x11_image(Some(id)),
            Self::Wayland(pid) => {
                let tree = sway_tree();
                let rect = &sway_window(&tree, pid)?["rect"];
                let area = format!(
                    "{},{} {}x{}",
                    rect["x"], rect["y"], rect["width"], rect["height"]
                );
                let png = run("grim", &["-g", &area, "-"]);
                Some(image::load_from_memory(&png).unwrap().into_rgb8())
            }
        }
    }

    pub fn screen(&self) -> (u32, u32) {
        match self {
            Self::X11(_) => {
                let (conn, screen) = x11rb::connect(None).unwrap();
                let root = &conn.setup().roots[screen];
                (root.width_in_pixels.into(), root.height_in_pixels.into())
            }
            Self::Wayland(_) => {
                let rect = &sway_tree()["rect"];
                (
                    rect["width"].as_u64().unwrap() as u32,
                    rect["height"].as_u64().unwrap() as u32,
                )
            }
        }
    }

    pub fn binary_minus_one(&self) {
        match self {
            Self::X11(_) => {
                let [qword, negate, binary] = x11_function_keys();
                run(
                    "xdotool",
                    &[
                        "key", "--delay", "80", &qword, "1", &negate, &binary, "Home",
                    ],
                )
            }
            Self::Wayland(_) => run(
                "wtype",
                &[
                    "-d", "80", "-k", "F12", "-k", "1", "-k", "F9", "-k", "F8", "-k", "Home",
                ],
            ),
        };
    }

    pub fn reset_zoom(&self) {
        match *self {
            Self::X11(id) => {
                run("xdotool", &["windowfocus", &id.to_string()]);
                run("xdotool", &["key", "ctrl+0"]);
            }
            Self::Wayland(pid) => {
                assert_eq!(sway_window(&sway_tree(), pid).unwrap()["focused"], true);
                run("wtype", &["-M", "ctrl", "-k", "0", "-m", "ctrl"]);
            }
        }
    }

    pub fn start_sum(&self) {
        // Both displays are fresh. Never accept a stale result.
        assert_ne!(self.clipboard().as_deref(), Some("42"));
        match *self {
            Self::X11(id) => {
                run("xdotool", &["windowfocus", &id.to_string()]);
                run("xdotool", &["key", "--delay", "80", "1", "2", "plus"]);
            }
            Self::Wayland(pid) => {
                assert_eq!(sway_window(&sway_tree(), pid).unwrap()["focused"], true);
                run("wtype", &["-d", "80", "12+"]);
            }
        }
    }

    pub fn finish_sum(&self) {
        match self {
            Self::X11(_) => run("xdotool", &["key", "--delay", "80", "3", "0", "equal"]),
            Self::Wayland(_) => run("wtype", &["-d", "80", "30="]),
        };
    }

    pub fn tab_and_enter(&self, counts: [usize; 3]) {
        for tabs in counts {
            let mut keys = vec!["Tab"; tabs];
            keys.push("Return");
            match self {
                Self::X11(_) => {
                    let mut args = vec!["key", "--delay", "100"];
                    args.extend(keys);
                    run("xdotool", &args);
                }
                Self::Wayland(_) => {
                    let mut args = vec!["-d", "100"];
                    for key in keys {
                        args.extend(["-k", key]);
                    }
                    run("wtype", &args);
                }
            }
        }
    }

    pub fn copy(&self) {
        match self {
            Self::X11(_) => run("xdotool", &["key", "ctrl+c"]),
            Self::Wayland(_) => run("wtype", &["-M", "ctrl", "-k", "c", "-m", "ctrl"]),
        };
    }

    pub fn clipboard(&self) -> Option<String> {
        let out = match self {
            Self::X11(_) => command("xclip", &["-selection", "clipboard", "-o"]),
            Self::Wayland(_) => command("wl-paste", &["--no-newline"]),
        };
        out.status
            .success()
            .then(|| String::from_utf8(out.stdout).unwrap())
    }

    pub fn programmer_mode(&self) {
        match self {
            Self::X11(_) => run("xdotool", &["key", "alt+3"]),
            Self::Wayland(_) => run("wtype", &["-M", "alt", "-k", "3", "-m", "alt"]),
        };
    }

    pub fn close(&self) {
        match *self {
            Self::X11(id) => {
                // Xvfb has no window manager to translate Alt+F4.
                let (conn, _) = x11rb::connect(None).unwrap();
                let atom = |name| conn.intern_atom(false, name).unwrap().reply().unwrap().atom;
                let close = ClientMessageEvent::new(
                    32,
                    id,
                    atom(b"WM_PROTOCOLS"),
                    [atom(b"WM_DELETE_WINDOW"), x11rb::CURRENT_TIME, 0, 0, 0],
                );
                conn.send_event(false, id, EventMask::NO_EVENT, close)
                    .unwrap()
                    .check()
                    .unwrap();
            }
            Self::Wayland(pid) => {
                // Sway sends xdg_toplevel.close to a native Wayland client.
                run("swaymsg", &[&format!("[pid={pid}] kill")]);
            }
        }
    }
}
