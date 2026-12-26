//! The calculator session. Only the active mode exists at startup.
//!
//! Scientific, programmer, statistics, and the side panels are created the
//! first time the user opens them.

use super::dates::{self, CivilDate, DateSpan};
use super::error::CalcError;
use super::format::{format_number, FormatOpts};
use super::keymap::{Command, Mode, Panel};
use super::num::CalcNum;
use super::programmer::{BitOp, IntBase, ProgrammerCalc, WordSize};
use super::scientific::{SciFn, ScientificCalc};
use super::standard::{StandardCalc, Step};
use super::statistics::{Stat, StatisticsCalc};
use super::trig::AngleMode;
use super::units::{self, Category};
use super::worksheets::{
    lease_solve, liters_per_100_solve, mortgage_solve, mpg_solve, FuelField, LeaseField,
    LeaseInput, MortgageField, MortgageInput,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Copy(String),
    Paste,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitForm {
    pub category: Category,
    pub from_index: usize,
    pub to_index: usize,
    pub input: String,
    pub output: String,
}

impl UnitForm {
    fn new() -> Self {
        Self {
            category: Category::Length,
            from_index: 2,
            to_index: 4,
            input: "0".into(),
            output: String::new(),
        }
    }

    pub fn recompute(&mut self) {
        self.recompute_value();
    }

    pub fn recompute_value(&mut self) -> Option<Result<CalcNum, CalcError>> {
        let list = units::units(self.category);
        let (Some(from), Some(to)) = (list.get(self.from_index), list.get(self.to_index)) else {
            self.output.clear();
            return None;
        };
        let value = CalcNum::parse(&self.input)
            .map_err(|_| CalcError::InvalidInput)
            .and_then(|v| units::convert(&v, from, to));
        self.output = english_number(&value);
        Some(value)
    }
}

fn english_number(value: &Result<CalcNum, CalcError>) -> String {
    value
        .as_ref()
        .map(format_std)
        .unwrap_or_else(|e| e.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateResults {
    pub difference: Result<DateSpan, CalcError>,
    pub shifted: Result<CivilDate, CalcError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateForm {
    pub from_year: String,
    pub from_month: String,
    pub from_day: String,
    pub to_year: String,
    pub to_month: String,
    pub to_day: String,
    pub add_years: String,
    pub add_months: String,
    pub add_days: String,
    pub difference: String,
    pub shifted: String,
}

impl DateForm {
    fn new(today: chrono::NaiveDate) -> Self {
        use chrono::Datelike;
        Self {
            from_year: today.year().to_string(),
            from_month: today.month().to_string(),
            from_day: today.day().to_string(),
            to_year: today.year().to_string(),
            to_month: today.month().to_string(),
            to_day: today.day().to_string(),
            add_years: "0".into(),
            add_months: "0".into(),
            add_days: "0".into(),
            difference: String::new(),
            shifted: String::new(),
        }
    }

    pub fn recompute(&mut self) {
        self.recompute_dates();
    }

    pub fn recompute_dates(&mut self) -> DateResults {
        let from = parse_date(&self.from_year, &self.from_month, &self.from_day);
        let to = parse_date(&self.to_year, &self.to_month, &self.to_day);
        let difference = from.and_then(|f| dates::difference(f, to?));
        self.difference = difference
            .map(format_span)
            .unwrap_or_else(|e| e.to_string());
        let shifted = from.and_then(|date| {
            dates::shift(
                date,
                parse_i32(&self.add_years).unwrap_or(0),
                parse_i32(&self.add_months).unwrap_or(0),
                parse_i32(&self.add_days).unwrap_or(0),
            )
        });
        self.shifted = shifted.map(format_date).unwrap_or_else(|e| e.to_string());
        DateResults {
            difference,
            shifted,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetField {
    Mortgage(MortgageField),
    Lease(LeaseField),
    Mpg(FuelField),
    LitersPer100(FuelField),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetKind {
    Mortgage,
    Lease,
    Mpg,
    LitersPer100,
}

// Keep the solver order and the legacy labels in a single declaration.
macro_rules! sheets {
    ($($kind:ident: $field:ident { $($id:ident => $label:literal),+ }),+ $(,)?) => {
        impl SheetKind {
            pub fn fields(self) -> &'static [SheetField] {
                match self { $(Self::$kind => &[$(SheetField::$kind($field::$id)),+]),+ }
            }
            pub fn labels(self) -> &'static [&'static str] {
                match self { $(Self::$kind => &[$($label),+]),+ }
            }
        }
    };
}
sheets! {
    Mortgage: MortgageField {
        Price => "Purchase price",
        Down => "Down payment",
        Years => "Term (years)",
        Rate => "Interest (%)",
        Payment => "Monthly payment"
    },
    Lease: LeaseField {
        Value => "Lease value",
        Residual => "Residual value",
        Term => "Term (months)",
        Rate => "Interest (%)",
        Payment => "Monthly payment"
    },
    Mpg: FuelField {
        Distance => "Distance (miles)",
        Fuel => "Fuel (gallons)",
        Economy => "Economy (mpg)"
    },
    LitersPer100: FuelField {
        Distance => "Distance (km)",
        Fuel => "Fuel (liters)",
        Economy => "Economy (L/100 km)"
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetForm {
    pub kind: SheetKind,
    pub unknown: usize,
    pub values: Vec<String>,
    pub result: String,
}

impl SheetForm {
    fn new(kind: SheetKind) -> Self {
        let n = kind.fields().len();
        Self {
            kind,
            unknown: n - 1,
            values: vec!["0".into(); n],
            result: String::new(),
        }
    }

    pub fn recompute(&mut self) {
        let _ = self.recompute_value();
    }

    pub fn recompute_value(&mut self) -> Result<CalcNum, CalcError> {
        let value = self.solve();
        self.result = english_number(&value);
        value
    }

    fn solve(&self) -> Result<CalcNum, CalcError> {
        let fields = self.kind.fields();
        if fields.len() != self.values.len() {
            return Err(CalcError::InvalidInput);
        }
        let unknown = *fields.get(self.unknown).ok_or(CalcError::InvalidInput)?;
        let parsed: Vec<CalcNum> = self
            .values
            .iter()
            .map(|text| {
                if text.trim().is_empty() {
                    CalcNum::zero()
                } else {
                    CalcNum::parse(text).unwrap_or_else(|_| CalcNum::zero())
                }
            })
            .collect();
        match unknown {
            SheetField::Mortgage(field) => mortgage_solve(
                &MortgageInput {
                    price: parsed[0].clone(),
                    down: parsed[1].clone(),
                    years: parsed[2].clone(),
                    rate_percent: parsed[3].clone(),
                    payment: parsed[4].clone(),
                },
                field,
            ),
            SheetField::Lease(field) => lease_solve(
                &LeaseInput {
                    value: parsed[0].clone(),
                    residual: parsed[1].clone(),
                    term_months: parsed[2].clone(),
                    rate_percent: parsed[3].clone(),
                    payment: parsed[4].clone(),
                },
                field,
            ),
            SheetField::Mpg(field) => mpg_solve(&parsed[0], &parsed[1], &parsed[2], field),
            SheetField::LitersPer100(field) => {
                liters_per_100_solve(&parsed[0], &parsed[1], &parsed[2], field)
            }
        }
    }
}

// A mutable borrow for egui edits does not imply a change. Keep one snapshot
// per open form so legacy edits and explicit recompute calls cannot leave a
// stale typed value. Only expose the synchronized pair by shared reference.
struct Cached<F, R> {
    form: F,
    snapshot: F,
    result: R,
}

impl<F: Clone + PartialEq, R> Cached<F, R> {
    fn new(mut form: F, compute: fn(&mut F) -> R) -> Self {
        let result = compute(&mut form);
        Self {
            snapshot: form.clone(),
            form,
            result,
        }
    }

    fn parts(&mut self, compute: fn(&mut F) -> R, force: bool) -> (&F, &R) {
        if force || self.form != self.snapshot {
            self.result = compute(&mut self.form);
            self.snapshot.clone_from(&self.form);
        }
        (&self.form, &self.result)
    }
}

pub type Conversion = Option<Result<CalcNum, CalcError>>;

pub struct Session {
    mode: Mode,
    panel: Panel,
    grouping: bool,
    history: Vec<Step>,
    notice: Option<CalcError>,
    selected_bit: u32,
    standard: StandardCalc,
    scientific: Option<ScientificCalc>,
    programmer: Option<ProgrammerCalc>,
    statistics: Option<StatisticsCalc>,
    units: Option<Cached<UnitForm, Conversion>>,
    dates: Option<Cached<DateForm, DateResults>>,
    sheet: Option<Cached<SheetForm, Result<CalcNum, CalcError>>>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self {
            mode: Mode::Standard,
            panel: Panel::None,
            grouping: false,
            history: Vec::new(),
            notice: None,
            selected_bit: 0,
            standard: StandardCalc::new(),
            scientific: None,
            programmer: None,
            statistics: None,
            units: None,
            dates: None,
            sheet: None,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn panel(&self) -> Panel {
        self.panel
    }

    pub fn grouping(&self) -> bool {
        self.grouping
    }

    pub fn history(&self) -> &[Step] {
        &self.history
    }

    pub fn selected_bit(&self) -> u32 {
        self.selected_bit
    }

    pub fn scientific(&self) -> Option<&ScientificCalc> {
        self.scientific.as_ref()
    }

    pub fn programmer(&self) -> Option<&ProgrammerCalc> {
        self.programmer.as_ref()
    }

    pub fn statistics(&self) -> Option<&StatisticsCalc> {
        self.statistics.as_ref()
    }

    pub fn unit_form(&self) -> Option<&UnitForm> {
        self.units.as_ref().map(|s| &s.form)
    }

    pub fn unit_form_mut(&mut self) -> Option<&mut UnitForm> {
        self.units.as_mut().map(|s| &mut s.form)
    }

    pub fn unit_form_with_result(&mut self) -> Option<(&UnitForm, &Conversion)> {
        Some(self.units.as_mut()?.parts(UnitForm::recompute_value, false))
    }

    pub fn date_form(&self) -> Option<&DateForm> {
        self.dates.as_ref().map(|s| &s.form)
    }

    pub fn date_form_mut(&mut self) -> Option<&mut DateForm> {
        self.dates.as_mut().map(|s| &mut s.form)
    }

    pub fn date_form_with_result(&mut self) -> Option<(&DateForm, &DateResults)> {
        Some(self.dates.as_mut()?.parts(DateForm::recompute_dates, false))
    }

    pub fn sheet(&self) -> Option<&SheetForm> {
        self.sheet.as_ref().map(|s| &s.form)
    }

    pub fn sheet_mut(&mut self) -> Option<&mut SheetForm> {
        self.sheet.as_mut().map(|s| &mut s.form)
    }

    pub fn sheet_with_result(
        &mut self,
        force: bool,
    ) -> Option<(&SheetForm, &Result<CalcNum, CalcError>)> {
        Some(
            self.sheet
                .as_mut()?
                .parts(SheetForm::recompute_value, force),
        )
    }

    pub fn memory_active(&self) -> bool {
        !self.pull_memory().is_zero()
    }

    pub fn angle(&self) -> AngleMode {
        self.scientific
            .as_ref()
            .map(|s| s.angle())
            .unwrap_or_default()
    }

    pub fn inv(&self) -> bool {
        self.scientific.as_ref().map(|s| s.inv()).unwrap_or(false)
    }

    pub fn hyp(&self) -> bool {
        self.scientific.as_ref().map(|s| s.hyp()).unwrap_or(false)
    }

    pub fn fe(&self) -> bool {
        self.scientific.as_ref().map(|s| s.fe()).unwrap_or(false)
    }

    pub fn word_size(&self) -> WordSize {
        self.programmer
            .as_ref()
            .map(|p| p.word_size())
            .unwrap_or(WordSize::Qword)
    }

    pub fn int_base(&self) -> IntBase {
        self.programmer
            .as_ref()
            .map(|p| p.base())
            .unwrap_or(IntBase::Dec)
    }

    pub fn display(&self) -> String {
        self.display_result().unwrap_or_else(|e| e.to_string())
    }

    pub fn display_result(&self) -> Result<String, CalcError> {
        if let Some(err) = self.notice {
            return Err(err);
        }
        match self.mode {
            Mode::Standard => self.standard.display_result(),
            Mode::Scientific => self
                .scientific
                .as_ref()
                .map(|s| s.display_result())
                .unwrap_or_else(|| Ok("0".into())),
            Mode::Programmer => self
                .programmer
                .as_ref()
                .map(|p| p.display_result())
                .unwrap_or_else(|| Ok("0".into())),
            Mode::Statistics => self
                .statistics
                .as_ref()
                .map(|s| s.keypad().display_result())
                .unwrap_or_else(|| Ok("0".into())),
        }
    }

    pub fn expression(&self) -> String {
        match self.mode {
            Mode::Standard => self.standard.expression(),
            Mode::Scientific => self
                .scientific
                .as_ref()
                .map(|s| s.expression())
                .unwrap_or_default(),
            Mode::Programmer => self
                .programmer
                .as_ref()
                .map(|p| p.expression())
                .unwrap_or_default(),
            Mode::Statistics => self
                .statistics
                .as_ref()
                .map(|s| s.keypad().expression())
                .unwrap_or_default(),
        }
    }

    pub fn apply(&mut self, command: Command) -> Effect {
        self.notice = None;
        match command {
            Command::SetMode(mode) => self.set_mode(mode),
            Command::SetPanel(panel) => self.set_panel(panel),
            Command::ToggleGrouping => self.toggle_grouping(),
            Command::Copy => return Effect::Copy(self.display()),
            Command::PasteRequest => return Effect::Paste,
            Command::ClearHistory => self.history.clear(),
            Command::Digit(d) => self.digit(d),
            Command::Dot => self.dot(),
            Command::Add => self.binary_add(),
            Command::Sub => self.binary_sub(),
            Command::Mul => self.binary_mul(),
            Command::Div => self.binary_div(),
            Command::Equals => self.equals(),
            Command::Clear => self.clear(),
            Command::ClearEntry => self.clear_entry(),
            Command::Backspace => self.backspace(),
            Command::Negate => self.negate(),
            Command::Sqrt => self.sqrt(),
            Command::Recip => self.recip(),
            Command::Percent => self.percent(),
            Command::MemClear => self.mem_clear(),
            Command::MemRecall => self.mem_recall(),
            Command::MemStore => self.mem_store(),
            Command::MemAdd => self.mem_add(),
            Command::MemSub => self.mem_sub(),
            Command::Sin => self.sci(SciFn::Sin),
            Command::Cos => self.sci(SciFn::Cos),
            Command::Tan => self.sci(SciFn::Tan),
            Command::Sinh => self.sci(SciFn::Sinh),
            Command::Cosh => self.sci(SciFn::Cosh),
            Command::Tanh => self.sci(SciFn::Tanh),
            Command::Ln => self.sci(SciFn::Ln),
            Command::Log => self.sci(SciFn::Log),
            Command::Square => self.sci(SciFn::Square),
            Command::Cube => self.sci(SciFn::Cube),
            Command::CubeRoot => self.sci_forced(SciFn::Cube, true),
            Command::Pow => self.sci(SciFn::Pow),
            Command::YRoot => self.sci_forced(SciFn::YRoot, false),
            Command::TenPow => self.sci_forced(SciFn::TenPow, false),
            Command::Fact => self.sci(SciFn::Fact),
            Command::Mod => self.modulo(),
            Command::Exp => self.sci(SciFn::Exp),
            Command::Pi => self.sci(SciFn::Pi),
            Command::ToggleFe => self.sci(SciFn::Fe),
            Command::Dms => self.sci(SciFn::Dms),
            Command::Int => self.sci(SciFn::Int),
            Command::LParen => self.paren(true),
            Command::RParen => self.paren(false),
            Command::ToggleInv => {
                if let Some(s) = self.scientific.as_mut() {
                    s.toggle_inv();
                }
            }
            Command::ToggleHyp => {
                if let Some(s) = self.scientific.as_mut() {
                    s.toggle_hyp();
                }
            }
            Command::Degrees => self.set_angle(AngleMode::Degrees),
            Command::Radians => self.set_angle(AngleMode::Radians),
            Command::Grads => self.set_angle(AngleMode::Grads),
            Command::And => self.bit(BitOp::And),
            Command::Or => self.bit(BitOp::Or),
            Command::Xor => self.bit(BitOp::Xor),
            Command::Not => self.bit_not(),
            Command::Lsh => self.bit(BitOp::Lsh),
            Command::Rsh => self.bit(BitOp::Rsh),
            Command::Rol => self.bit(BitOp::Rol),
            Command::Ror => self.bit(BitOp::Ror),
            Command::Hex => self.set_base(IntBase::Hex),
            Command::Dec => self.set_base(IntBase::Dec),
            Command::Oct => self.set_base(IntBase::Oct),
            Command::Bin => self.set_base(IntBase::Bin),
            Command::Qword => self.set_word(WordSize::Qword),
            Command::Dword => self.set_word(WordSize::Dword),
            Command::Word => self.set_word(WordSize::Word),
            Command::Byte => self.set_word(WordSize::Byte),
            Command::ToggleSelectedBit => self.toggle_bit(self.selected_bit),
            Command::AddDatum => self.add_datum(),
            Command::ClearData => {
                if let Some(s) = self.statistics.as_mut() {
                    s.clear_data();
                }
            }
            Command::Stat(stat) => self.show_stat(stat),
        }
        Effect::None
    }

    pub fn paste(&mut self, text: &str) {
        self.notice = None;
        let result = match self.mode {
            Mode::Standard => self.standard.paste(text),
            Mode::Scientific => self
                .scientific
                .as_mut()
                .map(|s| s.paste(text))
                .unwrap_or(Ok(())),
            Mode::Programmer => self
                .programmer
                .as_mut()
                .map(|p| p.paste(text))
                .unwrap_or(Ok(())),
            Mode::Statistics => self
                .statistics
                .as_mut()
                .map(|s| s.keypad_mut().paste(text))
                .unwrap_or(Ok(())),
        };
        if let Err(e) = result {
            self.notice = Some(e);
        }
    }

    pub fn recall(&mut self, index: usize) {
        let Some(step) = self.history.get(index).cloned() else {
            return;
        };
        match self.mode {
            Mode::Standard => self.standard.set_value(step.value),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.set_value(step.value);
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    let _ = p.paste(&step.result_text);
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().set_value(step.value);
                }
            }
        }
    }

    pub fn toggle_bit(&mut self, index: u32) {
        if index < 64 {
            self.selected_bit = index;
        }
        if let Some(p) = self.programmer.as_mut() {
            p.toggle_bit(index);
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        if mode == self.mode {
            return;
        }
        let memory = self.pull_memory();
        self.mode = mode;
        self.ensure_mode();
        self.reset_active();
        self.push_memory(memory);
        self.notice = None;
    }

    fn set_panel(&mut self, panel: Panel) {
        if self.panel == panel {
            self.panel = Panel::None;
            return;
        }
        self.panel = panel;
        match panel {
            Panel::Units => {
                if self.units.is_none() {
                    self.units = Some(Cached::new(UnitForm::new(), UnitForm::recompute_value));
                }
            }
            Panel::Date => {
                if self.dates.is_none() {
                    let today = chrono::Local::now().date_naive();
                    self.dates = Some(Cached::new(DateForm::new(today), DateForm::recompute_dates));
                }
            }
            Panel::Mortgage => self.ensure_sheet(SheetKind::Mortgage),
            Panel::Lease => self.ensure_sheet(SheetKind::Lease),
            Panel::Mpg => self.ensure_sheet(SheetKind::Mpg),
            Panel::LitersPer100 => self.ensure_sheet(SheetKind::LitersPer100),
            Panel::None | Panel::History => {}
        }
    }

    fn ensure_sheet(&mut self, kind: SheetKind) {
        let replace = self.sheet().map(|s| s.kind) != Some(kind);
        if replace {
            self.sheet = Some(Cached::new(
                SheetForm::new(kind),
                SheetForm::recompute_value,
            ));
        }
    }

    fn ensure_mode(&mut self) {
        let grouping = self.grouping;
        match self.mode {
            Mode::Standard => {}
            Mode::Scientific if self.scientific.is_none() => {
                let mut calc = ScientificCalc::new();
                calc.set_grouping(grouping);
                self.scientific = Some(calc);
            }
            Mode::Programmer if self.programmer.is_none() => {
                let mut calc = ProgrammerCalc::new();
                calc.set_grouping(grouping);
                self.programmer = Some(calc);
            }
            Mode::Statistics if self.statistics.is_none() => {
                let mut calc = StatisticsCalc::new();
                calc.keypad_mut().set_grouping(grouping);
                self.statistics = Some(calc);
            }
            _ => {}
        }
    }

    fn reset_active(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.reset_calculation(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.reset_calculation();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.reset_calculation();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().reset_calculation();
                }
            }
        }
    }

    fn pull_memory(&self) -> CalcNum {
        match self.mode {
            Mode::Standard => self.standard.memory_value(),
            Mode::Scientific => self
                .scientific
                .as_ref()
                .map(|s| s.memory_value())
                .unwrap_or_else(CalcNum::zero),
            Mode::Programmer => self
                .programmer
                .as_ref()
                .map(|p| p.memory_value())
                .unwrap_or_else(CalcNum::zero),
            Mode::Statistics => self
                .statistics
                .as_ref()
                .map(|s| s.keypad().memory_value())
                .unwrap_or_else(CalcNum::zero),
        }
    }

    fn push_memory(&mut self, memory: CalcNum) {
        match self.mode {
            Mode::Standard => self.standard.set_memory(memory),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.set_memory(memory);
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.set_memory(memory);
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().set_memory(memory);
                }
            }
        }
    }

    fn toggle_grouping(&mut self) {
        self.grouping = !self.grouping;
        let grouping = self.grouping;
        self.standard.set_grouping(grouping);
        if let Some(s) = self.scientific.as_mut() {
            s.set_grouping(grouping);
        }
        if let Some(p) = self.programmer.as_mut() {
            p.set_grouping(grouping);
        }
        if let Some(s) = self.statistics.as_mut() {
            s.keypad_mut().set_grouping(grouping);
        }
    }

    fn record(&mut self, step: Option<Step>) {
        if self.mode == Mode::Programmer {
            return;
        }
        if let Some(step) = step {
            self.history.push(step);
            if self.history.len() > 100 {
                self.history.remove(0);
            }
        }
    }

    fn digit(&mut self, digit: u8) {
        match self.mode {
            Mode::Standard => self.standard.digit(digit),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.digit(digit);
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.digit(digit);
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().digit(digit);
                }
            }
        }
    }

    fn dot(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.dot(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.dot();
                }
            }
            Mode::Programmer => {}
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().dot();
                }
            }
        }
    }

    fn binary_add(&mut self) {
        self.binary(super::standard::BinOp::Add, BitOp::Add, true);
    }
    fn binary_sub(&mut self) {
        self.binary(super::standard::BinOp::Sub, BitOp::Sub, false);
    }
    fn binary_mul(&mut self) {
        self.binary(super::standard::BinOp::Mul, BitOp::Mul, false);
    }
    fn binary_div(&mut self) {
        self.binary(super::standard::BinOp::Div, BitOp::Div, false);
    }

    fn binary(&mut self, std_op: super::standard::BinOp, bit_op: BitOp, sci_add: bool) {
        match self.mode {
            Mode::Standard => self.standard.op(std_op),
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().op(std_op);
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.op(bit_op);
                }
            }
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    if sci_add {
                        s.op_add();
                    } else {
                        match bit_op {
                            BitOp::Sub => s.op_sub(),
                            BitOp::Mul => s.op_mul(),
                            _ => s.op_div(),
                        }
                    }
                }
            }
        }
    }

    fn equals(&mut self) {
        let step = match self.mode {
            Mode::Standard => self.standard.equals(),
            Mode::Scientific => self.scientific.as_mut().and_then(|s| s.equals()),
            Mode::Programmer => self.programmer.as_mut().and_then(|p| p.equals()),
            Mode::Statistics => self
                .statistics
                .as_mut()
                .and_then(|s| s.keypad_mut().equals()),
        };
        self.record(step);
    }

    fn clear(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.clear(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.clear();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.clear();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().clear();
                }
            }
        }
    }

    fn clear_entry(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.clear_entry(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.clear_entry();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.clear_entry();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().clear_entry();
                }
            }
        }
    }

    fn backspace(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.backspace(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.backspace();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.backspace();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().backspace();
                }
            }
        }
    }

    fn negate(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.negate(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.negate();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.negate();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().negate();
                }
            }
        }
    }

    fn sqrt(&mut self) {
        let step = match self.mode {
            Mode::Standard => self.standard.sqrt(),
            Mode::Statistics => self.statistics.as_mut().and_then(|s| s.keypad_mut().sqrt()),
            Mode::Scientific => self.scientific.as_mut().and_then(|s| s.fun(SciFn::Sqrt)),
            Mode::Programmer => None,
        };
        self.record(step);
    }

    fn recip(&mut self) {
        let step = match self.mode {
            Mode::Standard => self.standard.recip(),
            Mode::Statistics => self
                .statistics
                .as_mut()
                .and_then(|s| s.keypad_mut().recip()),
            Mode::Scientific => self.scientific.as_mut().and_then(|s| s.fun(SciFn::Recip)),
            Mode::Programmer => None,
        };
        self.record(step);
    }

    fn percent(&mut self) {
        let step = match self.mode {
            Mode::Standard => self.standard.percent(),
            Mode::Statistics => self
                .statistics
                .as_mut()
                .and_then(|s| s.keypad_mut().percent()),
            Mode::Scientific => self.scientific.as_mut().and_then(|s| s.percent()),
            Mode::Programmer => None,
        };
        self.record(step);
    }

    fn mem_clear(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.memory_clear(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.memory_clear();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.memory_clear();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().memory_clear();
                }
            }
        }
    }

    fn mem_recall(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.memory_recall(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.memory_recall();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.memory_recall();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().memory_recall();
                }
            }
        }
    }

    fn mem_store(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.memory_store(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.memory_store();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.memory_store();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().memory_store();
                }
            }
        }
    }

    fn mem_add(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.memory_add(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.memory_add();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.memory_add();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().memory_add();
                }
            }
        }
    }

    fn mem_sub(&mut self) {
        match self.mode {
            Mode::Standard => self.standard.memory_sub(),
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    s.memory_sub();
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    p.memory_sub();
                }
            }
            Mode::Statistics => {
                if let Some(s) = self.statistics.as_mut() {
                    s.keypad_mut().memory_sub();
                }
            }
        }
    }

    fn sci(&mut self, key: SciFn) {
        let step = self.scientific.as_mut().and_then(|s| s.fun(key));
        self.record(step);
    }

    /// Run a scientific key as if Inv were `inv`, then restore the latch.
    fn sci_forced(&mut self, key: SciFn, inv: bool) {
        let Some(calc) = self.scientific.as_mut() else {
            return;
        };
        let was = calc.inv();
        if was != inv {
            calc.toggle_inv();
        }
        let step = calc.fun(key);
        if was != inv {
            calc.toggle_inv();
        }
        self.record(step);
    }

    fn modulo(&mut self) {
        match self.mode {
            Mode::Scientific => self.sci(SciFn::Mod),
            Mode::Programmer => self.bit(BitOp::Mod),
            _ => {}
        }
    }

    fn paren(&mut self, open: bool) {
        match self.mode {
            Mode::Scientific => {
                if let Some(s) = self.scientific.as_mut() {
                    if open {
                        s.fun(SciFn::LParen);
                    } else {
                        s.fun(SciFn::RParen);
                    }
                }
            }
            Mode::Programmer => {
                if let Some(p) = self.programmer.as_mut() {
                    if open {
                        p.open_paren();
                    } else {
                        p.close_paren();
                    }
                }
            }
            _ => {}
        }
    }

    fn set_angle(&mut self, angle: AngleMode) {
        if let Some(s) = self.scientific.as_mut() {
            s.set_angle(angle);
        }
    }

    fn bit(&mut self, op: BitOp) {
        if let Some(p) = self.programmer.as_mut() {
            p.op(op);
        }
    }

    fn bit_not(&mut self) {
        if let Some(p) = self.programmer.as_mut() {
            p.bit_not();
        }
    }

    fn set_base(&mut self, base: IntBase) {
        if let Some(p) = self.programmer.as_mut() {
            p.set_base(base);
        }
    }

    fn set_word(&mut self, word: WordSize) {
        if let Some(p) = self.programmer.as_mut() {
            p.set_word_size(word);
        }
    }

    fn add_datum(&mut self) {
        if let Some(s) = self.statistics.as_mut() {
            if let Err(e) = s.add_datum() {
                self.notice = Some(e);
            }
        }
    }

    fn show_stat(&mut self, stat: Stat) {
        let Some(stats) = self.statistics.as_mut() else {
            return;
        };
        match stats.show(stat) {
            Ok(step) => self.history.push(step),
            Err(e) => self.notice = Some(e),
        }
    }
}

