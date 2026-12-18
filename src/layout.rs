//! Keypad geometry.
//!
//! The window size and the key rectangles come from the same numbers. Keys
//! stretch to fill whatever space the window gives them, so no mode leaves an
//! empty strip beside its keypad, and a resized window resizes the keys.
//! This module is plain arithmetic: no allocation, no text layout.

use acalc::engine::keymap::{Mode, Panel};
use eframe::egui::{pos2, vec2, Rect, Vec2};

/// Key size at each mode's default window size.
pub const KEY_W: f32 = 56.0;
pub const KEY_H: f32 = 40.0;
/// Space between neighboring keys.
pub const GAP: f32 = 4.0;
/// Space between key groups, such as the scientific and standard pads.
pub const GROUP_GAP: f32 = 12.0;
/// Inner margin of the central panel.
pub const MARGIN: f32 = 10.0;
/// Height of the menu bar panel, including its bottom border.
pub const MENU_H: f32 = 23.0;
/// Height of the display (expression line and value line).
pub fn display_height(result: u16) -> f32 {
    // Keep the expression line clear of large results without shrinking keys.
    82.0 + (f32::from(result.saturating_sub(100)) * 0.5).ceil()
}
/// Space between the display, the header row, and the keys.
pub const SECTION_GAP: f32 = 8.0;
/// Height of the angle selector row in Scientific mode.
pub const ANGLE_ROW_H: f32 = 28.0;
/// Height of one row of the bit field (32 bits) in Programmer mode.
pub const BIT_ROW_H: f32 = 22.0;
/// Height of the bit position captions under each bit row.
pub const BIT_CAPTION_H: f32 = 13.0;
/// Width the side panel adds to the window.
pub const SIDE_PANEL_W: f32 = 300.0;
/// Smallest key the grid shrinks to before the keypad overflows.
pub const MIN_KEY: Vec2 = Vec2 { x: 36.0, y: 26.0 };

/// Every mode's keypad has this many rows.
pub const ROWS: usize = 6;

/// Column groups and the fixed-height header above the keys for one mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    /// Number of key columns in each group, left to right.
    pub groups: &'static [usize],
    /// Height of the row above the keys (0 when the mode has none).
    pub header: f32,
}

pub fn spec(mode: Mode) -> Spec {
    match mode {
        Mode::Standard => Spec {
            groups: &[5],
            header: 0.0,
        },
        Mode::Scientific => Spec {
            groups: &[4, 5],
            header: ANGLE_ROW_H,
        },
        // Base and word size, logic and hex digits, integer keypad.
        Mode::Programmer => Spec {
            groups: &[1, 3, 5],
            header: bit_field_height(),
        },
        Mode::Statistics => Spec {
            groups: &[3, 5],
            header: 0.0,
        },
    }
}

/// Height of the two-row bit field with captions.
pub fn bit_field_height() -> f32 {
    2.0 * (BIT_ROW_H + BIT_CAPTION_H) + GAP
}

/// Width of a grid whose keys are `key_w` wide.
pub fn grid_width(groups: &[usize], key_w: f32) -> f32 {
    let cols: usize = groups.iter().sum();
    let inner_gaps = cols - groups.len();
    let group_gaps = groups.len().saturating_sub(1);
    cols as f32 * key_w + inner_gaps as f32 * GAP + group_gaps as f32 * GROUP_GAP
}

/// Height of a grid whose keys are `key_h` tall.
pub fn grid_height(rows: usize, key_h: f32) -> f32 {
    rows as f32 * key_h + rows.saturating_sub(1) as f32 * GAP
}

/// Height taken above the keys inside the central panel.
pub fn above_keys(mode: Mode, result: u16) -> f32 {
    let header = spec(mode).header;
    let header = if header > 0.0 {
        header + SECTION_GAP
    } else {
        0.0
    };
    display_height(result) + SECTION_GAP + header
}

/// Inner window size that gives every key exactly `KEY_W` x `KEY_H`.
pub fn window_size(mode: Mode, panel: Panel, result: u16) -> Vec2 {
    window_size_for(mode, panel, result, vec2(KEY_W, KEY_H))
}

/// Smallest inner window size before keys drop below `MIN_KEY`.
pub fn min_window_size(mode: Mode, panel: Panel, result: u16) -> Vec2 {
    window_size_for(mode, panel, result, MIN_KEY)
}

