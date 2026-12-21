//! Standard mode: immediate left-to-right arithmetic, like classic Calculator.

use super::error::CalcError;
use super::format::{format_number, FormatOpts};
use super::num::CalcNum;

const MAX_DIGITS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl BinOp {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
        }
    }

    fn apply(self, left: &CalcNum, right: &CalcNum) -> Result<CalcNum, CalcError> {
        match self {
            Self::Add => left.add(right),
            Self::Sub => left.sub(right),
            Self::Mul => left.mul(right),
            Self::Div => left.div(right),
        }
    }
}

/// A finished calculation the history panel can store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub expression: String,
    pub result_text: String,
    pub value: CalcNum,
}

#[derive(Clone, Debug)]
pub struct StandardCalc {
    shown: CalcNum,
    entry: Option<String>,
    acc: CalcNum,
    pending: Option<BinOp>,
    /// An operator was just pressed and the right-hand number has not started.
    op_armed: bool,
    /// Equals (or a finished unary) just ran; the next digit starts over.
    fresh: bool,
    last_op: Option<BinOp>,
    last_rhs: CalcNum,
    memory: CalcNum,
    error: Option<CalcError>,
    expr: String,
    grouping: bool,
}

impl Default for StandardCalc {
    fn default() -> Self {
        Self::new()
    }
}

impl StandardCalc {
    pub fn new() -> Self {
        Self {
            shown: CalcNum::zero(),
            entry: None,
            acc: CalcNum::zero(),
            pending: None,
            op_armed: false,
            fresh: true,
            last_op: None,
            last_rhs: CalcNum::zero(),
            memory: CalcNum::zero(),
            error: None,
            expr: String::new(),
            grouping: false,
        }
    }

    pub fn set_grouping(&mut self, grouping: bool) {
        self.grouping = grouping;
    }

    pub fn memory_value(&self) -> CalcNum {
        self.memory.clone()
    }

    pub fn set_memory(&mut self, value: CalcNum) {
        self.memory = value;
    }

    pub fn memory_active(&self) -> bool {
        !self.memory.is_zero()
    }

    pub fn has_error(&self) -> bool {
        self.error.is_some()
    }

    pub fn current_value(&self) -> Result<CalcNum, CalcError> {
        if let Some(err) = self.error {
            return Err(err);
        }
        Ok(self.value())
    }

    /// Put `value` on the display as a finished result (history recall, memory).
    pub fn set_value(&mut self, value: CalcNum) {
        self.error = None;
        self.entry = None;
        self.shown = value.clone();
        if self.pending.is_some() {
            self.op_armed = false;
        } else {
            self.acc = value;
            self.fresh = true;
            self.last_op = None;
        }
    }

    pub fn display(&self) -> String {
        self.display_result().unwrap_or_else(|e| e.to_string())
    }

    pub fn display_result(&self) -> Result<String, CalcError> {
        if let Some(err) = self.error {
            return Err(err);
        }
        if let Some(text) = &self.entry {
            return Ok(format_entry(text, self.grouping));
        }
        Ok(self.fmt(&self.shown))
    }

    pub fn expression(&self) -> String {
        self.expr.clone()
    }

    pub fn digit(&mut self, d: u8) {
        if self.error.is_some() || d > 9 {
            return;
        }
        if self.entry.is_none() {
            if self.fresh && self.pending.is_none() {
                self.expr.clear();
                self.acc = CalcNum::zero();
                self.last_op = None;
            }
            self.fresh = false;
            self.op_armed = false;
            self.entry = Some(if d == 0 {
                "0".to_string()
            } else {
                d.to_string()
            });
            return;
        }
        let entry = self.entry.as_mut().unwrap();
        if entry == "0" {
            if d != 0 {
                *entry = d.to_string();
            }
            return;
        }
        if entry == "-0" {
            if d != 0 {
                *entry = format!("-{d}");
            }
            return;
        }
        if countable_digits(entry) >= MAX_DIGITS {
            return;
        }
        entry.push(char::from_digit(u32::from(d), 10).unwrap());
    }

    pub fn dot(&mut self) {
        if self.error.is_some() {
            return;
        }
        if self.entry.is_none() {
            if self.fresh && self.pending.is_none() {
                self.expr.clear();
                self.acc = CalcNum::zero();
                self.last_op = None;
            }
            self.fresh = false;
            self.op_armed = false;
            self.entry = Some("0.".to_string());
            return;
        }
        let entry = self.entry.as_mut().unwrap();
        if !entry.contains('.') {
            entry.push('.');
        }
    }

