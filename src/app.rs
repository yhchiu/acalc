//! Calculator window. Buttons call the session; they do not do math.

use std::time::Instant;

use eframe::egui::{
    self, pos2, vec2, Align2, ComboBox, FontId, Rect, RichText, ScrollArea, Sense, SidePanel,
    TextEdit, TopBottomPanel, UiBuilder, ViewportCommand, WindowLevel,
};

use acalc::engine::format::{format_number, FormatOpts};
use acalc::engine::keymap::{map_key, Command, KeyId, Mode, Mods, Panel};
use acalc::engine::programmer::IntBase;
use acalc::engine::programmer::WordSize;
use acalc::engine::session::{Effect, Session};
use acalc::engine::statistics::Stat;
use acalc::engine::trig::AngleMode;
use acalc::engine::units::{self, Category};

use crate::appearance::{Appearance, Preferences};
use crate::appearance_ui::Action;
use crate::i18n::{Language, Locale};
use crate::layout::{self, Grid};
use crate::theme;
use crate::typography::{Desktop, Role, Typography};

const DIGIT_LABELS: [&str; 16] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F",
];

pub struct CalculatorApp {
    session: Session,
    text: &'static crate::i18n::Catalog,
    started: Instant,
    first_frame: bool,
    laid_out: Option<(Mode, Panel, Appearance, Option<egui::Vec2>)>,
    zoom_pending: bool,
    key_scale: f32,
    supports_always_on_top: bool,
    always_on_top: bool,
    key_sounds: bool,
    display: crate::display::Display,
    typo: Typography,
    draft: Option<Appearance>,
    language: Language,
    locale: Locale,
    pending_locale: Option<Locale>,
    menu_active: bool,
    choosing_language: bool,
    focus_language: bool,
    preferred: fn() -> Vec<String>,
    path: Option<std::path::PathBuf>,
    save_failed: bool,
    editing_panel: bool,
    compact_menu: bool,
    about: bool,
}

fn visuals() -> egui::Visuals {
    use egui::{Rounding, Stroke};
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = theme::BACKGROUND;
    visuals.window_fill = theme::SURFACE;
    visuals.faint_bg_color = theme::SURFACE;
    visuals.extreme_bg_color = egui::Color32::WHITE;
    visuals.override_text_color = None;
    visuals.hyperlink_color = theme::ACCENT;
    visuals.selection.bg_fill = theme::ACCENT_SOFT;
    visuals.selection.stroke = Stroke::new(1.0_f32, theme::ACCENT);
    visuals.window_rounding = Rounding::same(8.0);
    visuals.menu_rounding = Rounding::same(6.0);
    visuals.window_stroke = Stroke::new(1.0_f32, theme::BORDER);
    visuals.window_shadow.blur = 12.0;
    visuals.window_shadow.offset = egui::vec2(0.0, 4.0);
    visuals.popup_shadow.blur = 8.0;
    visuals.popup_shadow.offset = egui::vec2(0.0, 2.0);
    let widgets = &mut visuals.widgets;
    // Panel separators and frames: one light hairline.
    widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, theme::BORDER);
    widgets.noninteractive.fg_stroke.color = theme::TEXT;
    for (state, fill) in [
        (&mut widgets.inactive, egui::Color32::WHITE),
        (&mut widgets.hovered, egui::Color32::from_rgb(247, 247, 247)),
        (&mut widgets.active, egui::Color32::from_rgb(237, 237, 237)),
        (&mut widgets.open, egui::Color32::from_rgb(247, 247, 247)),
    ] {
        state.rounding = Rounding::same(5.0);
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0_f32, theme::BORDER);
        state.expansion = 0.0;
    }
    widgets.inactive.fg_stroke.color = theme::TEXT;
    widgets.hovered.fg_stroke.color = theme::TEXT;
    widgets.active.fg_stroke.color = theme::TEXT;
    visuals
}

impl CalculatorApp {
    #[cfg(test)]
    pub fn new(ctx: &egui::Context, session: Session, started: Instant, typo: Typography) -> Self {
        let mut app = Self::start(
            ctx,
            session,
            started,
            typo.desktop,
            Preferences {
                appearance: typo.prefs,
                ..Default::default()
            },
            Locale::En,
            true,
        );
        app.path = None;
        app
    }

    pub fn start(
        ctx: &egui::Context,
        session: Session,
        started: Instant,
        desktop: Desktop,
        preferences: Preferences,
        locale: Locale,
        supports_always_on_top: bool,
    ) -> Self {
        let typo = Typography {
            desktop,
            prefs: preferences.appearance,
        };
        ctx.set_visuals(visuals());
        ctx.set_fonts(crate::fonts::for_locale(locale));
        {
            use egui::TextStyle::*;
            ctx.style_mut(|style| {
                for (style_id, role) in [
                    (Body, Role::Body),
                    (Button, Role::Body),
                    (Heading, Role::Title),
                    (Small, Role::Caption),
                ] {
                    style.text_styles.insert(style_id, typo.font(role));
                }
                style
                    .text_styles
                    .insert(Monospace, FontId::monospace(typo.desktop.general));
                style.spacing.menu_width = typo.desktop.menu * 14.;
            });
        }
        // Set the initial scale before the first input pass, with native DPI
        // still supplied separately by the window system.
        ctx.options_mut(|o| {
            o.zoom_factor = typo.prefs.zoom_factor();
            o.zoom_with_keyboard = false;
        });
        Self {
            session,
            text: locale.text(),
            typo,
            zoom_pending: false,
            key_scale: 1.,
            supports_always_on_top,
            always_on_top: preferences.always_on_top,
            key_sounds: preferences.key_sounds,
            display: crate::display::Display::new(preferences.copy),
            draft: None,
            language: preferences.language,
            locale,
            pending_locale: None,
            menu_active: false,
            choosing_language: false,
            focus_language: false,
            preferred: crate::system_locale::preferred,
            path: crate::appearance::config_path(),
            save_failed: false,
            started,
            first_frame: true,
            laid_out: None,
            editing_panel: false,
            compact_menu: false,
            about: false,
        }
    }

    fn choose_language(&mut self, ctx: &egui::Context, language: Language) {
        let locale = language.resolve(self.preferred);
        self.language = language;
        self.save();
        if locale != self.locale {
            // set_fonts takes effect at the beginning of the next pass.
            // Finish this pass entirely with the original catalog and atlas.
            ctx.set_fonts(crate::fonts::for_locale(locale));
            self.pending_locale = Some(locale);
        }
        ctx.request_repaint();
    }

    fn save(&mut self) {
        self.save_failed = Preferences {
            appearance: self.typo.prefs,
            language: self.language,
            copy: self.display.copy,
            always_on_top: self.always_on_top,
            key_sounds: self.key_sounds,
        }
        .save(self.path.as_deref())
        .is_err();
    }

    fn on_first_frame(&mut self, ctx: &egui::Context) {
        if !self.first_frame {
            return;
        }
        self.first_frame = false;
        // Both renderers show the window before processing these commands.
        // X11 window managers can ignore level requests before the window maps.
        if self.supports_always_on_top && self.always_on_top {
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
        }
        if std::env::var_os("ACALC_TRACE_STARTUP").is_some() {
            eprintln!("ACALC_LANGUAGE={}", self.locale.code());
            eprintln!(
                "ACALC_FIRST_FRAME_MS={:.3}",
                self.started.elapsed().as_secs_f64() * 1000.0
            );
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        // A single frame may contain several edits and a clipboard shortcut.
        // Keep their order when applying them outside the egui input lock.
        enum InputAction {
            Command(Command),
            Paste(String),
        }
        let editing = self.editing_panel;
        let mode = self.session.mode();
        let mut actions = Vec::new();
        ctx.input(|input| {
            let mods_now = mods_of(input.modifiers);
            // Tab can focus and activate the menu bar in the same frame,
            // before menus() has recorded the new focus.
            let navigating = self.menu_active || input.key_pressed(egui::Key::Tab);
            let mut key_mods = None;
            for event in &input.events {
                // egui-winit emits Text immediately after its Key event. Alt
                // may already be released by the time this frame is drawn.
                let text_mods = key_mods.take().unwrap_or(mods_now);
                match event {
                    egui::Event::Copy if !editing => {
                        actions.push(InputAction::Command(Command::Copy));
                    }
                    egui::Event::Paste(text) if !editing => {
                        actions.push(InputAction::Paste(text.clone()));
                    }
                    egui::Event::Text(text) => {
                        if editing || text_mods.ctrl || text_mods.alt {
                            continue;
                        }
                        for ch in text.chars() {
                            if let Some(cmd) = map_key(Mods::NONE, KeyId::Char(ch), mode) {
                                actions.push(InputAction::Command(cmd));
                            }
                        }
                    }
                    egui::Event::Key {
                        key,
                        pressed: true,
                        repeat,
                        modifiers,
                        ..
                    } => {
                        let mods = mods_of(*modifiers);
                        key_mods = Some(mods);
                        let id = key_id(*key);
                        let Some(id) = id else { continue };
                        // egui uses these keys to dismiss the menu or activate
                        // the focused item. Do not also modify the calculation.
                        if navigating && matches!(id, KeyId::Escape | KeyId::Space | KeyId::Enter) {
                            continue;
                        }
                        if *repeat && !matches!(id, KeyId::Backspace | KeyId::Enter) {
                            continue;
                        }
                        if editing && !(mods.alt || mods.ctrl) {
                            continue;
                        }
                        // Printable keys also arrive as Text. Handle them once.
                        if !mods.ctrl && !mods.alt && !is_command_key(id) {
                            continue;
                        }
                        if let Some(cmd) = map_key(mods, id, mode) {
                            if editing && !is_global(cmd) {
                                continue;
                            }
                            actions.push(InputAction::Command(cmd));
                        }
                    }
                    _ => {}
                }
            }
        });
        for action in actions {
            match action {
                InputAction::Command(cmd) => self.press(ctx, cmd),
                InputAction::Paste(text) => self.session.paste(&text),
            }
        }
    }

    fn press(&mut self, ctx: &egui::Context, cmd: Command) {
        if self.key_sounds
            && !is_global(cmd)
            && !matches!(cmd, Command::Copy | Command::PasteRequest)
        {
            crate::sound::play();
        }
        if let Effect::Copy(text) = self.session.apply(cmd) {
            ctx.copy_text(text);
        }
        if cmd == Command::Equals {
            // The next event in this frame may already start another calculation.
            self.display.copy_after_equals(ctx, &self.session);
        }
    }

    fn sync_window(&mut self, ctx: &egui::Context) {
        // egui applies a queued zoom at the next pass, after egui-winit
        // measured the viewport using the previous zoom. Wait for a fresh
        // monitor measurement before deciding whether the monitor changed.
        if std::mem::take(&mut self.zoom_pending) {
            ctx.request_repaint();
            return;
        }
        let mode = self.session.mode();
        let panel = self.session.panel();
        let current = ctx.zoom_factor();
        let (monitor, outer) = ctx.input(|i| (i.viewport().monitor_size, i.viewport().outer_rect));
        let key = (
            mode,
            panel,
            self.typo.prefs,
            monitor.map(|m| (m * current).round()),
        );
        if self.laid_out == Some(key) {
            return;
        }
        let first = self.laid_out.is_none();
        self.laid_out = Some(key);
        let minimum = self.typo.min_window_size(mode, panel);
        let preferred = self.typo.window_size(mode, panel);
        // Viewport coordinates are in the current zoom until the next pass.
        let requested = self.typo.prefs.zoom_factor() / current;
        let (scale, size) = layout::fit_window(minimum, preferred, requested, monitor, current);
        if first && mode == Mode::Standard && panel == Panel::None && size == preferred {
            return;
        }
        if (scale - 1.0).abs() > 0.001 {
            self.zoom_pending = true;
            ctx.set_zoom_factor(current * scale);
        }
        // Keep the top left corner unless growing would push controls off screen.
        if let (Some(screen), Some(window)) = (monitor, outer) {
            if Rect::from_min_size(egui::Pos2::ZERO, screen).contains(window.min) {
                let limit = (screen - size - vec2(16.0, 64.0) / current).max(egui::Vec2::ZERO);
                let pos = window.min.min(limit.to_pos2());
                if pos != window.min {
                    ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
                }
            }
        }
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(minimum * scale));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
    }
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.show(ctx);
    }
}

