//! Static faces in lookup order. No filesystem or platform font discovery.
use eframe::egui::{FontData, FontDefinitions, FontFamily, FontTweak};

pub const UBUNTU: &[u8] = include_bytes!("../fonts/Ubuntu-Regular.ttf");
pub const MONO: &[u8] = include_bytes!("../fonts/JetBrainsMonoNL-Regular.ttf");

// Included in both portable executables, accessible offline from Help.
pub const LICENSES: &str = concat!(
    "Ubuntu Regular\n",
    include_str!("../fonts/Ubuntu-LICENSE.txt"),
    "\nJetBrains Mono NL Regular\n",
    include_str!("../fonts/JetBrainsMono-LICENSE.txt"),
    "\nNoto Emoji\n",
    include_str!("../fonts/NotoEmoji-LICENSE.txt"),
    "\nEmoji Icon Font\n",
    include_str!("../fonts/emoji-icon-LICENSE.txt"),
);

pub fn definitions() -> FontDefinitions {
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
    for (family, first, second) in [
        (FontFamily::Proportional, "Ubuntu", "JetBrains"),
        (FontFamily::Monospace, "JetBrains", "Ubuntu"),
    ] {
        defs.families.insert(
            family,
            [first, second, "Noto", "Icons"].map(String::from).into(),
        );
    }
    defs
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{text::Fonts, Color32, FontId};
    use ttf_parser::Face;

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
