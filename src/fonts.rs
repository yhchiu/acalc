//! Static faces in lookup order. No filesystem or platform font discovery.
use crate::i18n::Locale;
use eframe::egui::{FontData, FontDefinitions, FontFamily, FontTweak};

pub const UBUNTU: &[u8] = include_bytes!("../fonts/Ubuntu-Regular.ttf");
pub const MONO: &[u8] = include_bytes!("../fonts/JetBrainsMonoNL-Regular.ttf");

// Included in both portable executables, accessible offline from Help.
pub const LICENSES: &str = concat!(
    "Ubuntu Regular\n",
    include_str!("../fonts/Ubuntu-LICENSE.txt"),
    "\nJetBrains Mono NL Regular\n",
    include_str!("../fonts/JetBrainsMono-LICENSE.txt"),
    "\n",
    include_str!("../fonts/NotoSansCJK-LICENSE.txt"),
    "\nNoto Emoji\n",
    include_str!("../fonts/NotoEmoji-LICENSE.txt"),
    "\nEmoji Icon Font\n",
    include_str!("../fonts/emoji-icon-LICENSE.txt"),
);

pub fn name_family(locale: Locale) -> FontFamily {
    if locale == Locale::En {
        FontFamily::Proportional
    } else {
        FontFamily::Name(locale.code().into())
    }
}

#[cfg(test)]
pub fn definitions() -> FontDefinitions {
    for_locale(Locale::En)
}

