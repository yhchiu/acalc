//! Logical type sizes. Window DPI and Interface are applied by egui afterwards.
use crate::appearance::Appearance;
use eframe::egui::FontId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Desktop {
    pub general: f32,
    pub menu: f32,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub enum Size {
    Logical(f32),
    Points(f32),
    Physical { pixels: f32, dpi: f32 },
}

impl Size {
    // Reject sizes outside egui's representable font atlas range before
    // deriving the largest result (4.5x) at up to 4x combined zoom.
    pub fn logical(self, extra_text_scale: Option<f32>) -> Option<f32> {
        let size = match self {
            Self::Logical(v) => v,
            Self::Points(pt) => pt * (96.0 / 72.0),
            Self::Physical { pixels, dpi } if dpi > 0.0 && dpi <= u32::MAX as f32 => {
                pixels * (96.0 / dpi)
            }
            Self::Physical { .. } => return None,
        };
        let multiplier = extra_text_scale.unwrap_or(1.0);
        let value = size * multiplier;
        (size > 0.0 && value.is_normal() && value > 0.0 && value <= 4096.0 / (4.5 * 4.0 * 1.32))
            .then_some(value)
    }
}

impl Desktop {
    pub fn resolve(general: Option<Size>, menu: Option<Size>) -> Self {
        let general = general.and_then(|s| s.logical(None)).unwrap_or(14.0);
        let menu = menu.and_then(|s| s.logical(None)).unwrap_or(general);
        Self { general, menu }
    }
}

#[derive(Clone, Copy)]
pub enum Role {
    Menu,
    Body,
    Title,
    Caption,
    HistoryValue,
    MemoryKey,
    Function,
    Choice,
    Clear,
    Digit,
    Equals,
    Expression,
    Memory,
    Value,
    Error,
    Bit,
    Index,
    Data,
}

#[derive(Clone, Copy)]
pub struct Typography {
    pub desktop: Desktop,
    pub prefs: Appearance,
}

impl Typography {
    pub fn initial(prefs: Appearance) -> Self {
        let mut desktop = Desktop::resolve(None, None);
        if !cfg!(test) {
            desktop.menu = 12.5;
        }
        Self { desktop, prefs }
    }

    // Ascender minus descender plus line gap, in ems. Checked against the
    // embedded faces in fonts.rs. Reserve rounding room at fractional DPI.
    pub fn line(self, role: Role) -> f32 {
        let id = self.font(role);
        let em = if id.family == eframe::egui::FontFamily::Monospace {
            1.32
        } else {
            1.149
        };
        (id.size * em).ceil() + 1.
    }

    pub fn font(self, role: Role) -> FontId {
        use Role::*;
        let prefs = self.prefs;
        let calc = |normal, mono| if prefs.monospace { mono } else { normal };
        let keys = f32::from(prefs.keys) / 100.0;
        let result = f32::from(prefs.result) / 100.0;
        let scale = self.desktop.general / 14.0;
        let base = match role {
            Menu => return FontId::proportional(self.desktop.menu),
            Body => return FontId::proportional(self.desktop.general),
            Title => return FontId::proportional(18.0 * scale),
            Caption => return FontId::proportional(13.0 * scale),
            HistoryValue => return FontId::proportional(19.0 * scale),
            Bit => return FontId::monospace(14.0 * scale),
            Index => return FontId::monospace(11.0 * scale),
            Data => return FontId::monospace(13.0 * scale),
            MemoryKey | Function | Choice => calc(14.0, 13.0) * keys,
            Clear => calc(15.0, 14.0) * keys,
            Digit => calc(18.0, 17.0) * keys,
            Equals => calc(20.0, 19.0) * keys,
            Expression => calc(14.0, 13.0),
            Memory => 13.0,
            Value => calc(42.0, 40.0) * result,
            Error => calc(28.0, 26.0) * result,
        };
        self.prefs.font(base * scale)
    }
}

#[cfg(test)]
mod tests {
    use super::{Role::*, Size::*, *};

    #[test]
    fn units_and_independent_fallbacks() {
        let get = |a, b| {
            let d = Desktop::resolve(a, b);
            (d.general, d.menu)
        };
        assert_eq!(get(None, None), (14., 14.));
        assert_eq!(get(None, Some(Logical(13.))), (14., 13.));
        assert_eq!(get(Some(Logical(12.)), None), (12., 12.));
        assert_eq!(get(Some(Logical(14.)), Some(Logical(16.))), (14., 16.));
        for n in [10., 11.] {
            assert!((Points(n).logical(None).unwrap() - n * 4. / 3.).abs() < 0.00001);
        }
        let pixels = Physical {
            pixels: 15.,
            dpi: 120.,
        };
        assert_eq!(pixels.logical(None), Some(12.));
        assert_eq!(pixels.logical(Some(1.25)), Logical(15.).logical(None));
        for bad in [
            -1.,
            0.,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            f32::MAX,
        ] {
            assert_eq!(get(Some(Points(bad)), Some(Logical(bad))), (14., 14.));
            assert_eq!(
                Physical {
                    pixels: 15.,
                    dpi: bad
                }
                .logical(None),
                None
            );
            assert_eq!(Logical(14.).logical(Some(bad)), None);
        }
    }

    #[test]
    fn roles_scale_independently_of_zoom_and_menu() {
        for general in [12., 14., 16.] {
            for monospace in [true, false] {
                for keys in [80, 100, 150] {
                    for result in [80, 100, 150] {
                        let t = Typography {
                            desktop: Desktop { general, menu: 18. },
                            prefs: Appearance {
                                monospace,
                                keys,
                                result,
                                zoom: 125,
                            },
                        };
                        let expected =
                            |size: f32, pct| size * general / 14. * f32::from(pct) / 100.;
                        for (role, n, pct) in [
                            (Digit, if monospace { 17. } else { 18. }, keys),
                            (Value, if monospace { 40. } else { 42. }, result),
                            (Error, if monospace { 26. } else { 28. }, result),
                            (Expression, if monospace { 13. } else { 14. }, 100),
                            (Body, 14., 100),
                            (Title, 18., 100),
                            (Caption, 13., 100),
                            (HistoryValue, 19., 100),
                            (Memory, 13., 100),
                            (Clear, if monospace { 14. } else { 15. }, keys),
                            (Equals, if monospace { 19. } else { 20. }, keys),
                            (MemoryKey, if monospace { 13. } else { 14. }, keys),
                            (Function, if monospace { 13. } else { 14. }, keys),
                            (Choice, if monospace { 13. } else { 14. }, keys),
                            (Bit, 14., 100),
                            (Index, 11., 100),
                            (Data, 13., 100),
                        ] {
                            assert!((t.font(role).size - expected(n, pct)).abs() < 0.0001);
                        }
                        assert_eq!(t.font(Menu).size, 18.);
                        assert_eq!(t.prefs.zoom_factor() * 1.25, 1.5625);
                    }
                }
            }
        }
    }
}
