//! Scientific mode. Operator precedence is algebraic, and parentheses group.
//!
//! Precedence, high to low: `^` and `yroot` (right-associative), then
//! `* / Mod`, then `+ -`. Unary functions run immediately.

use super::error::CalcError;
use super::format::{format_number, FormatOpts};
use super::num::CalcNum;
use super::standard::Step;
use super::trig::AngleMode;

const MAX_DIGITS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SciOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Root,
    Mod,
}

impl SciOp {
    fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Pow => "^",
            Self::Root => "yroot",
            Self::Mod => "Mod",
        }
    }

    fn prec(self) -> u8 {
        match self {
            Self::Pow | Self::Root => 3,
            Self::Mul | Self::Div | Self::Mod => 2,
            Self::Add | Self::Sub => 1,
        }
    }

    fn right_assoc(self) -> bool {
        matches!(self, Self::Pow | Self::Root)
    }

    fn apply(self, left: &CalcNum, right: &CalcNum) -> Result<CalcNum, CalcError> {
        match self {
            Self::Add => left.add(right),
            Self::Sub => left.sub(right),
            Self::Mul => left.mul(right),
            Self::Div => left.div(right),
            Self::Pow => left.pow(right),
            Self::Root => left.yroot(right),
            Self::Mod => left.modulo(right),
        }
    }
}

#[derive(Clone, Debug)]
enum Tok {
    Val { n: CalcNum, text: String },
    Op(SciOp),
    Open,
    Close,
}

#[derive(Clone, Debug)]
struct Entry {
    mantissa: String,
    exp_neg: bool,
    /// `None` while typing the mantissa. `Some` after Exp.
    exp_digits: Option<String>,
}

impl Entry {
    fn text(&self) -> String {
        let Some(digits) = &self.exp_digits else {
            return self.mantissa.clone();
        };
        let sign = if self.exp_neg { "-" } else { "+" };
        let body = if digits.is_empty() {
            "0"
        } else {
            digits.as_str()
        };
        format!("{}e{sign}{body}", self.mantissa)
    }

    fn value(&self) -> Result<CalcNum, CalcError> {
        let mant = self.mantissa.trim_end_matches('.');
        let mant = if mant.is_empty() || mant == "-" {
            "0"
        } else {
            mant
        };
        let mut n = CalcNum::parse(mant)?;
        if let Some(digits) = &self.exp_digits {
            let exp: i64 = if digits.is_empty() {
                0
            } else {
                digits.parse().map_err(|_| CalcError::InvalidInput)?
            };
            let exp = if self.exp_neg { -exp } else { exp };
            if exp.abs() > 9999 {
                return Err(CalcError::Overflow);
            }
            n = n.mul(&CalcNum::from_i64(exp).pow10()?)?;
        }
        Ok(n)
    }
}

#[derive(Clone, Debug)]
enum Current {
    Typing(Entry),
    Ready { n: CalcNum, text: String },
}

impl Current {
    fn value(&self) -> Result<CalcNum, CalcError> {
        match self {
            Self::Typing(e) => e.value(),
            Self::Ready { n, .. } => Ok(n.clone()),
        }
    }

    fn text(&self) -> String {
        match self {
            Self::Typing(e) => e.text(),
            Self::Ready { text, .. } => text.clone(),
        }
    }
}

/// Buttons that are not plain digits or the four arithmetic keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SciFn {
    Sin,
    Cos,
    Tan,
    Sinh,
    Cosh,
    Tanh,
    Ln,
    Log,
    Square,
    Cube,
    Pow,
    YRoot,
    TenPow,
    Fact,
    Mod,
    Exp,
    Pi,
    Fe,
    Dms,
    Int,
    Sqrt,
    Recip,
    LParen,
    RParen,
}

#[derive(Clone, Debug)]
pub struct ScientificCalc {
    toks: Vec<Tok>,
    current: Option<Current>,
    /// Result of the last equals, used when the token list is clear.
    shown: CalcNum,
    fresh: bool,
    inv: bool,
    hyp: bool,
    angle: AngleMode,
    fe: bool,
    memory: CalcNum,
    error: Option<CalcError>,
    frozen: Option<String>,
    last_op: Option<(SciOp, CalcNum)>,
    grouping: bool,
    override_text: Option<String>,
}

impl Default for ScientificCalc {
    fn default() -> Self {
        Self::new()
    }
}

impl ScientificCalc {
    pub fn new() -> Self {
        Self {
            toks: Vec::new(),
            current: None,
            shown: CalcNum::zero(),
            fresh: true,
            inv: false,
            hyp: false,
            angle: AngleMode::Degrees,
            fe: false,
            memory: CalcNum::zero(),
            error: None,
            frozen: None,
            last_op: None,
            grouping: false,
            override_text: None,
        }
    }

    pub fn set_grouping(&mut self, grouping: bool) {
        self.grouping = grouping;
    }