impl CalculatorApp {
    /// Builds one frame. Both the OpenGL and the software renderer call this.
    pub fn show(&mut self, ctx: &egui::Context) {
        self.on_first_frame(ctx);
        if let Some(locale) = self.pending_locale.take() {
            self.locale = locale;
            self.text = locale.text();
            ctx.send_viewport_cmd(ViewportCommand::Title(self.text.menu.title.into()));
            // Window geometry depends on type sizes alone. Preserve the
            // cached geometry so switching languages never resizes a window.
        }
        if let Some(draft) = &mut self.draft {
            match draft.show(ctx, self.typo.desktop, self.text.appearance) {
                Action::Editing => return,
                Action::Apply if *draft != self.typo.prefs => {
                    self.typo.prefs = *draft;
                    self.save();
                    self.sync_window(ctx);
                }
                Action::Cancel | Action::Apply => {}
            }
            self.draft = None;
            // The new zoom takes effect at the beginning of the next pass.
            ctx.request_repaint();
            return;
        }
        if let Some(zoom) = self.typo.prefs.zoom_shortcut(ctx) {
            self.typo.prefs.zoom = zoom;
            self.save();
        }
        self.handle_input(ctx);
        self.editing_panel = false;
        TopBottomPanel::top("menu")
            .exact_height(self.typo.menu_height())
            .show(ctx, |ui| self.menus(ui));
        let panel = self.session.panel();
        if panel != Panel::None {
            SidePanel::right("side")
                .frame(
                    egui::Frame::side_top_panel(&ctx.style())
                        .fill(theme::SURFACE)
                        .inner_margin(12.0),
                )
                .exact_width(self.typo.side_width())
                .resizable(false)
                .show(ctx, |ui| self.side_panel(ui, panel));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(layout::MARGIN))
            .show(ctx, |ui| self.body(ui));
        if self.about {
            self.about_window(ctx);
        }
        if self.save_failed && self.pending_locale.is_none() {
            egui::Window::new(self.text.appearance.heading)
                .id(egui::Id::new("save-failure"))
                .max_width(ctx.screen_rect().width() - 24.)
                .open(&mut self.save_failed)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(self.text.appearance.failed);
                });
        }
        self.sync_window(ctx);
    }
}

impl CalculatorApp {
    fn menu_style(&self, ui: &mut egui::Ui) {
        ui.style_mut().override_font_id = Some(self.typo.font(Role::Menu));
        for style in [egui::TextStyle::Body, egui::TextStyle::Button] {
            ui.style_mut()
                .text_styles
                .insert(style, self.typo.font(Role::Menu));
        }
        ui.spacing_mut().interact_size.y = self.typo.menu_height() - 4.;
    }

    fn menus(&mut self, ui: &mut egui::Ui) {
        self.menu_style(ui);
        let m = self.text.menu;
        egui::menu::bar(ui, |ui| {
            let compact = menu_width(ui, m, self.typo.font(Role::Menu)) > ui.available_width();
            if self.compact_menu != compact {
                egui::menu::BarState::default().store(ui.ctx(), ui.id());
                self.compact_menu = compact;
            }
            let first = if compact { m.combined } else { m.view };
            let mut view_open = false;
            let view = egui::menu::menu_custom_button(ui, egui::Button::new(first), |ui| {
                view_open = true;
                if self.choosing_language {
                    self.popup(ui, |app, ui| {
                        ui.push_id("languages", |ui| app.language_menu(ui));
                    });
                    return;
                }
                self.popup(ui, |app, ui| {
                    app.view_menu(ui);
                    if compact {
                        ui.separator();
                        app.edit_menu(ui);
                        ui.separator();
                        app.help_menu(ui);
                    }
                });
            });
            let mut focused = view.response.has_focus();
            if !view_open {
                self.choosing_language = false;
            }
            if !compact {
                let edit = egui::menu::menu_custom_button(ui, egui::Button::new(m.edit), |ui| {
                    self.popup(ui, Self::edit_menu)
                });
                let help = egui::menu::menu_custom_button(ui, egui::Button::new(m.help), |ui| {
                    self.popup(ui, Self::help_menu)
                });
                focused |= edit.response.has_focus() || help.response.has_focus();
            }
            self.menu_active = focused || egui::menu::BarState::load(ui.ctx(), ui.id()).is_some();
        });
    }

    fn popup(&mut self, ui: &mut egui::Ui, contents: impl FnOnce(&mut Self, &mut egui::Ui)) {
        self.menu_style(ui);
        let screen = ui.ctx().screen_rect();
        // A previous language list may have been shorter than the View menu.
        ui.set_max_height((screen.height() - self.typo.menu_height() - 18.).max(50.));
        ui.set_width(
            (self.typo.desktop.menu * 15.)
                .min(screen.width() - 24.)
                .max(60.),
        );
        ScrollArea::vertical()
            .id_salt(("menu-list", self.choosing_language))
            .max_height((screen.height() - self.typo.menu_height() - 18.).max(50.))
            .show(ui, |ui| contents(self, ui));
    }

    fn help_menu(&mut self, ui: &mut egui::Ui) {
        if ui.button(self.text.menu.about).clicked() {
            self.about = true;
            ui.close_menu();
        }
    }

    // Replace the popup contents in place. Even a minimum-width window can
    // show the full list without a nested flyout covering its parent.
    fn language_menu(&mut self, ui: &mut egui::Ui) {
        let choices = std::iter::once(Language::Auto).chain(Locale::ALL.map(Language::Manual));
        for choice in choices {
            let label = match choice {
                Language::Auto => RichText::new(self.text.menu.automatic),
                Language::Manual(l) => RichText::new(l.name()).font(FontId::new(
                    self.typo.desktop.menu,
                    crate::fonts::name_family(l),
                )),
            };
            let radio = ui.radio(choice == self.language, label);
            if choice == self.language && std::mem::take(&mut self.focus_language) {
                radio.request_focus();
            }
            if radio.clicked() {
                self.choosing_language = false;
                ui.close_menu();
                self.choose_language(ui.ctx(), choice);
                break;
            }
        }
    }

