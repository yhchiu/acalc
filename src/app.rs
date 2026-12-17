//! Calculator window. Buttons call the session; they do not do math.

use std::time::Instant;

use eframe::egui::{
    self, Align, Button, Color32, ComboBox, Layout, RichText, ScrollArea, SidePanel, TextEdit,
    TopBottomPanel, Vec2, ViewportCommand,
};

use acalc::engine::format::{format_number, FormatOpts};
use acalc::engine::keymap::{map_key, Command, KeyId, Mode, Mods, Panel};
use acalc::engine::programmer::IntBase;
use acalc::engine::programmer::WordSize;
use acalc::engine::session::{Effect, Session};
use acalc::engine::statistics::Stat;
use acalc::engine::trig::AngleMode;
use acalc::engine::units::{self, Category};

const KEY_W: f32 = 54.0;
const KEY_H: f32 = 36.0;
const GAP: f32 = 4.0;

pub struct CalculatorApp {
    session: Session,
    started: Instant,
    first_frame: bool,
    laid_out: Option<(Mode, Panel)>,
    editing_panel: bool,
    about: bool,
}

pub fn visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = Color32::from_rgb(243, 244, 246);
    visuals.window_fill = Color32::from_rgb(243, 244, 246);
    visuals.extreme_bg_color = Color32::WHITE;
    visuals
}

impl CalculatorApp {
    pub fn new(session: Session, started: Instant) -> Self {
        Self {
            session,
            started,
            first_frame: true,
            laid_out: None,
            editing_panel: false,
            about: false,
        }
    }

    fn trace_first_frame(&mut self) {
        if !self.first_frame {
            return;
        }
        self.first_frame = false;
        if std::env::var_os("ACALC_TRACE_STARTUP").is_some() {
            eprintln!(
                "ACALC_FIRST_FRAME_MS={:.3}",
                self.started.elapsed().as_secs_f64() * 1000.0
            );
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let editing = self.editing_panel;
        let mode = self.session.mode();
        let mut commands = Vec::new();
        let mut pasted = None;
        let mut copied = false;
        ctx.input(|input| {
            let mods_now = mods_of(input.modifiers);
            for event in &input.events {
                match event {
                    egui::Event::Copy => {
                        if !editing {
                            copied = true;
                        }
                    }
                    egui::Event::Paste(text) => {
                        if !editing {
                            pasted = Some(text.clone());
                        }
                    }
                    egui::Event::Text(text) => {
                        if editing || mods_now.ctrl || mods_now.alt {
                            continue;
                        }
                        for ch in text.chars() {
                            if let Some(cmd) = map_key(Mods::NONE, KeyId::Char(ch), mode) {
                                commands.push(cmd);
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
                        let id = key_id(*key);
                        let Some(id) = id else { continue };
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
                            commands.push(cmd);
                        }
                    }
                    _ => {}
                }
            }
        });
        if copied {
            if let Effect::Copy(text) = self.session.apply(Command::Copy) {
                ctx.copy_text(text);
            }
        }
        if let Some(text) = pasted {
            self.session.paste(&text);
        }
        for cmd in commands {
            let effect = self.session.apply(cmd);
            if let Effect::Copy(text) = effect {
                ctx.copy_text(text);
            }
        }
    }

    fn sync_window(&mut self, ctx: &egui::Context) {
        let key = (self.session.mode(), self.session.panel());
        if self.laid_out == Some(key) {
            return;
        }
        let first = self.laid_out.is_none();
        self.laid_out = Some(key);
        if first && key == (Mode::Standard, Panel::None) {
            return;
        }
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(window_size(key.0, key.1)));
    }
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.trace_first_frame();
        self.handle_input(ctx);
        self.editing_panel = false;
        TopBottomPanel::top("menu").show(ctx, |ui| self.menus(ui));
        let panel = self.session.panel();
        if panel != Panel::None {
            SidePanel::right("side")
                .exact_width(300.0)
                .resizable(false)
                .show(ctx, |ui| self.side_panel(ui, panel));
        }
        egui::CentralPanel::default().show(ctx, |ui| self.body(ui));
        if self.about {
            self.about_window(ctx);
        }
        self.sync_window(ctx);
    }
}