    pub fn angle(&self) -> AngleMode {
        self.angle
    }

    pub fn set_angle(&mut self, angle: AngleMode) {
        self.angle = angle;
    }

    pub fn inv(&self) -> bool {
        self.inv
    }

    pub fn hyp(&self) -> bool {
        self.hyp
    }

    pub fn toggle_inv(&mut self) {
        self.inv = !self.inv;
    }

    pub fn toggle_hyp(&mut self) {
        self.hyp = !self.hyp;
    }

    pub fn fe(&self) -> bool {
        self.fe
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
        Ok(self.value_now())
    }

    pub fn set_value(&mut self, value: CalcNum) {
        self.error = None;
        self.override_text = None;
        let text = self.fmt(&value);
        if self.fresh {
            self.toks.clear();
            self.frozen = None;
            self.current = Some(Current::Ready {
                n: value.clone(),
                text,
            });
            self.shown = value;
            self.fresh = true;
            return;
        }
        self.current = Some(Current::Ready {
            n: value.clone(),
            text,
        });
        self.shown = value;
        self.frozen = None;
    }

    pub fn display(&self) -> String {
        self.display_result().unwrap_or_else(|e| e.to_string())
    }

    pub fn display_result(&self) -> Result<String, CalcError> {
        if let Some(err) = self.error {
            return Err(err);
        }
        if let Some(text) = &self.override_text {
            if matches!(self.current, Some(Current::Ready { .. }) | None) {
                return Ok(text.clone());
            }
        }
        if let Some(Current::Typing(entry)) = &self.current {
            return Ok(format_entry_text(&entry.text(), self.grouping));
        }
        Ok(self.fmt(&self.value_now()))
    }

    pub fn expression(&self) -> String {
        if let Some(frozen) = &self.frozen {
            return frozen.clone();
        }
        render(&self.toks, self.current.as_ref())
    }

    pub fn digit(&mut self, d: u8) {
        if self.error.is_some() || d > 9 {
            return;
        }
        self.override_text = None;
        if self.fresh {
            self.toks.clear();
            self.current = None;
            self.frozen = None;
            self.last_op = None;
            self.fresh = false;
        }
        match self.current.take() {
            Some(Current::Typing(mut entry)) => {
                push_digit(&mut entry, d);
                self.current = Some(Current::Typing(entry));
            }
            _ => {
                self.current = Some(Current::Typing(Entry {
                    mantissa: if d == 0 { "0".into() } else { d.to_string() },
                    exp_neg: false,
                    exp_digits: None,
                }));
            }
        }
    }

    pub fn dot(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.override_text = None;
        if self.fresh {
            self.toks.clear();
            self.current = None;
            self.frozen = None;
            self.last_op = None;
            self.fresh = false;
        }
        match self.current.take() {
            Some(Current::Typing(mut entry)) => {
                if entry.exp_digits.is_none() && !entry.mantissa.contains('.') {
                    entry.mantissa.push('.');
                }
                self.current = Some(Current::Typing(entry));
            }
            _ => {
                self.current = Some(Current::Typing(Entry {
                    mantissa: "0.".into(),
                    exp_neg: false,
                    exp_digits: None,
                }));
            }
        }
    }

    pub fn op_add(&mut self) {
        self.binary(SciOp::Add);
    }
    pub fn op_sub(&mut self) {
        self.binary(SciOp::Sub);
    }
    pub fn op_mul(&mut self) {
        self.binary(SciOp::Mul);
    }
    pub fn op_div(&mut self) {
        self.binary(SciOp::Div);
    }

    pub fn equals(&mut self) -> Option<Step> {
        if self.error.is_some() {
            return None;
        }
        if self.fresh {
            if let Some((op, rhs)) = self.last_op.clone() {
                let left = self.value_now();
                return self.complete_repeat(op, &left, &rhs);
            }
        }
        if self.current.is_none() {
            if let Some(Tok::Op(op)) = self.toks.last().cloned() {
                if let Some(left) = last_value(&self.toks) {
                    self.toks.push(Tok::Val {
                        n: left.clone(),
                        text: self.fmt(&left),
                    });
                    self.last_op = Some((op, left));
                }
            }
        } else if let Some(cur) = self.current.take() {
            match cur.value() {
                Ok(n) => {
                    let text = match &cur {
                        Current::Typing(e) => e.text(),
                        Current::Ready { text, .. } => text.clone(),
                    };
                    if let Some(op) = trailing_op(&self.toks) {
                        self.last_op = Some((op, n.clone()));
                    }
                    self.toks.push(Tok::Val { n, text });
                }
                Err(e) => {
                    self.fail(e);
                    return None;
                }
            }
        }
        if self.toks.is_empty() {
            let v = self.shown.clone();
            self.frozen = Some(format!("{} =", self.fmt(&v)));
            self.fresh = true;
            return Some(self.step(v));
        }
        let expr = render(&self.toks, None);
        match eval(&self.toks) {
            Ok(v) => {
                self.shown = v.clone();
                self.current = Some(Current::Ready {
                    n: v.clone(),
                    text: self.fmt(&v),
                });
                self.toks.clear();
                self.fresh = true;
                self.frozen = Some(format!("{expr}="));
                self.override_text = None;
                Some(self.step(v))
            }
            Err(e) => {
                self.fail(e);
                None
            }
        }
    }