    fn view_menu(&mut self, ui: &mut egui::Ui) {
        let m = self.text.menu;
        for (label, shortcut, mode) in [
            (m.standard, "Alt+1", Mode::Standard),
            (m.scientific, "Alt+2", Mode::Scientific),
            (m.programmer, "Alt+3", Mode::Programmer),
            (m.statistics, "Alt+4", Mode::Statistics),
        ] {
            if menu_item(ui, label, shortcut, self.session.mode() == mode) {
                self.session.apply(Command::SetMode(mode));
                ui.close_menu();
            }
        }
        ui.separator();
        let language = ui.button(m.language);
        if language.clicked() {
            self.focus_language = language.has_focus();
            self.choosing_language = true;
            ui.ctx().request_repaint();
        }
        if ui.button(m.appearance).clicked() {
            self.draft = Some(self.typo.prefs);
            ui.close_menu();
            ui.ctx().request_repaint();
        }
        if self.supports_always_on_top
            && ui
                .checkbox(&mut self.always_on_top, m.always_on_top)
                .changed()
        {
            let level = if self.always_on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            };
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::WindowLevel(level));
            self.save();
            ui.close_menu();
        }
        ui.separator();
        self.panel_item(ui, m.basic, "Ctrl+F4", Panel::None);
        self.panel_item(ui, m.history, "Ctrl+H", Panel::History);
        if menu_item(ui, m.grouping, "", self.session.grouping()) {
            self.session.apply(Command::ToggleGrouping);
            ui.close_menu();
        }
        self.panel_item(ui, m.units, "Ctrl+U", Panel::Units);
        self.panel_item(ui, m.date, "Ctrl+E", Panel::Date);
        ui.menu_button(m.sheets, |ui| {
            self.popup(ui, |app, ui| {
                app.panel_item(ui, m.mortgage, "", Panel::Mortgage);
                app.panel_item(ui, m.lease, "", Panel::Lease);
                app.panel_item(ui, m.mpg, "", Panel::Mpg);
                app.panel_item(ui, m.liters, "", Panel::LitersPer100);
            });
        });
    }

    fn panel_item(&mut self, ui: &mut egui::Ui, label: &str, shortcut: &str, panel: Panel) {
        let on = self.session.panel() == panel && panel != Panel::None;
        if menu_item(ui, label, shortcut, on) {
            self.session.apply(Command::SetPanel(panel));
            ui.close_menu();
        }
    }

    fn edit_menu(&mut self, ui: &mut egui::Ui) {
        let m = self.text.menu;
        if menu_item(ui, m.copy, "Ctrl+C", false) {
            if let Effect::Copy(text) = self.session.apply(Command::Copy) {
                ui.ctx().copy_text(text);
            }
            ui.close_menu();
        }
        if menu_item(ui, m.paste, "Ctrl+V", false) {
            if let Some(text) = read_clipboard() {
                self.session.paste(&text);
            }
            ui.close_menu();
        }
        ui.separator();
        let copy = &mut self.display.copy;
        let click = ui.checkbox(&mut copy.on_click, m.copy_on_click);
        let equals = ui.checkbox(&mut copy.on_equals, m.copy_on_equals);
        let sound = ui.checkbox(&mut self.key_sounds, m.key_sounds);
        if click.changed() || equals.changed() || sound.changed() {
            self.save();
            ui.close_menu();
        }
        ui.separator();
        if menu_item(ui, m.clear, "Ctrl+Shift+D", false) {
            self.session.apply(Command::ClearHistory);
            ui.close_menu();
        }
    }

    fn pad(&self) -> Pad {
        Pad {
            mode: self.session.mode(),
            typo: self.typo,
            scale: self.key_scale,
        }
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let mode = self.session.mode();
        let spec = self.typo.spec(mode);
        let area = ui.available_rect_before_wrap();
        let (display, rest) = take_top(area, self.typo.display_height(), layout::SECTION_GAP);
        self.display.show(
            ui,
            display,
            self.typo,
            &self.session,
            !self.editing_panel,
            self.text,
        );
        let (header, keys) = if spec.header > 0.0 {
            take_top(rest, spec.header, layout::SECTION_GAP)
        } else {
            (Rect::NOTHING, rest)
        };
        let grid = Grid::fit(keys, spec.groups);
        self.key_scale = grid.label_scale(self.typo.key_sizes(mode).1);
        match mode {
            Mode::Standard => self.standard_pad(ui, &grid, 0, [true; 10], true),
            Mode::Scientific => {
                let sci = grid.span(0, 0, 4, 1);
                let angles = Rect::from_x_y_ranges(sci.x_range(), header.y_range());
                self.angle_row(ui, angles);
                self.scientific_pad(ui, &grid);
                self.standard_pad(ui, &grid, grid.first_col(1), [true; 10], true);
            }
            Mode::Programmer => {
                self.bit_field(ui, header);
                self.programmer_pad(ui, &grid);
                let digits = std::array::from_fn(|d| {
                    self.session
                        .programmer()
                        .map(|p| p.digit_enabled(d as u8))
                        .unwrap_or(true)
                });
                self.standard_pad(ui, &grid, grid.first_col(2), digits, false);
            }
            Mode::Statistics => {
                self.statistics_pad(ui, &grid);
                self.standard_pad(ui, &grid, grid.first_col(1), [true; 10], true);
            }
        }
        // Claim the area without adding a widget that could sit above the keys.
        ui.advance_cursor_after_rect(area);
    }

    /// Memory, clear, digits, and arithmetic: five columns starting at `col`.
    fn standard_pad(
        &mut self,
        ui: &mut egui::Ui,
        grid: &Grid,
        col: usize,
        digits: [bool; 10],
        extras: bool,
    ) {
        let c = col;
        let rows: [[(&str, Command, Kind, bool); 5]; 2] = [
            [
                ("MC", Command::MemClear, Kind::Mem, true),
                ("MR", Command::MemRecall, Kind::Mem, true),
                ("MS", Command::MemStore, Kind::Mem, true),
                ("M+", Command::MemAdd, Kind::Mem, true),
                ("M-", Command::MemSub, Kind::Mem, true),
            ],
            [
                ("<-", Command::Backspace, Kind::Clear, true),
                ("CE", Command::ClearEntry, Kind::Clear, true),
                ("C", Command::Clear, Kind::Clear, true),
                ("±", Command::Negate, Kind::Op, true),
                ("√", Command::Sqrt, Kind::Op, extras),
            ],
        ];
        for (row, cells) in rows.iter().enumerate() {
            for (i, (label, cmd, kind, enabled)) in cells.iter().enumerate() {
                if self
                    .pad()
                    .key(ui, grid.cell(c + i, row), label, *kind, *enabled)
                {
                    self.press(ui.ctx(), *cmd);
                }
            }
        }
        for (row, (first, op_label, op)) in [
            (7u8, "/", Command::Div),
            (4, "*", Command::Mul),
            (1, "-", Command::Sub),
        ]
        .into_iter()
        .enumerate()
        {
            for i in 0..3u8 {
                let d = first + i;
                let label = DIGIT_LABELS[d as usize];
                let rect = grid.cell(c + i as usize, row + 2);
                if self
                    .pad()
                    .key(ui, rect, label, Kind::Digit, digits[d as usize])
                {
                    self.press(ui.ctx(), Command::Digit(d));
                }
            }
            if self
                .pad()
                .key(ui, grid.cell(c + 3, row + 2), op_label, Kind::Op, true)
            {
                self.press(ui.ctx(), op);
            }
        }
        if self
            .pad()
            .key(ui, grid.span(c, 5, 2, 1), "0", Kind::Digit, digits[0])
        {
            self.press(ui.ctx(), Command::Digit(0));
        }
        if self
            .pad()
            .key(ui, grid.cell(c + 2, 5), ".", Kind::Digit, extras)
        {
            self.press(ui.ctx(), Command::Dot);
        }
        if self.pad().key(ui, grid.cell(c + 3, 5), "+", Kind::Op, true) {
            self.press(ui.ctx(), Command::Add);
        }
        if self
            .pad()
            .key(ui, grid.cell(c + 4, 2), "%", Kind::Op, extras)
        {
            self.press(ui.ctx(), Command::Percent);
        }
        if self
            .pad()
            .key(ui, grid.cell(c + 4, 3), "1/x", Kind::Op, extras)
        {
            self.press(ui.ctx(), Command::Recip);
        }
        if self
            .pad()
            .key(ui, grid.span(c + 4, 4, 1, 2), "=", Kind::Equal, true)
        {
            self.press(ui.ctx(), Command::Equals);
        }
    }

    fn angle_row(&mut self, ui: &mut egui::Ui, rect: Rect) {
        segment_track(ui, rect);
        for (i, (label, angle, cmd)) in [
            (
                self.text.panel.degrees,
                AngleMode::Degrees,
                Command::Degrees,
            ),
            (
                self.text.panel.radians,
                AngleMode::Radians,
                Command::Radians,
            ),
            (self.text.panel.grads, AngleMode::Grads, Command::Grads),
        ]
        .into_iter()
        .enumerate()
        {
            let cell = layout::split_h(rect.shrink(2.0), 3, i, 2.0);
            if self
                .pad()
                .choice(ui, cell, label, self.session.angle() == angle)
            {
                self.press(ui.ctx(), cmd);
            }
        }
    }

    fn scientific_pad(&mut self, ui: &mut egui::Ui, grid: &Grid) {
        let rows = [
            [
                ("Inv", Command::ToggleInv),
                ("Hyp", Command::ToggleHyp),
                ("F-E", Command::ToggleFe),
                ("π", Command::Pi),
            ],
            [
                ("sin", Command::Sin),
                ("cos", Command::Cos),
                ("tan", Command::Tan),
                ("ln", Command::Ln),
            ],
            [
                ("sinh", Command::Sinh),
                ("cosh", Command::Cosh),
                ("tanh", Command::Tanh),
                ("log", Command::Log),
            ],
            [
                ("x²", Command::Square),
                ("x³", Command::Cube),
                ("x^y", Command::Pow),
                ("y√x", Command::YRoot),
            ],
            [
                ("10^x", Command::TenPow),
                ("n!", Command::Fact),
                ("Mod", Command::Mod),
                ("Exp", Command::Exp),
            ],
            [
                ("dms", Command::Dms),
                ("Int", Command::Int),
                ("(", Command::LParen),
                (")", Command::RParen),
            ],
        ];
        for (row, cells) in rows.into_iter().enumerate() {
            for (col, (label, cmd)) in cells.into_iter().enumerate() {
                let kind = match cmd {
                    Command::ToggleInv => toggle(self.session.inv()),
                    Command::ToggleHyp => toggle(self.session.hyp()),
                    Command::ToggleFe => toggle(self.session.fe()),
                    _ => Kind::Func,
                };
                if self.pad().key(ui, grid.cell(col, row), label, kind, true) {
                    self.press(ui.ctx(), cmd);
                }
            }
        }
    }

    /// Base and word size (group 0), logic keys and hex digits (group 1).
    fn programmer_pad(&mut self, ui: &mut egui::Ui, grid: &Grid) {
        let bases = grid.span(0, 0, 1, 3);
        segment_track(ui, bases);
        for (i, (label, base, cmd)) in [
            ("Hex", IntBase::Hex, Command::Hex),
            ("Dec", IntBase::Dec, Command::Dec),
            ("Oct", IntBase::Oct, Command::Oct),
            ("Bin", IntBase::Bin, Command::Bin),
        ]
        .into_iter()
        .enumerate()
        {
            let cell = layout::split_v(bases.shrink(2.0), 4, i, 2.0);
            if self
                .pad()
                .choice(ui, cell, label, self.session.int_base() == base)
            {
                self.press(ui.ctx(), cmd);
            }
        }
        let words = grid.span(0, 3, 1, 3);
        segment_track(ui, words);
        for (i, (label, word, cmd)) in [
            ("Qword", WordSize::Qword, Command::Qword),
            ("Dword", WordSize::Dword, Command::Dword),
            ("Word", WordSize::Word, Command::Word),
            ("Byte", WordSize::Byte, Command::Byte),
        ]
        .into_iter()
        .enumerate()
        {
            let cell = layout::split_v(words.shrink(2.0), 4, i, 2.0);
            if self
                .pad()
                .choice(ui, cell, label, self.session.word_size() == word)
            {
                self.press(ui.ctx(), cmd);
            }
        }

        let c = grid.first_col(1);
        if self
            .pad()
            .key(ui, grid.span(c, 0, 2, 1), "Mod", Kind::Func, true)
        {
            self.press(ui.ctx(), Command::Mod);
        }
        let pairs = [
            (("(", Command::LParen), (")", Command::RParen)),
            (("RoL", Command::Rol), ("RoR", Command::Ror)),
            (("Or", Command::Or), ("Xor", Command::Xor)),
            (("Lsh", Command::Lsh), ("Rsh", Command::Rsh)),
            (("Not", Command::Not), ("And", Command::And)),
        ];
        for (i, ((a, a_cmd), (b, b_cmd))) in pairs.into_iter().enumerate() {
            if self.pad().key(ui, grid.cell(c, i + 1), a, Kind::Func, true) {
                self.press(ui.ctx(), a_cmd);
            }
            if self
                .pad()
                .key(ui, grid.cell(c + 1, i + 1), b, Kind::Func, true)
            {
                self.press(ui.ctx(), b_cmd);
            }
        }
        for (row, digit) in (10u8..16).enumerate() {
            let enabled = self
                .session
                .programmer()
                .map(|p| p.digit_enabled(digit))
                .unwrap_or(false);
            let label = DIGIT_LABELS[digit as usize];
            if self
                .pad()
                .key(ui, grid.cell(c + 2, row), label, Kind::Digit, enabled)
            {
                self.press(ui.ctx(), Command::Digit(digit));
            }
        }
    }

    /// Two rows of 32 bits, most significant first, grouped by nibble.
    fn bit_field(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let selected = self.session.selected_bit();
        let Some(calc) = self.session.programmer() else {
            return;
        };
        let mut bits = [(false, false); 64];
        for (index, bit) in bits.iter_mut().enumerate() {
            *bit = (calc.bit(index as u32), calc.bit_enabled(index as u32));
        }
        let painter = ui.painter_at(rect);
        let font = self.typo.font(Role::Bit);
        let caption = self.typo.font(Role::Index);
        let mut toggled = None;
        for index in (0..64).rev() {
            let cell = self.typo.bit_cell(rect, index);
            let slot = (63 - index) % 32;
            let (on, enabled) = bits[index];
            let sense = if enabled {
                Sense::click()
            } else {
                Sense::hover()
            };
            let response = ui.interact(cell, ui.id().with(("bit", index)), sense);
            if enabled && response.hovered() {
                painter.rect_filled(cell, theme::BIT_ROUNDING, theme::BIT_HOVER);
            }
            let color = match (enabled, on) {
                (false, _) => theme::BIT_DISABLED,
                (true, true) => theme::BIT_ON,
                (true, false) => theme::BIT_OFF,
            };
            painter.text(
                cell.center(),
                Align2::CENTER_CENTER,
                if on { "1" } else { "0" },
                font.clone(),
                color,
            );
            if selected as usize == index {
                let bar = Rect::from_min_max(
                    pos2(cell.min.x + 1.0, cell.max.y - 2.0),
                    pos2(cell.max.x - 1.0, cell.max.y),
                );
                painter.rect_filled(bar, 1.0, theme::ACCENT);
            }
            if response.clicked() {
                toggled = Some(index as u32);
            }
            // Caption the first bit of each byte and the last bit of the row.
            let caption_text = if slot % 8 == 0 {
                Some((index, Align2::LEFT_TOP, cell.left_bottom()))
            } else if slot == 31 {
                Some((index, Align2::RIGHT_TOP, cell.right_bottom()))
            } else {
                None
            };
            if let Some((n, align, pos)) = caption_text {
                painter.text(
                    pos,
                    align,
                    n.to_string(),
                    caption.clone(),
                    theme::CAPTION_TEXT,
                );
            }
        }
        if let Some(index) = toggled {
            if self.key_sounds {
                crate::sound::play();
            }
            self.session.toggle_bit(index);
        }
    }

    /// Data list and statistics keys: three columns at the left of the grid.
    fn statistics_pad(&mut self, ui: &mut egui::Ui, grid: &Grid) {
        let list = grid.span(0, 0, 3, 2);
        self.data_list(ui, list);
        if self.pad().key(
            ui,
            grid.span(0, 2, 2, 1),
            self.text.panel.add,
            Kind::Equal,
            true,
        ) {
            self.press(ui.ctx(), Command::AddDatum);
        }
        if self
            .pad()
            .key(ui, grid.cell(2, 2), "CAD", Kind::Clear, true)
        {
            self.press(ui.ctx(), Command::ClearData);
        }
        for (col, (label, stat)) in [
            ("n", Stat::Count),
            ("avg", Stat::Mean),
            ("avg²", Stat::MeanSquare),
        ]
        .into_iter()
        .enumerate()
        {
            if self
                .pad()
                .key(ui, grid.cell(col, 3), label, Kind::Func, true)
            {
                self.press(ui.ctx(), Command::Stat(stat));
            }
        }
        let pairs = [
            [("Σx", Stat::Sum), ("Σx²", Stat::SumSquare)],
            [("σn", Stat::PopStdDev), ("σn-1", Stat::SampleStdDev)],
        ];
        for (row, pair) in pairs.into_iter().enumerate() {
            let band = grid.span(0, row + 4, 3, 1);
            for (i, (label, stat)) in pair.into_iter().enumerate() {
                let rect = layout::split_h(band, 2, i, layout::GAP);
                if self.pad().key(ui, rect, label, Kind::Func, true) {
                    self.press(ui.ctx(), Command::Stat(stat));
                }
            }
        }
    }

    fn data_list(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let grouping = self.session.grouping();
        let lines: Vec<String> = self
            .session
            .statistics()
            .map(|s| {
                s.data()
                    .iter()
                    .map(|n| {
                        format_number(
                            n,
                            FormatOpts {
                                sig_digits: 16,
                                grouping,
                                scientific: false,
                            },
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        ui.painter().rect(
            rect,
            theme::LIST_ROUNDING,
            theme::LIST_FILL,
            theme::LIST_STROKE,
        );
        ui.allocate_new_ui(UiBuilder::new().max_rect(rect.shrink(6.0)), |ui| {
            ui.label(
                RichText::new((self.text.count)(lines.len()))
                    .font(self.typo.font(Role::Caption))
                    .color(theme::CAPTION_TEXT),
            );
            ScrollArea::both()
                .id_salt("data")
                .min_scrolled_height(self.typo.line(Role::Data))
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for (i, line) in lines.iter().enumerate() {
                        let text = RichText::new(format!("{:>3}  {line}", i + 1))
                            .font(self.typo.font(Role::Data));
                        ui.add(egui::Label::new(text).extend());
                    }
                });
        });
    }

    fn side_panel(&mut self, ui: &mut egui::Ui, panel: Panel) {
        let spacing = ui.spacing_mut();
        spacing.button_padding = vec2(10.0, 4.0);
        spacing.interact_size.y = 26.0_f32.max(self.typo.line(Role::Body) + 8.);
        spacing.item_spacing.y = 6.0;
        let menu = self.text.menu;
        let title = match panel {
            Panel::None => return,
            Panel::History => menu.history,
            Panel::Units => menu.units,
            Panel::Date => menu.date,
            Panel::Mortgage => menu.mortgage,
            Panel::Lease => menu.lease,
            Panel::Mpg => menu.mpg,
            Panel::LitersPer100 => menu.liters,
        };
        if panel_title(ui, title, menu.basic) {
            self.session.apply(Command::SetPanel(Panel::None));
            return;
        }
        if panel == Panel::History {
            return self.history_panel(ui);
        }
        ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| match panel {
                Panel::History => unreachable!(),
                Panel::Units => self.units_panel(ui),
                Panel::Date => self.date_panel(ui),
                Panel::Mortgage | Panel::Lease | Panel::Mpg | Panel::LitersPer100 => {
                    self.sheet_panel(ui)
                }
                Panel::None => {}
            });
    }

    fn history_panel(&mut self, ui: &mut egui::Ui) {
        let rows: Vec<(usize, String, String)> = self
            .session
            .history()
            .iter()
            .enumerate()
            .map(|(i, step)| (i, step.expression.clone(), step.result_text.clone()))
            .collect();
        let mut recall = None;
        let list_height = (ui.available_height() - ui.spacing().interact_size.y - 16.).max(60.0);
        ScrollArea::both()
            .auto_shrink([false, true])
            .max_height(list_height)
            .show(ui, |ui| {
                if rows.is_empty() {
                    ui.label(RichText::new(self.text.panel.empty).color(theme::TEXT_MUTED));
                }
                for (i, expression, result) in &rows {
                    if history_row(ui, self.typo, expression, result) {
                        recall = Some(*i);
                    }
                }
            });
        if let Some(index) = recall {
            self.session.recall(index);
        }
        ui.add_space(6.0);
        if ui.button(self.text.menu.clear).clicked() {
            self.session.apply(Command::ClearHistory);
        }
    }

    fn units_panel(&mut self, ui: &mut egui::Ui) {
        let Some(form) = self.session.unit_form_mut() else {
            return;
        };
        let mut category = form.category;
        ComboBox::from_id_salt("unit-category")
            .selected_text((self.text.category)(category))
            .show_ui(ui, |ui| {
                for item in Category::all() {
                    ui.selectable_value(&mut category, *item, (self.text.category)(*item));
                }
            });
        if category != form.category {
            form.category = category;
            form.from_index = 0;
            form.to_index = 1.min(units::units(category).len().saturating_sub(1));
        }
        let names: Vec<&str> = units::units(form.category)
            .iter()
            .map(|u| (self.text.unit)(u.id))
            .collect();
        let mut from_index = form.from_index.min(names.len().saturating_sub(1));
        let mut to_index = form.to_index.min(names.len().saturating_sub(1));
        combo_index(
            ui,
            "unit-from",
            self.text.panel.unit_from,
            &names,
            &mut from_index,
        );
        combo_index(
            ui,
            "unit-to",
            self.text.panel.unit_to,
            &names,
            &mut to_index,
        );
        form.from_index = from_index;
        form.to_index = to_index;
        ui.label(self.text.panel.value);
        self.editing_panel |= number_edit(ui, &mut form.input, 240.);
        let (form, cached) = self.session.unit_form_with_result().unwrap();
        let value = match cached {
            Some(Err(e)) => (self.text.error)(*e),
            _ => &form.output,
        };
        ui.label((self.text.result)(value));
    }

    fn date_panel(&mut self, ui: &mut egui::Ui) {
        let Some(form) = self.session.date_form_mut() else {
            return;
        };
        ui.label(self.text.panel.date_from);
        self.editing_panel |= date_row(
            ui,
            &mut form.from_year,
            &mut form.from_month,
            &mut form.from_day,
        );
        ui.label(self.text.panel.date_to);
        self.editing_panel |= date_row(ui, &mut form.to_year, &mut form.to_month, &mut form.to_day);
        let (_, dates) = self.session.date_form_with_result().unwrap();
        ui.label(
            dates
                .difference
                .map(self.text.span)
                .unwrap_or_else(|e| (self.text.error)(e).into()),
        );
        ui.separator();
        ui.label(self.text.panel.shift);
        let form = self.session.date_form_mut().unwrap();
        ui.horizontal(|ui| {
            self.editing_panel |= labeled_edit(ui, self.text.panel.years, &mut form.add_years);
            self.editing_panel |= labeled_edit(ui, self.text.panel.months, &mut form.add_months);
            self.editing_panel |= labeled_edit(ui, self.text.panel.days, &mut form.add_days);
        });
        let (form, dates) = self.session.date_form_with_result().unwrap();
        let value = match dates.shifted {
            Ok(_) => &form.shifted,
            Err(e) => (self.text.error)(e),
        };
        ui.label((self.text.result)(value));
    }

    fn sheet_panel(&mut self, ui: &mut egui::Ui) {
        let mut focused = false;
        {
            let Some(form) = self.session.sheet_mut() else {
                return;
            };
            let labels: Vec<&str> = form
                .kind
                .fields()
                .iter()
                .copied()
                .map(self.text.field)
                .collect();
            ui.label(self.text.panel.solve);
            let mut unknown = form.unknown;
            for (i, label) in labels.iter().enumerate() {
                ui.radio_value(&mut unknown, i, *label);
            }

            form.unknown = unknown;
            let (form, cached) = self.session.sheet_with_result(false).unwrap();
            let result = match cached {
                Ok(_) => form.result.clone(),
                Err(e) => (self.text.error)(*e).to_owned(),
            };
            let form = self.session.sheet_mut().unwrap();
            for (i, label) in labels.iter().enumerate() {
                ui.label(*label);
                if i == unknown {
                    ui.label(&result);
                } else if i < form.values.len() {
                    focused |= number_edit(ui, &mut form.values[i], 220.);
                }
            }
            let force = ui.button(self.text.panel.calculate).clicked();
            let (form, cached) = self.session.sheet_with_result(force).unwrap();
            let value = match cached {
                Ok(_) => &form.result,
                Err(e) => (self.text.error)(*e),
            };
            if result != value {
                ui.ctx().request_repaint();
            }
            ui.label((self.text.result)(value));
        }
        self.editing_panel |= focused;
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        let mut open = self.about;
        let mut close = false;
        egui::Window::new(self.text.menu.about)
            .id(egui::Id::new("about"))
            .max_size(ctx.screen_rect().size() - vec2(24., 56.))
            .vscroll(true)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(concat!("acalc ", env!("CARGO_PKG_VERSION")));
                ui.label("Copyright (C) Yu-Hsiung Chiu");
                ui.label(self.text.about.description);
                ui.label(self.text.about.precedence);
                for (id, title, text) in [
                    (
                        "software",
                        "acalc (GPL-3.0-only)",
                        include_str!("../LICENSE"),
                    ),
                    ("fonts", self.text.about.fonts, crate::fonts::LICENSES),
                ] {
                    egui::CollapsingHeader::new(title)
                        .id_salt(id)
                        .show(ui, |ui| {
                            ScrollArea::vertical()
                                .max_height(ui.ctx().screen_rect().height() * 0.4)
                                .show(ui, |ui| {
                                    ui.add(egui::Label::new(text).wrap().selectable(true));
                                });
                        });
                }
                close = ui.button(self.text.about.ok).clicked();
            });
        self.about = open && !close;
    }
}