fn window_size_for(mode: Mode, panel: Panel, result: u16, key: Vec2) -> Vec2 {
    let s = spec(mode);
    let w = grid_width(s.groups, key.x) + 2.0 * MARGIN;
    let h = MENU_H + 2.0 * MARGIN + above_keys(mode, result) + grid_height(ROWS, key.y);
    let side = if panel == Panel::None {
        0.0
    } else {
        SIDE_PANEL_W
    };
    vec2(w + side, h)
}

/// Respect the requested zoom whenever the minimum keypad fits. On smaller
/// displays, reduce the window first, then the effective zoom for this mode.
pub fn fit_window(
    minimum: Vec2,
    preferred: Vec2,
    requested: f32,
    monitor: Option<Vec2>,
    current: f32,
) -> (f32, Vec2) {
    let Some(screen) = monitor.filter(|s| s.x > 0.0 && s.y > 0.0) else {
        return (requested, preferred * requested);
    };
    let room = (screen - vec2(16.0, 64.0) / current).max(minimum / current);
    let scale = requested.min(room.x / minimum.x).min(room.y / minimum.y);
    (scale, (preferred * scale).min(room))
}

/// Key rectangles for one keypad that exactly fills `rect`.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    rect: Rect,
    key: Vec2,
    groups: &'static [usize],
}

impl Grid {
    /// Stretch keys so the grid covers `rect` edge to edge.
    pub fn fit(rect: Rect, groups: &'static [usize]) -> Self {
        let cols: usize = groups.iter().sum();
        let fixed_w = grid_width(groups, 0.0);
        let fixed_h = grid_height(ROWS, 0.0);
        let key = vec2(
            ((rect.width() - fixed_w) / cols as f32).max(MIN_KEY.x),
            ((rect.height() - fixed_h) / ROWS as f32).max(MIN_KEY.y),
        );
        Self { rect, key, groups }
    }

    #[cfg(test)]
    pub fn key_size(&self) -> Vec2 {
        self.key
    }

    /// Index of the first column of `group`.
    pub fn first_col(&self, group: usize) -> usize {
        self.groups[..group].iter().sum()
    }

    fn col_x(&self, col: usize) -> f32 {
        let mut group_breaks = 0;
        let mut start = 0;
        for &width in self.groups {
            start += width;
            if col >= start {
                group_breaks += 1;
            }
        }
        let inner = col - group_breaks;
        self.rect.min.x
            + col as f32 * self.key.x
            + inner as f32 * GAP
            + group_breaks as f32 * GROUP_GAP
    }

    fn row_y(&self, row: usize) -> f32 {
        self.rect.min.y + row as f32 * (self.key.y + GAP)
    }

    /// One key at `col`, `row`.
    pub fn cell(&self, col: usize, row: usize) -> Rect {
        self.span(col, row, 1, 1)
    }

    /// A key covering `cols` x `rows` cells, gaps included. Spans stay in one group.
    pub fn span(&self, col: usize, row: usize, cols: usize, rows: usize) -> Rect {
        let min = pos2(self.col_x(col), self.row_y(row));
        let last_col = col + cols - 1;
        let max = pos2(
            self.col_x(last_col) + self.key.x,
            self.row_y(row + rows - 1) + self.key.y,
        );
        Rect::from_min_max(min, max)
    }
}

/// Part `index` of `count` equal pieces of `rect`, side by side with `gap` between.
pub fn split_h(rect: Rect, count: usize, index: usize, gap: f32) -> Rect {
    let w = (rect.width() - gap * (count - 1) as f32) / count as f32;
    let x = rect.min.x + index as f32 * (w + gap);
    Rect::from_min_size(pos2(x, rect.min.y), vec2(w, rect.height()))
}