    pub fn percent(&mut self) -> Option<Step> {
        if self.error.is_some() {
            return None;
        }
        let cur = match self.take_open_value() {
            Ok(v) => v,
            Err(e) => {
                self.fail(e);
                return None;
            }
        };
        if let Some(op) = trailing_op(&self.toks) {
            let left = match last_value(&self.toks) {
                Some(v) => v,
                None => {
                    self.fail(CalcError::InvalidInput);
                    return None;
                }
            };
            let rhs = match op {
                SciOp::Add | SciOp::Sub => {
                    left.mul(&cur).and_then(|v| v.div(&CalcNum::from_i64(100)))
                }
                _ => cur.div(&CalcNum::from_i64(100)),
            };
            let rhs = match rhs {
                Ok(v) => v,
                Err(e) => {
                    self.fail(e);
                    return None;
                }
            };
            self.current = Some(Current::Ready {
                text: self.fmt(&rhs),
                n: rhs,
            });
            return self.equals();
        }
        match cur.div(&CalcNum::from_i64(100)) {
            Ok(v) => {
                self.toks.clear();
                self.current = Some(Current::Ready {
                    text: self.fmt(&v),
                    n: v.clone(),
                });
                self.shown = v.clone();
                self.fresh = true;
                self.last_op = None;
                self.frozen = Some(format!("{}% =", self.fmt(&cur)));
                Some(self.step(v))
            }
            Err(e) => {
                self.fail(e);
                None
            }
        }
    }

    pub fn fun(&mut self, key: SciFn) -> Option<Step> {
        if self.error.is_some() {
            return None;
        }
        match key {
            SciFn::Fe => {
                self.fe = !self.fe;
                None
            }
            SciFn::Pow => {
                self.binary(if self.inv { SciOp::Root } else { SciOp::Pow });
                None
            }
            SciFn::YRoot => {
                self.binary(if self.inv { SciOp::Pow } else { SciOp::Root });
                None
            }
            SciFn::Mod => {
                self.binary(SciOp::Mod);
                None
            }
            SciFn::Exp => {
                self.begin_exp();
                None
            }
            SciFn::Pi => self.insert_ready(CalcNum::pi(), "π"),
            SciFn::LParen => {
                self.open_paren();
                None
            }
            SciFn::RParen => self.close_paren(),
            SciFn::Sqrt => self.unary("√", |_, v| v.sqrt()),
            SciFn::Recip => self.unary("1/", |_, v| v.recip()),
            SciFn::Fact => self.unary("fact", |_, v| v.factorial()),
            SciFn::Int => self.unary("int", |_, v| Ok(v.trunc())),
            SciFn::Dms => self.dms(),
            SciFn::Square => {
                if self.inv {
                    self.unary("sqrt", |_, v| v.sqrt())
                } else {
                    self.unary("sqr", |_, v| v.mul(v))
                }
            }
            SciFn::Cube => {
                if self.inv {
                    self.unary("cbrt", |_, v| v.cbrt())
                } else {
                    self.unary("cube", |_, v| {
                        let squared = v.mul(v)?;
                        squared.mul(v)
                    })
                }
            }
            SciFn::TenPow => {
                if self.inv {
                    self.unary("log", |_, v| v.log10())
                } else {
                    self.unary("10^", |_, v| v.pow10())
                }
            }
            SciFn::Ln => {
                if self.inv {
                    self.unary("exp", |_, v| v.exp())
                } else {
                    self.unary("ln", |_, v| v.ln())
                }
            }
            SciFn::Log => {
                if self.inv {
                    self.unary("10^", |_, v| v.pow10())
                } else {
                    self.unary("log", |_, v| v.log10())
                }
            }
            SciFn::Sin => self.trig_key(false, false),
            SciFn::Cos => self.trig_key(true, false),
            SciFn::Tan => self.trig_key(false, true),
            SciFn::Sinh => {
                if self.inv {
                    self.unary("asinh", |_, v| v.asinh())
                } else {
                    self.unary("sinh", |_, v| v.sinh())
                }
            }
            SciFn::Cosh => {
                if self.inv {
                    self.unary("acosh", |_, v| v.acosh())
                } else {
                    self.unary("cosh", |_, v| v.cosh())
                }
            }
            SciFn::Tanh => {
                if self.inv {
                    self.unary("atanh", |_, v| v.atanh())
                } else {
                    self.unary("tanh", |_, v| v.tanh())
                }
            }
        }
    }