    pub fn op(&mut self, op: BinOp) {
        if self.error.is_some() {
            return;
        }
        if self.pending.is_some() && !self.op_armed {
            let rhs = self.value();
            let left = self.acc.clone();
            match self.pending.unwrap().apply(&left, &rhs) {
                Ok(v) => {
                    self.shown = v.clone();
                    self.acc = v;
                    self.last_op = self.pending;
                    self.last_rhs = rhs;
                }
                Err(e) => {
                    self.fail(e);
                    return;
                }
            }
        } else {
            self.acc = self.value();
            self.shown = self.acc.clone();
        }
        self.pending = Some(op);
        self.entry = None;
        self.op_armed = true;
        self.fresh = false;
        self.expr = format!("{} {} ", self.fmt(&self.acc), op.symbol());
    }

    pub fn equals(&mut self) -> Option<Step> {
        if self.error.is_some() {
            return None;
        }
        if let Some(op) = self.pending {
            let rhs = if self.op_armed && self.entry.is_none() {
                self.acc.clone()
            } else {
                self.value()
            };
            let left = self.acc.clone();
            return self.finish_binary(op, &left, &rhs);
        }
        if let Some(op) = self.last_op {
            let left = self.value();
            let rhs = self.last_rhs.clone();
            return self.finish_binary(op, &left, &rhs);
        }
        let v = self.value();
        self.shown = v.clone();
        self.acc = v.clone();
        self.entry = None;
        self.fresh = true;
        self.expr = format!("{} =", self.fmt(&v));
        Some(self.step(v))
    }

    pub fn percent(&mut self) -> Option<Step> {
        if self.error.is_some() {
            return None;
        }
        let cur = self.value();
        if let Some(op) = self.pending {
            let base = self.acc.clone();
            let rhs = match op {
                BinOp::Add | BinOp::Sub => {
                    base.mul(&cur).and_then(|v| v.div(&CalcNum::from_i64(100)))
                }
                BinOp::Mul | BinOp::Div => cur.div(&CalcNum::from_i64(100)),
            };
            let rhs = match rhs {
                Ok(v) => v,
                Err(e) => {
                    self.fail(e);
                    return None;
                }
            };
            return self.finish_binary(op, &base, &rhs);
        }
        match cur.div(&CalcNum::from_i64(100)) {
            Ok(v) => {
                self.shown = v.clone();
                self.acc = v.clone();
                self.entry = None;
                self.pending = None;
                self.op_armed = false;
                self.fresh = true;
                self.last_op = None;
                self.expr = format!("{}% =", self.fmt(&cur));
                Some(self.step(v))
            }
            Err(e) => {
                self.fail(e);
                None
            }
        }
    }

    pub fn sqrt(&mut self) -> Option<Step> {
        self.unary("√", |v| v.sqrt())
    }

    pub fn recip(&mut self) -> Option<Step> {
        self.unary("1/", |v| v.recip())
    }

    pub fn negate(&mut self) {
        if self.error.is_some() {
            return;
        }
        if self.op_armed && self.entry.is_none() && self.pending.is_some() {
            self.entry = Some("-0".to_string());
            self.op_armed = false;
            self.fresh = false;
            return;
        }
        if let Some(text) = self.entry.as_mut() {
            if let Some(rest) = text.strip_prefix('-') {
                *text = rest.to_string();
                if text.is_empty() {
                    *text = "0".to_string();
                }
            } else {
                text.insert(0, '-');
            }
            return;
        }
        let v = self.shown.neg();
        self.shown = v.clone();
        if self.pending.is_some() {
            self.op_armed = false;
        } else {
            self.acc = v;
            self.fresh = true;
        }
    }

    pub fn backspace(&mut self) {
        if self.error.is_some() {
            return;
        }
        let Some(text) = self.entry.as_mut() else {
            return;
        };
        text.pop();
        if text.is_empty() || text == "-" {
            *text = "0".to_string();
        }
    }

    pub fn clear_entry(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.entry = None;
        self.shown = CalcNum::zero();
        if self.pending.is_some() {
            self.op_armed = false;
        } else {
            self.acc = CalcNum::zero();
            self.fresh = true;
            self.expr.clear();
        }
    }

    pub fn clear(&mut self) {
        let memory = self.memory.clone();
        let grouping = self.grouping;
        *self = Self::new();
        self.memory = memory;
        self.grouping = grouping;
    }

    /// Drop the in-progress calculation. Memory and grouping stay.
    pub fn reset_calculation(&mut self) {
        self.clear();
    }

    pub fn memory_clear(&mut self) {
        self.memory = CalcNum::zero();
    }

    pub fn memory_recall(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.set_value(self.memory.clone());
    }

    pub fn memory_store(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.memory = self.value();
    }

