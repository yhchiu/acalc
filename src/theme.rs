//! Colors, sizes, and corner radii for the calculator window.
//!
//! Everything is a `const`, so the theme costs nothing at startup.

use eframe::egui::{Color32, Rounding, Stroke};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const BACKGROUND: Color32 = rgb(243, 244, 246);
pub const ACCENT: Color32 = rgb(37, 99, 235);
pub const BORDER: Color32 = rgb(203, 213, 225);

// Display.
pub const DISPLAY_FILL: Color32 = Color32::WHITE;
pub const DISPLAY_STROKE: Stroke = Stroke {
    width: 1.0,
    color: BORDER,
};
pub const DISPLAY_ROUNDING: Rounding = Rounding::ZERO;
pub const EXPR_SIZE: f32 = 13.0;
pub const EXPR_TEXT: Color32 = rgb(100, 116, 139);
/// Font sizes tried in order until the value fits; the last one truncates.
pub const VALUE_SIZES: [f32; 4] = [32.0, 26.0, 21.0, 17.0];
pub const ERROR_SIZES: [f32; 2] = [24.0, 17.0];
pub const VALUE_TEXT: Color32 = rgb(15, 23, 42);
pub const ERROR_TEXT: Color32 = rgb(185, 28, 28);
pub const MEMORY_SIZE: f32 = 16.0;
pub const MEMORY_TEXT: Color32 = rgb(15, 23, 42);

// Keys.
pub const KEY_ROUNDING: Rounding = Rounding::same(2.0);
pub const DISABLED_TEXT: Color32 = rgb(160, 170, 184);

#[derive(Clone, Copy)]
pub struct KeyStyle {
    pub fill: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub text: Color32,
    pub stroke: Stroke,
    pub size: f32,
}

const KEY_STROKE: Stroke = Stroke {
    width: 1.0,
    color: BORDER,
};

pub const DIGIT: KeyStyle = KeyStyle {
    fill: Color32::WHITE,
    hover: rgb(248, 250, 252),
    pressed: rgb(226, 232, 240),
    text: rgb(15, 23, 42),
    stroke: KEY_STROKE,
    size: 15.0,
};
pub const OPERATOR: KeyStyle = KeyStyle {
    fill: rgb(226, 232, 240),
    hover: rgb(214, 222, 232),
    pressed: rgb(203, 213, 225),
    text: rgb(15, 23, 42),
    stroke: KEY_STROKE,
    size: 15.0,
};
pub const FUNCTION: KeyStyle = OPERATOR;
pub const MEMORY: KeyStyle = KeyStyle {
    fill: rgb(241, 245, 249),
    hover: rgb(226, 232, 240),
    pressed: rgb(214, 222, 232),
    text: rgb(51, 65, 85),
    stroke: KEY_STROKE,
    size: 15.0,
};
pub const CLEAR: KeyStyle = MEMORY;
pub const EQUAL: KeyStyle = KeyStyle {
    fill: ACCENT,
    hover: rgb(29, 78, 216),
    pressed: rgb(30, 64, 175),
    text: Color32::WHITE,
    stroke: KEY_STROKE,
    size: 15.0,
};
pub const TOGGLED: KeyStyle = EQUAL;

// Segmented selectors (angle, base, word size).
pub const TRACK_FILL: Color32 = Color32::TRANSPARENT;
pub const TRACK_STROKE: Stroke = Stroke::NONE;
pub const CHOICE_ROUNDING: Rounding = Rounding::same(2.0);
pub const CHOICE_ON_FILL: Color32 = rgb(144, 209, 255);
pub const CHOICE_ON_STROKE: Stroke = Stroke::NONE;
pub const CHOICE_HOVER: Color32 = rgb(226, 232, 240);
pub const CHOICE_TEXT: Color32 = rgb(60, 60, 60);
pub const CHOICE_ON_TEXT: Color32 = rgb(15, 23, 42);
pub const CHOICE_SIZE: f32 = 13.0;

// Programmer bit field.
pub const BIT_SIZE: f32 = 13.0;
pub const BIT_CAPTION_SIZE: f32 = 10.0;
pub const BIT_ROUNDING: Rounding = Rounding::same(2.0);
pub const BIT_HOVER: Color32 = rgb(226, 232, 240);
pub const BIT_ON: Color32 = ACCENT;
pub const BIT_OFF: Color32 = rgb(71, 85, 105);
pub const BIT_DISABLED: Color32 = rgb(203, 213, 225);
pub const CAPTION_TEXT: Color32 = rgb(100, 116, 139);

// Statistics data list.
pub const LIST_FILL: Color32 = Color32::WHITE;
pub const LIST_STROKE: Stroke = Stroke {
    width: 1.0,
    color: BORDER,
};
pub const LIST_ROUNDING: Rounding = Rounding::ZERO;