fn menu_width(ui: &egui::Ui, m: crate::i18n::Menu, font: FontId) -> f32 {
    let padding = ui.spacing().button_padding.x * 2.;
    [m.view, m.edit, m.help]
        .into_iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(label.into(), font.clone(), theme::TEXT)
                .size()
                .x
                + padding
        })
        .sum::<f32>()
        + ui.spacing().item_spacing.x * 2.
}

fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str, selected: bool) -> bool {
    ui.add(
        egui::Button::new(label)
            .wrap()
            .selected(selected)
            .shortcut_text(shortcut),
    )
    .clicked()
}

/// Split `rect` into a band of height `h` at the top and the rest below `gap`.
fn take_top(rect: Rect, h: f32, gap: f32) -> (Rect, Rect) {
    let top = Rect::from_min_size(rect.min, vec2(rect.width(), h));
    let rest = Rect::from_min_max(pos2(rect.min.x, rect.min.y + h + gap), rect.max);
    (top, rest)
}

#[derive(Clone, Copy)]
enum Kind {
    Digit,
    Op,
    Func,
    Mem,
    Clear,
    Equal,
    Toggled,
}

fn toggle(on: bool) -> Kind {
    if on {
        Kind::Toggled
    } else {
        Kind::Func
    }
}

fn key_style(kind: Kind) -> theme::KeyStyle {
    match kind {
        Kind::Digit => theme::DIGIT,
        Kind::Op => theme::OPERATOR,
        Kind::Func => theme::FUNCTION,
        Kind::Mem => theme::MEMORY,
        Kind::Clear => theme::CLEAR,
        Kind::Equal => theme::EQUAL,
        Kind::Toggled => theme::TOGGLED,
    }
}