impl CalculatorApp {
    fn menus(&mut self, ui: &mut egui::Ui) {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("View", |ui| self.view_menu(ui));
            ui.menu_button("Edit", |ui| self.edit_menu(ui));
            ui.menu_button("Help", |ui| {
                if ui.button("About Calculator").clicked() {
                    self.about = true;
                    ui.close_menu();
                }
            });
        });
    }

    fn view_menu(&mut self, ui: &mut egui::Ui) {
        self.mode_item(ui, "Standard    Alt+1", Mode::Standard);
        self.mode_item(ui, "Scientific    Alt+2", Mode::Scientific);
        self.mode_item(ui, "Programmer    Alt+3", Mode::Programmer);
        self.mode_item(ui, "Statistics    Alt+4", Mode::Statistics);
        ui.separator();
        self.panel_item(ui, "History    Ctrl+H", Panel::History);
        if ui
            .selectable_label(self.session.grouping(), "Digit grouping")
            .clicked()
        {
            self.session.apply(Command::ToggleGrouping);
            ui.close_menu();
        }
        self.panel_item(ui, "Basic    Ctrl+F4", Panel::None);
        self.panel_item(ui, "Unit conversion    Ctrl+U", Panel::Units);
        self.panel_item(ui, "Date calculation    Ctrl+E", Panel::Date);
        ui.menu_button("Worksheets", |ui| {
            self.panel_item(ui, "Mortgage", Panel::Mortgage);
            self.panel_item(ui, "Vehicle lease", Panel::Lease);
            self.panel_item(ui, "Fuel economy (mpg)", Panel::Mpg);
            self.panel_item(ui, "Fuel economy (L/100 km)", Panel::LitersPer100);
        });
    }

    fn mode_item(&mut self, ui: &mut egui::Ui, label: &str, mode: Mode) {
        if ui
            .selectable_label(self.session.mode() == mode, label)
            .clicked()
        {
            self.session.apply(Command::SetMode(mode));
            ui.close_menu();
        }
    }

    fn panel_item(&mut self, ui: &mut egui::Ui, label: &str, panel: Panel) {
        let on = self.session.panel() == panel && panel != Panel::None;
        if ui.selectable_label(on, label).clicked() {
            self.session.apply(Command::SetPanel(panel));
            ui.close_menu();
        }
    }

    fn edit_menu(&mut self, ui: &mut egui::Ui) {
        if ui.button("Copy    Ctrl+C").clicked() {
            if let Effect::Copy(text) = self.session.apply(Command::Copy) {
                ui.ctx().copy_text(text);
            }
            ui.close_menu();
        }
        if ui.button("Paste    Ctrl+V").clicked() {
            if let Some(text) = read_clipboard() {
                self.session.paste(&text);
            }
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Clear history    Ctrl+Shift+D").clicked() {
            self.session.apply(Command::ClearHistory);
            ui.close_menu();
        }
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        self.draw_display(ui);
        ui.add_space(6.0);
        match self.session.mode() {
            Mode::Standard => self.standard_pad(ui, true),
            Mode::Scientific => {
                ui.horizontal_top(|ui| {
                    self.scientific_pad(ui);
                    ui.add_space(8.0);
                    // The parent layout is horizontal, so the standard pad needs its own column.
                    ui.vertical(|ui| self.standard_pad(ui, true));
                });
            }
            Mode::Programmer => self.programmer_pad(ui),
            Mode::Statistics => {
                ui.horizontal_top(|ui| {
                    self.statistics_pad(ui);
                    ui.add_space(8.0);
                    ui.vertical(|ui| self.standard_pad(ui, true));
                });
            }
        }
    }

    fn draw_display(&self, ui: &mut egui::Ui) {
        let expr = self.session.expression();
        let value = self.session.display();
        let memory = self.session.memory_active();
        let error = matches!(
            value.as_str(),
            "Cannot divide by zero" | "Invalid input" | "Overflow"
        );
        egui::Frame::none()
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)))
            .inner_margin(10.0)
            .show(ui, |ui| {
                // Bound each row. `with_layout` would otherwise claim the whole panel
                // and push the keypad below the window.
                let width = ui.available_width();
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 18.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(if expr.is_empty() { " " } else { &expr })
                                .size(13.0)
                                .color(Color32::from_rgb(100, 116, 139)),
                        );
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 40.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        if memory {
                            ui.label(RichText::new("M").strong().size(16.0));
                        }
                        let mut text = RichText::new(&value).size(32.0).strong();
                        if error {
                            text = text.color(Color32::from_rgb(185, 28, 28));
                        }
                        ui.add(egui::Label::new(text).wrap_mode(egui::TextWrapMode::Truncate));
                    },
                );
            });
    }

    fn standard_pad(&mut self, ui: &mut egui::Ui, extras: bool) {
        ui.spacing_mut().item_spacing = egui::vec2(GAP, GAP);
        let w = KEY_W;
        let h = KEY_H;
        ui.horizontal(|ui| {
            for (label, cmd) in [
                ("MC", Command::MemClear),
                ("MR", Command::MemRecall),
                ("MS", Command::MemStore),
                ("M+", Command::MemAdd),
                ("M-", Command::MemSub),
            ] {
                if key(ui, label, vec2(w, h), Kind::Mem, true) {
                    self.session.apply(cmd);
                }
            }
        });
        ui.horizontal(|ui| {
            for (label, cmd) in [
                ("<-", Command::Backspace),
                ("CE", Command::ClearEntry),
                ("C", Command::Clear),
                ("±", Command::Negate),
                ("√", Command::Sqrt),
            ] {
                let enabled = extras || !matches!(cmd, Command::Sqrt);
                if key(ui, label, vec2(w, h), Kind::Mem, enabled) {
                    self.session.apply(cmd);
                }
            }
        });
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                self.key_row(
                    ui,
                    &[
                        ("7", Command::Digit(7), Kind::Digit),
                        ("8", Command::Digit(8), Kind::Digit),
                        ("9", Command::Digit(9), Kind::Digit),
                        ("/", Command::Div, Kind::Op),
                    ],
                );
                self.key_row(
                    ui,
                    &[
                        ("4", Command::Digit(4), Kind::Digit),
                        ("5", Command::Digit(5), Kind::Digit),
                        ("6", Command::Digit(6), Kind::Digit),
                        ("*", Command::Mul, Kind::Op),
                    ],
                );
                self.key_row(
                    ui,
                    &[
                        ("1", Command::Digit(1), Kind::Digit),
                        ("2", Command::Digit(2), Kind::Digit),
                        ("3", Command::Digit(3), Kind::Digit),
                        ("-", Command::Sub, Kind::Op),
                    ],
                );
                ui.horizontal(|ui| {
                    if key(ui, "0", vec2(w * 2.0 + GAP, h), Kind::Digit, true) {
                        self.session.apply(Command::Digit(0));
                    }
                    if key(ui, ".", vec2(w, h), Kind::Digit, extras) {
                        self.session.apply(Command::Dot);
                    }
                    if key(ui, "+", vec2(w, h), Kind::Op, true) {
                        self.session.apply(Command::Add);
                    }
                });
            });
            ui.vertical(|ui| {
                if key(ui, "%", vec2(w, h), Kind::Op, extras) {
                    self.session.apply(Command::Percent);
                }
                if key(ui, "1/x", vec2(w, h), Kind::Op, extras) {
                    self.session.apply(Command::Recip);
                }
                if key(ui, "=", vec2(w, h * 2.0 + GAP), Kind::Equal, true) {
                    self.session.apply(Command::Equals);
                }
            });
        });
    }

    fn key_row(&mut self, ui: &mut egui::Ui, cells: &[(&str, Command, Kind)]) {
        ui.horizontal(|ui| {
            for (label, cmd, kind) in cells {
                if key(ui, label, vec2(KEY_W, KEY_H), *kind, true) {
                    self.session.apply(*cmd);
                }
            }
        });
    }

    fn scientific_pad(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                angle_button(ui, &mut self.session, "Degrees", AngleMode::Degrees);
                angle_button(ui, &mut self.session, "Radians", AngleMode::Radians);
                angle_button(ui, &mut self.session, "Grads", AngleMode::Grads);
            });
            ui.add_space(4.0);
            let grid = [
                [
                    ("Inv", Command::ToggleInv, true),
                    ("Hyp", Command::ToggleHyp, true),
                    ("F-E", Command::ToggleFe, true),
                    ("π", Command::Pi, false),
                ],
                [
                    ("sin", Command::Sin, false),
                    ("cos", Command::Cos, false),
                    ("tan", Command::Tan, false),
                    ("ln", Command::Ln, false),
                ],
                [
                    ("sinh", Command::Sinh, false),
                    ("cosh", Command::Cosh, false),
                    ("tanh", Command::Tanh, false),
                    ("log", Command::Log, false),
                ],
                [
                    ("x²", Command::Square, false),
                    ("x³", Command::Cube, false),
                    ("x^y", Command::Pow, false),
                    ("y√x", Command::YRoot, false),
                ],
                [
                    ("10^x", Command::TenPow, false),
                    ("n!", Command::Fact, false),
                    ("Mod", Command::Mod, false),
                    ("Exp", Command::Exp, false),
                ],
                [
                    ("dms", Command::Dms, false),
                    ("Int", Command::Int, false),
                    ("(", Command::LParen, false),
                    (")", Command::RParen, false),
                ],
            ];
            for row in grid {
                ui.horizontal(|ui| {
                    for (label, cmd, toggle) in row {
                        let on = toggle
                            && match cmd {
                                Command::ToggleInv => self.session.inv(),
                                Command::ToggleHyp => self.session.hyp(),
                                Command::ToggleFe => self.session.fe(),
                                _ => false,
                            };
                        let kind = if on { Kind::Equal } else { Kind::Op };
                        if key(ui, label, vec2(KEY_W, KEY_H), kind, true) {
                            self.session.apply(cmd);
                        }
                    }
                });
            }
        });
    }

    fn programmer_pad(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                for (label, base) in [
                    ("Hex", IntBase::Hex),
                    ("Dec", IntBase::Dec),
                    ("Oct", IntBase::Oct),
                    ("Bin", IntBase::Bin),
                ] {
                    if ui
                        .selectable_label(self.session.int_base() == base, label)
                        .clicked()
                    {
                        let cmd = match base {
                            IntBase::Hex => Command::Hex,
                            IntBase::Dec => Command::Dec,
                            IntBase::Oct => Command::Oct,
                            IntBase::Bin => Command::Bin,
                        };
                        self.session.apply(cmd);
                    }
                }
            });
            ui.horizontal(|ui| {
                for (label, word) in [
                    ("Qword", WordSize::Qword),
                    ("Dword", WordSize::Dword),
                    ("Word", WordSize::Word),
                    ("Byte", WordSize::Byte),
                ] {
                    if ui
                        .selectable_label(self.session.word_size() == word, label)
                        .clicked()
                    {
                        let cmd = match word {
                            WordSize::Qword => Command::Qword,
                            WordSize::Dword => Command::Dword,
                            WordSize::Word => Command::Word,
                            WordSize::Byte => Command::Byte,
                        };
                        self.session.apply(cmd);
                    }
                }
            });
            self.bit_grid(ui);
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (label, cmd) in [
                    ("And", Command::And),
                    ("Or", Command::Or),
                    ("Xor", Command::Xor),
                    ("Not", Command::Not),
                    ("Lsh", Command::Lsh),
                    ("Rsh", Command::Rsh),
                    ("RoL", Command::Rol),
                    ("RoR", Command::Ror),
                    ("Mod", Command::Mod),
                ] {
                    if key(ui, label, vec2(KEY_W, KEY_H), Kind::Op, true) {
                        self.session.apply(cmd);
                    }
                }
            });
            ui.horizontal(|ui| {
                for digit in 10..16 {
                    let label = char::from_digit(digit, 16).unwrap().to_ascii_uppercase();
                    let enabled = self
                        .session
                        .programmer()
                        .map(|p| p.digit_enabled(digit as u8))
                        .unwrap_or(false);
                    if key(
                        ui,
                        &label.to_string(),
                        vec2(KEY_W, KEY_H),
                        Kind::Digit,
                        enabled,
                    ) {
                        self.session.apply(Command::Digit(digit as u8));
                    }
                }
            });
            self.integer_pad(ui);
        });
    }

    fn bit_grid(&mut self, ui: &mut egui::Ui) {
        let selected = self.session.selected_bit();
        for row in 0..4 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                for col in 0..16 {
                    if col > 0 && col % 4 == 0 {
                        ui.add_space(6.0);
                    }
                    let index = 63 - (row * 16 + col);
                    let (on, enabled) = self
                        .session
                        .programmer()
                        .map(|p| (p.bit(index), p.bit_enabled(index)))
                        .unwrap_or((false, false));
                    let fill = if !enabled {
                        Color32::from_rgb(226, 232, 240)
                    } else if on {
                        Color32::from_rgb(37, 99, 235)
                    } else {
                        Color32::WHITE
                    };
                    let fg = if on && enabled {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(15, 23, 42)
                    };
                    let label = if selected == index { "•" } else { " " };
                    let button = Button::new(RichText::new(label).size(10.0).color(fg))
                        .fill(fill)
                        .min_size(vec2(16.0, 16.0));
                    if ui.add_enabled(enabled, button).clicked() {
                        self.session.toggle_bit(index);
                    }
                }
            });
        }
    }

    fn integer_pad(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = egui::vec2(GAP, GAP);
        ui.horizontal(|ui| {
            for (label, cmd) in [
                ("MC", Command::MemClear),
                ("MR", Command::MemRecall),
                ("MS", Command::MemStore),
                ("M+", Command::MemAdd),
                ("M-", Command::MemSub),
            ] {
                if key(ui, label, vec2(KEY_W, KEY_H), Kind::Mem, true) {
                    self.session.apply(cmd);
                }
            }
        });
        let digit_ok = |app: &Self, d: u8| {
            app.session
                .programmer()
                .map(|p| p.digit_enabled(d))
                .unwrap_or(true)
        };
        for spec in [[7, 8, 9], [4, 5, 6], [1, 2, 3]] {
            ui.horizontal(|ui| {
                for d in spec {
                    let enabled = digit_ok(self, d);
                    if key(ui, &d.to_string(), vec2(KEY_W, KEY_H), Kind::Digit, enabled) {
                        self.session.apply(Command::Digit(d));
                    }
                }
                let (label, cmd) = match spec[0] {
                    7 => ("/", Command::Div),
                    4 => ("*", Command::Mul),
                    _ => ("-", Command::Sub),
                };
                if key(ui, label, vec2(KEY_W, KEY_H), Kind::Op, true) {
                    self.session.apply(cmd);
                }
            });
        }
        ui.horizontal(|ui| {
            let zero_ok = digit_ok(self, 0);
            if key(
                ui,
                "0",
                vec2(KEY_W * 2.0 + GAP, KEY_H),
                Kind::Digit,
                zero_ok,
            ) {
                self.session.apply(Command::Digit(0));
            }
            if key(ui, ".", vec2(KEY_W, KEY_H), Kind::Digit, false) {}
            if key(ui, "+", vec2(KEY_W, KEY_H), Kind::Op, true) {
                self.session.apply(Command::Add);
            }
        });
        ui.horizontal(|ui| {
            if key(ui, "(", vec2(KEY_W, KEY_H), Kind::Op, true) {
                self.session.apply(Command::LParen);
            }
            if key(ui, ")", vec2(KEY_W, KEY_H), Kind::Op, true) {
                self.session.apply(Command::RParen);
            }
            if key(ui, "=", vec2(KEY_W * 2.0 + GAP, KEY_H), Kind::Equal, true) {
                self.session.apply(Command::Equals);
            }
        });
        ui.horizontal(|ui| {
            for (label, cmd) in [
                ("<-", Command::Backspace),
                ("CE", Command::ClearEntry),
                ("C", Command::Clear),
                ("±", Command::Negate),
            ] {
                if key(ui, label, vec2(KEY_W, KEY_H), Kind::Mem, true) {
                    self.session.apply(cmd);
                }
            }
        });
    }

    fn statistics_pad(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                if key(ui, "Add", vec2(KEY_W * 2.0, KEY_H), Kind::Equal, true) {
                    self.session.apply(Command::AddDatum);
                }
                if key(ui, "CAD", vec2(KEY_W, KEY_H), Kind::Mem, true) {
                    self.session.apply(Command::ClearData);
                }
            });
            ui.horizontal(|ui| {
                for (label, stat) in [
                    ("n", Stat::Count),
                    ("avg", Stat::Mean),
                    ("avg²", Stat::MeanSquare),
                ] {
                    if key(ui, label, vec2(KEY_W, KEY_H), Kind::Op, true) {
                        self.session.apply(Command::Stat(stat));
                    }
                }
            });
            ui.horizontal(|ui| {
                for (label, stat) in [("Σx", Stat::Sum), ("Σx²", Stat::SumSquare)] {
                    if key(ui, label, vec2(KEY_W, KEY_H), Kind::Op, true) {
                        self.session.apply(Command::Stat(stat));
                    }
                }
            });
            ui.horizontal(|ui| {
                for (label, stat) in [("σn", Stat::PopStdDev), ("σn-1", Stat::SampleStdDev)] {
                    if key(ui, label, vec2(KEY_W + 8.0, KEY_H), Kind::Op, true) {
                        self.session.apply(Command::Stat(stat));
                    }
                }
            });
            ui.label("Data");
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
            ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                if lines.is_empty() {
                    ui.label("Empty");
                }
                for (i, line) in lines.iter().enumerate() {
                    ui.label(format!("{:>3}  {line}", i + 1));
                }
            });
        });
    }

    fn side_panel(&mut self, ui: &mut egui::Ui, panel: Panel) {
        match panel {
            Panel::History => self.history_panel(ui),
            Panel::Units => self.units_panel(ui),
            Panel::Date => self.date_panel(ui),
            Panel::Mortgage | Panel::Lease | Panel::Mpg | Panel::LitersPer100 => {
                self.sheet_panel(ui)
            }
            Panel::None => {}
        }
    }

    fn history_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("History");
        let rows: Vec<(usize, String)> = self
            .session
            .history()
            .iter()
            .enumerate()
            .map(|(i, step)| (i, format!("{}  {}", step.expression, step.result_text)))
            .collect();
        let mut recall = None;
        ScrollArea::vertical().show(ui, |ui| {
            if rows.is_empty() {
                ui.label("No history yet.");
            }
            for (i, line) in &rows {
                if ui.button(line).clicked() {
                    recall = Some(*i);
                }
            }
        });
        if let Some(index) = recall {
            self.session.recall(index);
        }
        if ui.button("Clear history").clicked() {
            self.session.apply(Command::ClearHistory);
        }
    }

    fn units_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Unit conversion");
        let (output, focused) = {
            let Some(form) = self.session.unit_form_mut() else {
                return;
            };
            let mut category = form.category;
            ComboBox::from_id_salt("unit-category")
                .selected_text(category.label())
                .show_ui(ui, |ui| {
                    for item in Category::all() {
                        ui.selectable_value(&mut category, *item, item.label());
                    }
                });
            if category != form.category {
                form.category = category;
                form.from_index = 0;
                form.to_index = 1.min(units::units(category).len().saturating_sub(1));
            }
            let names: Vec<&str> = units::units(form.category).iter().map(|u| u.name).collect();
            let mut from_index = form.from_index.min(names.len().saturating_sub(1));
            let mut to_index = form.to_index.min(names.len().saturating_sub(1));
            combo_index(ui, "unit-from", "From", &names, &mut from_index);
            combo_index(ui, "unit-to", "To", &names, &mut to_index);
            form.from_index = from_index;
            form.to_index = to_index;
            ui.label("Value");
            let value_edit = ui.add(TextEdit::singleline(&mut form.input).desired_width(240.0));
            let focused = value_edit.has_focus();
            form.recompute();
            (form.output.clone(), focused)
        };
        self.editing_panel |= focused;
        ui.label(format!("Result: {output}"));
    }

    fn date_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Date calculation");
        let mut focused = false;
        let shifted = {
            let Some(form) = self.session.date_form_mut() else {
                return;
            };
            let mut changed = false;
            ui.label("From");
            let (from_changed, from_focus) = date_row(
                ui,
                &mut form.from_year,
                &mut form.from_month,
                &mut form.from_day,
            );
            changed |= from_changed;
            focused |= from_focus;
            ui.label("To");
            let (to_changed, to_focus) =
                date_row(ui, &mut form.to_year, &mut form.to_month, &mut form.to_day);
            changed |= to_changed;
            focused |= to_focus;
            if changed {
                form.recompute();
            }
            ui.label(&form.difference);
            ui.separator();
            ui.label("Add or subtract from the From date");
            changed = false;
            ui.horizontal(|ui| {
                let (years_changed, years_focus) = labeled_edit(ui, "Years", &mut form.add_years);
                let (months_changed, months_focus) =
                    labeled_edit(ui, "Months", &mut form.add_months);
                let (days_changed, days_focus) = labeled_edit(ui, "Days", &mut form.add_days);
                changed |= years_changed || months_changed || days_changed;
                focused |= years_focus || months_focus || days_focus;
            });
            if changed {
                form.recompute();
            }
            form.shifted.clone()
        };
        self.editing_panel |= focused;
        ui.label(format!("Result: {shifted}"));
    }

    fn sheet_panel(&mut self, ui: &mut egui::Ui) {
        let title = match self.session.panel() {
            Panel::Mortgage => "Mortgage",
            Panel::Lease => "Vehicle lease",
            Panel::Mpg => "Fuel economy (mpg)",
            Panel::LitersPer100 => "Fuel economy (L/100 km)",
            _ => "Worksheet",
        };
        ui.heading(title);
        let mut focused = false;
        {
            let Some(form) = self.session.sheet_mut() else {
                return;
            };
            let labels: Vec<&str> = form.kind.labels().to_vec();
            ui.label("Solve for");
            let mut unknown = form.unknown;
            for (i, label) in labels.iter().enumerate() {
                ui.radio_value(&mut unknown, i, *label);
            }
            form.unknown = unknown;
            let mut changed = false;
            for (i, label) in labels.iter().enumerate() {
                ui.label(*label);
                if i == unknown {
                    ui.label(&form.result);
                } else if i < form.values.len() {
                    let edit =
                        ui.add(TextEdit::singleline(&mut form.values[i]).desired_width(220.0));
                    changed |= edit.changed();
                    focused |= edit.has_focus();
                }
            }
            if changed || ui.button("Calculate").clicked() {
                form.recompute();
            }
            ui.label(format!("Result: {}", form.result));
        }
        self.editing_panel |= focused;
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        let mut open = self.about;
        egui::Window::new("About Calculator")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("acalc");
                ui.label("A native calculator modeled on Windows 7 / Server 2012 Calculator.");
                ui.label("Standard arithmetic is left to right. Scientific mode uses precedence.");
                if ui.button("OK").clicked() {
                    self.about = false;
                }
            });
        self.about = open;
    }
}