/// Part `index` of `count` equal pieces of `rect`, stacked with `gap` between.
pub fn split_v(rect: Rect, count: usize, index: usize, gap: f32) -> Rect {
    let h = (rect.height() - gap * (count - 1) as f32) / count as f32;
    let y = rect.min.y + index as f32 * (h + gap);
    Rect::from_min_size(pos2(rect.min.x, y), vec2(rect.width(), h))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: [Mode; 4] = [
        Mode::Standard,
        Mode::Scientific,
        Mode::Programmer,
        Mode::Statistics,
    ];

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    /// The rectangle the keypad gets inside a window of `size`, without a side panel.
    fn keypad_rect(mode: Mode, size: Vec2) -> Rect {
        let top = MENU_H + MARGIN + above_keys(mode, 100);
        Rect::from_min_max(pos2(MARGIN, top), pos2(size.x - MARGIN, size.y - MARGIN))
    }

    #[test]
    fn zoom_keeps_all_modes_within_a_small_screen() {
        let screen = vec2(1280.0, 720.0);
        for mode in MODES {
            for panel in [Panel::None, Panel::History] {
                let min = min_window_size(mode, panel, 150);
                let preferred = window_size(mode, panel, 150);
                let (scale, size) = fit_window(min, preferred, 2.0, Some(screen), 1.0);
                assert!((1.0..=2.0).contains(&scale));
                assert!(size.x >= min.x * scale - 0.01 && size.y >= min.y * scale - 0.01);
                assert!(size.x <= screen.x && size.y <= screen.y);
                let (_, restored) =
                    fit_window(min, preferred, 1.0 / scale, Some(screen / scale), scale);
                assert!(close(restored.x * scale, preferred.x));
                assert!(close(restored.y * scale, preferred.y));
            }
        }
    }

    #[test]
    fn default_window_gives_preferred_key_size() {
        for mode in MODES {
            let size = window_size(mode, Panel::None, 100);
            let grid = Grid::fit(keypad_rect(mode, size), spec(mode).groups);
            assert!(close(grid.key_size().x, KEY_W), "{mode:?} width");
            assert!(close(grid.key_size().y, KEY_H), "{mode:?} height");
        }
    }

    #[test]
    fn keypad_reaches_the_right_and_bottom_edges() {
        for mode in MODES {
            for size in [window_size(mode, Panel::None, 100), vec2(900.0, 760.0)] {
                let rect = keypad_rect(mode, size);
                let s = spec(mode);
                let grid = Grid::fit(rect, s.groups);
                let cols: usize = s.groups.iter().sum();
                let all = grid.span(0, 0, cols, ROWS);
                assert!(close(all.min.x, rect.min.x), "{mode:?} left");
                assert!(close(all.max.x, rect.max.x), "{mode:?} right");
                assert!(close(all.max.y, rect.max.y), "{mode:?} bottom");
                // The last column of the last group touches the right edge.
                assert!(close(grid.cell(cols - 1, 0).max.x, rect.max.x));
            }
        }
    }

    #[test]
    fn groups_are_separated_by_the_group_gap() {
        let grid = Grid::fit(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 300.0)),
            &[1, 3, 5],
        );
        let a = grid.cell(0, 0);
        let b = grid.cell(1, 0);
        let c = grid.cell(3, 0);
        let d = grid.cell(4, 0);
        assert!(close(b.min.x - a.max.x, GROUP_GAP));
        assert!(close(grid.cell(2, 0).min.x - b.max.x, GAP));
        assert!(close(d.min.x - c.max.x, GROUP_GAP));
        assert_eq!(grid.first_col(2), 4);
    }

    #[test]
    fn spans_include_the_gaps_they_cover() {
        let grid = Grid::fit(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, 260.0)),
            &[5],
        );
        let wide = grid.span(0, 5, 2, 1);
        assert!(close(wide.width(), grid.key_size().x * 2.0 + GAP));
        let tall = grid.span(4, 4, 1, 2);
        assert!(close(tall.height(), grid.key_size().y * 2.0 + GAP));
    }

    #[test]
    fn splits_cover_the_whole_rect() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(170.0, 84.0));
        let left = split_h(rect, 2, 0, GAP);
        let right = split_h(rect, 2, 1, GAP);
        assert!(close(left.min.x, rect.min.x));
        assert!(close(right.max.x, rect.max.x));
        assert!(close(right.min.x - left.max.x, GAP));
        let bottom = split_v(rect, 4, 3, 2.0);
        assert!(close(bottom.max.y, rect.max.y));
    }

    #[test]
    fn side_panel_only_widens_the_window() {
        for mode in MODES {
            let plain = window_size(mode, Panel::None, 100);
            let with_panel = window_size(mode, Panel::History, 100);
            assert!(close(with_panel.x - plain.x, SIDE_PANEL_W));
            assert!(close(with_panel.y, plain.y));
        }
    }

    #[test]
    fn minimum_window_is_smaller_than_default() {
        for mode in MODES {
            let min = min_window_size(mode, Panel::None, 100);
            let default = window_size(mode, Panel::None, 100);
            assert!(min.x < default.x && min.y < default.y, "{mode:?}");
        }
    }
}