    pub fn memory_add(&mut self) {
        if self.error.is_some() {
            return;
        }
        match self.memory.add(&self.value()) {
            Ok(v) => self.memory = v,
            Err(e) => self.fail(e),
        }
    }

    pub fn memory_sub(&mut self) {
        if self.error.is_some() {
            return;
        }
        match self.memory.sub(&self.value()) {
            Ok(v) => self.memory = v,
            Err(e) => self.fail(e),
        }
    }

    pub fn paste(&mut self, text: &str) -> Result<(), CalcError> {
        if self.error.is_some() {
            return Err(self.error.unwrap());
        }
        let v = CalcNum::parse(text)?;
        self.set_value(v);
        Ok(())
    }

    fn unary<F>(&mut self, name: &str, f: F) -> Option<Step>
    where
        F: FnOnce(&CalcNum) -> Result<CalcNum, CalcError>,
    {
        if self.error.is_some() {
            return None;
        }
        let v = self.value();
        let result = match f(&v) {
            Ok(r) => r,
            Err(e) => {
                self.fail(e);
                return None;
            }
        };
        self.shown = result.clone();
        self.entry = None;
        if self.pending.is_some() && self.op_armed {
            self.acc = result.clone();
            let op = self.pending.unwrap();
            self.expr = format!("{} {} ", self.fmt(&self.acc), op.symbol());
            None
        } else if self.pending.is_some() {
            self.op_armed = false;
            None
        } else {
            self.acc = result.clone();
            self.fresh = true;
            self.last_op = None;
            self.expr = format!("{name}({})", self.fmt(&v));
            Some(self.step(result))
        }
    }

    fn finish_binary(&mut self, op: BinOp, left: &CalcNum, rhs: &CalcNum) -> Option<Step> {
        match op.apply(left, rhs) {
            Ok(v) => {
                self.shown = v.clone();
                self.acc = v.clone();
                self.last_op = Some(op);
                self.last_rhs = rhs.clone();
                self.pending = None;
                self.entry = None;
                self.op_armed = false;
                self.fresh = true;
                self.expr = format!("{} {} {} =", self.fmt(left), op.symbol(), self.fmt(rhs));
                Some(self.step(v))
            }
            Err(e) => {
                self.fail(e);
                None
            }
        }
    }

    fn step(&self, value: CalcNum) -> Step {
        Step {
            expression: self.expr.clone(),
            result_text: self.fmt(&value),
            value,
        }
    }

    fn value(&self) -> CalcNum {
        if let Some(text) = &self.entry {
            parse_entry(text).unwrap_or_else(|_| CalcNum::zero())
        } else {
            self.shown.clone()
        }
    }

    fn fmt(&self, n: &CalcNum) -> String {
        format_number(
            n,
            FormatOpts {
                sig_digits: MAX_DIGITS,
                grouping: self.grouping,
                scientific: false,
            },
        )
    }

    fn fail(&mut self, err: CalcError) {
        self.error = Some(err);
        self.entry = None;
        self.pending = None;
        self.op_armed = false;
        self.fresh = false;
    }
}

fn parse_entry(text: &str) -> Result<CalcNum, CalcError> {
    let text = text.trim_end_matches('.');
    if text.is_empty() || text == "-" {
        return Ok(CalcNum::zero());
    }
    CalcNum::parse(text)
}

fn format_entry(text: &str, grouping: bool) -> String {
    let (sign, rest) = if let Some(r) = text.strip_prefix('-') {
        ("-", r)
    } else {
        ("", text)
    };
    let (int_part, frac) = if let Some((a, b)) = rest.split_once('.') {
        (if a.is_empty() { "0" } else { a }, Some(b))
    } else {
        (if rest.is_empty() { "0" } else { rest }, None)
    };
    let grouped = if grouping {
        group_int(int_part)
    } else {
        int_part.to_string()
    };
    match frac {
        Some(f) => format!("{sign}{grouped}.{f}"),
        None => format!("{sign}{grouped}"),
    }
}

fn group_int(int_part: &str) -> String {
    let digits = int_part.trim_start_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let mut out = String::new();
    for (i, c) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out.chars().rev().collect()
}

fn countable_digits(text: &str) -> usize {
    let s = text.trim_start_matches('-');
    let digits = if let Some(rest) = s.strip_prefix("0.") {
        rest.chars().filter(|c| c.is_ascii_digit()).count()
    } else {
        s.chars().filter(|c| c.is_ascii_digit()).count()
    };
    digits
}