fn format_std(n: &CalcNum) -> String {
    format_number(
        n,
        FormatOpts {
            sig_digits: 16,
            grouping: false,
            scientific: false,
        },
    )
}

fn parse_i32(text: &str) -> Result<i32, CalcError> {
    text.trim().parse().map_err(|_| CalcError::InvalidInput)
}

fn parse_date(year: &str, month: &str, day: &str) -> Result<CivilDate, CalcError> {
    Ok(CivilDate {
        year: parse_i32(year)?,
        month: parse_i32(month)?
            .try_into()
            .map_err(|_| CalcError::InvalidInput)?,
        day: parse_i32(day)?
            .try_into()
            .map_err(|_| CalcError::InvalidInput)?,
    })
}

fn format_date(date: CivilDate) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

fn format_span(span: DateSpan) -> String {
    format!(
        "{} years, {} months, {} days ({} total days)",
        span.years, span.months, span.days, span.total_days
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipboard_and_history_contract() {
        use Command::*;
        let mut s = Session::new();
        for (raw, expected) in [
            ("1,5", "15"),
            ("1.5", "1.5"),
            ("1,234.56", "1234.56"),
            ("1.234,56", "1.23456"),
            ("-42", "-42"),
            ("1.23e-7", "1.23e-7"),
        ] {
            s.paste(raw);
            assert_eq!(s.display(), expected);
            assert_eq!(s.apply(Copy), Effect::Copy(expected.into()));
        }
        s.paste("abc");
        assert_eq!(s.display(), "Invalid input");
        assert_eq!(s.apply(Copy), Effect::Copy("1.23e-7".into()));
        press(&mut s, &[Clear, Dot]);
        assert_eq!(s.apply(Copy), Effect::Copy("0.".into()));
        press(&mut s, &[Clear, Digit(1), Div, Digit(0), Equals]);
        assert_eq!(s.apply(Copy), Effect::Copy("Cannot divide by zero".into()));

        for mode in [
            Mode::Standard,
            Mode::Scientific,
            Mode::Programmer,
            Mode::Statistics,
        ] {
            let mut s = Session::new();
            s.set_mode(mode);
            let (lhs, rhs, result) = if mode == Mode::Programmer {
                s.apply(Hex);
                ("A", "1", "B")
            } else {
                ("12", "30", "42")
            };
            s.paste(lhs);
            s.apply(Add);
            s.paste(rhs);
            s.apply(Equals);
            let end = if matches!(mode, Mode::Scientific | Mode::Programmer) {
                "="
            } else {
                " ="
            };
            assert_eq!(s.expression(), format!("{lhs} + {rhs}{end}"), "{mode:?}");
            assert_eq!(s.display(), result);
            if mode == Mode::Programmer {
                assert!(s.history().is_empty());
                assert_eq!(s.apply(Copy), Effect::Copy(result.into()));
                // Programmer reads existing history in the selected base.
                press(
                    &mut s,
                    &[
                        SetMode(Mode::Standard),
                        Digit(1),
                        Digit(0),
                        Equals,
                        SetMode(Mode::Programmer),
                        Hex,
                    ],
                );
                s.recall(0);
                assert_eq!(s.display(), "10");
                s.apply(Dec);
                assert_eq!(s.apply(Copy), Effect::Copy("16".into()));
                continue;
            }
            assert_eq!(s.history()[0].result_text, result);
            s.apply(Clear);
            s.recall(0);
            assert_eq!(s.apply(Copy), Effect::Copy(result.into()));
        }
    }

    #[test]
    fn errors_survive_rendering_and_notice_takes_precedence() {
        use Command::*;
        for mode in [
            Mode::Standard,
            Mode::Scientific,
            Mode::Programmer,
            Mode::Statistics,
        ] {
            let mut s = Session::new();
            s.set_mode(mode);
            s.paste("");
            assert_eq!(s.display_result(), Err(CalcError::InvalidInput));
            press(&mut s, &[Digit(1), Div, Digit(0), Equals]);
            assert_eq!(s.display_result(), Err(CalcError::DivideByZero));
            s.notice = Some(CalcError::Overflow);
            assert_eq!(s.display_result(), Err(CalcError::Overflow));
            assert_eq!(s.apply(Copy), Effect::Copy("Cannot divide by zero".into()));
            press(&mut s, &[Clear, Digit(3)]);
            assert_eq!(s.display_result().as_deref(), Ok("3"));
        }
        let mut s = Session::new();
        s.set_mode(Mode::Scientific);
        s.paste("10000");
        s.apply(TenPow);
        assert_eq!(s.display_result(), Err(CalcError::Overflow));
        assert_eq!(s.apply(Copy), Effect::Copy("Overflow".into()));
        s.set_mode(Mode::Standard);
        s.apply(ToggleGrouping);
        s.paste("1234");
        assert_eq!(s.display_result().as_deref(), Ok("1,234"));
        press(&mut s, &[Clear, Dot]);
        assert_eq!(s.display_result().as_deref(), Ok("0."));
        s.paste("1e-7");
        assert_eq!(s.display_result().as_deref(), Ok("1e-7"));
    }

    fn press(session: &mut Session, commands: &[Command]) {
        for command in commands {
            session.apply(*command);
        }
    }

    #[test]
    fn startup_loads_only_standard_and_keeps_shared_memory() {
        let mut session = Session::new();
        assert!(session.scientific().is_none());
        assert!(session.programmer().is_none());
        assert!(session.statistics().is_none());
        assert!(session.unit_form().is_none());
        assert!(session.date_form().is_none());
        assert!(session.sheet().is_none());
        press(
            &mut session,
            &[
                Command::Digit(0),
                Command::Dot,
                Command::Digit(1),
                Command::Add,
                Command::Digit(0),
                Command::Dot,
                Command::Digit(2),
                Command::Equals,
            ],
        );
        assert_eq!(session.display(), "0.3");
        assert_eq!(session.history().len(), 1);

        press(&mut session, &[Command::Digit(5), Command::MemStore]);
        session.apply(Command::SetMode(Mode::Scientific));
        assert!(session.scientific().is_some());
        assert!(session.programmer().is_none());
        assert!(session.memory_active());
        assert_eq!(session.display(), "0");

        session.apply(Command::SetMode(Mode::Programmer));
        press(
            &mut session,
            &[
                Command::Digit(1),
                Command::Add,
                Command::Digit(1),
                Command::Equals,
            ],
        );
        assert_eq!(session.display(), "2");
        assert_eq!(session.history().len(), 1);
    }

    #[test]
    fn legacy_edits_refresh_typed_results_only_on_change() {
        let mut s = Session::new();
        s.apply(Command::SetPanel(Panel::Units));
        let f = s.unit_form_mut().unwrap();
        f.input = "abc".into();
        f.recompute();
        let (f, r) = s.unit_form_with_result().unwrap();
        assert_eq!(f.output, "Invalid input");
        assert_eq!(*r, Some(Err(CalcError::InvalidInput)));
        s.apply(Command::SetPanel(Panel::Date));
        s.date_form_mut().unwrap().to_day = "99".into();
        assert!(s.date_form_with_result().unwrap().1.difference.is_err());
        s.apply(Command::SetPanel(Panel::Mpg));
        s.sheet_mut().unwrap().values = vec!["300".into(), "10".into(), "0".into()];
        assert_eq!(
            *s.sheet_with_result(false).unwrap().1,
            Ok(CalcNum::from_i64(30))
        );
        s.sheet
            .as_mut()
            .unwrap()
            .parts(|_| panic!("unchanged worksheet recomputed"), false);
    }

    #[test]
    fn typed_forms_preserve_legacy_outputs() {
        let mut form = UnitForm::new();
        assert_eq!(form.recompute_value(), Some(Ok(CalcNum::zero())));
        form.input = "abc".into();
        assert_eq!(form.recompute_value(), Some(Err(CalcError::InvalidInput)));
        assert_eq!(form.output, "Invalid input");
        form.from_index = usize::MAX;
        assert!(form.recompute_value().is_none() && form.output.is_empty());
        let mut d = DateForm::new(chrono::NaiveDate::from_ymd_opt(2020, 1, 1).unwrap());
        d.to_year = "2021".into();
        assert_eq!(d.recompute_dates().difference.unwrap().total_days, 366);
        assert_eq!(d.difference, "1 years, 0 months, 0 days (366 total days)");
        d.add_days = "59".into();
        assert_eq!(d.recompute_dates().shifted.unwrap().day, 29);
        assert_eq!(d.shifted, "2020-02-29");
        std::mem::swap(&mut d.from_year, &mut d.to_year);
        assert_eq!(d.recompute_dates().difference.unwrap().total_days, -366);
        d.from_month = "13".into();
        assert!(d.recompute_dates().difference.is_err());
        assert!(d.recompute_dates().shifted.is_err());
    }

    #[test]
    fn each_worksheet_target_round_trips() {
        for (kind, values) in [
            (
                SheetKind::Mortgage,
                &["160000", "10000", "30", "6", "0"][..],
            ),
            (SheetKind::Lease, &["30000", "15000", "36", "4", "0"]),
            (SheetKind::Mpg, &["300", "10", "30"]),
            (SheetKind::LitersPer100, &["200", "16", "8"]),
        ] {
            let mut s = SheetForm::new(kind);
            assert_eq!(kind.fields().len(), kind.labels().len());
            s.values = values.iter().map(|x| x.to_string()).collect();
            let payment = s.recompute_value().unwrap();
            assert_eq!(s.result, format_std(&payment));
            s.values[s.unknown] = s.result.clone();
            for i in 0..s.values.len() {
                s.unknown = i;
                let v = s.recompute_value().unwrap();
                assert_eq!(s.result, format_std(&v));
                let input = |idx: usize| CalcNum::parse(&s.values[idx]).unwrap();
                let expected = match kind {
                    SheetKind::Mortgage => mortgage_solve(
                        &MortgageInput {
                            price: input(0),
                            down: input(1),
                            years: input(2),
                            rate_percent: input(3),
                            payment: input(4),
                        },
                        [
                            MortgageField::Price,
                            MortgageField::Down,
                            MortgageField::Years,
                            MortgageField::Rate,
                            MortgageField::Payment,
                        ][i],
                    ),
                    SheetKind::Lease => lease_solve(
                        &LeaseInput {
                            value: input(0),
                            residual: input(1),
                            term_months: input(2),
                            rate_percent: input(3),
                            payment: input(4),
                        },
                        [
                            LeaseField::Value,
                            LeaseField::Residual,
                            LeaseField::Term,
                            LeaseField::Rate,
                            LeaseField::Payment,
                        ][i],
                    ),
                    SheetKind::Mpg | SheetKind::LitersPer100 => {
                        let solve = if kind == SheetKind::Mpg {
                            mpg_solve
                        } else {
                            liters_per_100_solve
                        };
                        solve(
                            &input(0),
                            &input(1),
                            &input(2),
                            [FuelField::Distance, FuelField::Fuel, FuelField::Economy][i],
                        )
                    }
                };
                assert_eq!(Ok(v), expected, "{kind:?} {i}");
            }
        }
    }

    #[test]
    fn panels_compute_when_opened() {
        let mut session = Session::new();
        session.apply(Command::SetPanel(Panel::Units));
        let form = session.unit_form_mut().unwrap();
        form.from_index = 4;
        form.to_index = 2;
        form.input = "1".into();
        form.recompute();
        assert_eq!(session.unit_form().unwrap().output, "0.0254");

        let before = chrono::Local::now().date_naive();
        session.apply(Command::SetPanel(Panel::Date));
        let after = chrono::Local::now().date_naive();
        let (form, dates) = session.date_form_with_result().unwrap();
        assert_eq!(dates.difference.unwrap().total_days, 0);
        assert!(form.shifted == before.to_string() || form.shifted == after.to_string());
        session.date_form_mut().unwrap().to_year = "2031".into();
        session.apply(Command::SetPanel(Panel::None));
        session.apply(Command::SetPanel(Panel::Date));
        assert_eq!(session.date_form().unwrap().to_year, "2031");

        session.apply(Command::SetPanel(Panel::Mortgage));
        let sheet = session.sheet_mut().unwrap();
        sheet.values = vec![
            "160000".into(),
            "0".into(),
            "30".into(),
            "6".into(),
            "0".into(),
        ];
        sheet.unknown = 4;
        sheet.recompute();
        assert!(session.sheet().unwrap().result.starts_with("959.28"));
    }

    #[test]
    fn statistics_dataset() {
        let mut session = Session::new();
        session.apply(Command::SetMode(Mode::Statistics));
        for value in ["2", "4", "4", "4", "5", "5", "7", "9"] {
            session.paste(value);
            session.apply(Command::AddDatum);
        }
        session.apply(Command::Stat(Stat::Mean));
        assert_eq!(session.display(), "5");
        session.apply(Command::Stat(Stat::PopStdDev));
        assert_eq!(session.display(), "2");
    }
}
