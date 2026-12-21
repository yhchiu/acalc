//! Appearance controls use the current window and keep edits local until Apply.

use eframe::egui::{self, vec2, Align2, Color32, FontId, Painter, Rect, RichText, Sense};

use crate::appearance::{Appearance, FONT_RANGE, ZOOM_LEVELS};
use crate::theme;
use crate::typography::{Desktop, Role, Typography};

pub enum Action {
    Editing,
    Apply,
    Cancel,
}

/// Keep long scientific functions and segmented choices within their cells.
pub fn label(painter: &Painter, rect: Rect, text: &str, mut font: FontId, color: Color32) {
    let room = rect.size() - vec2(4.0, 2.0);
    let mut galley = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    if galley.size().x > room.x || galley.size().y > room.y {
        let ratio = (room.x / galley.size().x).min(room.y / galley.size().y);
        font.size *= (ratio * 0.98).clamp(0.70, 1.0);
        galley = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    }
    let pos = Align2::CENTER_CENTER
        .anchor_size(rect.center(), galley.size())
        .min;
    painter.with_clip_rect(rect).galley(pos, galley, color);
}

impl Appearance {
    pub fn zoom_factor(self) -> f32 {
        f32::from(self.zoom) / 100.0
    }

    /// Keep egui's keyboard shortcuts in sync with the interface slider.
    pub fn zoom_shortcut(self, ctx: &egui::Context) -> Option<u16> {
        use egui::gui_zoom::kb_shortcuts::*;
        ctx.input_mut(|i| {
            let zoom = if i.consume_shortcut(&ZOOM_RESET) {
                100
            } else if i.consume_shortcut(&ZOOM_IN) || i.consume_shortcut(&ZOOM_IN_SECONDARY) {
                ZOOM_LEVELS.into_iter().find(|z| *z > self.zoom)?
            } else if i.consume_shortcut(&ZOOM_OUT) {
                ZOOM_LEVELS.into_iter().rev().find(|z| *z < self.zoom)?
            } else {
                return None;
            };
            (zoom != self.zoom).then_some(zoom)
        })
    }

    pub fn font(self, size: f32) -> FontId {
        if self.monospace {
            FontId::monospace(size)
        } else {
            FontId::proportional(size)
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        desktop: Desktop,
        labels: crate::i18n::Settings,
    ) -> Action {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            return Action::Cancel;
        }
        let mut action = Action::Editing;
        egui::CentralPanel::default().show(ctx, |ui| {
            let width = (desktop.general * 20.)
                .min(ui.available_width())
                .max(desktop.general * 14.);
            ui.add_space(((ui.available_height() - desktop.general * 20.) / 2.).max(0.));
            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let left = ui.cursor().left() + ((ui.available_width() - width) / 2.).max(0.);
                    let rect = Rect::from_min_size(
                        egui::pos2(left, ui.cursor().top()),
                        vec2(width, ui.available_height()),
                    );
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
                        ui.set_width(width);
                        ui.spacing_mut().item_spacing = vec2(6.0, 8.0);
                        ui.spacing_mut().interact_size.y = (desktop.general * 1.7).max(24.);
                        ui.heading(labels.heading);
                        self.preview(ui, desktop);
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut self.monospace, false, labels.default);
                            ui.radio_value(
                                &mut self.monospace,
                                true,
                                RichText::new(labels.mono).monospace(),
                            );
                        });
                        ui.spacing_mut().slider_width = width - desktop.general * 8.5;
                        egui::Grid::new("appearance")
                            .spacing([6.0, 6.0])
                            .show(ui, |ui| {
                                for (name, value) in [
                                    (labels.keys, &mut self.keys),
                                    (labels.result, &mut self.result),
                                ] {
                                    ui.label(name);
                                    ui.add(egui::Slider::new(value, FONT_RANGE).show_value(false));
                                    ui.label(format!("{value}%"));
                                    ui.end_row();
                                }
                                ui.label(labels.interface);
                                let mut index = ZOOM_LEVELS
                                    .iter()
                                    .position(|n| *n == self.zoom)
                                    .unwrap_or(0);
                                ui.add(
                                    egui::Slider::new(&mut index, 0..=ZOOM_LEVELS.len() - 1)
                                        .show_value(false),
                                );
                                self.zoom = ZOOM_LEVELS[index];
                                ui.label(format!("{}%", self.zoom));
                                ui.end_row();
                            });
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button(labels.reset).clicked() {
                                *self = Self::default();
                                action = Action::Apply;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let apply = egui::Button::new(
                                        RichText::new(labels.apply).color(Color32::WHITE),
                                    )
                                    .fill(theme::ACCENT)
                                    .min_size(vec2(58.0, 26.0));
                                    if ui.add(apply).clicked() {
                                        action = Action::Apply;
                                    }
                                    if ui.button(labels.cancel).clicked() {
                                        action = Action::Cancel;
                                    }
                                },
                            );
                        });
                    });
                });
        });
        action
    }

    fn preview(self, ui: &mut egui::Ui, desktop: Desktop) {
        let typo = Typography {
            desktop,
            prefs: self,
        };
        let (rect, _) = ui.allocate_exact_size(
            vec2(
                ui.available_width(),
                (typo.line(Role::Value) + 12.).max(64.),
            ),
            Sense::hover(),
        );
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, theme::KEY_ROUNDING, theme::SURFACE);
        let inner = rect.shrink(6.0);
        let left = Rect::from_min_max(inner.min, inner.center_bottom());
        label(
            &painter,
            left,
            "6 × 7",
            typo.font(Role::Digit),
            theme::TEXT_MUTED,
        );
        let right = Rect::from_min_max(inner.center_top(), inner.max);
        let value = crate::display::fit(&painter, typo, "42", right.width(), false);
        painter.with_clip_rect(right).galley(
            Align2::RIGHT_CENTER
                .anchor_size(right.right_center(), value.size())
                .min,
            value,
            theme::TEXT,
        );
    }
}

#[test]
fn appearance_controls_edit_the_draft_and_restore_defaults() {
    // Locate buttons by their labels, independently of DPI and font metrics.
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::fonts::definitions());
    let frame = |draft: &mut Appearance, events| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(216.0, 309.0))),
            events,
            ..Default::default()
        };
        let mut action = Action::Editing;
        let output = ctx.run(input, |ctx| {
            action = draft.show(
                ctx,
                Desktop::resolve(None, None),
                crate::i18n::Locale::En.text().appearance,
            )
        });
        (action, output.shapes)
    };
    let click = |draft: &mut Appearance, label: &str| {
        let (_, shapes) = frame(draft, vec![]);
        let pos = shapes
            .into_iter()
            .find_map(|shape| match shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(text.pos + text.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect("missing appearance control");
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(draft, vec![egui::Event::PointerMoved(pos), button(true)]);
        frame(draft, vec![button(false)]).0
    };

    let mut draft = Appearance::default();
    frame(&mut draft, vec![]);
    assert!(matches!(click(&mut draft, "Monospace"), Action::Editing));
    assert!(draft.monospace);
    assert!(matches!(click(&mut draft, "Cancel"), Action::Cancel));
    assert!(matches!(click(&mut draft, "Apply"), Action::Apply));
    draft.result = 150;
    draft.keys = 150;
    draft.zoom = 200;
    assert!(matches!(click(&mut draft, "Default"), Action::Editing));
    assert!(!draft.monospace);
    assert!(matches!(click(&mut draft, "Apply"), Action::Apply));
    assert!(matches!(click(&mut draft, "Reset"), Action::Apply));
    assert_eq!(draft, Appearance::default());
}