#[derive(Clone, Copy)]
struct Pad {
    mode: Mode,
    typo: Typography,
    scale: f32,
}

impl Pad {
    fn font(self, role: Role) -> FontId {
        let mut id = self.typo.font(role);
        // Quantize only during a resize to limit transient glyphs in the atlas.
        if (self.scale - 1.).abs() > 0.01 {
            id.size = (id.size * self.scale * 2.).round() / 2.;
        }
        id
    }

    /// One keypad key painted into `rect`. Returns true when clicked.
    fn key(self, ui: &mut egui::Ui, rect: Rect, label: &str, kind: Kind, enabled: bool) -> bool {
        // The grid emits every cell in a fixed order, even when disabled.
        let id = ui.auto_id_with(("key", self.mode as u8));
        ui.skip_ahead_auto_ids(1);
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(rect, id, sense);
        let style = key_style(kind);
        let (fill, text) = if !enabled {
            (style.fill, theme::DISABLED_TEXT)
        } else if response.is_pointer_button_down_on() {
            (style.pressed, style.text)
        } else if response.hovered() {
            (style.hover, style.text)
        } else {
            (style.fill, style.text)
        };
        let role = match kind {
            Kind::Digit | Kind::Op => Role::Digit,
            Kind::Func | Kind::Toggled => Role::Function,
            Kind::Equal => Role::Equals,
            Kind::Clear => Role::Clear,
            Kind::Mem => Role::MemoryKey,
        };
        let painter = ui.painter();
        painter.rect(rect, theme::KEY_ROUNDING, fill, style.stroke);
        crate::appearance_ui::label(painter, rect, label, self.font(role), text);
        response.clicked()
    }
}

/// Keep the close button visible while the panel contents scroll.
fn panel_title(ui: &mut egui::Ui, title: &str, basic: &str) -> bool {
    let size = vec2(ui.available_width(), ui.spacing().interact_size.y);
    let close = ui.allocate_ui_with_layout(
        size,
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            let close = ui
                .button(RichText::new("×").heading())
                .on_hover_text(format!("{basic} (Ctrl+F4)"));
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(title).heading().color(theme::TEXT)).wrap());
            });
            close.clicked()
        },
    );
    ui.add_space(8.0);
    close.inner
}

