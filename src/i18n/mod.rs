//! The UI owns one complete, static catalog. No translation is used as an ID.
use acalc::engine::{
    dates::DateSpan,
    session::SheetField,
    units::{Category, UnitId},
    worksheets::{FuelField, LeaseField, MortgageField},
    CalcError,
};

mod en;
mod ja;
mod ko;
mod zh_cn;
mod zh_tw;

mod language;
pub use language::{Language, Locale};

impl Locale {
    pub fn text(self) -> &'static Catalog {
        match self {
            Self::En => &en::TEXT,
            Self::ZhTw => &zh_tw::TEXT,
            Self::ZhCn => &zh_cn::TEXT,
            Self::Ja => &ja::TEXT,
            Self::Ko => &ko::TEXT,
        }
    }
}

// Generate the iterable inventory and required fields together. Enum lookups
// use exhaustive matches in each translation, including the worksheet targets.
macro_rules! catalog {
    ($($group:ident: $ty:ident { $($key:ident),+ $(,)? }),+ $(,)?) => {
        $(
            #[derive(Clone, Copy)]
            pub struct $ty { $(pub $key: &'static str),+ }
        )+

        #[derive(Clone, Copy)]
        pub struct Catalog {
            $(pub $group:$ty,)+
            pub error:fn(CalcError)->&'static str,
            pub category:fn(Category)->&'static str,
            pub unit:fn(UnitId)->&'static str,
            pub field:fn(SheetField)->&'static str,
            pub span:fn(DateSpan)->String,
            pub count:fn(usize)->String,
            pub result:fn(&str)->String,
        }

        #[cfg(test)]
        impl Catalog {
            fn fixed(&self)->Vec<(String,String)> {
                vec![$($( (concat!(stringify!($group),".",stringify!($key)).into(),self.$group.$key.into()), )+)+]
            }
        }
    }
}
catalog! {
    menu: Menu { title, combined, language, automatic, view, edit, help, standard, scientific, programmer, statistics, appearance, always_on_top, history, grouping, basic, units, date, sheets, mortgage, lease, mpg, liters, copy, paste, copy_on_click, copy_on_equals, key_sounds, clear, about },
    panel: PanelText { degrees, radians, grads, add, empty, unit_from, unit_to, value, date_from, date_to, shift, years, months, days, solve, calculate, drag, click_to_copy, copied },
    appearance: Settings { heading, default, mono, keys, result, interface, reset, apply, cancel, failed },
    about: About { description, precedence, fonts, ok },
}

#[cfg(test)]
impl Catalog {
    pub fn messages(&self) -> Vec<(String, String)> {
        use acalc::engine::{session::SheetKind, units::units};
        let mut inventory = self.fixed();
        for err in [
            CalcError::DivideByZero,
            CalcError::InvalidInput,
            CalcError::Overflow,
        ] {
            inventory.push((format!("error.{err:?}"), (self.error)(err).into()));
        }
        for &category in Category::all() {
            inventory.push((
                format!("category.{category:?}"),
                (self.category)(category).into(),
            ));
            for unit in units(category) {
                inventory.push((format!("unit.{:?}", unit.id), (self.unit)(unit.id).into()));
            }
        }
        for sheet in [
            SheetKind::Mortgage,
            SheetKind::Lease,
            SheetKind::Mpg,
            SheetKind::LitersPer100,
        ] {
            for &field in sheet.fields() {
                inventory.push((format!("field.{field:?}"), (self.field)(field).into()));
            }
        }
        for (years, months, days, total_days) in [
            (0, 0, 0, 0),
            (1, 0, 0, 366),
            (0, 1, 1, 32),
            (0, 0, -1, -1),
            (-1, -2, -3, -431),
            (2, 3, 4, 824),
        ] {
            let span = DateSpan {
                years,
                months,
                days,
                total_days,
            };
            inventory.push((format!("span.{total_days}"), (self.span)(span)));
        }
        for count in [0, 1, 27] {
            inventory.push((format!("count.{count}"), (self.count)(count)));
        }
        inventory.push(("result".into(), (self.result)("-1.23e+45")));
        inventory
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acalc::engine::units::units;
    #[test]
    fn all_messages_and_numeric_arguments_are_present() {
        for locale in Locale::ALL {
            let (code, text) = (locale.code(), locale.text());
            let messages = text.messages();
            let mut keys = std::collections::HashSet::new();
            for (key, _) in &messages {
                assert!(keys.insert(key), "{code} duplicate {key}");
            }
            for (key, value) in &messages {
                assert!(
                    !value.trim().is_empty() && !value.contains(['{', '}']),
                    "{code} {key}: {value}"
                );
            }
            for (prefix, n) in [
                ("field.", 16),
                ("unit.", 75),
                ("category.", 11),
                ("error.", 3),
            ] {
                assert_eq!(
                    messages
                        .iter()
                        .filter(|(k, _)| k.starts_with(prefix))
                        .count(),
                    n
                );
            }
            for count in [0, 1, 27] {
                assert!((text.count)(count).contains(&count.to_string()));
            }
            assert!((text.result)("-1.23e+45").contains("-1.23e+45"));
            for sign in [-1, 1] {
                let span = DateSpan {
                    years: 2 * sign,
                    months: 3 * sign,
                    days: 4 * sign,
                    total_days: 824 * i64::from(sign),
                };
                let value = (text.span)(span);
                let numbers: Vec<i64> = value
                    .split(|c: char| !c.is_ascii_digit() && c != '-')
                    .filter_map(|word| word.parse().ok())
                    .collect();
                assert_eq!(
                    numbers,
                    [2, 3, 4, 824].map(|n| n * i64::from(sign)),
                    "{code} {value}"
                );
            }
        }
    }

    #[test]
    fn english_names_and_inflection() {
        use acalc::engine::session::SheetKind;
        let text = Locale::En.text();
        for e in [
            CalcError::InvalidInput,
            CalcError::Overflow,
            CalcError::DivideByZero,
        ] {
            assert_eq!((text.error)(e), e.message());
        }
        for kind in [
            SheetKind::Mortgage,
            SheetKind::Lease,
            SheetKind::Mpg,
            SheetKind::LitersPer100,
        ] {
            assert_eq!(
                kind.fields()
                    .iter()
                    .copied()
                    .map(text.field)
                    .collect::<Vec<_>>(),
                kind.labels()
            );
        }
        for &category in Category::all() {
            assert_eq!((text.category)(category), category.label());
            for unit in units(category) {
                assert_eq!((text.unit)(unit.id), unit.name);
            }
        }
        for (years, months, days, total_days, expected) in [
            (1, 0, 0, 366, "1 year, 0 months, 0 days (366 total days)"),
            (0, 0, -1, -1, "0 years, 0 months, -1 day (-1 total day)"),
            (
                -1,
                -1,
                -2,
                -398,
                "-1 year, -1 month, -2 days (-398 total days)",
            ),
            (2, 1, 1, 762, "2 years, 1 month, 1 day (762 total days)"),
        ] {
            assert_eq!(
                (text.span)(DateSpan {
                    years,
                    months,
                    days,
                    total_days
                }),
                expected
            );
        }
    }
}

#[test]
fn export_font_inventory() {
    use std::io::Write;
    let Some(path) = std::env::var_os("ACALC_GLYPHS") else {
        return;
    };
    let mut out = std::fs::File::create_new(path).unwrap();
    for locale in Locale::ALL {
        writeln!(out, "{}\tautonym\t{}", locale.code(), locale.name()).unwrap();
        let (code, catalog) = (locale.code(), locale.text());
        for (key, text) in catalog.messages() {
            writeln!(out, "{code}\t{key}\t{}", text.replace('\n', " ")).unwrap();
        }
    }
}

#[test]
fn chinese_units_keep_their_region_and_conversion() {
    use acalc::engine::{
        units::{convert, units},
        CalcNum,
    };
    use UnitId::*;
    for (locale, us, uk) in [
        (Locale::ZhTw, "美制加侖", "英制加侖"),
        (Locale::ZhCn, "美制加仑", "英制加仑"),
    ] {
        let name = locale.text().unit;
        assert_eq!(name(GallonsUs), us);
        assert_eq!(name(GallonsUk), uk);
        assert_eq!(name(FluidOuncesUs), "美制液量盎司");
        assert_eq!(name(FluidOuncesUk), "英制液量盎司");
        assert_eq!(name(Ounces), "盎司");
        assert_eq!(name(TroyOunces), "金衡盎司");
        assert!(name(ShortTons).starts_with('短'));
        assert!(name(LongTons).starts_with(['長', '长']));
        let find = |id| units(Category::Volume).iter().find(|u| u.id == id).unwrap();
        for (id, value) in [(GallonsUs, "3.785411784"), (GallonsUk, "4.54609")] {
            assert_eq!(
                convert(&CalcNum::one(), find(id), find(Liters)),
                CalcNum::parse(value)
            );
        }
        assert_eq!(
            locale
                .text()
                .messages()
                .iter()
                .map(|m| &m.0)
                .collect::<Vec<_>>(),
            Locale::En
                .text()
                .messages()
                .iter()
                .map(|m| &m.0)
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn japanese_calendar_and_count() {
    let text = Locale::Ja.text();
    for months in [0, 1, 3, -3] {
        let total_days = i64::from(months) * 30;
        let span = DateSpan {
            years: 0,
            months,
            days: 0,
            total_days,
        };
        assert_eq!(
            (text.span)(span),
            format!("0 年 {months} か月 0 日（合計 {total_days} 日）")
        );
    }
    assert_eq!((text.count)(1), "データ（1 件）");
    for (key, text) in text.messages() {
        assert!(!text.contains(['\u{3099}', '\u{309a}']), "ja {key}");
    }
}

#[test]
fn korean_uses_composed_syllables_and_preserves_units() {
    let text = Locale::Ko.text();
    for (key, value) in text.messages() {
        assert!(!value.chars().any(|ch|matches!(ch as u32,0x1100..=0x11ff|0x3130..=0x318f|0xa960..=0xa97f|0xd7b0..=0xd7ff)),"ko {key}: {value}");
    }
    assert_eq!(
        (text.span)(DateSpan {
            years: -1,
            months: -2,
            days: -3,
            total_days: -431
        }),
        "-1년 -2개월 -3일(총 -431일)"
    );
    assert_eq!((text.count)(0), "데이터 0개");
    assert_eq!((text.result)("-12.3"), "결과: -12.3");
}
