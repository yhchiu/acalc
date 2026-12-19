//! Optional GIO lookup. Resolve every function before acquiring GLib objects.
//! The library must stay loaded because GLib registers process-wide types.
use super::{pango, Size};
use libloading::Library;
use std::{
    ffi::{c_char, c_void, CStr},
    ptr,
    sync::OnceLock,
};

type Object = *mut c_void;
type Str = *const c_char;

pub(super) fn read() -> Option<Size> {
    // Avoid autolaunching a session bus outside a desktop session.
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none()
        && !matches!(
            std::env::var("GSETTINGS_BACKEND").as_deref(),
            Ok("memory" | "keyfile")
        )
    {
        return None;
    }
    static GIO: OnceLock<Option<Library>> = OnceLock::new();
    // SAFETY: GIO, GObject and GLib export the following stable C signatures.
    // Only borrow strings while their parent variant is alive. Release each
    // owned schema, settings and value, including on missing keys or bad types.
    unsafe {
        let gio = GIO
            .get_or_init(|| Library::new("libgio-2.0.so.0").ok())
            .as_ref()?;
        macro_rules! load {
            ($symbol:ident ($($arg:ty),*) $(-> $ret:ty)?)=>{
                let $symbol=gio.get::<unsafe extern "C" fn($($arg),*) $(-> $ret)?>(stringify!($symbol).as_bytes()).ok()?;
            };
        }
        load!(g_settings_schema_source_get_default()->Object);
        load!(g_settings_schema_source_lookup(Object,Str,i32)->Object);
        load!(g_settings_schema_get_path(Object)->Str);
        load!(g_settings_schema_has_key(Object,Str)->i32);
        load!(g_settings_new_full(Object,Object,Str)->Object);
        load!(g_settings_get_value(Object,Str)->Object);
        load!(g_variant_get_type_string(Object)->Str);
        load!(g_variant_get_string(Object, *mut usize) -> Str);
        load!(g_variant_get_double(Object)->f64);
        load!(g_variant_unref(Object));
        load!(g_object_unref(Object));
        load!(g_settings_schema_unref(Object));
        let source = g_settings_schema_source_get_default();
        if source.is_null() {
            return None;
        }
        let schema =
            g_settings_schema_source_lookup(source, c"org.gnome.desktop.interface".as_ptr(), 1);
        if schema.is_null() {
            return None;
        }
        let settings = if g_settings_schema_get_path(schema).is_null() {
            ptr::null_mut()
        } else {
            g_settings_new_full(schema, ptr::null_mut(), ptr::null())
        };
        let result = if settings.is_null() {
            None
        } else {
            let get = |key: &CStr, kind: &CStr| {
                if g_settings_schema_has_key(schema, key.as_ptr()) == 0 {
                    return None;
                }
                let value = g_settings_get_value(settings, key.as_ptr());
                if value.is_null() {
                    return None;
                }
                if CStr::from_ptr(g_variant_get_type_string(value)) != kind {
                    g_variant_unref(value);
                    return None;
                }
                Some(value)
            };
            let scale = get(c"text-scaling-factor", c"d").map(|v| {
                let scale = g_variant_get_double(v) as f32;
                g_variant_unref(v);
                scale
            });
            let size = get(c"font-name", c"s").and_then(|v| {
                let mut n = 0;
                let text = g_variant_get_string(v, &mut n);
                let size = if n <= 1024 && !text.is_null() {
                    std::str::from_utf8(std::slice::from_raw_parts(text.cast(), n))
                        .ok()
                        .and_then(|s| pango(s, scale))
                } else {
                    None
                };
                g_variant_unref(v);
                size
            });
            g_object_unref(settings);
            size
        };
        g_settings_schema_unref(schema);
        result
    }
}