/// Run a short key script. Digits and `+ - * / = . %` are themselves.
/// `q` square root, `r` reciprocal, `n` negate, `c` clear, `e` clear entry, `b` backspace.
pub fn run(script: &str) -> StandardCalc {
    let mut c = StandardCalc::new();
    for ch in script.chars() {
        match ch {
            '0'..='9' => c.digit(ch.to_digit(10).unwrap() as u8),
            '+' => c.op(BinOp::Add),
            '-' => c.op(BinOp::Sub),
            '*' => c.op(BinOp::Mul),
            '/' => c.op(BinOp::Div),
            '=' => {
                c.equals();
            }
            '.' => c.dot(),
            '%' => {
                c.percent();
            }
            'q' => {
                c.sqrt();
            }
            'r' => {
                c.recip();
            }
            'n' => c.negate(),
            'c' => c.clear(),
            'e' => c.clear_entry(),
            'b' => c.backspace(),
            ' ' => {}
            _ => panic!("bad script char {ch}"),
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(script: &str) -> String {
        run(script).display()
    }

    #[test]
    fn left_to_right_and_exact_tenths() {
        assert_eq!(show("6*4+12/4-4*5="), "25");
        assert_eq!(show("2+3*4="), "20");
        assert_eq!(show("8/2/2="), "2");
        assert_eq!(show("1+2+3="), "6");
        assert_eq!(show("0.1+0.2="), "0.3");
        assert_eq!(show("1/3*3="), "1");
    }

    #[test]
    fn repeat_equals_and_empty_rhs() {
        let mut c = run("5+3=");
        assert_eq!(c.display(), "8");
        c.equals();
        assert_eq!(c.display(), "11");
        c.equals();
        assert_eq!(c.display(), "14");
        assert_eq!(show("2*3=="), "18");
        assert_eq!(show("5+="), "10");
        assert_eq!(show("5*="), "25");
    }

    #[test]
    fn operator_is_replaced_until_a_number_is_entered() {
        assert_eq!(show("5+*2="), "10");
        assert_eq!(show("5+-2="), "3");
    }

    #[test]
    fn percent_matches_classic_calculator() {
        assert_eq!(show("100+10%"), "110");
        assert_eq!(show("100-10%"), "90");
        assert_eq!(show("200*5%"), "10");
        assert_eq!(show("200/5%"), "4000");
        assert_eq!(show("50%"), "0.5");
        let mut c = run("100+10%");
        c.equals();
        assert_eq!(c.display(), "120");
    }

    #[test]
    fn unary_sqrt_recip_and_negate() {
        assert_eq!(show("9q"), "3");
        assert_eq!(show("4r"), "0.25");
        assert_eq!(show("5n"), "-5");
        assert_eq!(show("5nn"), "5");
        assert_eq!(show("2*n3="), "-6");
        assert_eq!(show("9+q="), "6");
        assert!(run("9n q").has_error());
        assert!(run("0r").has_error());
        assert!(run("1/0=").has_error());
        assert_eq!(run("1/0=").display(), "Cannot divide by zero");
        let mut c = run("1/0=");
        c.digit(1);
        assert!(c.has_error());
        c.clear();
        assert_eq!(c.display(), "0");
    }

    #[test]
    fn editing_keys() {
        assert_eq!(show("123bb"), "1");
        assert_eq!(show("123bbb"), "0");
        assert_eq!(show("12..3"), "12.3");
        assert_eq!(show("5+3e="), "5");
        assert_eq!(show("5+3c"), "0");
        let mut c = run("12345678901234567");
        assert_eq!(c.display(), "1234567890123456");
        c.dot();
        c.digit(9);
        // 16 significant digits already used in the integer part.
        assert_eq!(c.display(), "1234567890123456.");
    }

    #[test]
    fn memory_and_paste_and_expression() {
        let mut c = StandardCalc::new();
        for d in [5] {
            c.digit(d);
        }
        c.memory_store();
        assert!(c.memory_active());
        c.clear();
        assert!(c.memory_active());
        c.memory_recall();
        assert_eq!(c.display(), "5");
        c.digit(2);
        c.memory_add();
        assert_eq!(c.memory_value(), CalcNum::parse("7").unwrap());
        c.memory_sub();
        c.memory_clear();
        assert!(!c.memory_active());
        c.paste("0.1").unwrap();
        c.op(BinOp::Add);
        c.paste("0.2").unwrap();
        c.equals();
        assert_eq!(c.display(), "0.3");
        assert_eq!(c.expression(), "0.1 + 0.2 =");
    }

    #[test]
    fn entry_keeps_trailing_zeros_until_commit() {
        let c = run("0.10");
        assert_eq!(c.display(), "0.10");
        let c = run("0.10=");
        assert_eq!(c.display(), "0.1");
    }
}
