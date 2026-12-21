//! Exercise the actual painted labels, including the selected font stack.
use super::*;
use crate::i18n::{Locale, CATALOGS};
use acalc::engine::{dates::DateSpan, CalcError};

fn localized(ctx: &egui::Context, typo: Typography, locale: Locale) -> CalculatorApp {
    let mut app = CalculatorApp::new(ctx, Session::new(), Instant::now(), typo);
    app.text = locale.text();
    ctx.set_fonts(crate::fonts::for_locale(locale));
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

fn locales() -> impl Iterator<Item = Locale> {
    Locale::ALL
        .into_iter()
        .filter(|l| CATALOGS.iter().any(|(c, _)| *c == l.code()))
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
    for locale in locales() {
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
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(
        ctx,
        app,
        min,
        vec![egui::Event::PointerMoved(pos), button(true)],
    );
    frame(ctx, app, min, vec![button(false)]);
}

#[test]
fn all_panels_dialogs_and_errors() {
    for locale in locales() {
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
                                years: 1,
                                months: 0,
                                days: 0,
                                total_days: 366,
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