/// One history entry: expression above, result below, both right-aligned.
fn history_row(ui: &mut egui::Ui, typo: Typography, expression: &str, result: &str) -> bool {
    let expr = ui.painter().layout_no_wrap(
        expression.to_owned(),
        typo.font(Role::Caption),
        theme::TEXT_MUTED,
    );
    let value = ui.painter().layout_no_wrap(
        result.to_owned(),
        typo.font(Role::HistoryValue),
        theme::TEXT,
    );
    let size = vec2(
        ui.available_width()
            .max(expr.size().x.max(value.size().x) + 20.),
        expr.size().y + value.size().y + 15.,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter_at(rect);
    if response.hovered() {
        painter.rect_filled(rect, theme::LIST_ROUNDING, theme::ROW_HOVER);
    }
    let inner = rect.shrink2(vec2(10.0, 6.0));
    painter.galley(
        inner.right_top() - vec2(expr.size().x, 0.),
        expr,
        theme::TEXT_MUTED,
    );
    painter.galley(inner.right_bottom() - value.size(), value, theme::TEXT);
    response.clicked()
}

/// Background for a group of `choice` items.
fn segment_track(ui: &egui::Ui, rect: Rect) {
    ui.painter().rect(
        rect,
        theme::CHOICE_ROUNDING,
        theme::TRACK_FILL,
        theme::TRACK_STROKE,
    );
}

impl Pad {
    /// One option of a segmented selector. Returns true when clicked.
    fn choice(self, ui: &mut egui::Ui, rect: Rect, label: &str, selected: bool) -> bool {
        let id = ui.auto_id_with(("choice", self.mode as u8));
        ui.skip_ahead_auto_ids(1);
        let response = ui.interact(rect, id, Sense::click());
        let painter = ui.painter();
        if selected {
            painter.rect(
                rect,
                theme::CHOICE_ROUNDING,
                theme::CHOICE_ON_FILL,
                theme::CHOICE_ON_STROKE,
            );
        } else if response.hovered() {
            painter.rect_filled(rect, theme::CHOICE_ROUNDING, theme::CHOICE_HOVER);
        }
        let color = if selected {
            theme::CHOICE_ON_TEXT
        } else {
            theme::CHOICE_TEXT
        };
        crate::appearance_ui::label(painter, rect, label, self.font(Role::Choice), color);
        response.clicked()
    }
}

fn combo_index(ui: &mut egui::Ui, id: &str, caption: &str, names: &[&str], index: &mut usize) {
    if names.is_empty() {
        return;
    }
    let selected = names.get(*index).copied().unwrap_or(names[0]);
    ui.label(caption);
    ComboBox::from_id_salt(id)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for (i, name) in names.iter().enumerate() {
                ui.selectable_value(index, i, *name);
            }
        });
}

fn number_edit(ui: &mut egui::Ui, text: &mut String, width: f32) -> bool {
    use egui::text::{CCursor, CCursorRange};
    // Resolve Tab before TextEdit handles input, including digits delivered
    // in the same frame. Pointer clicks still place the caret normally.
    let id = ui.next_auto_id();
    let focused = ui.memory_mut(|memory| {
        memory.interested_in_focus(id);
        memory.has_focus(id) && !memory.had_focus_last_frame(id)
    });
    if focused {
        let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let all = CCursorRange::two(CCursor::new(0), CCursor::new(text.chars().count()));
        state.cursor.set_char_range(Some(all));
        state.store(ui.ctx(), id);
    }
    ui.add(TextEdit::singleline(text).id(id).desired_width(width))
        .has_focus()
}

fn date_row(ui: &mut egui::Ui, year: &mut String, month: &mut String, day: &mut String) -> bool {
    ui.horizontal(|ui| {
        let y = number_edit(ui, year, 70.);
        let m = number_edit(ui, month, 40.);
        let d = number_edit(ui, day, 40.);
        y || m || d
    })
    .inner
}

fn labeled_edit(ui: &mut egui::Ui, label: &str, text: &mut String) -> bool {
    ui.label(label);
    number_edit(ui, text, 48.)
}

fn mods_of(mods: egui::Modifiers) -> Mods {
    Mods {
        ctrl: mods.command || mods.ctrl,
        alt: mods.alt,
        shift: mods.shift,
    }
}

fn key_id(key: egui::Key) -> Option<KeyId> {
    Some(match key {
        egui::Key::Enter => KeyId::Enter,
        egui::Key::Escape => KeyId::Escape,
        egui::Key::Backspace => KeyId::Backspace,
        egui::Key::Delete => KeyId::Delete,
        egui::Key::Space => KeyId::Space,
        egui::Key::F1 => KeyId::F(1),
        egui::Key::F2 => KeyId::F(2),
        egui::Key::F3 => KeyId::F(3),
        egui::Key::F4 => KeyId::F(4),
        egui::Key::F5 => KeyId::F(5),
        egui::Key::F6 => KeyId::F(6),
        egui::Key::F7 => KeyId::F(7),
        egui::Key::F8 => KeyId::F(8),
        egui::Key::F9 => KeyId::F(9),
        egui::Key::F10 => KeyId::F(10),
        egui::Key::F11 => KeyId::F(11),
        egui::Key::F12 => KeyId::F(12),
        egui::Key::A => KeyId::Char('a'),
        egui::Key::B => KeyId::Char('b'),
        egui::Key::C => KeyId::Char('c'),
        egui::Key::D => KeyId::Char('d'),
        egui::Key::E => KeyId::Char('e'),
        egui::Key::F => KeyId::Char('f'),
        egui::Key::G => KeyId::Char('g'),
        egui::Key::H => KeyId::Char('h'),
        egui::Key::I => KeyId::Char('i'),
        egui::Key::J => KeyId::Char('j'),
        egui::Key::K => KeyId::Char('k'),
        egui::Key::L => KeyId::Char('l'),
        egui::Key::M => KeyId::Char('m'),
        egui::Key::N => KeyId::Char('n'),
        egui::Key::O => KeyId::Char('o'),
        egui::Key::P => KeyId::Char('p'),
        egui::Key::Q => KeyId::Char('q'),
        egui::Key::R => KeyId::Char('r'),
        egui::Key::S => KeyId::Char('s'),
        egui::Key::T => KeyId::Char('t'),
        egui::Key::U => KeyId::Char('u'),
        egui::Key::V => KeyId::Char('v'),
        egui::Key::W => KeyId::Char('w'),
        egui::Key::X => KeyId::Char('x'),
        egui::Key::Y => KeyId::Char('y'),
        egui::Key::Z => KeyId::Char('z'),
        egui::Key::Num0 => KeyId::Char('0'),
        egui::Key::Num1 => KeyId::Char('1'),
        egui::Key::Num2 => KeyId::Char('2'),
        egui::Key::Num3 => KeyId::Char('3'),
        egui::Key::Num4 => KeyId::Char('4'),
        egui::Key::Num5 => KeyId::Char('5'),
        egui::Key::Num6 => KeyId::Char('6'),
        egui::Key::Num7 => KeyId::Char('7'),
        egui::Key::Num8 => KeyId::Char('8'),
        egui::Key::Num9 => KeyId::Char('9'),
        _ => return None,
    })
}

fn is_command_key(id: KeyId) -> bool {
    matches!(
        id,
        KeyId::Enter
            | KeyId::Escape
            | KeyId::Backspace
            | KeyId::Delete
            | KeyId::Space
            | KeyId::F(_)
    )
}

fn is_global(cmd: Command) -> bool {
    matches!(
        cmd,
        Command::SetMode(_) | Command::SetPanel(_) | Command::ClearHistory
    )
}

fn read_clipboard() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

#[test]
fn copy_uses_the_value_at_its_position_in_the_input_frame() {
    let ctx = egui::Context::default();
    let mut session = Session::new();
    session.set_mode(Mode::Programmer);
    for cmd in [Command::Qword, Command::Digit(1), Command::Negate] {
        session.apply(cmd);
    }
    let mut app = CalculatorApp::new(
        &ctx,
        session,
        Instant::now(),
        Typography::initial(Appearance::default()),
    );
    let press = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    // A slow frame can contain the base switch, scrolling, copy and the next edit.
    let input = egui::RawInput {
        events: vec![
            press(egui::Key::F8),
            press(egui::Key::Home),
            egui::Event::Copy,
            egui::Event::Paste("0".into()),
        ],
        ..Default::default()
    };
    let out = ctx.run(input, |ctx| app.handle_input(ctx));
    assert_eq!(out.platform_output.copied_text, "1".repeat(64));
    assert_eq!(app.session.display(), "0");
}

#[test]
fn releasing_alt_in_the_same_frame_does_not_type_the_mode_shortcut() {
    let ctx = egui::Context::default();
    let mut app = CalculatorApp::new(
        &ctx,
        Session::new(),
        Instant::now(),
        Typography::initial(Appearance::default()),
    );
    let key = |key, modifiers| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    // egui-winit can report both the shortcut and its text after Alt is up.
    let input = egui::RawInput {
        events: vec![
            key(egui::Key::Num3, egui::Modifiers::ALT),
            egui::Event::Text("3".into()),
            key(egui::Key::Num7, egui::Modifiers::NONE),
            egui::Event::Text("7".into()),
        ],
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| app.handle_input(ctx));
    assert_eq!(app.session.mode(), Mode::Programmer);
    assert_eq!(app.session.display(), "7");
}

#[test]
fn largest_fonts_stay_inside_the_smallest_window_in_every_mode() {
    for monospace in [false, true] {
        for mode in [
            Mode::Standard,
            Mode::Scientific,
            Mode::Programmer,
            Mode::Statistics,
        ] {
            let prefs = Appearance {
                monospace,
                keys: 150,
                result: 150,
                zoom: 150,
            };
            let ctx = egui::Context::default();
            let mut session = Session::new();
            session.set_mode(mode);
            let mut app =
                CalculatorApp::new(&ctx, session, Instant::now(), Typography::initial(prefs));
            for cmd in [
                Command::Digit(6),
                Command::Mul,
                Command::Digit(7),
                Command::Equals,
            ] {
                app.session.apply(cmd);
            }
            let size = app.typo.min_window_size(mode, Panel::None);
            let screen = Rect::from_min_size(egui::Pos2::ZERO, size);
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| app.show(ctx));
            assert_eq!(output.pixels_per_point, 1.5);
            let mut display = Vec::new();
            for shape in output.shapes {
                if let egui::Shape::Text(text) = shape.shape {
                    let bounds = Rect::from_min_size(text.pos, text.galley.size());
                    assert!(
                        screen.expand(1.0).contains_rect(bounds),
                        "{mode:?} {:?} {bounds:?}",
                        text.galley.text()
                    );
                    if mode == Mode::Standard
                        && text.pos.y > app.typo.menu_height()
                        && text.pos.y < app.typo.menu_height() + app.typo.display_height()
                    {
                        display.push((text.galley.text().to_owned(), bounds));
                    }
                }
            }
            if mode == Mode::Standard {
                assert_eq!(display.len(), 2, "{display:?}");
                assert_eq!(display[1].0, "42");
                assert!(display[0].1.bottom() <= display[1].1.top());
            }
        }
    }
}

