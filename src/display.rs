//! The expression and the value have separate, stable line boxes.
use crate::{
    appearance::CopySettings,
    layout, theme,
    typography::{Role, Typography},
};
use acalc::engine::session::Session;
use eframe::egui::{self, vec2, Align2, Galley, Key, Painter, Rect, Sense, Ui};
use std::{sync::Arc, time::Duration};

#[derive(Default)]
pub struct Display {
    pub copy: CopySettings,
    copied_until: f64,
    value: String,
    // Distance from the right edge. New input follows the least significant digit.
    offset: f32,
}

pub fn fit(
    painter: &Painter,
    typo: Typography,
    text: &str,
    width: f32,
    error: bool,
) -> Arc<Galley> {
    let (role, steps, color): (_, &[f32], _) = if error {
        (Role::Error, &theme::ERROR_SIZES, theme::ERROR_TEXT)
    } else {
        (Role::Value, &theme::VALUE_SIZES, theme::VALUE_TEXT)
    };
    let mut id = typo.font(role);
    let maximum = id.size;
    for &step in steps {
        id.size = maximum * step / steps[0];
        let galley = painter.layout_no_wrap(text.to_owned(), id.clone(), color);
        if galley.size().x <= width || step == steps[steps.len() - 1] {
            return galley;
        }
    }
    unreachable!("both size ladders have a final step")
}

impl Display {
    pub fn new(copy: CopySettings) -> Self {
        Self {
            copy,
            ..Default::default()
        }
    }

    fn set_value(&mut self, value: String) {
        if self.value != value {
            self.offset = 0.;
            self.copied_until = 0.;
            self.value = value;
        }
    }

    fn copy_value(&mut self, ctx: &egui::Context) {
        ctx.copy_text(self.value.clone());
        self.copied_until = ctx.input(|i| i.time) + 1.;
    }