pub fn for_locale(locale: Locale) -> FontDefinitions {
    let mut defs = FontDefinitions::empty();
    for (name, bytes, scale) in [
        ("Ubuntu", UBUNTU, 1.0),
        ("JetBrains", MONO, 1.0),
        ("Noto", epaint_default_fonts::NOTO_EMOJI_REGULAR, 0.81),
        ("Icons", epaint_default_fonts::EMOJI_ICON, 0.90),
    ] {
        defs.font_data.insert(
            name.into(),
            FontData::from_static(bytes).tweak(FontTweak {
                scale,
                ..Default::default()
            }),
        );
    }
    for (region, bytes) in [
        (
            Locale::ZhTw,
            include_bytes!("../fonts/acalc-zh-TW.otf").as_slice(),
        ),
        (
            Locale::ZhCn,
            include_bytes!("../fonts/acalc-zh-CN.otf").as_slice(),
        ),
        (
            Locale::Ja,
            include_bytes!("../fonts/acalc-ja.otf").as_slice(),
        ),
        (
            Locale::Ko,
            include_bytes!("../fonts/acalc-ko.otf").as_slice(),
        ),
    ] {
        // egui centers fallback faces by line height. Align the CJK baseline
        // with Ubuntu and JetBrains after that adjustment.
        defs.font_data.insert(
            region.code().into(),
            FontData::from_static(bytes).tweak(FontTweak {
                baseline_offset_factor: -0.05,
                ..Default::default()
            }),
        );
        defs.families.insert(
            name_family(region),
            vec![region.code().into(), "Ubuntu".into()],
        );
    }
    for (family, first, second) in [
        (FontFamily::Proportional, "Ubuntu", "JetBrains"),
        (FontFamily::Monospace, "JetBrains", "Ubuntu"),
    ] {
        let mut order = vec![first.into(), second.into()];
        if locale != Locale::En {
            order.push(locale.code().into());
        }
        order.extend(["Noto".into(), "Icons".into()]);
        defs.families.insert(family, order);
    }
    defs
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{text::Fonts, Color32, FontId};
    use ttf_parser::Face;

    fn check_source(
        defs: &FontDefinitions,
        fonts: &Fonts,
        id: &FontId,
        locale: Locale,
        key: &str,
        text: &str,
    ) -> Result<(), String> {
        let order = &defs.families[&id.family];
        let faces = order
            .iter()
            .map(|name| Face::parse(&defs.font_data[name].font, 0).unwrap())
            .collect::<Vec<_>>();
        for c in text.chars().filter(|c| !c.is_control()) {
            let found = faces
                .iter()
                .position(|f| f.glyph_index(c).is_some_and(|gid| gid.0 != 0));
            let regional = matches!(c as u32,0x3000..=0x9fff|0xac00..=0xd7af|0xff00..=0xffef);
            if found.is_none()
                || !fonts.has_glyph(id, c)
                || (regional && order[found.unwrap()] != locale.code())
            {
                return Err(format!(
                    "{} {key} U+{:04X} {c} expected {} in {order:?}",
                    locale.code(),
                    c as u32,
                    locale.code()
                ));
            }
        }
        Ok(())
    }

    #[test]
    fn regional_faces_cover_messages_and_all_language_names() {
        for locale in Locale::ALL {
            let defs = for_locale(locale);
            let fonts = Fonts::new(1., 4096, defs.clone());
            for name in Locale::ALL {
                let id = FontId::new(18., name_family(name));
                check_source(&defs, &fonts, &id, name, "autonym", name.name()).unwrap();
            }
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                let id = FontId::new(14., family);
                if locale != Locale::En {
                    check_source(&defs, &fonts, &id, locale, "region", "骨返").unwrap();
                    let g = fonts.layout_no_wrap("0骨返9".into(), id.clone(), Color32::BLACK);
                    assert!(g.rows[0].visuals.mesh.vertices.len() >= 16, "{locale:?}");
                    assert!(
                        g.rect.expand(1.).contains_rect(g.mesh_bounds),
                        "{locale:?} {:?} {:?}",
                        g.rect,
                        g.mesh_bounds
                    );
                }
                if locale == Locale::Ko {
                    let mixed = "결과: -12.3 연료 소비량(L/100 km)";
                    let g = fonts.layout_no_wrap(mixed.into(), id.clone(), Color32::BLACK);
                    assert!(
                        g.rect.expand(1.).contains_rect(g.mesh_bounds),
                        "{:?} {:?}",
                        g.rect,
                        g.mesh_bounds
                    );
                }
                for (key, text) in locale.text().messages() {
                    check_source(&defs, &fonts, &id, locale, &key, &text).unwrap();
                }
            }
        }
    }

    #[test]
    fn coverage_reports_the_missing_face_and_message() {
        let mut defs = for_locale(Locale::Ja);
        let id = FontId::proportional(14.);
        defs.families
            .get_mut(&id.family)
            .unwrap()
            .retain(|n| n != "ja");
        let fonts = Fonts::new(1., 4096, defs.clone());
        let error = check_source(&defs, &fonts, &id, Locale::Ja, "menu.title", "日").unwrap_err();
        assert!(error.contains("ja menu.title U+65E5") && error.contains("expected ja"));
    }

    const SIGNS: &str = "°±²³×̄Σπσ…√−÷←↑→↓⏵✔";
    const EXAMPLE: &str = "0/O 1/I/l −-±×÷√πΣσ²³ 1.23E-45";

    #[test]
    fn font_metrics_and_fixed_width_columns() {
        for (data, metrics, chars, width) in [
            (UBUNTU, (1000, 932, -189, 28, 693, 520), "0123456789", 564),
            (
                MONO,
                (1000, 1020, -300, 0, 730, 550),
                "0123456789ABCDEF ,.-+E",
                600,
            ),
        ] {
            let font = Face::parse(data, 0).unwrap();
            assert_eq!(
                (
                    font.units_per_em(),
                    font.ascender(),
                    font.descender(),
                    font.line_gap(),
                    font.capital_height().unwrap(),
                    font.x_height().unwrap()
                ),
                metrics
            );
            for ch in chars.chars() {
                assert_eq!(
                    font.glyph_hor_advance(font.glyph_index(ch).unwrap()),
                    Some(width),
                    "{ch}"
                );
            }
        }
    }

    #[test]
    fn every_interface_glyph_has_a_real_source() {
        let defs = definitions();
        let fonts = Fonts::new(1.0, 4096, defs.clone());
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let order = &defs.families[&family];
            let faces: Vec<_> = order
                .iter()
                .map(|name| Face::parse(&defs.font_data[name].font, 0).unwrap())
                .collect();
            let id = FontId::new(14.0, family);
            for ch in (' '..='~').chain(SIGNS.chars()) {
                let index = faces
                    .iter()
                    .position(|face| face.glyph_index(ch).is_some_and(|g| g.0 != 0))
                    .unwrap_or_else(|| panic!("Missing {ch:?} in {order:?}"));
                assert!(fonts.has_glyph(&id, ch));
                if index > 0 {
                    println!("{} {ch:?} -> {}", order[0], order[index]);
                }
            }
        }
    }

    #[test]
    fn compare_egui_layouts_at_fixed_sizes() {
        for stage in 0..=2 {
            let mut defs = definitions();
            if stage == 0 {
                defs.font_data.insert(
                    "Ubuntu".into(),
                    FontData::from_static(epaint_default_fonts::UBUNTU_LIGHT),
                );
            }
            if stage < 2 {
                defs.font_data.insert(
                    "JetBrains".into(),
                    FontData::from_static(epaint_default_fonts::HACK_REGULAR),
                );
            }
            let fonts = Fonts::new(1.0, 4096, defs);
            for id in [
                FontId::proportional(14.0),
                FontId::monospace(14.0),
                FontId::proportional(42.0),
                FontId::monospace(40.0),
            ] {
                assert!(fonts.has_glyphs(&id, EXAMPLE));
                let galley = fonts.layout_no_wrap(EXAMPLE.to_owned(), id.clone(), Color32::BLACK);
                assert_eq!(galley.rows.len(), 1);
                println!(
                    "{stage} {id:?} {:?} height {}",
                    galley.size(),
                    fonts.row_height(&id)
                );
            }
        }
    }
}