#[cfg(test)]
mod interface_tests {
    use super::*;
    use crate::typography::Desktop;
    #[test]
    fn menu_shortcuts_and_side_panels_use_separate_desktop_sizes() {
        for general in [12., 14., 16.] {
            let ctx = egui::Context::default();
            let typo = Typography {
                prefs: Appearance::default(),
                desktop: Desktop { general, menu: 18. },
            };
            let mut app = CalculatorApp::new(&ctx, Session::new(), Instant::now(), typo);
            let frame = |app: &mut CalculatorApp, events| {
                let size = typo.min_window_size(app.session.mode(), app.session.panel());
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                        events,
                        ..Default::default()
                    },
                    |ctx| app.show(ctx),
                )
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) => Some((
                        t.galley.text().to_owned(),
                        t.galley.job.sections[0].format.font_id.size,
                        t.pos + t.galley.size() * 0.5,
                        s.clip_rect,
                    )),
                    _ => None,
                })
                .collect::<Vec<_>>()
            };
            let click = |app: &mut CalculatorApp, label: &str| {
                let text = frame(app, vec![])
                    .into_iter()
                    .find(|t| t.0 == label)
                    .unwrap_or_else(|| panic!("missing {label}"));
                assert_eq!(text.1, 18., "{label}");
                let pos = text.2;
                assert!(text.3.contains(pos));
                let button = |pressed| egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                frame(app, vec![egui::Event::PointerMoved(pos), button(true)]);
                frame(app, vec![button(false)]);
                frame(app, vec![]);
            };
            click(&mut app, "View");
            let open = frame(&mut app, vec![]);
            let item = open.iter().find(|t| t.0 == "Scientific").unwrap();
            let shortcut = open.iter().find(|t| t.0 == "Alt+2").unwrap();
            assert!(item.2.x < shortcut.2.x && (item.2.y - shortcut.2.y).abs() < 1.);
            click(&mut app, "Scientific");
            assert_eq!(app.session.mode(), Mode::Scientific);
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
                frame(&mut app, vec![]);
                let texts = frame(&mut app, vec![]);
                assert!(texts.iter().any(|t| t.0 == "sinh" && t.3.contains(t.2)));
                assert!(
                    texts.iter().any(|t| t.1 == general && t.3.contains(t.2)),
                    "{panel:?}"
                );
                assert!(
                    texts
                        .iter()
                        .any(|t| t.1 == typo.font(Role::Title).size && t.3.contains(t.2)),
                    "{panel:?}"
                );
            }
        }
    }
}

#[cfg(test)]
mod data_tests {
    use super::*;

    fn frame(
        ctx: &egui::Context,
        app: &mut CalculatorApp,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let size = app.typo.min_window_size(app.session.mode(), Panel::None);
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| app.show(ctx),
        )
    }

    #[test]
    fn copy_on_equals_only_copies_successful_results_at_evaluation_time() {
        let input = |s: &str| egui::Event::Text(s.into());
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for mode in [
            Mode::Standard,
            Mode::Scientific,
            Mode::Programmer,
            Mode::Statistics,
        ] {
            let ctx = egui::Context::default();
            let mut session = Session::new();
            session.set_mode(mode);
            let mut app = CalculatorApp::new(
                &ctx,
                session,
                Instant::now(),
                Typography::initial(Appearance::default()),
            );
            let out = frame(&ctx, &mut app, vec![input("12+30=")]);
            assert!(out.platform_output.copied_text.is_empty());
            assert_eq!(app.session.display(), "42");

            app.display.copy.on_equals = true;
            let repeat = frame(&ctx, &mut app, vec![enter.clone()]);
            assert_eq!(repeat.platform_output.copied_text, "72", "{mode:?}");
            let next = frame(&ctx, &mut app, vec![input("6*7=9")]);
            assert_eq!(next.platform_output.copied_text, "42", "{mode:?}");
            assert_eq!(app.session.display(), "9");
            let error = frame(&ctx, &mut app, vec![input("/0=")]);
            assert!(app.session.display_result().is_err());
            assert!(error.platform_output.copied_text.is_empty());
        }
    }

    #[test]
    fn cancel_zoom_and_reset_preserve_the_language_choice() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("acalc-zoom-lang-{}", std::process::id()));
        let path = dir.join("appearance.ini");
        let ctx = egui::Context::default();
        let typo = Typography::initial(Appearance {
            zoom: 125,
            monospace: true,
            ..Default::default()
        });
        let mut app = CalculatorApp::new(&ctx, Session::new(), Instant::now(), typo);
        app.path = Some(path.clone());
        app.language = Language::Manual(crate::i18n::Locale::Ja);
        app.draft = Some(Appearance::default());
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            modifiers,
            pressed: true,
            repeat: false,
        };
        frame(
            &ctx,
            &mut app,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert!(app.draft.is_none() && !path.exists());
        frame(
            &ctx,
            &mut app,
            vec![key(egui::Key::Num0, egui::Modifiers::COMMAND)],
        );
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved.contains("zoom=100\nlanguage=ja"));
        app.draft = Some(app.typo.prefs);
        let out = frame(&ctx, &mut app, vec![]);
        let pos = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "Reset" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        let click = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(pos), click(true)],
        );
        frame(&ctx, &mut app, vec![click(false)]);
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved.contains("font=default") && saved.contains("language=ja"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn long_menus_collapse_at_the_measured_threshold() {
        let ctx = egui::Context::default();
        let mut typo = Typography::initial(Appearance::default());
        typo.desktop.menu = 18.;
        let mut app = CalculatorApp::new(&ctx, Session::new(), Instant::now(), typo);
        let mut text = *app.text;
        text.menu.view = "Ansicht";
        text.menu.edit = "Bearbeiten";
        text.menu.help = "Hilfe";
        app.text = Box::leak(Box::new(text));
        let mut threshold = 0.;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    threshold = menu_width(ui, app.text.menu, typo.font(Role::Menu))
                });
            });
        });
        assert!(threshold > 202.);
        for width in [
            202.,
            threshold - 1.,
            threshold - 1.,
            threshold + 1.,
            threshold + 1.,
            202.,
        ] {
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(width + 16., 400.),
                    )),
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            );
            let has = |s: &str| {
                out.shapes
                    .iter()
                    .any(|shape| matches!(&shape.shape,egui::Shape::Text(t) if t.galley.text()==s))
            };
            assert_eq!(has("Menu"), width < threshold);
            for label in ["Ansicht", "Bearbeiten", "Hilfe"] {
                assert_eq!(has(label), width >= threshold);
            }
        }
        let mut render = |w, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(w, 400.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            )
        };
        let wide = render(320., vec![]);
        let pos = wide
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "Bearbeiten" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        render(320., vec![egui::Event::PointerMoved(pos), button(true)]);
        render(320., vec![button(false)]);
        let open = |out: egui::FullOutput| {
            out.shapes
                .iter()
                .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Ctrl+C"))
        };
        assert!(open(render(320., vec![])));
        render(218., vec![]);
        assert!(!open(render(320., vec![])));
    }

    #[test]
    fn a_pointer_release_cannot_activate_a_different_mode() {
        let ctx = egui::Context::default();
        let mut app = CalculatorApp::new(
            &ctx,
            Session::new(),
            Instant::now(),
            Typography::initial(Appearance::default()),
        );
        let pos = frame(&ctx, &mut app, vec![])
            .shapes
            .into_iter()
            .find_map(|s| match s.shape {
                egui::Shape::Text(t) if t.galley.text() == "CE" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        let pointer = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::PointerMoved(pos), pointer(true)],
        );
        frame(
            &ctx,
            &mut app,
            vec![
                egui::Event::Key {
                    key: egui::Key::Num2,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::ALT,
                },
                pointer(false),
            ],
        );
        assert_eq!(app.session.mode(), Mode::Scientific);
        assert_eq!(app.session.display(), "0");
    }

    #[test]
    fn both_programmer_c_keys_have_distinct_actions() {
        let ctx = egui::Context::default();
        let typo = Typography::initial(Appearance::default());
        let mut s = Session::new();
        s.set_mode(Mode::Programmer);
        s.apply(Command::Hex);
        let mut app = CalculatorApp::new(&ctx, s, Instant::now(), typo);
        let mut buttons: Vec<_> = frame(&ctx, &mut app, vec![])
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) if t.galley.text() == "C" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .collect();
        assert_eq!(buttons.len(), 2);
        buttons.sort_by(|a, b| a.x.total_cmp(&b.x));
        for (pos, value) in buttons.into_iter().zip(["C", "0"]) {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(
                &ctx,
                &mut app,
                vec![egui::Event::PointerMoved(pos), button(true)],
            );
            frame(&ctx, &mut app, vec![button(false)]);
            assert_eq!(app.session.display(), value);
        }
    }

    #[test]
    fn form_widgets_render_semantic_labels_and_typed_results() {
        let ctx = egui::Context::default();
        let typo = Typography::initial(Appearance::default());
        let mut app = CalculatorApp::new(&ctx, Session::new(), Instant::now(), typo);
        let mut text = *app.text;
        text.panel.unit_from = "Source unit";
        text.panel.unit_to = "Destination unit";
        text.panel.date_from = "Start date";
        text.panel.date_to = "End date";
        text.error = |_| "Rejected";
        app.text = Box::leak(Box::new(text));
        for (panel, expected) in [
            (
                Panel::Units,
                &[
                    "Source unit",
                    "Destination unit",
                    "Meters",
                    "Inches",
                    "Result: Rejected",
                ][..],
            ),
            (
                Panel::Date,
                &[
                    "Start date",
                    "End date",
                    "0 years, 0 months, 0 days (0 total days)",
                ],
            ),
            (
                Panel::Mpg,
                &[
                    "Distance (miles)",
                    "Fuel (gallons)",
                    "Economy (mpg)",
                    "Result: Rejected",
                ],
            ),
        ] {
            app.session.apply(Command::SetPanel(panel));
            if panel == Panel::Units {
                app.session.unit_form_mut().unwrap().input = "abc".into();
            }
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(500., 900.))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| app.side_panel(ui, panel));
                },
            );
            let labels = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text()),
                    _ => None,
                })
                .collect::<Vec<_>>();
            for label in expected {
                assert!(labels.contains(label), "{label} missing in {labels:?}");
            }
            if panel == Panel::Date {
                let result = (text.result)(&app.session.date_form().unwrap().shifted);
                assert!(labels.contains(&result.as_str()));
            }
        }
    }

    #[test]
    fn idle_panels_do_not_recompute_or_rewrite_edits() {
        let ctx = egui::Context::default();
        let typo = Typography::initial(Appearance::default());
        let mut app = CalculatorApp::new(&ctx, Session::new(), Instant::now(), typo);
        for panel in [Panel::Units, Panel::Date, Panel::Mortgage] {
            app.session.apply(Command::SetPanel(panel));
            app.session.unit_form_mut().unwrap().input = "0.".into();
            let (unit, _) = app.session.unit_form_with_result().unwrap();
            let unit = unit.clone();
            let date = app.session.date_form().cloned();
            let sheet = app.session.sheet().cloned();
            for _ in 0..2 {
                let _ = ctx.run(Default::default(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| app.side_panel(ui, panel));
                });
            }
            assert_eq!(app.session.unit_form().unwrap().input, "0.");
            assert_eq!(app.session.unit_form(), Some(&unit));
            assert_eq!(app.session.date_form(), date.as_ref());
            assert_eq!(app.session.sheet(), sheet.as_ref());
        }
    }

    #[test]
    fn bit_grid_centers_hit_the_drawn_positions_and_respect_word_size() {
        for (general, zoom) in [(12., 100), (14., 125), (16., 200)] {
            let mut typo = Typography::initial(Appearance {
                zoom,
                ..Default::default()
            });
            typo.desktop.general = general;
            let ctx = egui::Context::default();
            let mut session = Session::new();
            session.set_mode(Mode::Programmer);
            let mut app = CalculatorApp::new(&ctx, session, Instant::now(), typo);
            let out = frame(&ctx, &mut app, vec![]);
            let size = typo.min_window_size(Mode::Programmer, Panel::None);
            let area = Rect::from_min_size(
                pos2(
                    layout::MARGIN,
                    typo.menu_height()
                        + layout::MARGIN
                        + typo.display_height()
                        + layout::SECTION_GAP,
                ),
                vec2(
                    size.x - 2. * layout::MARGIN,
                    typo.spec(Mode::Programmer).header,
                ),
            );
            let mut count = 0;
            let mut captions = Vec::new();
            for shape in out.shapes {
                if let egui::Shape::Text(t) = shape.shape {
                    let rect = Rect::from_min_size(t.pos, t.galley.size());
                    if !area.contains(rect.center()) {
                        continue;
                    }
                    let id = &t.galley.job.sections[0].format.font_id;
                    if *id == typo.font(Role::Bit) {
                        let index = 63 - count;
                        let cell = typo.bit_cell(area, index);
                        assert!(cell.expand(0.6).contains_rect(rect));
                        if index % 32 != 31 {
                            let gap = cell.left() - typo.bit_cell(area, index + 1).right();
                            assert_eq!(gap > 1., index % 4 == 3);
                        }
                        count += 1;
                    } else {
                        assert_eq!(id, &typo.font(Role::Index));
                        captions.push(t.galley.text().parse::<usize>().unwrap());
                    }
                }
            }
            assert_eq!(count, 64);
            assert_eq!(captions, [63, 55, 47, 39, 32, 31, 23, 15, 7, 0]);
            for (cmd, bits) in [
                (Command::Qword, 64),
                (Command::Dword, 32),
                (Command::Word, 16),
                (Command::Byte, 8),
            ] {
                app.session.apply(cmd);
                frame(&ctx, &mut app, vec![]);
                for index in [63, 60, 59, 32, 31, 28, 27, 15, 7, 0] {
                    let pos = typo.bit_cell(area, index).center();
                    let button = |pressed| egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    };
                    frame(
                        &ctx,
                        &mut app,
                        vec![egui::Event::PointerMoved(pos), button(true)],
                    );
                    frame(&ctx, &mut app, vec![button(false)]);
                    assert_eq!(
                        app.session.programmer().unwrap().bit(index as u32),
                        index < bits,
                        "{index}/{bits}"
                    );
                    if index < bits {
                        frame(
                            &ctx,
                            &mut app,
                            [true, false]
                                .map(|pressed| egui::Event::Key {
                                    key: egui::Key::Space,
                                    physical_key: None,
                                    pressed,
                                    repeat: false,
                                    modifiers: egui::Modifiers::NONE,
                                })
                                .into(),
                        );
                    }
                    assert_eq!(app.session.display(), "0");
                }
            }
        }
    }

    #[test]
    fn statistics_retains_full_single_line_rows_and_follows_new_data() {
        for monospace in [false, true] {
            let typo = Typography::initial(Appearance {
                monospace,
                result: 150,
                keys: 80,
                ..Default::default()
            });
            let ctx = egui::Context::default();
            let mut session = Session::new();
            session.set_mode(Mode::Statistics);
            let mut app = CalculatorApp::new(&ctx, session, Instant::now(), typo);
            frame(&ctx, &mut app, vec![]);
            app.session.apply(Command::ToggleGrouping);
            for _ in 0..11 {
                app.session.paste("-12345678901234.56");
                app.session.apply(Command::AddDatum);
            }
            frame(&ctx, &mut app, vec![]);
            let out = frame(&ctx, &mut app, vec![]);
            let row = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text().starts_with(" 11  ") => {
                        Some((t, s.clip_rect))
                    }
                    _ => None,
                })
                .unwrap();
            assert_eq!(row.0.galley.text(), " 11  -12,345,678,901,234.56");
            assert_eq!(
                row.0.galley.job.sections[0].format.font_id,
                FontId::monospace(13.)
            );
            assert_eq!(row.0.galley.rows.len(), 1);
            assert!(row.0.galley.size().x > row.1.width());
            assert!(row
                .1
                .y_range()
                .contains(row.0.pos.y + row.0.galley.size().y / 2.));
            frame(
                &ctx,
                &mut app,
                vec![
                    egui::Event::PointerMoved(row.1.center()),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(-64., 0.),
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
            let scrolled = frame(&ctx, &mut app, vec![]);
            assert!(scrolled.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==row.0.galley.text() && t.pos.x<row.0.pos.x)));
            app.session.paste("0.000000001");
            app.session.apply(Command::AddDatum);
            let out = frame(&ctx, &mut app, vec![]);
            assert!(out.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().starts_with(" 12  ") && t.galley.text().to_lowercase().contains('e') && t.galley.rows.len()==1)));
        }
    }
}