fn angle_button(ui: &mut egui::Ui, session: &mut Session, label: &str, angle: AngleMode) {
    if ui
        .selectable_label(session.angle() == angle, label)
        .clicked()
    {
        let cmd = match angle {
            AngleMode::Degrees => Command::Degrees,
            AngleMode::Radians => Command::Radians,
            AngleMode::Grads => Command::Grads,
        };
        session.apply(cmd);
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Digit,
    Op,
    Mem,
    Equal,
}

fn key(ui: &mut egui::Ui, label: &str, size: Vec2, kind: Kind, enabled: bool) -> bool {
    let (fill, color) = match kind {
        Kind::Digit => (Color32::WHITE, Color32::from_rgb(15, 23, 42)),
        Kind::Op => (
            Color32::from_rgb(226, 232, 240),
            Color32::from_rgb(15, 23, 42),
        ),
        Kind::Mem => (
            Color32::from_rgb(241, 245, 249),
            Color32::from_rgb(51, 65, 85),
        ),
        Kind::Equal => (Color32::from_rgb(37, 99, 235), Color32::WHITE),
    };
    let widget = Button::new(RichText::new(label).size(15.0).color(color))
        .fill(fill)
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)))
        .min_size(size);
    ui.add_enabled_ui(enabled, |ui| ui.add_sized(size, widget))
        .inner
        .clicked()
}

