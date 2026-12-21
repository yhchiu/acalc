//! Programmer mode: two's-complement integers inside a fixed word size.
//!
//! Decimal shows the signed value. Hex, octal, and binary show the bit
//! pattern. Right shift fills with zeros. Not, shifts, and rotates stay
//! inside the word. Precedence follows C: `* / Mod`, then `+ -`, then
//! shifts and rotates, then And, Xor, and Or.

use super::error::CalcError;
use super::num::CalcNum;
use super::standard::Step;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordSize {
    Byte,
    Word,
    Dword,
    Qword,
}

impl WordSize {
    pub fn bits(self) -> u32 {
        match self {
            Self::Byte => 8,
            Self::Word => 16,
            Self::Dword => 32,
            Self::Qword => 64,
        }
    }

    pub fn mask(self) -> u64 {
        match self.bits() {
            64 => u64::MAX,
            n => (1u64 << n) - 1,
        }
    }

    /// Largest positive signed value that fits in the word.
    pub fn signed_max(self) -> u64 {
        match self.bits() {
            64 => i64::MAX as u64,
            n => (1u64 << (n - 1)) - 1,
        }
    }

    /// Magnitude of the most negative signed value (`128` for a byte).
    pub fn signed_min_mag(self) -> u64 {
        1u64 << (self.bits() - 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntBase {
    Bin,
    Oct,
    Dec,
    Hex,
}

impl IntBase {
    pub fn radix(self) -> u32 {
        match self {
            Self::Bin => 2,
            Self::Oct => 8,
            Self::Dec => 10,
            Self::Hex => 16,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    And,
    Or,
    Xor,
    Lsh,
    Rsh,
    Rol,
    Ror,
}

impl BitOp {
    fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Mod => "Mod",
            Self::And => "And",
            Self::Or => "Or",
            Self::Xor => "Xor",
            Self::Lsh => "Lsh",
            Self::Rsh => "Rsh",
            Self::Rol => "RoL",
            Self::Ror => "RoR",
        }
    }

    fn prec(self) -> u8 {
        match self {
            Self::Mul | Self::Div | Self::Mod => 6,
            Self::Add | Self::Sub => 5,
            Self::Lsh | Self::Rsh | Self::Rol | Self::Ror => 4,
            Self::And => 3,
            Self::Xor => 2,
            Self::Or => 1,
        }
    }

    fn apply(self, left: u64, right: u64, word: WordSize) -> Result<u64, CalcError> {
        let mask = word.mask();
        let width = word.bits();
        let left = left & mask;
        let right = right & mask;
        let bits = match self {
            Self::Add => left.wrapping_add(right),
            Self::Sub => left.wrapping_sub(right),
            Self::Mul => left.wrapping_mul(right),
            Self::Div => {
                let l = to_signed(left, word);
                let r = to_signed(right, word);
                if r == 0 {
                    return Err(CalcError::DivideByZero);
                }
                let q = l.checked_div(r).ok_or(CalcError::Overflow)?;
                return Ok(from_signed(q, word));
            }
            Self::Mod => {
                let l = to_signed(left, word);
                let r = to_signed(right, word);
                if r == 0 {
                    return Err(CalcError::DivideByZero);
                }
                let m = l.checked_rem(r).ok_or(CalcError::Overflow)?;
                return Ok(from_signed(m, word));
            }
            Self::And => left & right,
            Self::Or => left | right,
            Self::Xor => left ^ right,
            Self::Lsh | Self::Rsh => {
                if right >= u64::from(width) {
                    0
                } else if self == Self::Lsh {
                    left << (right as u32)
                } else {
                    left >> (right as u32)
                }
            }
            Self::Rol => rotate_left(left, right % u64::from(width), width),
            Self::Ror => rotate_right(left, right % u64::from(width), width),
        };
        Ok(bits & mask)
    }
}

#[derive(Clone, Debug)]
enum Tok {
    Val(u64),
    Op(BitOp),
    Open,
    Close,
}

#[derive(Clone, Debug)]
struct Entry {
    digits: String,
    neg: bool,
}

#[derive(Clone, Debug)]
enum Current {
    Typing(Entry),
    Ready(u64),
}

#[derive(Clone, Debug)]
pub struct ProgrammerCalc {
    toks: Vec<Tok>,
    current: Option<Current>,
    shown: u64,
    fresh: bool,
    word: WordSize,
    base: IntBase,
    memory: CalcNum,
    error: Option<CalcError>,
    frozen: Option<String>,
    last_op: Option<(BitOp, u64)>,
    grouping: bool,
}

impl Default for ProgrammerCalc {
    fn default() -> Self {
        Self::new()
    }
}

impl ProgrammerCalc {
    pub fn new() -> Self {
        Self {
            toks: Vec::new(),
            current: None,
            shown: 0,
            fresh: true,
            word: WordSize::Qword,
            base: IntBase::Dec,
            memory: CalcNum::zero(),
            error: None,
            frozen: None,
            last_op: None,
            grouping: false,
        }
    }

    pub fn word_size(&self) -> WordSize {
        self.word
    }

    pub fn base(&self) -> IntBase {
        self.base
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

    pub fn bits(&self) -> u64 {
        self.value_now() & self.word.mask()
    }

    pub fn bit_enabled(&self, index: u32) -> bool {
        index < self.word.bits()
    }

    pub fn bit(&self, index: u32) -> bool {
        self.bit_enabled(index) && (self.bits() & (1u64 << index)) != 0
    }

    pub fn digit_enabled(&self, digit: u8) -> bool {
        u32::from(digit) < self.base.radix()
    }

    /// Decimal shows the signed value. Other bases show the bit pattern.
    pub fn display(&self) -> String {
        self.display_result().unwrap_or_else(|e| e.to_string())
    }

    pub fn display_result(&self) -> Result<String, CalcError> {
        if let Some(err) = self.error {
            return Err(err);
        }
        if let Some(Current::Typing(entry)) = &self.current {
            return Ok(format_entry(entry, self.base, self.grouping));
        }
        Ok(format_bits(
            self.bits(),
            self.base,
            self.word,
            self.grouping,
        ))
    }

    pub fn expression(&self) -> String {
        if let Some(frozen) = &self.frozen {
            return frozen.clone();
        }
        render(
            &self.toks,
            self.current.as_ref(),
            self.base,
            self.word,
            self.grouping,
        )
    }

    pub fn set_word_size(&mut self, word: WordSize) {
        if self.error.is_some() {
            return;
        }
        self.commit_typing();
        self.word = word;
        let masked = self.bits() & word.mask();
        self.force_ready(masked);
    }

    pub fn set_base(&mut self, base: IntBase) {
        if self.error.is_some() {
            return;
        }
        self.commit_typing();
        self.base = base;
    }

    pub fn digit(&mut self, digit: u8) {
        if self.error.is_some() || !self.digit_enabled(digit) {
            return;
        }
        if self.fresh {
            self.begin_fresh();
        }
        let ch = char::from_digit(u32::from(digit), 16)
            .unwrap()
            .to_ascii_uppercase();
        match self.current.take() {
            Some(Current::Typing(mut entry)) => {
                let mut next = entry.digits.clone();
                if next == "0" {
                    if digit != 0 {
                        next.clear();
                        next.push(ch);
                    }
                } else {
                    next.push(ch);
                }
                if !entry_fits(&next, entry.neg, self.base, self.word) {
                    self.current = Some(Current::Typing(entry));
                    return;
                }
                entry.digits = next;
                self.current = Some(Current::Typing(entry));
            }
            _ => {
                let text = if digit == 0 {
                    "0".to_string()
                } else {
                    ch.to_string()
                };
                self.current = Some(Current::Typing(Entry {
                    digits: text,
                    neg: false,
                }));
            }
        }
    }

    pub fn toggle_bit(&mut self, index: u32) {
        if self.error.is_some() || !self.bit_enabled(index) {
            return;
        }
        if self.fresh {
            self.begin_fresh();
        }
        let mut bits = self.value_now() & self.word.mask();
        bits ^= 1u64 << index;
        self.current = Some(Current::Ready(bits));
        self.shown = bits;
        self.frozen = None;
    }

    pub fn equals(&mut self) -> Option<Step> {
        if self.error.is_some() {
            return None;
        }
        if self.fresh {
            if let Some((op, rhs)) = self.last_op {
                let left = self.bits();
                return self.complete_repeat(op, left, rhs);
            }
        }
        if self.current.is_none() {
            if let Some(Tok::Op(op)) = self.toks.last().cloned() {
                if let Some(left) = last_value(&self.toks) {
                    self.toks.push(Tok::Val(left));
                    self.last_op = Some((op, left));
                }
            }
        } else if let Some(cur) = self.current.take() {
            match resolve(cur, self.base, self.word) {
                Ok(bits) => {
                    if let Some(op) = trailing_op(&self.toks) {
                        self.last_op = Some((op, bits));
                    }
                    self.toks.push(Tok::Val(bits));
                    self.shown = bits;
                }
                Err(e) => {
                    self.fail(e);
                    return None;
                }
            }
        }
        if self.toks.is_empty() {
            let bits = self.shown;
            self.fresh = true;
            self.frozen = Some(format!(
                "{} =",
                format_bits(bits, self.base, self.word, self.grouping)
            ));
            return Some(self.step(bits));
        }
        let expr = render(&self.toks, None, self.base, self.word, self.grouping);
        match eval(&self.toks, self.word) {
            Ok(bits) => {
                let bits = bits & self.word.mask();
                self.shown = bits;
                self.current = Some(Current::Ready(bits));
                self.toks.clear();
                self.fresh = true;
                self.frozen = Some(format!("{expr}="));
                Some(self.step(bits))
            }
            Err(e) => {
                self.fail(e);
                None
            }
        }
    }

    pub fn bit_not(&mut self) -> Option<Step> {
        if self.error.is_some() {
            return None;
        }
        let bits = self.value_now() & self.word.mask();
        let result = (!bits) & self.word.mask();
        if self.fresh {
            self.toks.clear();
            self.frozen = None;
            self.fresh = false;
        }
        self.current = None;
        let arg = format_bits(bits, self.base, self.word, false);
        self.current = Some(Current::Ready(result));
        self.shown = result;
        if self.toks.is_empty() {
            self.fresh = true;
            self.last_op = None;
            self.frozen = Some(format!("Not({arg}) ="));
            Some(self.step(result))
        } else {
            self.fresh = false;
            self.frozen = None;
            // Keep the function visible by storing it as the open value only.
            // The numeric display is the result; the expression shows Not(...).
            self.frozen = None;
            None
        }
    }

    pub fn op(&mut self, op: BitOp) {
        if self.error.is_some() {
            return;
        }
        if self.fresh {
            self.fresh = false;
            self.frozen = None;
            self.toks.clear();
            self.last_op = None;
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
        if !matches!(self.toks.last(), Some(Tok::Val(_))) {
            self.toks.push(Tok::Val(0));
        }
        self.toks.push(Tok::Op(op));
    }

    pub fn open_paren(&mut self) {
        if self.error.is_some() {
            return;
        }
        if self.fresh {
            self.begin_fresh();
            self.toks.push(Tok::Open);
            return;
        }
        if self.current.is_some() {
            if let Err(e) = self.commit_current() {
                self.fail(e);
                return;
            }
            self.toks.push(Tok::Op(BitOp::Mul));
        }
        self.toks.push(Tok::Open);
        self.frozen = None;
    }

    pub fn close_paren(&mut self) {
        if self.error.is_some() {
            return;
        }
        if self.current.is_none() {
            self.fail(CalcError::InvalidInput);
            return;
        }
        if let Err(e) = self.commit_current() {
            self.fail(e);
            return;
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
            return;
        };
        let inside = self.toks[open_at + 1..self.toks.len() - 1].to_vec();
        if inside.is_empty() {
            self.fail(CalcError::InvalidInput);
            return;
        }
        match eval(&inside, self.word) {
            Ok(bits) => {
                self.toks.truncate(open_at);
                let bits = bits & self.word.mask();
                self.current = Some(Current::Ready(bits));
                self.shown = bits;
                self.fresh = false;
                self.frozen = None;
            }
            Err(e) => self.fail(e),
        }
    }

    pub fn negate(&mut self) {
        if self.error.is_some() {
            return;
        }
        if self.fresh {
            self.fresh = false;
            self.frozen = None;
            self.toks.clear();
            self.last_op = None;
        }
        match self.current.as_mut() {
            Some(Current::Typing(entry)) if self.base == IntBase::Dec => {
                entry.neg = !entry.neg;
                if !entry_fits(&entry.digits, entry.neg, self.base, self.word) {
                    entry.neg = !entry.neg;
                }
            }
            _ => {
                let bits = self.value_now() & self.word.mask();
                let neg = bits.wrapping_neg() & self.word.mask();
                self.current = Some(Current::Ready(neg));
                self.shown = neg;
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
        entry.digits.pop();
        if entry.digits.is_empty() {
            entry.digits = "0".to_string();
            entry.neg = false;
        }
    }

    pub fn clear_entry(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.current = None;
        self.shown = 0;
        if self.toks.is_empty() {
            self.fresh = true;
            self.frozen = None;
            self.last_op = None;
        }
    }

    pub fn clear(&mut self) {
        let memory = self.memory.clone();
        let grouping = self.grouping;
        let word = self.word;
        let base = self.base;
        *self = Self::new();
        self.memory = memory;
        self.grouping = grouping;
        self.word = word;
        self.base = base;
    }

    pub fn reset_calculation(&mut self) {
        self.clear();
    }

    pub fn memory_clear(&mut self) {
        self.memory = CalcNum::zero();
    }

    pub fn memory_store(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.memory = CalcNum::from_i64(to_signed(self.bits(), self.word));
    }

    pub fn memory_recall(&mut self) {
        if self.error.is_some() {
            return;
        }
        if self.fresh {
            self.begin_fresh();
        }
        let bits = (self.memory.low_u64_bits()) & self.word.mask();
        self.current = Some(Current::Ready(bits));
        self.shown = bits;
        self.frozen = None;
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
        let bits = parse_paste(text, self.base, self.word)?;
        if self.fresh {
            self.begin_fresh();
        }
        self.current = Some(Current::Ready(bits));
        self.shown = bits;
        self.frozen = None;
        Ok(())
    }

    fn memory_merge(&mut self, add: bool) {
        if self.error.is_some() {
            return;
        }
        let cur = CalcNum::from_i64(to_signed(self.bits(), self.word));
        let result = if add {
            self.memory.add(&cur)
        } else {
            self.memory.sub(&cur)
        };
        match result {
            Ok(v) => self.memory = v,
            Err(e) => self.fail(e),
        }
    }

    fn begin_fresh(&mut self) {
        self.toks.clear();
        self.current = None;
        self.frozen = None;
        self.last_op = None;
        self.fresh = false;
    }

    fn force_ready(&mut self, bits: u64) {
        let bits = bits & self.word.mask();
        if self.fresh {
            self.shown = bits;
            self.current = Some(Current::Ready(bits));
            return;
        }
        self.current = Some(Current::Ready(bits));
        self.shown = bits;
    }

    fn commit_typing(&mut self) {
        if let Some(Current::Typing(entry)) = self.current.take() {
            if let Ok(bits) = bits_of_entry(&entry, self.base, self.word) {
                self.current = Some(Current::Ready(bits));
                self.shown = bits;
            }
        }
    }

    fn commit_current(&mut self) -> Result<(), CalcError> {
        let Some(cur) = self.current.take() else {
            return Ok(());
        };
        let bits = resolve(cur, self.base, self.word)?;
        self.shown = bits;
        self.toks.push(Tok::Val(bits));
        Ok(())
    }

    fn complete_repeat(&mut self, op: BitOp, left: u64, rhs: u64) -> Option<Step> {
        match op.apply(left, rhs, self.word) {
            Ok(bits) => {
                let bits = bits & self.word.mask();
                self.shown = bits;
                self.current = Some(Current::Ready(bits));
                self.toks.clear();
                self.fresh = true;
                self.frozen = Some(format!(
                    "{} {} {} =",
                    format_bits(left, self.base, self.word, false),
                    op.symbol(),
                    format_bits(rhs, self.base, self.word, false)
                ));
                Some(self.step(bits))
            }
            Err(e) => {
                self.fail(e);
                None
            }
        }
    }

    fn value_now(&self) -> u64 {
        if let Some(cur) = &self.current {
            if let Ok(bits) = resolve(cur.clone(), self.base, self.word) {
                return bits;
            }
        }
        if let Some(v) = last_value(&self.toks) {
            return v;
        }
        self.shown
    }

    fn step(&self, bits: u64) -> Step {
        Step {
            expression: self.expression(),
            result_text: format_bits(bits, self.base, self.word, self.grouping),
            value: CalcNum::from_i64(to_signed(bits, self.word)),
        }
    }

    fn fail(&mut self, err: CalcError) {
        self.error = Some(err);
        self.current = None;
        self.toks.clear();
        self.fresh = false;
        self.frozen = None;
    }
}

fn to_signed(bits: u64, word: WordSize) -> i64 {
    let bits = bits & word.mask();
    if word.bits() == 64 {
        return bits as i64;
    }
    let sign = 1u64 << (word.bits() - 1);
    if bits & sign != 0 {
        (bits | !word.mask()) as i64
    } else {
        bits as i64
    }
}

fn from_signed(value: i64, word: WordSize) -> u64 {
    (value as u64) & word.mask()
}

fn rotate_left(bits: u64, n: u64, width: u32) -> u64 {
    if width == 64 {
        return bits.rotate_left(n as u32);
    }
    let n = (n as u32) % width;
    let mask = (1u64 << width) - 1;
    let bits = bits & mask;
    if n == 0 {
        return bits;
    }
    ((bits << n) | (bits >> (width - n))) & mask
}

fn rotate_right(bits: u64, n: u64, width: u32) -> u64 {
    if width == 64 {
        return bits.rotate_right(n as u32);
    }
    let n = (n as u32) % width;
    let mask = (1u64 << width) - 1;
    let bits = bits & mask;
    if n == 0 {
        return bits;
    }
    ((bits >> n) | (bits << (width - n))) & mask
}

fn entry_fits(digits: &str, neg: bool, base: IntBase, word: WordSize) -> bool {
    let Ok(mag) = parse_mag(digits, base) else {
        return false;
    };
    match base {
        IntBase::Dec => {
            if neg {
                mag <= word.signed_min_mag()
            } else {
                mag <= word.signed_max()
            }
        }
        _ => !neg && mag <= word.mask(),
    }
}

fn parse_mag(digits: &str, base: IntBase) -> Result<u64, CalcError> {
    if digits.is_empty() {
        return Ok(0);
    }
    let mut value: u128 = 0;
    let radix = u128::from(base.radix());
    for ch in digits.chars() {
        let dig = ch.to_digit(base.radix()).ok_or(CalcError::InvalidInput)?;
        value = value
            .checked_mul(radix)
            .and_then(|v| v.checked_add(u128::from(dig)))
            .ok_or(CalcError::Overflow)?;
        if value > u128::from(u64::MAX) {
            return Err(CalcError::Overflow);
        }
    }
    Ok(value as u64)
}

fn bits_of_entry(entry: &Entry, base: IntBase, word: WordSize) -> Result<u64, CalcError> {
    let mag = parse_mag(&entry.digits, base)?;
    if !entry_fits(&entry.digits, entry.neg, base, word) {
        return Err(CalcError::Overflow);
    }
    if base == IntBase::Dec && entry.neg {
        if mag == word.signed_min_mag() {
            return Ok(word.signed_min_mag() & word.mask());
        }
        return Ok(from_signed(-(mag as i64), word));
    }
    Ok(mag & word.mask())
}

fn resolve(current: Current, base: IntBase, word: WordSize) -> Result<u64, CalcError> {
    match current {
        Current::Ready(bits) => Ok(bits & word.mask()),
        Current::Typing(entry) => bits_of_entry(&entry, base, word),
    }
}

fn format_bits(bits: u64, base: IntBase, word: WordSize, grouping: bool) -> String {
    let bits = bits & word.mask();
    match base {
        IntBase::Dec => {
            let text = to_signed(bits, word).to_string();
            if grouping {
                group_signed(&text)
            } else {
                text
            }
        }
        IntBase::Hex => format!("{bits:X}"),
        IntBase::Oct => format!("{bits:o}"),
        IntBase::Bin => format!("{bits:b}"),
    }
}

fn format_entry(entry: &Entry, base: IntBase, grouping: bool) -> String {
    let body = if grouping && base == IntBase::Dec {
        group_signed(&entry.digits)
    } else {
        entry.digits.clone()
    };
    if entry.neg && base == IntBase::Dec {
        format!("-{body}")
    } else {
        body
    }
}

fn group_signed(text: &str) -> String {
    let (sign, digits) = if let Some(rest) = text.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", text)
    };
    if digits.is_empty() {
        return format!("{sign}0");
    }
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let grouped: String = out.chars().rev().collect();
    format!("{sign}{grouped}")
}

fn render(
    toks: &[Tok],
    current: Option<&Current>,
    base: IntBase,
    word: WordSize,
    grouping: bool,
) -> String {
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
            Tok::Val(bits) => s.push_str(&format_bits(*bits, base, word, grouping)),
        }
    }
    if let Some(cur) = current {
        let text = match cur {
            Current::Typing(entry) => format_entry(entry, base, grouping),
            Current::Ready(bits) => format_bits(*bits, base, word, grouping),
        };
        if !s.is_empty() && !s.ends_with('(') && !s.ends_with(' ') {
            s.push(' ');
        }
        s.push_str(&text);
    }
    s
}

fn last_value(toks: &[Tok]) -> Option<u64> {
    toks.iter().rev().find_map(|t| match t {
        Tok::Val(v) => Some(*v),
        _ => None,
    })
}

fn trailing_op(toks: &[Tok]) -> Option<BitOp> {
    match toks.last() {
        Some(Tok::Op(op)) => Some(*op),
        _ => None,
    }
}

fn eval(toks: &[Tok], word: WordSize) -> Result<u64, CalcError> {
    #[derive(Clone, Copy)]
    enum Marker {
        Op(BitOp),
        Paren,
    }
    enum Item {
        Num(u64),
        Op(BitOp),
    }
    let mut out = Vec::new();
    let mut ops = Vec::new();
    for tok in toks {
        match tok {
            Tok::Val(n) => out.push(Item::Num(*n)),
            Tok::Op(op) => {
                while let Some(Marker::Op(top)) = ops.last().copied() {
                    if top.prec() >= op.prec() {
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
    let mut stack = Vec::new();
    for item in out {
        match item {
            Item::Num(n) => stack.push(n),
            Item::Op(op) => {
                let right = stack.pop().ok_or(CalcError::InvalidInput)?;
                let left = stack.pop().ok_or(CalcError::InvalidInput)?;
                stack.push(op.apply(left, right, word)?);
            }
        }
    }
    if stack.len() != 1 {
        return Err(CalcError::InvalidInput);
    }
    Ok(stack.pop().unwrap())
}

fn parse_paste(text: &str, base: IntBase, word: WordSize) -> Result<u64, CalcError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(CalcError::InvalidInput);
    }
    if base == IntBase::Dec {
        if let Ok(n) = CalcNum::parse(text) {
            return Ok(n.low_u64_bits() & word.mask());
        }
    }
    let (neg, digits) = if let Some(rest) = text.strip_prefix('-') {
        (true, rest)
    } else {
        (false, text)
    };
    if !entry_fits(digits, neg, base, word) {
        return Err(CalcError::Overflow);
    }
    bits_of_entry(
        &Entry {
            digits: digits.to_string(),
            neg,
        },
        base,
        word,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(script: &str) -> ProgrammerCalc {
        let mut c = ProgrammerCalc::new();
        apply(&mut c, script);
        c
    }

    fn apply(c: &mut ProgrammerCalc, script: &str) {
        for ch in script.chars() {
            match ch {
                '0'..='9' | 'A'..='F' | 'a'..='f' => {
                    c.digit(ch.to_digit(16).unwrap() as u8);
                }
                '+' => c.op(BitOp::Add),
                '-' => c.op(BitOp::Sub),
                '*' => c.op(BitOp::Mul),
                '/' => c.op(BitOp::Div),
                '%' => c.op(BitOp::Mod),
                '&' => c.op(BitOp::And),
                '|' => c.op(BitOp::Or),
                '^' => c.op(BitOp::Xor),
                '<' => c.op(BitOp::Lsh),
                '>' => c.op(BitOp::Rsh),
                '(' => c.open_paren(),
                ')' => c.close_paren(),
                '=' => {
                    c.equals();
                }
                '~' => {
                    c.bit_not();
                }
                'n' => c.negate(),
                ' ' => {}
                _ => panic!("bad char {ch}"),
            }
        }
    }

    #[test]
    fn precedence_repeat_and_parentheses() {
        assert_eq!(feed("5+3=").display(), "8");
        let mut c = feed("5+3=");
        c.equals();
        assert_eq!(c.display(), "11");
        assert_eq!(feed("2+3*4=").display(), "14");
        assert_eq!(feed("(2+3)*4=").display(), "20");
        assert_eq!(feed("8+3<1=").display(), "22");
        assert_eq!(feed("1|2&4=").display(), "1");
        assert_eq!(feed("1^2|4=").display(), "7");
        assert_eq!(feed("2+*3=").display(), "6");
        assert_eq!(feed("5+=").display(), "10");
    }

    #[test]
    fn word_size_bases_and_bitwise() {
        let mut c = ProgrammerCalc::new();
        c.set_word_size(WordSize::Byte);
        c.digit(1);
        c.negate();
        assert_eq!(c.display(), "-1");
        c.set_base(IntBase::Hex);
        assert_eq!(c.display(), "FF");
        c.set_base(IntBase::Bin);
        assert_eq!(c.display(), "11111111");
        c.set_base(IntBase::Oct);
        assert_eq!(c.display(), "377");

        let mut c = ProgrammerCalc::new();
        c.set_base(IntBase::Hex);
        c.digit(1);
        c.digit(0xF);
        c.digit(0xF);
        c.set_word_size(WordSize::Byte);
        assert_eq!(c.bits(), 0xFF);
        c.set_base(IntBase::Dec);
        assert_eq!(c.display(), "-1");

        let mut c = ProgrammerCalc::new();
        c.set_word_size(WordSize::Byte);
        c.set_base(IntBase::Hex);
        apply(&mut c, "80");
        c.set_base(IntBase::Dec);
        assert_eq!(c.display(), "-128");
        c.op(BitOp::Rsh);
        c.digit(1);
        c.equals();
        assert_eq!(c.display(), "64");

        let mut c = ProgrammerCalc::new();
        c.set_word_size(WordSize::Byte);
        c.set_base(IntBase::Hex);
        apply(&mut c, "81");
        c.op(BitOp::Rol);
        c.digit(1);
        c.equals();
        assert_eq!(c.display(), "3");

        let mut c = ProgrammerCalc::new();
        c.set_word_size(WordSize::Byte);
        c.digit(1);
        c.op(BitOp::Ror);
        c.digit(1);
        c.equals();
        assert_eq!(c.bits(), 0x80);
        assert_eq!(c.display(), "-128");

        let mut c = ProgrammerCalc::new();
        c.set_word_size(WordSize::Byte);
        c.bit_not();
        assert_eq!(c.display(), "-1");
        c.set_base(IntBase::Hex);
        assert_eq!(c.display(), "FF");
    }

    #[test]
    fn shifts_mod_digits_and_bits() {
        let mut c = ProgrammerCalc::new();
        c.set_word_size(WordSize::Byte);
        c.digit(1);
        c.op(BitOp::Lsh);
        c.digit(3);
        c.equals();
        assert_eq!(c.display(), "8");
        let mut c = ProgrammerCalc::new();
        c.set_word_size(WordSize::Byte);
        c.digit(1);
        c.op(BitOp::Lsh);
        c.digit(8);
        c.equals();
        assert_eq!(c.display(), "0");

        assert_eq!(feed("10n%3=").display(), "-1");
        assert_eq!(feed("10n/3=").display(), "-3");
        assert_eq!(feed("1/0=").display(), "Cannot divide by zero");

        let mut c = ProgrammerCalc::new();
        c.set_base(IntBase::Oct);
        assert!(!c.digit_enabled(8));
        c.digit(8);
        assert_eq!(c.display(), "0");
        c.set_base(IntBase::Bin);
        c.digit(2);
        assert_eq!(c.display(), "0");
        c.set_base(IntBase::Hex);
        c.digit(0xA);
        assert_eq!(c.display(), "A");
        c.set_base(IntBase::Dec);
        assert_eq!(c.display(), "10");

        let mut c = ProgrammerCalc::new();
        c.set_word_size(WordSize::Byte);
        c.digit(1);
        c.digit(1);
        c.digit(2);
        assert_eq!(c.display(), "112");
        c.digit(8);
        assert_eq!(c.display(), "112");

        let mut c = ProgrammerCalc::new();
        c.toggle_bit(0);
        assert!(c.bit(0));
        assert_eq!(c.display(), "1");
        c.set_word_size(WordSize::Byte);
        c.clear();
        c.toggle_bit(7);
        assert_eq!(c.display(), "-128");
        assert!(!c.bit_enabled(8));

        let mut c = ProgrammerCalc::new();
        c.set_grouping(true);
        apply(&mut c, "1000=");
        assert_eq!(c.display(), "1,000");

        let mut c = ProgrammerCalc::new();
        c.digit(1);
        c.digit(0);
        c.negate();
        c.digit(2);
        assert_eq!(c.display(), "-102");
    }
}