#[test]
fn native_scale_and_interface_preserve_logical_geometry() {
    for monospace in [false, true] {
        for (zoom, dpi) in [
            (100, 1.),
            (125, 1.),
            (150, 1.),
            (175, 1.),
            (200, 1.),
            (100, 1.25),
            (100, 1.5),
            (100, 1.75),
            (100, 2.),
            (125, 1.25),
            (200, 2.),
        ] {
            for (keys, result) in [(80, 80), (100, 100), (150, 150)] {
                let prefs = Appearance {
                    monospace,
                    keys,
                    result,
                    zoom,
                };
                let mut typo = Typography::initial(prefs);
                typo.desktop.general = 16.;
                let ctx = egui::Context::default();
                let mut app = CalculatorApp::new(&ctx, Session::new(), Instant::now(), typo);
                for mode in [
                    Mode::Standard,
                    Mode::Scientific,
                    Mode::Programmer,
                    Mode::Statistics,
                ] {
                    app.session.set_mode(mode);
                    for size in [
                        typo.window_size(mode, Panel::None),
                        typo.min_window_size(mode, Panel::None),
                    ] {
                        let mut input = egui::RawInput::default();
                        input
                            .viewports
                            .get_mut(&egui::ViewportId::ROOT)
                            .unwrap()
                            .native_pixels_per_point = Some(dpi);
                        let screen = Rect::from_min_size(egui::Pos2::ZERO, size);
                        input.screen_rect = Some(screen);
                        let out = ctx.run(input, |ctx| app.show(ctx));
                        assert_eq!(out.pixels_per_point, dpi * prefs.zoom_factor());
                        for s in out.shapes {
                            if let egui::Shape::Text(t) = s.shape {
                                let bounds = Rect::from_min_size(t.pos, t.galley.size());
                                let clip = s.clip_rect.intersect(screen);
                                assert!(
                                    clip.expand(0.75).contains_rect(bounds),
                                    "{mode:?} {prefs:?} dpi {dpi} {:?} {bounds:?} {clip:?}",
                                    t.galley.text()
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn temporary_zoom_stabilizes_and_restores_on_a_larger_monitor() {
    let typo = Typography::initial(Appearance {
        zoom: 125,
        ..Default::default()
    });
    let ctx = egui::Context::default();
    let mut app = CalculatorApp::new(&ctx, Session::new(), Instant::now(), typo);
    app.session.set_mode(Mode::Programmer);
    for screen in [vec2(512., 384.), vec2(1600., 900.)] {
        let mut changes = 0;
        for _ in 0..6 {
            // As in egui-winit, measure before ctx.run applies queued zoom.
            let mut input = egui::RawInput::default();
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .monitor_size = Some(screen / ctx.zoom_factor());
            let output = ctx.run(input, |ctx| app.show(ctx));
            changes += output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .filter(|c| matches!(c, ViewportCommand::InnerSize(_)))
                .count();
        }
        assert_eq!(changes, 1);
        assert_eq!(app.typo.prefs.zoom, 125);
        if screen.x < 600. {
            assert!(ctx.zoom_factor() < 1.);
        } else {
            assert!((ctx.zoom_factor() - 1.25).abs() < 0.001);
        }
    }
}

#[cfg(test)]
mod localization;