    pub fn copy_after_equals(&mut self, ctx: &egui::Context, session: &Session) {
        if self.copy.on_equals {
            if let Ok(value) = session.display_result() {
                self.set_value(value);
                self.copy_value(ctx);
            }
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        typo: Typography,
        session: &Session,
        keyboard: bool,
        text: &crate::i18n::Catalog,
    ) {
        let painter = ui.painter_at(rect);
        painter.rect(
            rect,
            theme::DISPLAY_ROUNDING,
            theme::DISPLAY_FILL,
            theme::DISPLAY_STROKE,
        );
        let inner = rect.shrink2(vec2(12., layout::DISPLAY_PADDING));
        let mut top = inner;
        top.set_height(typo.expression_height());
        let mut bottom = inner;
        bottom.min.y = top.bottom() + layout::LINE_GAP;
        let result = session.display_result();
        let error = result.is_err();
        self.set_value(result.unwrap_or_else(|e| (text.error)(e).to_owned()));
        let galley = fit(&painter, typo, &self.value, bottom.width(), error);
        let scrollable = galley.size().x > bottom.width();

        // One target lets egui distinguish a click from a drag on long values.
        let clickable = self.copy.on_click && !error;
        let target = Align2::RIGHT_CENTER
            .anchor_size(bottom.right_center(), galley.size())
            .expand(4.)
            .intersect(bottom);
        let sense = Sense {
            click: clickable,
            drag: scrollable,
            focusable: false,
        };
        let response = ui.interact(
            if scrollable { bottom } else { target },
            ui.id().with("result"),
            sense,
        );
        if clickable && response.clicked_by(egui::PointerButton::Primary) {
            self.copy_value(ui.ctx());
        }
        let now = ui.input(|i| i.time);
        let copied = self.copied_until > now;
        if session.memory_active() {
            let marker = painter.text(
                top.left_center(),
                Align2::LEFT_CENTER,
                "M",
                typo.font(Role::Memory),
                theme::MEMORY_TEXT,
            );
            top.min.x = marker.right() + 6.;
        }
        if copied {
            let marker = painter.text(
                top.left_center(),
                Align2::LEFT_CENTER,
                format!("✔ {}", text.panel.copied),
                typo.font(Role::Caption),
                theme::ACCENT,
            );
            top.min.x = marker.right() + 6.;
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(self.copied_until - now));
        }
        let expr = session.expression();
        if !expr.is_empty() {
            let mut job = egui::text::LayoutJob::simple_singleline(
                expr,
                typo.font(Role::Expression),
                theme::EXPR_TEXT,
            );
            job.wrap.max_width = top.width().max(1.);
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
            job.wrap.overflow_character = Some('…');
            let galley = painter.layout_job(job);
            let pos = Align2::RIGHT_CENTER
                .anchor_size(top.right_center(), galley.size())
                .min;
            painter
                .with_clip_rect(top)
                .galley(pos, galley, theme::EXPR_TEXT);
        }
        if scrollable {
            let hint = typo.font(Role::Body);
            let view = bottom.shrink2(vec2((hint.size + 4.).min(bottom.width() * 0.2), 0.));
            let limit = galley.size().x - view.width();
            self.offset += response.drag_delta().x;
            ui.input(|input| {
                if response.hovered() {
                    let wheel = input.smooth_scroll_delta;
                    self.offset += wheel.x + wheel.y;
                }
                if keyboard && input.modifiers.is_none() {
                    for (key, delta) in [(Key::ArrowLeft, 1.), (Key::ArrowRight, -1.)] {
                        if input.key_pressed(key) {
                            self.offset += delta * view.width() * 0.75;
                        }
                    }
                    if input.key_pressed(Key::Home) {
                        self.offset = limit;
                    }
                    if input.key_pressed(Key::End) {
                        self.offset = 0.;
                    }
                }
            });
            self.offset = self.offset.clamp(0., limit);
            if self.offset < limit {
                painter.text(
                    bottom.left_center(),
                    Align2::LEFT_CENTER,
                    "←",
                    hint.clone(),
                    theme::ACCENT,
                );
            }
            if self.offset > 0. {
                painter.text(
                    bottom.right_center(),
                    Align2::RIGHT_CENTER,
                    "→",
                    hint,
                    theme::ACCENT,
                );
            }
            bottom = view;
        } else {
            self.offset = 0.;
        }
        if clickable && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if !copied && (clickable || scrollable) {
            response.on_hover_ui(|ui| {
                if clickable {
                    ui.label(text.panel.click_to_copy);
                }
                if scrollable {
                    ui.label(text.panel.drag);
                }
            });
        }
        let pos = Align2::RIGHT_CENTER
            .anchor_size(bottom.right_center(), galley.size())
            .min
            + vec2(self.offset, 0.);
        painter.with_clip_rect(bottom).galley(
            pos,
            galley,
            if error {
                theme::ERROR_TEXT
            } else {
                theme::VALUE_TEXT
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::CalculatorApp, appearance::Appearance};
    use acalc::engine::keymap::{Command::*, Mode, Panel};
    use std::time::Instant;

    #[test]
    fn both_lines_fit_at_full_size_even_with_memory() {
        for monospace in [false, true] {
            for result in [80, 100, 150] {
                let typo = Typography::initial(Appearance {
                    monospace,
                    result,
                    ..Default::default()
                });
                let ctx = egui::Context::default();
                let mut session = Session::new();
                for cmd in [
                    Digit(1),
                    Digit(2),
                    MemStore,
                    Add,
                    Digit(3),
                    Digit(0),
                    Equals,
                ] {
                    session.apply(cmd);
                }
                let mut app = CalculatorApp::new(&ctx, session, Instant::now(), typo);
                let screen = Rect::from_min_size(
                    egui::Pos2::ZERO,
                    typo.window_size(Mode::Standard, Panel::None),
                );
                let out = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ctx| app.show(ctx),
                );
                let mut lines = vec![];
                for s in out.shapes {
                    if let egui::Shape::Text(t) = s.shape {
                        if t.pos.y > typo.menu_height()
                            && t.pos.y < typo.menu_height() + typo.display_height()
                        {
                            if t.galley.text() == "42" {
                                assert_eq!(
                                    t.galley.job.sections[0].format.font_id,
                                    typo.font(Role::Value)
                                );
                            }
                            let bounds = Rect::from_min_size(t.pos, t.galley.size());
                            assert!(s.clip_rect.expand(0.51).contains_rect(bounds));
                            assert!(lines.iter().all(|r| !bounds.intersects(*r)));
                            lines.push(bounds);
                        }
                    }
                }
                assert_eq!(lines.len(), 3);
            }
        }
    }

    #[test]
    fn error_style_is_independent_of_message() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::fonts::definitions());
        let typo = Typography::initial(Appearance::default());
        let mut session = Session::new();
        session.paste("?");
        for (message, error) in [
            ("Invalid input", crate::i18n::Locale::En.text().error),
            ("123", |_| "123"),
        ] {
            let text = crate::i18n::Catalog {
                error,
                ..*crate::i18n::Locale::En.text()
            };
            let out = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let rect =
                        Rect::from_min_size(ui.min_rect().min, vec2(500., typo.display_height()));
                    Display::default().show(ui, rect, typo, &session, true, &text);
                });
            });
            assert!(out.shapes.iter().any(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == message => {
                    let format = &t.galley.job.sections[0].format;
                    format.color == theme::ERROR_TEXT && format.font_id == typo.font(Role::Error)
                }
                _ => false,
            }));
        }
    }

    #[test]
    fn narrow_displays_keep_the_complete_galley() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::fonts::definitions());
        let typo = Typography::initial(Appearance::default());
        let _ = ctx.run(Default::default(), |ctx| {
            for (text, error) in [
                ("-123,456,789.0123456", false),
                ("-1.23e-289", false),
                ("Cannot divide by zero", true),
                ("Overflow", true),
            ] {
                let g = fit(&ctx.debug_painter(), typo, text, 32., error);
                assert_eq!(g.text(), text);
                assert_eq!(g.job.sections[0].format.font_id.size, 18.);
                assert!(!g.elided);
            }
        });
    }

    #[test]
    fn binary_can_scroll_to_either_end_and_copy_all_digits() {
        let ctx = egui::Context::default();
        let typo = Typography::initial(Appearance {
            result: 150,
            ..Default::default()
        });
        let mut session = Session::new();
        session.set_mode(Mode::Programmer);
        for cmd in [Digit(1), Negate, Bin] {
            session.apply(cmd);
        }
        assert_eq!(session.display(), "1".repeat(64));
        let mut app = CalculatorApp::new(&ctx, session, Instant::now(), typo);
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        typo.min_window_size(Mode::Programmer, Panel::None),
                    )),
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            )
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let has = |out: &egui::FullOutput, s: &str| {
            out.shapes
                .iter()
                .any(|shape| matches!(&shape.shape,egui::Shape::Text(t) if t.galley.text()==s))
        };
        let end = frame(vec![]);
        assert!(has(&end, "←") && !has(&end, "→"));
        let start = frame(vec![key(Key::Home), egui::Event::Copy]);
        assert!(has(&start, "→") && !has(&start, "←"));
        assert_eq!(start.platform_output.copied_text, "1".repeat(64));
        let right = frame(vec![key(Key::ArrowRight)]);
        assert!(has(&right, "→") && has(&right, "←"));
        assert!(!has(&frame(vec![key(Key::End)]), "→"));
        let pos = egui::pos2(120., 100.);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![egui::Event::PointerMoved(pos), button(pos, true)]);
        let moved = pos + vec2(75., 0.);
        let drag = frame(vec![egui::Event::PointerMoved(moved)]);
        assert!(has(&drag, "→"));
        assert!(drag.platform_output.copied_text.is_empty());
        let release = frame(vec![button(moved, false)]);
        assert!(release.platform_output.copied_text.is_empty());
        frame(vec![button(moved, true)]);
        let click = frame(vec![button(moved, false)]);
        assert_eq!(click.platform_output.copied_text, "1".repeat(64));
        let clear = frame(vec![key(Key::Escape)]);
        assert!(!has(&clear, "←") && !has(&clear, "→"));
    }
}