fn vec2(x: f32, y: f32) -> Vec2 {
    egui::vec2(x, y)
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

fn date_row(
    ui: &mut egui::Ui,
    year: &mut String,
    month: &mut String,
    day: &mut String,
) -> (bool, bool) {
    ui.horizontal(|ui| {
        let y = ui.add(TextEdit::singleline(year).desired_width(70.0));
        let m = ui.add(TextEdit::singleline(month).desired_width(40.0));
        let d = ui.add(TextEdit::singleline(day).desired_width(40.0));
        (
            y.changed() || m.changed() || d.changed(),
            y.has_focus() || m.has_focus() || d.has_focus(),
        )
    })
    .inner
}

fn labeled_edit(ui: &mut egui::Ui, label: &str, text: &mut String) -> (bool, bool) {
    ui.label(label);
    let edit = ui.add(TextEdit::singleline(text).desired_width(48.0));
    (edit.changed(), edit.has_focus())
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

fn window_size(mode: Mode, panel: Panel) -> Vec2 {
    let (w, h) = match mode {
        Mode::Standard => (360.0, 384.0),
        Mode::Scientific => (580.0, 408.0),
        Mode::Programmer => (620.0, 640.0),
        Mode::Statistics => (640.0, 460.0),
    };
    let extra = if panel == Panel::None { 0.0 } else { 320.0 };
    vec2(w + extra, h)
}
