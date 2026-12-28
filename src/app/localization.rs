//! Exercise the actual painted labels, including the selected font stack.
use super::*;
use crate::i18n::Locale;
use acalc::engine::{dates::DateSpan, CalcError};

fn localized(ctx: &egui::Context, typo: Typography, locale: Locale) -> CalculatorApp {
    let mut app = CalculatorApp::start(
        ctx,
        Session::new(),
        Instant::now(),
        typo.desktop,
        Preferences {
            appearance: typo.prefs,
            language: Language::Manual(locale),
            ..Default::default()
        },
        locale,
        true,
    );
    app.path = None;
    app
}

fn frame(
    ctx: &egui::Context,
    app: &mut CalculatorApp,
    min: bool,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mode = app.session.mode();
    let panel = app.session.panel();
    let size = if min {
        app.typo.min_window_size(mode, panel)
    } else {
        app.typo.window_size(mode, panel)
    };
    ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ctx| app.show(ctx),
    )
}

fn labels(output: &egui::FullOutput) -> impl Iterator<Item = (&egui::epaint::TextShape, Rect)> {
    output.shapes.iter().filter_map(|s| match &s.shape {
        egui::Shape::Text(t) => Some((t, s.clip_rect)),
        _ => None,
    })
}

fn expect(out: &egui::FullOutput, label: &str) {
    assert!(
        labels(out).any(|(t, _)| t.galley.text() == label),
        "missing {label} in {:?}",
        labels(out)
            .map(|(t, _)| t.galley.text())
            .collect::<Vec<_>>()
    );
}

