//! Colors, sizes, and corner radii for the calculator window.
//!
//! Everything is a `const`, so the theme costs nothing at startup.

use eframe::egui::{Color32, Rounding, Stroke};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const BACKGROUND: Color32 = rgb(240, 240, 240);
/// Surface for side panels and lists, one step lighter than the background.
pub const SURFACE: Color32 = rgb(251, 251, 251);
pub const ACCENT: Color32 = rgb(0, 95, 184);
pub const ACCENT_SOFT: Color32 = rgb(211, 229, 246);
pub const BORDER: Color32 = rgb(229, 229, 229);
pub const TEXT: Color32 = rgb(27, 27, 27);
pub const TEXT_MUTED: Color32 = rgb(96, 96, 96);

// Display: no box, large right-aligned value.
pub const DISPLAY_FILL: Color32 = Color32::TRANSPARENT;
pub const DISPLAY_STROKE: Stroke = Stroke::NONE;
pub const DISPLAY_ROUNDING: Rounding = Rounding::ZERO;
pub const EXPR_SIZE: f32 = 14.0;
pub const EXPR_TEXT: Color32 = TEXT_MUTED;
/// Font sizes tried in order until the value fits; the last one truncates.
pub const VALUE_SIZES: [f32; 5] = [42.0, 34.0, 28.0, 22.0, 18.0];
pub const ERROR_SIZES: [f32; 3] = [28.0, 22.0, 18.0];
pub const VALUE_TEXT: Color32 = TEXT;
pub const ERROR_TEXT: Color32 = rgb(196, 43, 28);
pub const MEMORY_SIZE: f32 = 13.0;
pub const MEMORY_TEXT: Color32 = ACCENT;

// Keys.
/// 5 px is the largest radius epaint draws with five points per corner;
/// from 6 px it switches to nine, which doubled per-frame tessellation time.
pub const KEY_ROUNDING: Rounding = Rounding::same(5.0);
pub const DISABLED_TEXT: Color32 = rgb(190, 190, 190);

#[derive(Clone, Copy)]
pub struct KeyStyle {
    pub fill: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub text: Color32,
    pub stroke: Stroke,
    /// Label size at the default key size; it grows with larger keys.
    pub size: f32,
}

const KEY_STROKE: Stroke = Stroke {
    width: 1.0,
    color: BORDER,
};

pub const DIGIT: KeyStyle = KeyStyle {
    fill: Color32::WHITE,
    hover: rgb(247, 247, 247),
    pressed: rgb(237, 237, 237),
    text: TEXT,
    stroke: KEY_STROKE,
    size: 18.0,
};
pub const OPERATOR: KeyStyle = KeyStyle {
    fill: rgb(250, 250, 250),
    hover: rgb(244, 244, 244),
    pressed: rgb(234, 234, 234),
    text: TEXT,
    // Only digit keys carry a border; fill alone separates the others and
    // keeps tessellation as cheap as the old theme.
    stroke: Stroke::NONE,
    size: 18.0,
};
pub const FUNCTION: KeyStyle = KeyStyle {
    size: 14.0,
    ..OPERATOR
};
pub const CLEAR: KeyStyle = KeyStyle {
    size: 15.0,
    ..OPERATOR
};
/// Memory keys sit flat on the background, as in current desktop calculators.
pub const MEMORY: KeyStyle = KeyStyle {
    fill: BACKGROUND,
    hover: rgb(230, 230, 230),
    pressed: rgb(220, 220, 220),
    text: TEXT,
    stroke: Stroke::NONE,
    size: 13.0,
};
pub const EQUAL: KeyStyle = KeyStyle {
    fill: ACCENT,
    hover: rgb(25, 110, 191),
    pressed: rgb(49, 125, 198),
    text: Color32::WHITE,
    stroke: Stroke::NONE,
    size: 20.0,
};
pub const TOGGLED: KeyStyle = KeyStyle {
    fill: ACCENT_SOFT,
    hover: rgb(198, 221, 243),
    pressed: rgb(184, 212, 240),
    text: ACCENT,
    stroke: Stroke {
        width: 1.0,
        color: rgb(170, 203, 236),
    },
    size: 14.0,
};

// Segmented selectors (angle, base, word size).
pub const TRACK_FILL: Color32 = rgb(228, 228, 228);
pub const TRACK_STROKE: Stroke = Stroke::NONE;
pub const CHOICE_ROUNDING: Rounding = Rounding::same(5.0);
pub const CHOICE_ON_FILL: Color32 = Color32::WHITE;
pub const CHOICE_ON_STROKE: Stroke = Stroke {
    width: 1.0,
    color: rgb(218, 218, 218),
};
pub const CHOICE_HOVER: Color32 = rgb(236, 236, 236);
pub const CHOICE_TEXT: Color32 = TEXT_MUTED;
pub const CHOICE_ON_TEXT: Color32 = ACCENT;
pub const CHOICE_SIZE: f32 = 13.0;

// Programmer bit field.
pub const BIT_SIZE: f32 = 14.0;
pub const BIT_CAPTION_SIZE: f32 = 10.0;
pub const BIT_ROUNDING: Rounding = Rounding::same(3.0);
pub const BIT_HOVER: Color32 = rgb(226, 226, 226);
pub const BIT_ON: Color32 = ACCENT;
pub const BIT_OFF: Color32 = rgb(110, 110, 110);
pub const BIT_DISABLED: Color32 = rgb(208, 208, 208);
pub const CAPTION_TEXT: Color32 = rgb(138, 138, 138);

// Statistics data list and side panels.
pub const LIST_FILL: Color32 = Color32::WHITE;
pub const LIST_STROKE: Stroke = Stroke {
    width: 1.0,
    color: BORDER,
};
pub const LIST_ROUNDING: Rounding = Rounding::same(5.0);
pub const ROW_HOVER: Color32 = rgb(236, 236, 236);
