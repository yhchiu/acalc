//! Only the current screen's XSETTINGS manager can supply Gtk/FontName.
use super::{pango, Size, LIMIT};
use x11rb::protocol::xproto::ConnectionExt;

pub(super) fn read() -> Option<Size> {
    let (conn, screen) = x11rb::connect(None).ok()?;
    let atom = |name: &[u8]| {
        let id = conn.intern_atom(true, name).ok()?.reply().ok()?.atom;
        (id != x11rb::NONE).then_some(id)
    };
    let selection = atom(format!("_XSETTINGS_S{screen}").as_bytes())?;
    let owner = conn
        .get_selection_owner(selection)
        .ok()?
        .reply()
        .ok()?
        .owner;
    if owner == x11rb::NONE {
        return None;
    }
    let key = atom(b"_XSETTINGS_SETTINGS")?;
    let property = conn
        .get_property(false, owner, key, key, 0, (LIMIT / 4) as u32)
        .ok()?
        .reply()
        .ok()?;
    if property.format != 8 || property.bytes_after != 0 || property.type_ != key {
        return None;
    }
    parse(&property.value)
}

fn take<'a>(buf: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (head, rest) = buf.split_at_checked(n)?;
    *buf = rest;
    Some(head)
}

fn parse(mut bytes: &[u8]) -> Option<Size> {
    if bytes.len() > LIMIT {
        return None;
    }
    let little = match take(&mut bytes, 8)?[0] {
        0 | b'l' => true,
        1 | b'B' => false,
        _ => return None,
    };
    let word = |buf: &mut &[u8]| -> Option<u32> {
        let n = take(buf, 4)?.try_into().ok()?;
        Some(if little {
            u32::from_le_bytes(n)
        } else {
            u32::from_be_bytes(n)
        })
    };
    for _ in 0..word(&mut bytes)? {
        let header = take(&mut bytes, 4)?;
        let n = header[2..].try_into().ok()?;
        let n = if little {
            u16::from_le_bytes(n)
        } else {
            u16::from_be_bytes(n)
        } as usize;
        let key = &take(&mut bytes, n.next_multiple_of(4))?[..n];
        take(&mut bytes, 4)?; // change serial
        match header[0] {
            0 => {
                take(&mut bytes, 4)?;
            }
            1 => {
                let len = word(&mut bytes)? as usize;
                if len > LIMIT {
                    return None;
                }
                let value = &take(&mut bytes, len.next_multiple_of(4))?[..len];
                if key == b"Gtk/FontName" {
                    return pango(std::str::from_utf8(value).ok()?, None);
                }
            }
            2 => {
                take(&mut bytes, 8)?;
            }
            _ => return None,
        }
    }
    None
}

#[test]
fn property_endianness_padding_and_truncation() {
    for order in [0, 1, b'l', b'B'] {
        let little = matches!(order, 0 | b'l');
        let word = |n: u32| {
            if little {
                n.to_le_bytes()
            } else {
                n.to_be_bytes()
            }
        };
        let short = |n: u16| {
            if little {
                n.to_le_bytes()
            } else {
                n.to_be_bytes()
            }
        };
        let mut bytes = vec![order, 0, 0, 0, 0, 0, 0, 0];
        bytes.extend(word(3));
        for kind in [0, 2, 1] {
            bytes.extend([kind, 0]);
            let name = if kind == 1 {
                b"Gtk/FontName".as_slice()
            } else {
                b"Other"
            };
            bytes.extend(short(name.len() as u16));
            bytes.extend(name);
            bytes.resize(bytes.len().next_multiple_of(4) + 4, 0);
            if kind == 1 {
                bytes.extend(word(7));
                bytes.extend(b"Test 12\0");
            } else {
                bytes.extend(vec![0; if kind == 2 { 8 } else { 4 }]);
            }
        }
        assert_eq!(parse(&bytes).unwrap().logical(None), Some(16.));
        for len in 0..bytes.len() {
            assert!(parse(&bytes[..len]).is_none());
        }
        let n = bytes.len();
        bytes[n - 12..n - 8].fill(255);
        assert!(parse(&bytes).is_none());
    }
}

#[test]
#[ignore = "requires an isolated Xvfb server without a settings manager"]
fn isolated_manager_supplies_the_screen_font() {
    use x11rb::{
        connection::Connection,
        protocol::xproto::{CreateWindowAux, PropMode, WindowClass},
        wrapper::ConnectionExt as _,
    };
    assert_eq!(std::env::var("ACALC_TEST_DESKTOP").as_deref(), Ok("x11"));
    let (conn, screen) = x11rb::connect(None).unwrap();
    let atom = |name: &[u8]| conn.intern_atom(false, name).unwrap().reply().unwrap().atom;
    let selection = atom(format!("_XSETTINGS_S{screen}").as_bytes());
    let settings = atom(b"_XSETTINGS_SETTINGS");
    assert_eq!(
        conn.get_selection_owner(selection)
            .unwrap()
            .reply()
            .unwrap()
            .owner,
        x11rb::NONE
    );
    let owner = conn.generate_id().unwrap();
    conn.create_window(
        0,
        owner,
        conn.setup().roots[screen].root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_ONLY,
        0,
        &CreateWindowAux::default(),
    )
    .unwrap()
    .check()
    .unwrap();
    let mut property = vec![0; 8];
    property.extend([1, 0, 0, 0, 1, 0, 12, 0]);
    property.extend(b"Gtk/FontName");
    property.extend([0, 0, 0, 0, 7, 0, 0, 0]);
    property.extend(b"Test 12\0");
    conn.change_property8(PropMode::REPLACE, owner, settings, settings, &property)
        .unwrap()
        .check()
        .unwrap();
    conn.set_selection_owner(owner, selection, x11rb::CURRENT_TIME)
        .unwrap()
        .check()
        .unwrap();
    assert_eq!(read().unwrap().logical(None), Some(16.));
    assert_eq!(super::detect().general, 16.);
}