#[test]
fn mode_layout_matrix() {
    // Sweep individual controls, then the low and high extremes together.
    let configurations = [
        (14., 100, 100, 100),
        (18., 100, 100, 100),
        (14., 100, 100, 125),
        (14., 100, 100, 150),
        (14., 100, 100, 175),
        (14., 100, 100, 200),
        (14., 80, 100, 100),
        (14., 150, 100, 100),
        (14., 100, 80, 100),
        (14., 100, 150, 100),
        (18., 80, 80, 100),
        (18., 150, 150, 200),
    ];
    for locale in Locale::ALL {
        for monospace in [false, true] {
            for (menu, keys, result, zoom) in configurations {
                let mut typo = Typography::initial(Appearance {
                    monospace,
                    keys,
                    result,
                    zoom,
                });
                typo.desktop.menu = menu;
                let ctx = egui::Context::default();
                let mut app = localized(&ctx, typo, locale);
                for mode in [
                    Mode::Standard,
                    Mode::Scientific,
                    Mode::Programmer,
                    Mode::Statistics,
                ] {
                    app.session.set_mode(mode);
                    for min in [true, false] {
                        let out = frame(&ctx, &mut app, min, vec![]);
                        assert_eq!(out.pixels_per_point, typo.prefs.zoom_factor());
                        expect(&out, app.text.menu.view);
                        match mode {
                            Mode::Scientific => expect(&out, app.text.panel.radians),
                            Mode::Statistics => {
                                expect(&out, app.text.panel.add);
                                expect(&out, &(app.text.count)(0));
                            }
                            Mode::Programmer => expect(&out, "Qword"),
                            Mode::Standard => expect(&out, "MC"),
                        }
                        let mut bounds = vec![];
                        for (t, clip) in labels(&out) {
                            let area = Rect::from_min_size(t.pos, t.galley.size());
                            assert!(
                                clip.expand(1.).contains_rect(area),
                                "{locale:?} {mode:?} {min} {menu} {keys} {result} {zoom} {monospace} {} {area:?} {clip:?}",
                                t.galley.text()
                            );
                            assert!(
                                bounds
                                    .iter()
                                    .all(|other: &Rect| !other.intersects(area.shrink(0.6))),
                                "overlap {locale:?} {mode:?} {} {area:?}",
                                t.galley.text()
                            );
                            bounds.push(area);
                        }
                    }
                }
                app.session.set_mode(Mode::Standard);
                for panel in [
                    Panel::History,
                    Panel::Units,
                    Panel::Date,
                    Panel::Mortgage,
                    Panel::Lease,
                    Panel::Mpg,
                    Panel::LitersPer100,
                ] {
                    app.session.apply(Command::SetPanel(panel));
                    for min in [true, false] {
                        let out = frame(&ctx, &mut app, min, vec![]);
                        let heading = match panel {
                            Panel::History => app.text.panel.empty,
                            Panel::Units => app.text.panel.unit_to,
                            Panel::Date => app.text.panel.date_to,
                            _ => app.text.panel.solve,
                        };
                        expect(&out, heading);
                        if let Some(sheet) = app.session.sheet() {
                            for &field in sheet.kind.fields() {
                                target_position(
                                    &out,
                                    app.text.panel.solve,
                                    (app.text.field)(field),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

fn target_position(out: &egui::FullOutput, solve: &str, label: &str) -> egui::Pos2 {
    let (t, clip) = labels(out)
        .skip_while(|(t, _)| t.galley.text() != solve)
        .find(|(t, _)| t.galley.text() == label)
        .unwrap_or_else(|| panic!("missing {label}"));
    let bounds = Rect::from_min_size(t.pos, t.galley.size());
    assert!(
        clip.expand(1.).contains_rect(bounds),
        "{label} {bounds:?} {clip:?}"
    );
    bounds.center()
}

fn click_target(ctx: &egui::Context, app: &mut CalculatorApp, min: bool, label: &str) {
    let out = frame(ctx, app, min, vec![]);
    let pos = target_position(&out, app.text.panel.solve, label);
    frame(ctx, app, min, vec![egui::Event::PointerMoved(pos)]);
    click_at(ctx, app, min, pos);
}

#[test]
fn all_panels_dialogs_and_errors() {
    for locale in Locale::ALL {
        let text = locale.text();
        let m = text.menu;
        assert!(!m.title.is_empty());
        for monospace in [false, true] {
            let ctx = egui::Context::default();
            let typo = Typography::initial(Appearance {
                monospace,
                ..Default::default()
            });
            let mut app = localized(&ctx, typo, locale);
            for (panel, title) in [
                (Panel::History, m.history),
                (Panel::Units, m.units),
                (Panel::Date, m.date),
                (Panel::Mortgage, m.mortgage),
                (Panel::Lease, m.lease),
                (Panel::Mpg, m.mpg),
                (Panel::LitersPer100, m.liters),
            ] {
                app.session.apply(Command::SetPanel(panel));
                for min in [true, false] {
                    let out = frame(&ctx, &mut app, min, vec![]);
                    expect(&out, title);
                    match panel {
                        Panel::History => expect(&out, text.panel.empty),
                        Panel::Units => expect(&out, text.panel.unit_from),
                        Panel::Date => expect(
                            &out,
                            &(text.span)(DateSpan {
                                years: 0,
                                months: 0,
                                days: 0,
                                total_days: 0,
                            }),
                        ),
                        _ => {
                            expect(&out, text.panel.solve);
                            let fields = app.session.sheet().unwrap().kind.fields();
                            for (index, &field) in fields.iter().enumerate() {
                                click_target(&ctx, &mut app, min, (text.field)(field));
                                assert_eq!(
                                    app.session.sheet().unwrap().unknown,
                                    index,
                                    "{locale:?} {panel:?} {min} {field:?}"
                                );
                            }
                        }
                    }
                }
            }
            app.session.apply(Command::SetPanel(Panel::None));
            for error in [
                CalcError::InvalidInput,
                CalcError::DivideByZero,
                CalcError::Overflow,
            ] {
                app.session.apply(Command::Clear);
                match error {
                    CalcError::InvalidInput => app.session.paste("?"),
                    CalcError::DivideByZero => {
                        for cmd in [
                            Command::Digit(1),
                            Command::Div,
                            Command::Digit(0),
                            Command::Equals,
                        ] {
                            app.session.apply(cmd);
                        }
                    }
                    CalcError::Overflow => {
                        app.session.set_mode(Mode::Scientific);
                        app.session.paste("10000");
                        app.session.apply(Command::TenPow);
                    }
                }
                let out = frame(&ctx, &mut app, true, vec![]);
                let (t, clip) = labels(&out)
                    .find(|(t, _)| t.galley.text() == (text.error)(error))
                    .unwrap();
                assert_eq!(t.galley.job.sections[0].format.color, theme::ERROR_TEXT);
                assert!(
                    clip.expand(1.)
                        .contains_rect(Rect::from_min_size(t.pos, t.galley.size()))
                        || labels(&out).any(|(t, _)| t.galley.text() == "←")
                );
            }
            app.session.set_mode(Mode::Standard);
            app.draft = Some(typo.prefs);
            let out = frame(&ctx, &mut app, true, vec![]);
            expect(&out, text.appearance.heading);
            expect(&out, text.appearance.mono);
            app.draft = None;
            app.about = true;
            frame(&ctx, &mut app, true, vec![]);
            let out = frame(&ctx, &mut app, true, vec![]);
            expect(&out, text.about.fonts);
            expect(&out, text.about.description);
            app.about = false;
            app.save_failed = true;
            frame(&ctx, &mut app, true, vec![]);
            expect(&frame(&ctx, &mut app, true, vec![]), text.appearance.failed);
        }
    }
}

#[test]
fn traditional_chinese_date_span() {
    let span = Locale::ZhTw.text().span;
    assert_eq!(
        span(DateSpan {
            years: 1,
            months: 0,
            days: 0,
            total_days: 366
        }),
        "1 年 0 個月 0 天（共 366 天）"
    );
    assert_eq!(
        span(DateSpan {
            years: -1,
            months: 0,
            days: 0,
            total_days: -366
        }),
        "-1 年 0 個月 0 天（共 -366 天）"
    );
}

#[test]
fn worksheet_labels_select_the_same_numeric_inputs() {
    for language in [Locale::ZhTw, Locale::ZhCn, Locale::Ko] {
        let ctx = egui::Context::default();
        let mut app = localized(&ctx, Typography::initial(Appearance::default()), language);
        for (panel, inputs, target, labels, answer) in [
            (
                Panel::Mortgage,
                &["1200", "360", "1", "0", "70"][..],
                1,
                ["頭期款", "首付款", "자기자금(대출 제외)"],
                "360",
            ),
            (
                Panel::Lease,
                &["30000", "15000", "36", "4", "0"],
                4,
                ["每月租金", "月租金", "월 리스료"],
                "491.6666666666667",
            ),
            (
                Panel::Mpg,
                &["300", "10", "30"],
                1,
                ["用油量（加侖）", "耗油量（加仑）", "연료 사용량(갤런)"],
                "10",
            ),
            (
                Panel::LitersPer100,
                &["500", "35", "7"],
                2,
                [
                    "油耗（L/100 km）",
                    "百公里油耗（L/100 km）",
                    "연료 소비량(L/100 km)",
                ],
                "7",
            ),
        ] {
            app.session.apply(Command::SetPanel(panel));
            let form = app.session.sheet_mut().unwrap();
            form.values = inputs.iter().map(|v| v.to_string()).collect();
            form.unknown = 0;
            let label = match language {
                Locale::ZhTw => labels[0],
                Locale::ZhCn => labels[1],
                _ => labels[2],
            };
            click_target(&ctx, &mut app, true, label);
            let sheet = app.session.sheet().unwrap();
            assert_eq!(sheet.unknown, target);
            assert_eq!(sheet.result, answer);
            if panel == Panel::Lease {
                let term = match language {
                    Locale::ZhTw | Locale::ZhCn => "租期（月）",
                    _ => "리스 기간(개월)",
                };
                click_target(&ctx, &mut app, true, term);
                assert_eq!(app.session.sheet().unwrap().unknown, 2);
            }
        }
    }
}

fn click_at(
    ctx: &egui::Context,
    app: &mut CalculatorApp,
    min: bool,
    pos: egui::Pos2,
) -> egui::FullOutput {
    let button = |pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: egui::Modifiers::NONE,
    };
    frame(ctx, app, min, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, app, min, vec![button(true)]);
    frame(ctx, app, min, vec![button(false)])
}

fn label_rect(out: &egui::FullOutput, label: &str) -> Rect {
    let (t, clip) = labels(out)
        .find(|(t, _)| t.galley.text() == label)
        .unwrap_or_else(|| panic!("missing {label}"));
    let rect = Rect::from_min_size(t.pos, t.galley.size());
    assert!(
        clip.expand(1.).contains_rect(rect),
        "{label} {rect:?} {clip:?}"
    );
    rect
}

#[test]
fn click_copies_only_values_and_confirms_briefly_in_each_language() {
    for locale in Locale::ALL {
        let ctx = egui::Context::default();
        let mut app = localized(&ctx, Typography::initial(Appearance::default()), locale);
        app.session.paste("42");
        let out = frame(&ctx, &mut app, true, vec![]);
        let number = label_rect(&out, "42");
        let pos = pos2(layout::MARGIN + 4., number.center().y);
        assert!(!number.contains(pos));
        let hover = frame(&ctx, &mut app, true, vec![egui::Event::PointerMoved(pos)]);
        assert_eq!(
            hover.platform_output.cursor_icon,
            egui::CursorIcon::PointingHand
        );
        assert!(hover.platform_output.copied_text.is_empty());
        let out = click_at(&ctx, &mut app, true, pos);
        assert_eq!(out.platform_output.copied_text, "42");
        let confirmation = format!("✔ {}", app.text.panel.copied);
        label_rect(&out, &confirmation);
        let later = ctx.run(
            egui::RawInput {
                time: Some(ctx.input(|i| i.time) + 1.1),
                ..Default::default()
            },
            |ctx| app.show(ctx),
        );
        assert!(!labels(&later).any(|(t, _)| t.galley.text() == confirmation));

        let corner = pos2(
            layout::MARGIN + 6.,
            app.typo.menu_height() + layout::MARGIN + 6.,
        );
        assert_eq!(
            click_at(&ctx, &mut app, true, corner)
                .platform_output
                .copied_text,
            "42"
        );

        app.session.paste("?");
        let out = frame(&ctx, &mut app, true, vec![]);
        let error = (app.text.error)(CalcError::InvalidInput);
        let pos = label_rect(&out, error).center();
        let out = click_at(&ctx, &mut app, true, pos);
        assert!(out.platform_output.copied_text.is_empty());
        expect(&out, error);
    }
}

#[test]
fn view_menu_changes_window_level_once_and_preserves_the_calculation() {
    let dir = std::env::temp_dir().join(format!("acalc-top-{}", std::process::id()));
    let path = dir.join("appearance.ini");
    for locale in Locale::ALL {
        let ctx = egui::Context::default();
        let mut app = localized(&ctx, Typography::initial(Appearance::default()), locale);
        app.path = Some(path.clone());
        app.session.paste("12");
        app.session.apply(Command::Add);
        let m = app.text.menu;
        for level in [WindowLevel::AlwaysOnTop, WindowLevel::Normal] {
            let out = frame(&ctx, &mut app, true, vec![]);
            assert!(window_levels(&out).is_empty());
            click_at(&ctx, &mut app, true, label_rect(&out, m.view).center());
            let out = frame(&ctx, &mut app, true, vec![]);
            let pos = label_rect(&out, m.always_on_top).center();
            let out = click_at(&ctx, &mut app, true, pos);
            assert_eq!(window_levels(&out), [level]);
            let saved = Preferences::read(&path).unwrap();
            assert_eq!(saved.always_on_top, level == WindowLevel::AlwaysOnTop);
            assert_eq!(saved.language, Language::Manual(locale));
        }
        app.session.paste("30");
        app.session.apply(Command::Equals);
        assert_eq!(app.session.display(), "42");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

fn window_levels(out: &egui::FullOutput) -> Vec<WindowLevel> {
    out.viewport_output[&egui::ViewportId::ROOT]
        .commands
        .iter()
        .filter_map(|command| match command {
            ViewportCommand::WindowLevel(level) => Some(*level),
            _ => None,
        })
        .collect()
}

#[test]
fn restores_the_saved_level_once_only_on_supported_desktops() {
    for supported in [true, false] {
        let ctx = egui::Context::default();
        let mut app = CalculatorApp::start(
            &ctx,
            Session::new(),
            Instant::now(),
            Desktop::resolve(None, None),
            Preferences {
                always_on_top: true,
                ..Default::default()
            },
            Locale::En,
            supported,
        );
        let out = frame(&ctx, &mut app, false, vec![]);
        assert_eq!(
            window_levels(&out),
            supported.then_some(WindowLevel::AlwaysOnTop).as_slice()
        );
        click_at(&ctx, &mut app, false, label_rect(&out, "View").center());
        let out = frame(&ctx, &mut app, false, vec![]);
        assert!(window_levels(&out).is_empty());
        let m = app.text.menu;
        let above = label_rect(
            &out,
            if supported {
                m.always_on_top
            } else {
                m.appearance
            },
        );
        let basic = label_rect(&out, m.basic);
        assert!(basic.bottom() < label_rect(&out, m.history).top());
        assert!(out.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::LineSegment { points: [a, b], .. }
                if a.y == b.y && a.y > above.bottom() && a.y < basic.top()
        )));
        assert_eq!(
            labels(&out).any(|(t, _)| t.galley.text() == "Always on top"),
            supported
        );
        assert!(app.always_on_top);
    }
}

#[test]
fn edit_menu_saves_key_sounds_in_every_language() {
    let dir = std::env::temp_dir().join(format!("acalc-sound-{}", std::process::id()));
    let path = dir.join("appearance.ini");
    for locale in Locale::ALL {
        let ctx = egui::Context::default();
        let mut app = localized(&ctx, Typography::initial(Appearance::default()), locale);
        app.path = Some(path.clone());
        let m = app.text.menu;
        assert!(!app.key_sounds);
        for enabled in [true, false] {
            for label in [m.edit, m.key_sounds] {
                let out = frame(&ctx, &mut app, true, vec![]);
                click_at(&ctx, &mut app, true, label_rect(&out, label).center());
            }
            assert_eq!(app.key_sounds, enabled);
            let prefs = Preferences::read(&path).unwrap();
            assert_eq!(prefs.key_sounds, enabled);
            assert_eq!(prefs.copy, Default::default());
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn closing_each_side_panel_keeps_the_calculator_mode_and_value() {
    let ctx = egui::Context::default();
    let typo = Typography::initial(Appearance::default());
    let mut app = localized(&ctx, typo, Locale::En);
    app.session.set_mode(Mode::Scientific);
    app.session.paste("42");
    let menu = app.text.menu;
    for (panel, title) in [
        (Panel::History, menu.history),
        (Panel::Units, menu.units),
        (Panel::Date, menu.date),
        (Panel::Mortgage, menu.mortgage),
        (Panel::Lease, menu.lease),
        (Panel::Mpg, menu.mpg),
        (Panel::LitersPer100, menu.liters),
    ] {
        app.session.apply(Command::SetPanel(panel));
        let out = frame(&ctx, &mut app, true, vec![]);
        let heading = label_rect(&out, title);
        let close = label_rect(&out, "×");
        assert!(close.left() > heading.right());
        assert!(heading.y_range().contains(close.center().y));
        click_at(&ctx, &mut app, true, close.center());
        assert_eq!(app.session.panel(), Panel::None, "{panel:?}");
        assert_eq!(app.session.mode(), Mode::Scientific);
        assert_eq!(app.session.display(), "42");
    }
}

#[test]
fn tab_selects_side_panel_numbers_for_replacement() {
    for panel in [
        Panel::Units,
        Panel::Date,
        Panel::Mortgage,
        Panel::Lease,
        Panel::Mpg,
        Panel::LitersPer100,
    ] {
        let ctx = egui::Context::default();
        let mut app = localized(&ctx, Typography::initial(Appearance::default()), Locale::En);
        app.session.apply(Command::SetPanel(panel));
        let tab_events = |shift| {
            [true, false].map(|pressed| egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers {
                    shift,
                    ..Default::default()
                },
            })
        };
        let tab = |app: &mut CalculatorApp, shift| {
            frame(&ctx, app, false, tab_events(shift).into());
            frame(&ctx, app, false, vec![]);
        };
        let type_value = |app: &mut CalculatorApp, value: &str| {
            assert!(app.editing_panel, "{panel:?}");
            frame(&ctx, app, false, vec![egui::Event::Text(value.into())]);
            assert_eq!(app.session.display(), "0");
        };
        frame(&ctx, &mut app, false, vec![]);
        for _ in 0..16 {
            tab(&mut app, false);
            if app.editing_panel {
                break;
            }
        }
        type_value(&mut app, "2024");
        match panel {
            Panel::Units => {
                assert_eq!(app.session.unit_form().unwrap().input, "2024");
                tab(&mut app, false);
                let out = frame(&ctx, &mut app, false, vec![]);
                let left = label_rect(&out, "2024").left_center();
                click_at(&ctx, &mut app, false, left);
                type_value(&mut app, "9");
                assert_eq!(app.session.unit_form().unwrap().input, "92024");
            }
            Panel::Date => {
                for value in ["2", "29", "2024", "3", "1", "0", "0", "-1"] {
                    tab(&mut app, false);
                    type_value(&mut app, value);
                }
                let (form, result) = app.session.date_form_with_result().unwrap();
                assert_eq!(result.difference.unwrap().total_days, 1);
                assert_eq!(form.shifted, "2024-02-28");
                tab(&mut app, true);
                type_value(&mut app, "12");
                assert_eq!(app.session.date_form().unwrap().add_months, "12");
            }
            _ => {
                let mut events = tab_events(false).to_vec();
                events.push(egui::Event::Text("7.5".into()));
                frame(&ctx, &mut app, false, events);
                assert_eq!(app.session.sheet().unwrap().values[..2], ["2024", "7.5"]);
            }
        }
    }
}

#[test]
fn edit_menu_saves_independent_copy_settings_and_keeps_manual_copy_available() {
    let dir = std::env::temp_dir().join(format!("acalc-click-{}", std::process::id()));
    let path = dir.join("appearance.ini");
    for locale in Locale::ALL {
        let ctx = egui::Context::default();
        let mut app = localized(&ctx, Typography::initial(Appearance::default()), locale);
        app.path = Some(path.clone());
        app.session.paste("42");
        let m = app.text.menu;
        for label in [m.edit, m.copy_on_click, m.edit, m.copy_on_equals] {
            let out = frame(&ctx, &mut app, true, vec![]);
            click_at(&ctx, &mut app, true, label_rect(&out, label).center());
        }
        assert!(!app.save_failed);
        let saved = Preferences::read(&path).unwrap();
        assert!(!saved.copy.on_click && saved.copy.on_equals);
        let out = frame(&ctx, &mut app, true, vec![]);
        let pos = label_rect(&out, "42").center();
        let out = click_at(&ctx, &mut app, true, pos);
        assert!(out.platform_output.copied_text.is_empty());
        assert_ne!(
            out.platform_output.cursor_icon,
            egui::CursorIcon::PointingHand
        );
        let manual = frame(&ctx, &mut app, true, vec![egui::Event::Copy]);
        assert_eq!(manual.platform_output.copied_text, "42");

        let out = frame(&ctx, &mut app, true, vec![egui::Event::Text("+8".into())]);
        assert!(out.platform_output.copied_text.is_empty());
        let equals = label_rect(&out, "=").center();
        let out = click_at(&ctx, &mut app, true, equals);
        assert_eq!(out.platform_output.copied_text, "50");
        let out = frame(&ctx, &mut app, true, vec![]);
        expect(&out, &format!("✔ {}", app.text.panel.copied));
        assert!(out.platform_output.copied_text.is_empty());
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn japanese_shortcuts_and_long_unit_are_selectable() {
    let ctx = egui::Context::default();
    let mut typo = Typography::initial(Appearance::default());
    typo.desktop.menu = 18.;
    let mut app = localized(&ctx, typo, Locale::Ja);
    let mut click = |label: &str| {
        let out = frame(&ctx, &mut app, true, vec![]);
        click_at(&ctx, &mut app, true, label_rect(&out, label).center());
    };
    click("表示");
    let out = frame(&ctx, &mut app, true, vec![]);
    let mode = label_rect(&out, "プログラマー");
    assert!(mode.right() < label_rect(&out, "Alt+3").left());
    click_at(&ctx, &mut app, true, mode.center());
    assert_eq!(app.session.mode(), Mode::Programmer);
    app.session.set_mode(Mode::Standard);
    app.session.apply(Command::SetPanel(Panel::Units));
    let f = app.session.unit_form_mut().unwrap();
    f.category = Category::Area;
    f.from_index = 1;
    let out = frame(&ctx, &mut app, true, vec![]);
    click_at(
        &ctx,
        &mut app,
        true,
        label_rect(&out, "平方メートル").center(),
    );
    let out = frame(&ctx, &mut app, true, vec![]);
    click_at(
        &ctx,
        &mut app,
        true,
        label_rect(&out, "平方センチメートル").center(),
    );
    assert_eq!(app.session.unit_form().unwrap().from_index, 0);
}

fn switch(ctx: &egui::Context, app: &mut CalculatorApp, choice: Language) -> egui::FullOutput {
    let source = app.locale;
    let m = app.text.menu;
    let out = frame(ctx, app, true, vec![]);
    let view = if app.compact_menu { m.combined } else { m.view };
    click_at(ctx, app, true, label_rect(&out, view).center());
    let out = frame(ctx, app, true, vec![]);
    click_at(ctx, app, true, label_rect(&out, m.language).center());
    let out = frame(ctx, app, true, vec![]);
    for locale in Locale::ALL {
        let (t, _) = labels(&out)
            .find(|(t, _)| t.galley.text() == locale.name())
            .unwrap_or_else(|| {
                panic!(
                    "{source:?} missing {}, choosing {} labels {:?}",
                    locale.name(),
                    app.choosing_language,
                    labels(&out)
                        .map(|(t, _)| t.galley.text())
                        .collect::<Vec<_>>()
                )
            });
        assert_eq!(
            t.galley.job.sections[0].format.font_id.family,
            crate::fonts::name_family(locale)
        );
        label_rect(&out, locale.name());
    }
    let name = |language| match language {
        Language::Manual(l) => l.name(),
        Language::Auto => m.automatic,
    };
    // A checked radio paints the outer circle and one concentric dot.
    for option in std::iter::once(Language::Auto).chain(Locale::ALL.map(Language::Manual)) {
        let rect = label_rect(&out, name(option));
        let circles = out
            .shapes
            .iter()
            .filter(|s| {
                matches!(&s.shape, egui::Shape::Circle(c) if c.center.x < rect.left()
                && (c.center.y - rect.center().y).abs() < 1.)
            })
            .count();
        assert_eq!(circles, 1 + usize::from(option == app.language));
    }
    let label = name(choice);
    click_at(ctx, app, true, label_rect(&out, label).center());
    assert_eq!(app.language, choice);
    assert_eq!(app.locale, source);
    assert!(std::ptr::eq(app.text, source.text()));
    let out = frame(ctx, app, true, vec![]);
    assert!(!app.choosing_language);
    expect(&out, app.text.menu.view);
    let commands = &out.viewport_output[&egui::ViewportId::ROOT].commands;
    let titles = commands
        .iter()
        .filter_map(|c| match c {
            ViewportCommand::Title(t) => Some(t.as_str()),
            ViewportCommand::InnerSize(_) | ViewportCommand::OuterPosition(_) => {
                panic!("language changed window geometry")
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        titles,
        if source != app.locale {
            vec![app.text.menu.title]
        } else {
            vec![]
        }
    );
    ctx.fonts(|fonts| {
        let order =
            fonts.lock().fonts.definitions().families[&egui::FontFamily::Proportional].clone();
        assert_eq!(
            order[2],
            if app.locale == Locale::En {
                "Noto"
            } else {
                app.locale.code()
            }
        );
        for (t, _) in labels(&out) {
            if !t.galley.job.text.contains('\n') {
                assert!(
                    fonts.has_glyphs(&t.galley.job.sections[0].format.font_id, t.galley.text()),
                    "{}",
                    t.galley.text()
                );
            }
        }
    });
    out
}

#[test]
fn every_directed_language_switch_preserves_the_session() {
    use Command::*;
    let dir = std::env::temp_dir().join(format!("acalc-switch-{}", std::process::id()));
    let path = dir.join("appearance.ini");
    let mut runs = 0;
    for from in Locale::ALL {
        for to in Locale::ALL {
            if from == to {
                continue;
            }
            let ctx = egui::Context::default();
            let mut typo = Typography::initial(Appearance {
                monospace: runs % 2 == 0,
                ..Default::default()
            });
            typo.desktop.menu = 18.;
            let mut app = localized(&ctx, typo, from);
            app.path = Some(path.clone());
            app.preferred = || panic!("manual selection queried OS");
            let s = &mut app.session;
            for c in [Digit(7), Equals, MemStore, Clear, SetPanel(Panel::Units)] {
                s.apply(c);
            }
            s.unit_form_mut().unwrap().input = "1.2700".into();
            s.unit_form_with_result();
            s.apply(SetPanel(Panel::Date));
            s.date_form_mut().unwrap().add_days = "-3".into();
            s.date_form_with_result();
            s.apply(SetPanel(Panel::Lease));
            let sheet = s.sheet_mut().unwrap();
            sheet.values[0] = "1200.".into();
            sheet.unknown = 2;
            s.sheet_with_result(false);
            let scenario = runs % 5;
            match scenario {
                0 => {
                    s.apply(Dot);
                }
                1 => {
                    s.paste("12");
                    s.apply(Add);
                }
                2 => {
                    s.set_mode(Mode::Programmer);
                    s.apply(Hex);
                    s.apply(Word);
                    s.toggle_bit(7);
                }
                3 => {
                    s.set_mode(Mode::Statistics);
                    s.paste("32");
                    s.apply(AddDatum);
                }
                _ => {
                    for cmd in [Digit(1), Div, Digit(0), Equals] {
                        s.apply(cmd);
                    }
                }
            }
            let before = (
                s.mode(),
                s.expression(),
                s.display(),
                s.selected_bit(),
                s.history().len(),
            );
            let forms = (
                s.unit_form().cloned(),
                s.date_form().cloned(),
                s.sheet().cloned(),
            );
            let out = switch(&ctx, &mut app, Language::Manual(to));
            assert_eq!(app.locale, to);
            assert_eq!(
                Preferences::read(&path).unwrap(),
                Preferences {
                    appearance: typo.prefs,
                    language: Language::Manual(to),
                    ..Default::default()
                }
            );
            let s = &mut app.session;
            assert_eq!(
                (
                    s.mode(),
                    s.expression(),
                    s.display(),
                    s.selected_bit(),
                    s.history().len()
                ),
                before
            );
            assert_eq!(
                (
                    s.unit_form().cloned(),
                    s.date_form().cloned(),
                    s.sheet().cloned()
                ),
                forms
            );
            assert!(s.memory_active());
            assert_eq!(s.history()[0].result_text, "7");
            match scenario {
                0 => assert_eq!(s.display(), "0."),
                1 => {
                    s.paste("30");
                    s.apply(Equals);
                    assert_eq!(s.apply(Copy), Effect::Copy("42".into()));
                }
                2 => {
                    assert_eq!(s.int_base(), IntBase::Hex);
                    assert_eq!(s.word_size(), WordSize::Word);
                    assert_eq!(s.display(), "80");
                }
                3 => assert_eq!(s.statistics().unwrap().data().len(), 1),
                _ => {
                    let msg = (to.text().error)(CalcError::DivideByZero);
                    assert!(labels(&out).any(|(t, _)| t.galley.text() == msg
                        && t.galley.job.sections[0].format.color == theme::ERROR_TEXT));
                    assert_eq!(s.apply(Copy), Effect::Copy("Cannot divide by zero".into()));
                }
            }
            runs += 1;
        }
    }
    assert_eq!(runs, 20);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn auto_is_requeried_and_failed_writes_stay_local() {
    let ctx = egui::Context::default();
    let mut app = localized(&ctx, Typography::initial(Appearance::default()), Locale::Ja);
    app.preferred = || vec!["ja-JP".into()];
    let path = std::env::temp_dir().join(format!("acalc-auto-{}.ini", std::process::id()));
    app.path = Some(path.clone());
    switch(&ctx, &mut app, Language::Manual(Locale::Ja));
    switch(&ctx, &mut app, Language::Auto);
    assert_eq!(app.locale, Locale::Ja);
    assert_eq!(Preferences::read(&path).unwrap().language, Language::Auto);
    app.path = Some(path.join("invalid"));
    app.preferred = || vec!["zh-HK".into()];
    switch(&ctx, &mut app, Language::Auto);
    assert_eq!(app.locale, Locale::ZhTw);
    assert!(app.save_failed);
    expect(
        &frame(&ctx, &mut app, true, vec![]),
        app.text.appearance.failed,
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn no_config_directory_still_applies_the_selected_language() {
    let ctx = egui::Context::default();
    let mut app = localized(&ctx, Typography::initial(Appearance::default()), Locale::En);
    assert!(app.path.is_none());
    switch(&ctx, &mut app, Language::Manual(Locale::Ko));
    assert_eq!(app.locale, Locale::Ko);
    assert!(app.save_failed);
    expect(
        &frame(&ctx, &mut app, true, vec![]),
        app.text.appearance.failed,
    );
}

#[test]
fn menu_keys_do_not_also_clear_evaluate_or_flip_bits() {
    use egui::Key;
    for key in [Key::Escape, Key::Enter, Key::Space] {
        let ctx = egui::Context::default();
        let mut app = localized(&ctx, Typography::initial(Appearance::default()), Locale::En);
        if key == Key::Space {
            app.session.set_mode(Mode::Programmer);
        } else {
            app.session.paste("12");
            app.session.apply(Command::Add);
        }
        let press = |app: &mut CalculatorApp, key| {
            let keys = [true, false].map(|pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
            frame(&ctx, app, true, Vec::from(keys))
        };
        let activate = |app: &mut CalculatorApp, label, key| {
            frame(&ctx, app, true, vec![]);
            let mut out = frame(&ctx, app, true, vec![]);
            for _ in 0..12 {
                let pos = label_rect(&out, label).center();
                if ctx
                    .memory(|m| m.focused())
                    .and_then(|id| ctx.read_response(id))
                    .is_some_and(|r| {
                        r.sense.click
                            && r.rect.height() < 40.
                            && r.rect.contains(pos)
                            && (label == "View" || r.layer_id.order == egui::Order::Foreground)
                    })
                {
                    press(app, key);
                    return;
                }
                out = press(app, Key::Tab);
            }
            panic!("cannot reach {label} with Tab");
        };
        if key == Key::Escape {
            for label in ["View", "Language"] {
                let out = frame(&ctx, &mut app, true, vec![]);
                click_at(&ctx, &mut app, true, label_rect(&out, label).center());
            }
            press(&mut app, key);
        } else {
            activate(&mut app, "View", key);
            activate(&mut app, "Language", key);
            activate(&mut app, "日本語", key);
        }
        frame(&ctx, &mut app, true, vec![]);
        assert!(!app.choosing_language);
        assert_eq!(
            app.locale,
            if key == Key::Escape {
                Locale::En
            } else {
                Locale::Ja
            }
        );
        if key == Key::Space {
            assert_eq!(app.session.display(), "0");
            press(&mut app, Key::Space);
            assert_ne!(app.session.display(), "0");
        } else {
            app.session.paste("30");
            press(&mut app, Key::Enter);
            assert_eq!(app.session.display(), "42", "{key:?}");
            press(&mut app, Key::Escape);
            assert_eq!(app.session.display(), "0");
        }
    }
}

#[test]
fn focusing_and_opening_view_in_one_frame_keeps_pending_input() {
    use egui::Key;
    for key in [Key::Enter, Key::Space] {
        let ctx = egui::Context::default();
        let mut app = localized(&ctx, Typography::initial(Appearance::default()), Locale::En);
        if key == Key::Enter {
            app.session.paste("12");
            app.session.apply(Command::Add);
        } else {
            app.session.set_mode(Mode::Programmer);
        }
        frame(&ctx, &mut app, true, vec![]);
        let events = [Key::Tab, key]
            .into_iter()
            .flat_map(|key| {
                [true, false].map(|pressed| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                })
            })
            .collect();
        frame(&ctx, &mut app, true, events);
        expect(&frame(&ctx, &mut app, true, vec![]), "Language");
        if key == Key::Enter {
            app.session.paste("30");
            app.session.apply(Command::Equals);
            assert_eq!(app.session.display(), "42");
        } else {
            assert_eq!(app.session.display(), "0");
        }
    }
}
