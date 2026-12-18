use std::process::{Command, Output};

use serde_json::Value;
use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt, EventMask};

pub enum Window {
    X11(u32),
    Wayland(u32),
}

impl Window {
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
                let out = command("swaymsg", &[&format!("[pid={pid}] kill")]);
                assert!(out.status.success(), "Sway could not close Calculator");
            }
        }
    }
}

fn command(program: &str, args: &[&str]) -> Output {
    let output = Command::new("timeout")
        .args(["2s", program])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success() || output.status.code() == Some(1),
        "{program} {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn sway_window(tree: &Value, pid: u32) -> Option<&Value> {
    if tree["pid"] == pid
        && tree["name"] == "Calculator"
        && tree["shell"] == "xdg_shell"
        && tree["visible"] == true
    {
        return Some(tree);
    }
    ["nodes", "floating_nodes"]
        .into_iter()
        .filter_map(|key| tree[key].as_array())
        .flatten()
        .find_map(|child| sway_window(child, pid))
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
                    "--name",
                    "^Calculator$",
                ],
            );
            String::from_utf8(search.stdout)
                .unwrap()
                .lines()
                .next()
                .map(|id| Window::X11(id.parse().unwrap()))
        }
        Ok("wayland") => {
            let tree = command("swaymsg", &["-rt", "get_tree"]);
            let tree: Value = serde_json::from_slice(&tree.stdout).unwrap();
            sway_window(&tree, pid).map(|_| Window::Wayland(pid))
        }
        _ => panic!("Run GUI tests under scripts/with-linux-display.sh x11 or wayland"),
    }
}