    pub fn negate(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.override_text = None;
        if self.fresh {
            self.fresh = false;
            self.frozen = None;
            self.toks.clear();
            self.last_op = None;
        }
        match self.current.as_mut() {
            Some(Current::Typing(entry)) => {
                if entry.exp_digits.is_some() {
                    entry.exp_neg = !entry.exp_neg;
                } else if let Some(rest) = entry.mantissa.strip_prefix('-') {
                    entry.mantissa = rest.to_string();
                    if entry.mantissa.is_empty() {
                        entry.mantissa = "0".to_string();
                    }
                } else {
                    entry.mantissa.insert(0, '-');
                }
            }
            Some(Current::Ready { n, text }) => {
                *n = n.neg();
                *text = if let Some(rest) = text.strip_prefix('-') {
                    rest.to_string()
                } else {
                    format!("-{text}")
                };
                self.shown = n.clone();
            }
            None => {
                self.current = Some(Current::Typing(Entry {
                    mantissa: "-0".into(),
                    exp_neg: false,
                    exp_digits: None,
                }));
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.error.is_some() {
            return;
        }
        let Some(Current::Typing(entry)) = self.current.as_mut() else {
            return;
        };
        if let Some(digits) = entry.exp_digits.as_mut() {
            digits.pop();
            return;
        }
        entry.mantissa.pop();
        if entry.mantissa.is_empty() || entry.mantissa == "-" {
            entry.mantissa = "0".to_string();
        }
    }

    pub fn clear_entry(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.current = None;
        self.shown = CalcNum::zero();
        self.override_text = None;
        if self.toks.is_empty() {
            self.fresh = true;
            self.frozen = None;
            self.last_op = None;
        }
    }

    pub fn clear(&mut self) {
        let memory = self.memory.clone();
        let grouping = self.grouping;
        let angle = self.angle;
        let inv = self.inv;
        let hyp = self.hyp;
        let fe = self.fe;
        *self = Self::new();
        self.memory = memory;
        self.grouping = grouping;
        self.angle = angle;
        self.inv = inv;
        self.hyp = hyp;
        self.fe = fe;
    }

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
        let v = self.memory.clone();
        self.current = Some(Current::Ready {
            text: self.fmt(&v),
            n: v.clone(),
        });
        self.shown = v;
        self.fresh = false;
        self.frozen = None;
        self.override_text = None;
    }

    pub fn memory_store(&mut self) {
        if self.error.is_some() {
            return;
        }
        if let Ok(v) = self.live_value() {
            self.memory = v;
        }
    }

    pub fn memory_add(&mut self) {
        self.memory_merge(true);
    }

    pub fn memory_sub(&mut self) {
        self.memory_merge(false);
    }

    pub fn paste(&mut self, text: &str) -> Result<(), CalcError> {
        if self.error.is_some() {
            return Err(self.error.unwrap());
        }
        let v = CalcNum::parse(text)?;
        if self.fresh {
            self.toks.clear();
            self.frozen = None;
            self.fresh = false;
        }
        self.current = Some(Current::Ready {
            text: self.fmt(&v),
            n: v.clone(),
        });
        self.shown = v;
        self.override_text = None;
        Ok(())
    }

    fn memory_merge(&mut self, add: bool) {
        if self.error.is_some() {
            return;
        }
        let Ok(v) = self.live_value() else {
            return;
        };
        let result = if add {
            self.memory.add(&v)
        } else {
            self.memory.sub(&v)
        };
        match result {
            Ok(m) => self.memory = m,
            Err(e) => self.fail(e),
        }
    }

    fn trig_key(&mut self, cos: bool, tan: bool) -> Option<Step> {
        let inv = self.inv;
        let hyp = self.hyp;
        if cos {
            return match (inv, hyp) {
                (false, false) => self.unary("cos", |c, v| v.cos(c.angle)),
                (true, false) => self.unary("acos", |c, v| v.acos(c.angle)),
                (false, true) => self.unary("cosh", |_, v| v.cosh()),
                (true, true) => self.unary("acosh", |_, v| v.acosh()),
            };
        }
        if tan {
            return match (inv, hyp) {
                (false, false) => self.unary("tan", |c, v| v.tan(c.angle)),
                (true, false) => self.unary("atan", |c, v| v.atan(c.angle)),
                (false, true) => self.unary("tanh", |_, v| v.tanh()),
                (true, true) => self.unary("atanh", |_, v| v.atanh()),
            };
        }
        match (inv, hyp) {
            (false, false) => self.unary("sin", |c, v| v.sin(c.angle)),
            (true, false) => self.unary("asin", |c, v| v.asin(c.angle)),
            (false, true) => self.unary("sinh", |_, v| v.sinh()),
            (true, true) => self.unary("asinh", |_, v| v.asinh()),
        }
    }

    fn dms(&mut self) -> Option<Step> {
        let inv = self.inv;
        if inv {
            return self.unary("deg", |_, v| v.from_dms());
        }
        if self.error.is_some() {
            return None;
        }
        let v = match self.live_value() {
            Ok(v) => v,
            Err(e) => {
                self.fail(e);
                return None;
            }
        };
        let dms = match v.to_dms() {
            Ok(d) => d,
            Err(e) => {
                self.fail(e);
                return None;
            }
        };
        let text = dms.text.clone();
        self.prepare_for_value();
        self.current = Some(Current::Ready {
            n: dms.number.clone(),
            text: text.clone(),
        });
        self.shown = dms.number.clone();
        self.override_text = Some(text);
        self.fresh = self.toks.is_empty();
        if self.toks.is_empty() {
            self.last_op = None;
            let expr = format!("dms({})", self.fmt(&v));
            self.frozen = Some(expr);
            Some(self.step(dms.number))
        } else {
            self.frozen = None;
            self.fresh = false;
            None
        }
    }

    fn unary<F>(&mut self, name: &str, f: F) -> Option<Step>
    where
        F: FnOnce(&ScientificCalc, &CalcNum) -> Result<CalcNum, CalcError>,
    {
        if self.error.is_some() {
            return None;
        }
        let v = match self.live_value() {
            Ok(v) => v,
            Err(e) => {
                self.fail(e);
                return None;
            }
        };
        let result = match f(self, &v) {
            Ok(r) => r,
            Err(e) => {
                self.fail(e);
                return None;
            }
        };
        let arg = self.open_text().unwrap_or_else(|| self.fmt(&v));
        let text = format!("{name}({arg})");
        self.prepare_for_value();
        self.current = Some(Current::Ready {
            n: result.clone(),
            text,
        });
        self.shown = result.clone();
        self.override_text = None;
        if self.toks.is_empty() {
            self.fresh = true;
            self.last_op = None;
            let expr = self.expression();
            self.frozen = Some(format!("{expr} ="));
            Some(self.step(result))
        } else {
            self.fresh = false;
            self.frozen = None;
            None
        }
    }

    fn insert_ready(&mut self, n: CalcNum, text: &str) -> Option<Step> {
        self.prepare_for_value();
        self.current = Some(Current::Ready {
            n: n.clone(),
            text: text.to_string(),
        });
        self.shown = n.clone();
        self.override_text = None;
        self.fresh = false;
        self.frozen = None;
        None
    }

    fn binary(&mut self, op: SciOp) {
        if self.error.is_some() {
            return;
        }
        self.override_text = None;
        if self.fresh {
            self.fresh = false;
            self.frozen = None;
            self.toks.clear();
        }
        if self.current.is_none() {
            if let Some(Tok::Op(_)) = self.toks.last() {
                self.toks.pop();
                self.toks.push(Tok::Op(op));
                return;
            }
        }
        if let Err(e) = self.commit_current() {
            self.fail(e);
            return;
        }
        if !matches!(self.toks.last(), Some(Tok::Val { .. })) {
            // `+` at the very start is `0 +`.
            self.toks.push(Tok::Val {
                n: CalcNum::zero(),
                text: "0".into(),
            });
        }
        self.toks.push(Tok::Op(op));
    }

    fn open_paren(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.override_text = None;
        if self.fresh {
            self.toks.clear();
            self.current = None;
            self.frozen = None;
            self.fresh = false;
            self.toks.push(Tok::Open);
            return;
        }
        if self.current.is_some() {
            if let Err(e) = self.commit_current() {
                self.fail(e);
                return;
            }
            self.toks.push(Tok::Op(SciOp::Mul));
        }
        self.toks.push(Tok::Open);
        self.frozen = None;
    }

    fn close_paren(&mut self) -> Option<Step> {
        if self.error.is_some() {
            return None;
        }
        if self.current.is_none() {
            self.fail(CalcError::InvalidInput);
            return None;
        }
        if let Err(e) = self.commit_current() {
            self.fail(e);
            return None;
        }
        self.toks.push(Tok::Close);
        let mut depth = 0i32;
        let mut open_at = None;
        for (i, tok) in self.toks.iter().enumerate().rev() {
            match tok {
                Tok::Close => depth += 1,
                Tok::Open => {
                    depth -= 1;
                    if depth == 0 {
                        open_at = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(open_at) = open_at else {
            self.fail(CalcError::InvalidInput);
            return None;
        };
        let inside = self.toks[open_at + 1..self.toks.len() - 1].to_vec();
        if inside.is_empty() {
            self.fail(CalcError::InvalidInput);
            return None;
        }
        let text = render(&self.toks[open_at..], None);
        let value = match eval(&inside) {
            Ok(v) => v,
            Err(e) => {
                self.fail(e);
                return None;
            }
        };
        self.toks.truncate(open_at);
        self.current = Some(Current::Ready {
            n: value.clone(),
            text,
        });
        self.shown = value;
        self.fresh = false;
        self.frozen = None;
        self.override_text = None;
        None
    }

    fn begin_exp(&mut self) {
        self.override_text = None;
        if self.fresh {
            self.toks.clear();
            self.frozen = None;
            self.fresh = false;
            self.last_op = None;
        }
        match self.current.take() {
            Some(Current::Typing(mut entry)) => {
                if entry.exp_digits.is_none() {
                    entry.exp_digits = Some(String::new());
                    entry.exp_neg = false;
                }
                self.current = Some(Current::Typing(entry));
            }
            other => {
                let n = match other {
                    Some(cur) => cur.value().unwrap_or_else(|_| CalcNum::zero()),
                    None => self.value_now(),
                };
                let mantissa = self.fmt(&n);
                self.current = Some(Current::Typing(Entry {
                    mantissa,
                    exp_neg: false,
                    exp_digits: Some(String::new()),
                }));
            }
        }
    }

    fn prepare_for_value(&mut self) {
        if self.fresh {
            self.toks.clear();
            self.frozen = None;
            self.fresh = false;
        }
        // Drop the number unary is about to replace.
        self.current = None;
    }

    fn commit_current(&mut self) -> Result<(), CalcError> {
        let Some(cur) = self.current.take() else {
            return Ok(());
        };
        let n = cur.value()?;
        let text = cur.text();
        self.shown = n.clone();
        self.toks.push(Tok::Val { n, text });
        Ok(())
    }

    fn take_open_value(&mut self) -> Result<CalcNum, CalcError> {
        if let Some(cur) = self.current.take() {
            let n = cur.value()?;
            self.shown = n.clone();
            return Ok(n);
        }
        Ok(self.value_now())
    }

    fn open_text(&self) -> Option<String> {
        self.current.as_ref().map(Current::text)
    }

    fn complete_repeat(&mut self, op: SciOp, left: &CalcNum, rhs: &CalcNum) -> Option<Step> {
        match op.apply(left, rhs) {
            Ok(v) => {
                self.shown = v.clone();
                self.current = Some(Current::Ready {
                    n: v.clone(),
                    text: self.fmt(&v),
                });
                self.toks.clear();
                self.fresh = true;
                self.frozen = Some(format!(
                    "{} {} {} =",
                    self.fmt(left),
                    op.symbol(),
                    self.fmt(rhs)
                ));
                Some(self.step(v))
            }
            Err(e) => {
                self.fail(e);
                None
            }
        }
    }

    fn value_now(&self) -> CalcNum {
        if let Some(cur) = &self.current {
            if let Ok(v) = cur.value() {
                return v;
            }
        }
        if let Some(v) = last_value(&self.toks) {
            return v;
        }
        self.shown.clone()
    }

    fn live_value(&self) -> Result<CalcNum, CalcError> {
        if let Some(cur) = &self.current {
            return cur.value();
        }
        Ok(self.value_now())
    }

    fn fmt(&self, n: &CalcNum) -> String {
        format_number(
            n,
            FormatOpts {
                sig_digits: MAX_DIGITS,
                grouping: self.grouping,
                scientific: self.fe,
            },
        )
    }

    fn step(&self, value: CalcNum) -> Step {
        Step {
            expression: self.expression(),
            result_text: self.fmt(&value),
            value,
        }
    }

    fn fail(&mut self, err: CalcError) {
        self.error = Some(err);
        self.current = None;
        self.toks.clear();
        self.fresh = false;
        self.frozen = None;
        self.override_text = None;
    }
}

fn push_digit(entry: &mut Entry, d: u8) {
    if let Some(digits) = entry.exp_digits.as_mut() {
        if digits.len() < 4 {
            if digits == "0" {
                if d != 0 {
                    digits.clear();
                    digits.push(char::from_digit(u32::from(d), 10).unwrap());
                }
            } else {
                digits.push(char::from_digit(u32::from(d), 10).unwrap());
            }
        }
        return;
    }
    if entry.mantissa == "0" {
        if d != 0 {
            entry.mantissa = d.to_string();
        }
        return;
    }
    if entry.mantissa == "-0" {
        if d != 0 {
            entry.mantissa = format!("-{d}");
        }
        return;
    }
    if countable(&entry.mantissa) >= MAX_DIGITS {
        return;
    }
    entry
        .mantissa
        .push(char::from_digit(u32::from(d), 10).unwrap());
}

fn countable(mantissa: &str) -> usize {
    let s = mantissa.trim_start_matches('-');
    if let Some(rest) = s.strip_prefix("0.") {
        rest.chars().filter(|c| c.is_ascii_digit()).count()
    } else {
        s.chars().filter(|c| c.is_ascii_digit()).count()
    }
}

fn format_entry_text(text: &str, grouping: bool) -> String {
    if text.contains('e') || text.contains('E') || !grouping {
        return text.to_string();
    }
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
    } else {
        int_part.to_string()
    };
    match frac {
        Some(f) => format!("{sign}{grouped}.{f}"),
        None => format!("{sign}{grouped}"),
    }
}

fn render(toks: &[Tok], current: Option<&Current>) -> String {
    let mut s = String::new();
    for tok in toks {
        match tok {
            Tok::Open => s.push('('),
            Tok::Close => s.push(')'),
            Tok::Op(op) => {
                if !s.is_empty() && !s.ends_with('(') {
                    s.push(' ');
                }
                s.push_str(op.symbol());
                s.push(' ');
            }
            Tok::Val { text, .. } => s.push_str(text),
        }
    }
    if let Some(cur) = current {
        let text = cur.text();
        if !s.is_empty() && !s.ends_with('(') && !s.ends_with(' ') {
            s.push(' ');
        }
        s.push_str(&text);
    }
    s
}

fn last_value(toks: &[Tok]) -> Option<CalcNum> {
    toks.iter().rev().find_map(|t| match t {
        Tok::Val { n, .. } => Some(n.clone()),
        _ => None,
    })
}

fn trailing_op(toks: &[Tok]) -> Option<SciOp> {
    match toks.last() {
        Some(Tok::Op(op)) => Some(*op),
        _ => None,
    }
}

fn eval(toks: &[Tok]) -> Result<CalcNum, CalcError> {
    #[derive(Clone, Copy)]
    enum Marker {
        Op(SciOp),
        Paren,
    }
    enum Item {
        Num(CalcNum),
        Op(SciOp),
    }
    let mut out = Vec::new();
    let mut ops: Vec<Marker> = Vec::new();
    for tok in toks {
        match tok {
            Tok::Val { n, .. } => out.push(Item::Num(n.clone())),
            Tok::Op(op) => {
                while let Some(Marker::Op(top)) = ops.last().copied() {
                    let higher = if op.right_assoc() {
                        top.prec() > op.prec()
                    } else {
                        top.prec() >= op.prec()
                    };
                    if higher {
                        ops.pop();
                        out.push(Item::Op(top));
                    } else {
                        break;
                    }
                }
                ops.push(Marker::Op(*op));
            }
            Tok::Open => ops.push(Marker::Paren),
            Tok::Close => {
                let mut found = false;
                while let Some(top) = ops.pop() {
                    match top {
                        Marker::Op(op) => out.push(Item::Op(op)),
                        Marker::Paren => {
                            found = true;
                            break;
                        }
                    }
                }
                if !found {
                    return Err(CalcError::InvalidInput);
                }
            }
        }
    }
    while let Some(top) = ops.pop() {
        match top {
            Marker::Op(op) => out.push(Item::Op(op)),
            Marker::Paren => return Err(CalcError::InvalidInput),
        }
    }
    let mut stack: Vec<CalcNum> = Vec::new();
    for item in out {
        match item {
            Item::Num(n) => stack.push(n),
            Item::Op(op) => {
                let right = stack.pop().ok_or(CalcError::InvalidInput)?;
                let left = stack.pop().ok_or(CalcError::InvalidInput)?;
                stack.push(op.apply(&left, &right)?);
            }
        }
    }
    if stack.len() != 1 {
        return Err(CalcError::InvalidInput);
    }
    Ok(stack.pop().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc() -> ScientificCalc {
        ScientificCalc::new()
    }

    fn feed(script: &str) -> ScientificCalc {
        let mut c = calc();
        for ch in script.chars() {
            match ch {
                '0'..='9' => c.digit(ch.to_digit(10).unwrap() as u8),
                '+' => c.op_add(),
                '-' => c.op_sub(),
                '*' => c.op_mul(),
                '/' => c.op_div(),
                '^' => {
                    c.fun(SciFn::Pow);
                }
                '=' => {
                    c.equals();
                }
                '.' => c.dot(),
                '(' => {
                    c.fun(SciFn::LParen);
                }
                ')' => {
                    c.fun(SciFn::RParen);
                }
                '%' => {
                    c.percent();
                }
                '!' => {
                    c.fun(SciFn::Fact);
                }
                'q' => {
                    c.fun(SciFn::Sqrt);
                }
                ' ' => {}
                _ => panic!("bad char {ch}"),
            }
        }
        c
    }

    #[test]
    fn precedence_and_parentheses() {
        assert_eq!(feed("2+3*4=").display(), "14");
        assert_eq!(feed("(2+3)*4=").display(), "20");
        assert_eq!(feed("2*(3+4)=").display(), "14");
        assert_eq!(feed("((2+3)*4)+5=").display(), "25");
        assert_eq!(feed("6*4+12/4-4*5=").display(), "7");
        assert_eq!(feed("8/4/2=").display(), "1");
        assert_eq!(feed("8-3-2=").display(), "3");
        assert_eq!(feed("2^3^2=").display(), "512");
        assert_eq!(feed("2^10=").display(), "1024");
        assert_eq!(feed("2(3+4)=").display(), "14");
    }

    #[test]
    fn repeat_replace_percent_and_factorial() {
        let mut c = feed("2+3=");
        assert_eq!(c.display(), "5");
        c.equals();
        assert_eq!(c.display(), "8");
        assert_eq!(feed("5+=").display(), "10");
        assert_eq!(feed("2+*3=").display(), "6");
        assert_eq!(feed("100+10%").display(), "110");
        assert_eq!(feed("5!").display(), "120");
        assert_eq!(feed("0!").display(), "1");
        assert!(feed("1.5!").has_error());
        assert_eq!(feed("0-9=").display(), "-9");
    }

    #[test]
    fn powers_roots_logs_and_dms() {
        let mut c = calc();
        c.digit(2);
        c.fun(SciFn::Square);
        assert_eq!(c.display(), "4");
        let mut c = calc();
        c.digit(2);
        c.fun(SciFn::Cube);
        assert_eq!(c.display(), "8");
        let mut c = calc();
        c.digit(9);
        c.toggle_inv();
        c.fun(SciFn::Square);
        assert_eq!(c.display(), "3");
        assert_eq!(feed("8").fun_yroot_3(), "2");
        let mut c = calc();
        c.digit(1);
        c.fun(SciFn::Ln);
        assert_eq!(c.display(), "0");
        let mut c = calc();
        c.digit(1);
        c.digit(0);
        c.digit(0);
        c.digit(0);
        c.fun(SciFn::Log);
        assert_eq!(c.display(), "3");
        let mut c = calc();
        c.digit(3);
        c.fun(SciFn::TenPow);
        assert_eq!(c.display(), "1000");
        let mut c = calc();
        for ch in "22.5".chars() {
            if ch == '.' {
                c.dot();
            } else {
                c.digit(ch.to_digit(10).unwrap() as u8);
            }
        }
        c.fun(SciFn::Dms);
        assert_eq!(c.display(), "22.3000");
        c.toggle_inv();
        c.fun(SciFn::Dms);
        assert_eq!(c.display(), "22.5");
        let mut c = calc();
        c.negate();
        for ch in ['3', '.'] {
            if ch == '.' {
                c.dot();
            } else {
                c.digit(3);
            }
        }
        c.digit(9);
        c.fun(SciFn::Int);
        assert_eq!(c.display(), "-3");
    }

    #[test]
    fn trig_modes_and_inv() {
        let mut c = calc();
        c.digit(3);
        c.digit(0);
        c.fun(SciFn::Sin);
        assert_eq!(c.display(), "0.5");
        let mut c = calc();
        c.digit(9);
        c.digit(0);
        c.fun(SciFn::Cos);
        assert_eq!(c.display(), "0");
        let mut c = calc();
        c.digit(4);
        c.digit(5);
        c.fun(SciFn::Tan);
        assert_eq!(c.display(), "1");
        let mut c = calc();
        c.digit(9);
        c.digit(0);
        c.fun(SciFn::Tan);
        assert!(c.has_error());
        let mut c = calc();
        c.set_angle(AngleMode::Radians);
        c.fun(SciFn::Pi);
        c.fun(SciFn::Sin);
        assert_eq!(c.display(), "0");
        let mut c = calc();
        c.set_angle(AngleMode::Grads);
        c.digit(1);
        c.digit(0);
        c.digit(0);
        c.fun(SciFn::Sin);
        assert_eq!(c.display(), "1");
        let mut c = calc();
        c.digit(0);
        c.dot();
        c.digit(5);
        c.toggle_inv();
        c.fun(SciFn::Sin);
        assert_eq!(c.display(), "30");
        let mut c = calc();
        c.toggle_hyp();
        c.digit(0);
        c.fun(SciFn::Sin);
        assert_eq!(c.display(), "0");
    }

    #[test]
    fn mod_exp_and_divide_by_zero() {
        let mut c = calc();
        c.digit(1);
        c.digit(0);
        c.fun(SciFn::Mod);
        c.digit(3);
        c.equals();
        assert_eq!(c.display(), "1");
        let mut c = calc();
        c.digit(1);
        c.dot();
        c.digit(5);
        c.fun(SciFn::Exp);
        c.digit(2);
        c.equals();
        assert_eq!(c.display(), "150");
        let mut c = feed("1/0=");
        assert_eq!(c.display(), "Cannot divide by zero");
        c.clear();
        assert_eq!(c.display(), "0");
        assert_eq!(feed("2+10").display_after_mod_3(), "3");
    }

    impl ScientificCalc {
        fn fun_yroot_3(&mut self) -> String {
            self.fun(SciFn::YRoot);
            self.digit(3);
            self.equals();
            self.display()
        }

        fn display_after_mod_3(mut self) -> String {
            self.fun(SciFn::Mod);
            self.digit(3);
            self.equals();
            self.display()
        }
    }
}
