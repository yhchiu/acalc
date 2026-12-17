//! Exact rational numbers for calculator arithmetic.
//!
//! Basic operations stay as reduced fractions, so `0.1 + 0.2` is `0.3` and
//! `(1/3) * 3` is `1`. Irrational results are rounded to 40 significant digits.

use std::str::FromStr;

use bigdecimal::{BigDecimal, Context, RoundingMode};
use num_bigint::{BigInt, Sign};
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use super::error::CalcError;

const STORE_SIG: u32 = 40;
const ROUND_IF_DIGITS_ABOVE: usize = 48;
const EXP_LIMIT: i64 = 9999;

/// A calculator number. Equality is mathematical, not textual.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalcNum {
    v: BigRational,
}

/// Degrees-minutes-seconds encoded the way classic Calculator shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DmsValue {
    pub number: CalcNum,
    /// Fixed text such as `22.3000` (degrees, minutes, seconds).
    pub text: String,
}

impl CalcNum {
    pub fn zero() -> Self {
        Self {
            v: BigRational::zero(),
        }
    }

    pub fn one() -> Self {
        Self {
            v: BigRational::one(),
        }
    }

    pub fn from_i64(v: i64) -> Self {
        Self {
            v: BigRational::from_integer(BigInt::from(v)),
        }
    }

    pub fn from_ratio_i64(numer: i64, denom: i64) -> Result<Self, CalcError> {
        if denom == 0 {
            return Err(CalcError::DivideByZero);
        }
        finish(BigRational::new(BigInt::from(numer), BigInt::from(denom)))
    }

    /// Parse a decimal literal. Commas and spaces are ignored.
    /// Accepts plain decimals and scientific form (`1.5e-3`).
    pub fn parse(input: &str) -> Result<Self, CalcError> {
        let s: String = input
            .trim()
            .chars()
            .filter(|c| *c != ',' && *c != ' ' && *c != '_')
            .collect();
        if s.is_empty() {
            return Err(CalcError::InvalidInput);
        }
        parse_decimal(&s)
    }

    pub fn is_zero(&self) -> bool {
        self.v.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.v.is_negative()
    }

    pub fn is_integer(&self) -> bool {
        self.v.is_integer()
    }

    pub fn is_one(&self) -> bool {
        self.v.is_one()
    }

    pub fn abs(&self) -> Self {
        Self { v: self.v.abs() }
    }

    pub fn neg(&self) -> Self {
        if self.is_zero() {
            Self::zero()
        } else {
            Self { v: -self.v.clone() }
        }
    }

    pub fn add(&self, other: &Self) -> Result<Self, CalcError> {
        finish(&self.v + &other.v)
    }

    pub fn sub(&self, other: &Self) -> Result<Self, CalcError> {
        finish(&self.v - &other.v)
    }

    pub fn mul(&self, other: &Self) -> Result<Self, CalcError> {
        finish(&self.v * &other.v)
    }

    pub fn div(&self, other: &Self) -> Result<Self, CalcError> {
        if other.is_zero() {
            return Err(CalcError::DivideByZero);
        }
        finish(&self.v / &other.v)
    }

    pub fn recip(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Err(CalcError::DivideByZero);
        }
        finish(self.v.clone().recip())
    }

    /// Drop the fractional part, toward zero.
    pub fn trunc(&self) -> Self {
        Self { v: self.v.trunc() }
    }

    /// Remainder with the sign of the dividend. `b == 0` is an error.
    pub fn modulo(&self, other: &Self) -> Result<Self, CalcError> {
        if other.is_zero() {
            return Err(CalcError::DivideByZero);
        }
        let q = (&self.v / &other.v).trunc();
        finish(&self.v - &other.v * q)
    }

    /// Exact integer, or `None` when there is a fraction or it does not fit.
    pub fn to_i64(&self) -> Option<i64> {
        if !self.is_integer() {
            return None;
        }
        self.v.to_integer().to_i64()
    }

    /// Integer part toward zero, or `None` if that integer does not fit in `i64`.
    pub fn to_i64_trunc(&self) -> Option<i64> {
        self.v.to_integer().to_i64()
    }

    /// Low 64 bits of the integer part, as two's complement.
    pub fn low_u64_bits(&self) -> u64 {
        let (sign, digits) = self.v.to_integer().to_u64_digits();
        let mag = digits.first().copied().unwrap_or(0);
        match sign {
            Sign::Minus => mag.wrapping_neg(),
            _ => mag,
        }
    }

    pub fn factorial(&self) -> Result<Self, CalcError> {
        if self.is_negative() || !self.is_integer() {
            return Err(CalcError::InvalidInput);
        }
        let n = self.to_i64().ok_or(CalcError::Overflow)?;
        if n > 2000 {
            return Err(CalcError::Overflow);
        }
        let mut acc = BigRational::one();
        for i in 2..=n {
            acc *= BigInt::from(i);
        }
        finish(acc)
    }

    pub fn sqrt(&self) -> Result<Self, CalcError> {
        if self.is_negative() {
            return Err(CalcError::InvalidInput);
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        if let Some(exact) = perfect_root(&self.v, 2) {
            return finish(exact);
        }
        let bd = self.to_bigdecimal(50);
        let ctx = math_ctx(50);
        let root = bd.sqrt_with_context(&ctx).ok_or(CalcError::InvalidInput)?;
        from_rounded_decimal(root)
    }

    pub fn cbrt(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(Self::zero());
        }
        if let Some(exact) = perfect_root(&self.v, 3) {
            return finish(exact);
        }
        let bd = self.to_bigdecimal(50);
        let ctx = math_ctx(50);
        from_rounded_decimal(bd.cbrt_with_context(&ctx))
    }

    pub fn exp(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(Self::one());
        }
        let ord = floor_log10(&self.v).ok_or(CalcError::Overflow)?;
        // exp(x) overflows once |x| is past about 9999 * ln(10).
        if ord > 4 {
            return Err(CalcError::Overflow);
        }
        let bd = self.to_bigdecimal(50);
        if bd.abs() > bd_from_i64(23026) {
            return Err(CalcError::Overflow);
        }
        let ctx = math_ctx(50);
        from_rounded_decimal(bd.exp_with_context(&ctx))
    }

    pub fn ln(&self) -> Result<Self, CalcError> {
        if !self.v.is_positive() {
            return Err(CalcError::InvalidInput);
        }
        if self.is_one() {
            return Ok(Self::zero());
        }
        let bd = self.to_bigdecimal(50);
        from_rounded_decimal(ln_bd(&bd)?)
    }

    pub fn log10(&self) -> Result<Self, CalcError> {
        if !self.v.is_positive() {
            return Err(CalcError::InvalidInput);
        }
        if let Some(k) = pure_pow10(&self.v) {
            return Ok(Self::from_i64(k));
        }
        let ln = self.ln()?;
        let ln10 = Self::ln10();
        ln.div(&ln10)
    }

    /// `10^self`. Integer powers are exact.
    pub fn pow10(&self) -> Result<Self, CalcError> {
        if self.is_integer() {
            let n = self.to_i64().ok_or(CalcError::Overflow)?;
            if n.abs() > EXP_LIMIT {
                return Err(CalcError::Overflow);
            }
            return finish(pow10_rat(n));
        }
        let ln10 = Self::ln10();
        let x = self.mul(&ln10)?;
        x.exp()
    }

    pub fn pow(&self, exp: &Self) -> Result<Self, CalcError> {
        if exp.is_integer() {
            let e = exp.to_i64().ok_or(CalcError::Overflow)?;
            return pow_int(&self.v, e);
        }
        if self.is_negative() {
            return Err(CalcError::InvalidInput);
        }
        if self.is_zero() {
            if exp.is_negative() {
                return Err(CalcError::DivideByZero);
            }
            return Ok(Self::zero());
        }
        let ln = self.ln()?;
        let y = exp.mul(&ln)?;
        y.exp()
    }

    /// `y`th root of `self` (`self ^ (1/y)`). Integer roots of perfect powers are exact.
    pub fn yroot(&self, index: &Self) -> Result<Self, CalcError> {
        if index.is_zero() {
            return Err(CalcError::InvalidInput);
        }
        if index.is_integer() {
            let n = index.to_i64().ok_or(CalcError::Overflow)?;
            if n == 1 {
                return Ok(self.clone());
            }
            if n == -1 {
                return self.recip();
            }
            let neg_index = n < 0;
            let n_abs = n.unsigned_abs();
            if n_abs > 1000 {
                return Err(CalcError::Overflow);
            }
            let n_abs = n_abs as u32;
            if self.is_negative() && n_abs % 2 == 0 {
                return Err(CalcError::InvalidInput);
            }
            let rooted = if let Some(exact) = perfect_root(&self.v, n_abs) {
                finish(exact)?
            } else if n_abs == 2 {
                self.sqrt()?
            } else if n_abs == 3 {
                self.cbrt()?
            } else {
                decimal_root(self, n_abs)?
            };
            if neg_index {
                rooted.recip()
            } else {
                Ok(rooted)
            }
        } else {
            if self.is_negative() {
                return Err(CalcError::InvalidInput);
            }
            let inv = index.recip()?;
            self.pow(&inv)
        }
    }

    pub fn to_dms(&self) -> Result<DmsValue, CalcError> {
        let neg = self.is_negative();
        let x = self.abs();
        let deg = x.trunc();
        let frac = x.sub(&deg)?;
        let mins_full = frac.mul(&Self::from_i64(60))?;
        let mins = mins_full.trunc();
        let secs_full = mins_full.sub(&mins)?.mul(&Self::from_i64(60))?;
        let mut secs_i = secs_full
            .v
            .round()
            .to_integer()
            .to_i64()
            .ok_or(CalcError::Overflow)?;
        let mut mins_i = mins.to_i64().ok_or(CalcError::Overflow)?;
        let mut deg_i = deg.to_i64().ok_or(CalcError::Overflow)?;
        if secs_i == 60 {
            secs_i = 0;
            mins_i += 1;
        }
        if mins_i == 60 {
            mins_i = 0;
            deg_i += 1;
        }
        if secs_i < 0 || mins_i < 0 || deg_i < 0 {
            return Err(CalcError::InvalidInput);
        }
        let encoded = Self::from_i64(deg_i)
            .add(&Self::from_i64(mins_i).div(&Self::from_i64(100))?)?
            .add(&Self::from_i64(secs_i).div(&Self::from_i64(10000))?)?;
        let number = if neg { encoded.neg() } else { encoded };
        let text = if neg {
            format!("-{deg_i}.{mins_i:02}{secs_i:02}")
        } else {
            format!("{deg_i}.{mins_i:02}{secs_i:02}")
        };
        Ok(DmsValue { number, text })
    }

    /// Interpret `DD.MMSS` (minutes and seconds in the decimal digits).
    pub fn from_dms(&self) -> Result<Self, CalcError> {
        let neg = self.is_negative();
        let x = self.abs();
        let deg = x.trunc();
        let frac = x.sub(&deg)?;
        let mmss = (frac.v * BigRational::from_integer(BigInt::from(10000))).round();
        let mmss_i = mmss.to_integer().to_i64().ok_or(CalcError::InvalidInput)?;
        if mmss_i < 0 {
            return Err(CalcError::InvalidInput);
        }
        let mins = mmss_i / 100;
        let secs = mmss_i % 100;
        if mins >= 60 || secs >= 60 {
            return Err(CalcError::InvalidInput);
        }
        let decimal = deg
            .add(&Self::from_i64(mins).div(&Self::from_i64(60))?)?
            .add(&Self::from_i64(secs).div(&Self::from_i64(3600))?)?;
        if neg {
            Ok(decimal.neg())
        } else {
            Ok(decimal)
        }
    }

    /// Nearest integer when `self` is within `abs_tol` of that integer.
    pub(crate) fn nearest_i64(&self, abs_tol: &Self) -> Option<i64> {
        let rounded = self.v.round();
        let diff = (&self.v - &rounded).abs();
        if diff > abs_tol.v {
            return None;
        }
        rounded.to_integer().to_i64()
    }

    /// Positive remainder in `[0, m)`.
    pub(crate) fn rem_euclid(&self, modulus: &Self) -> Result<Self, CalcError> {
        if modulus.is_zero() {
            return Err(CalcError::DivideByZero);
        }
        let q = (&self.v / &modulus.v).floor();
        finish(&self.v - &modulus.v * q)
    }

    pub(crate) fn from_approximated(d: BigDecimal) -> Result<Self, CalcError> {
        from_rounded_decimal(d)
    }

    /// Round to `sig` significant decimal digits. Used by display and by tests.
    pub fn rounded(&self, sig: u32) -> Self {
        if self.is_zero() || sig == 0 {
            return Self::zero();
        }
        let bd = self.to_bigdecimal(sig as u64 + 8);
        from_rounded_decimal_sig(bd, sig).unwrap_or_else(|_| Self::zero())
    }

    pub fn pi() -> Self {
        Self::const_parsed("3.1415926535897932384626433832795028841971693993751")
    }

    pub fn e() -> Self {
        Self::const_parsed("2.7182818284590452353602874713526624977572470936999")
    }

    fn ln10() -> Self {
        Self::const_parsed("2.3025850929940456840179914546843642076011014886288")
    }

    fn const_parsed(s: &str) -> Self {
        // Constants are fixed literals; a parse failure would be a programming bug.
        parse_decimal(s).expect("constant")
    }

    pub(crate) fn to_bigdecimal(&self, prec: u64) -> BigDecimal {
        let n = BigDecimal::new(self.v.numer().clone(), 0);
        let d = BigDecimal::new(self.v.denom().clone(), 0);
        if d.is_one() {
            return n.normalized();
        }
        let q = &n / &d;
        round_bd(&q, prec.max(1)).normalized()
    }
}

impl Default for CalcNum {
    fn default() -> Self {
        Self::zero()
    }
}

fn finish(v: BigRational) -> Result<CalcNum, CalcError> {
    if v.is_zero() {
        return Ok(CalcNum::zero());
    }
    let nd = dec_digits(v.numer());
    let dd = dec_digits(v.denom());
    let diff = nd as i64 - dd as i64;
    if diff > EXP_LIMIT + 2 || diff < -(EXP_LIMIT + 2) {
        return Err(CalcError::Overflow);
    }
    let v = if nd > ROUND_IF_DIGITS_ABOVE || dd > ROUND_IF_DIGITS_ABOVE {
        round_rational(&v, STORE_SIG)
    } else {
        v
    };
    let k = floor_log10(&v).ok_or(CalcError::Overflow)?;
    if k.abs() > EXP_LIMIT {
        return Err(CalcError::Overflow);
    }
    Ok(CalcNum { v })
}

fn floor_log10(v: &BigRational) -> Option<i64> {
    if v.is_zero() {
        return Some(0);
    }
    let abs = v.abs();
    let mut k = dec_digits(abs.numer()) as i64 - dec_digits(abs.denom()) as i64;
    // `k` is floor(log10) or one above it. One comparison settles it.
    let base = pow10_rat(k);
    if abs < base {
        k -= 1;
    } else if abs >= &base * BigRational::from_integer(BigInt::from(10)) {
        k += 1;
    }
    if k.abs() > EXP_LIMIT {
        None
    } else {
        Some(k)
    }
}

fn dec_digits(i: &BigInt) -> usize {
    if i.is_zero() {
        1
    } else {
        i.magnitude().to_str_radix(10).len()
    }
}

fn pow10_rat(exp: i64) -> BigRational {
    let ten = BigInt::from(10);
    if exp >= 0 {
        BigRational::from_integer(ten.pow(exp as u32))
    } else {
        BigRational::new(BigInt::one(), ten.pow((-exp) as u32))
    }
}

fn pure_pow10(v: &BigRational) -> Option<i64> {
    if v.is_negative() || v.is_zero() {
        return None;
    }
    let n = v.numer();
    let d = v.denom();
    if n.is_one() && d.is_one() {
        return Some(0);
    }
    if n.is_one() {
        return pow10_exp(d).map(|e| -e);
    }
    if d.is_one() {
        return pow10_exp(n);
    }
    None
}

fn pow10_exp(i: &BigInt) -> Option<i64> {
    if i.sign() != Sign::Plus {
        return None;
    }
    let s = i.to_str_radix(10);
    if s.starts_with('1') && s.as_bytes().iter().skip(1).all(|b| *b == b'0') {
        Some((s.len() - 1) as i64)
    } else {
        None
    }
}

fn parse_decimal(s: &str) -> Result<CalcNum, CalcError> {
    let (neg, rest) = if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else {
        (false, s)
    };
    if rest.is_empty() {
        return Err(CalcError::InvalidInput);
    }
    let split_at = rest.find(['e', 'E']);
    let (mant, exp) = if let Some(i) = split_at {
        let e = &rest[i + 1..];
        if e.is_empty() {
            return Err(CalcError::InvalidInput);
        }
        let exp: i64 = e.parse().map_err(|_| CalcError::InvalidInput)?;
        (&rest[..i], exp)
    } else {
        (rest, 0)
    };
    if mant.is_empty() || mant == "." || mant == "+" || mant == "-" {
        return Err(CalcError::InvalidInput);
    }
    let (int_part, frac_part) = if let Some((a, b)) = mant.split_once('.') {
        if b.contains('.') {
            return Err(CalcError::InvalidInput);
        }
        (a, b)
    } else {
        (mant, "")
    };
    if !int_part.is_empty() && !int_part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(CalcError::InvalidInput);
    }
    if !frac_part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(CalcError::InvalidInput);
    }
    if int_part.is_empty() && frac_part.is_empty() {
        return Err(CalcError::InvalidInput);
    }
    let digits = if int_part.is_empty() {
        frac_part.to_string()
    } else if frac_part.is_empty() {
        int_part.to_string()
    } else {
        format!("{int_part}{frac_part}")
    };
    let scale = frac_part.len() as i64;
    let power = exp - scale;
    if power.abs() > EXP_LIMIT + 2000 {
        return Err(CalcError::Overflow);
    }
    let mag = BigInt::from_str(&digits).map_err(|_| CalcError::InvalidInput)?;
    let rat = if mag.is_zero() {
        BigRational::zero()
    } else if power >= 0 {
        BigRational::from_integer(mag * BigInt::from(10).pow(power as u32))
    } else {
        BigRational::new(mag, BigInt::from(10).pow((-power) as u32))
    };
    let rat = if neg && !rat.is_zero() { -rat } else { rat };
    finish(rat)
}

fn pow_int(base: &BigRational, exp: i64) -> Result<CalcNum, CalcError> {
    if exp == 0 {
        if base.is_zero() {
            return Err(CalcError::InvalidInput);
        }
        return Ok(CalcNum::one());
    }
    if base.is_zero() {
        return if exp < 0 {
            Err(CalcError::DivideByZero)
        } else {
            Ok(CalcNum::zero())
        };
    }
    if exp.abs() > 10000 {
        return Err(CalcError::Overflow);
    }
    let e = i32::try_from(exp).map_err(|_| CalcError::Overflow)?;
    finish(base.pow(e))
}

fn perfect_root(v: &BigRational, n: u32) -> Option<BigRational> {
    if n == 0 {
        return None;
    }
    if v.is_zero() {
        return Some(BigRational::zero());
    }
    let neg = v.is_negative();
    if neg && n % 2 == 0 {
        return None;
    }
    let abs = v.abs();
    let nr = iroot_floor(abs.numer(), n);
    let dr = iroot_floor(abs.denom(), n);
    if nr.pow(n) != *abs.numer() || dr.pow(n) != *abs.denom() {
        return None;
    }
    let out = BigRational::new(nr, dr);
    Some(if neg { -out } else { out })
}

fn iroot_floor(a: &BigInt, n: u32) -> BigInt {
    if n <= 1 || a.is_zero() || a.is_one() {
        return a.clone();
    }
    let shift = (a.bits() as u32).div_ceil(n);
    let mut x = BigInt::one() << shift;
    if x.is_zero() {
        x = BigInt::one();
    }
    for _ in 0..256 {
        let x_nm1 = x.pow(n - 1);
        if x_nm1.is_zero() {
            return BigInt::one();
        }
        let next = ((&x * BigInt::from(n - 1)) + (a / &x_nm1)) / BigInt::from(n);
        if next >= x {
            while x.pow(n) > *a {
                x -= 1;
                if x.is_zero() {
                    break;
                }
            }
            return x;
        }
        x = next;
    }
    x
}

fn decimal_root(base: &CalcNum, n: u32) -> Result<CalcNum, CalcError> {
    let neg = base.is_negative();
    let abs = base.abs();
    if abs.is_zero() {
        return Ok(CalcNum::zero());
    }
    let ln = abs.ln()?;
    let index = CalcNum::from_i64(i64::from(n));
    let root = ln.div(&index)?.exp()?;
    if neg {
        Ok(root.neg())
    } else {
        Ok(root)
    }
}

fn ln_bd(x: &BigDecimal) -> Result<BigDecimal, CalcError> {
    if x.sign() != Sign::Plus {
        return Err(CalcError::InvalidInput);
    }
    if x.is_one() {
        return Ok(bd_from_i64(0));
    }
    let ord = order_bd(x);
    let mut y = ln10_bd() * bd_from_i64(ord);
    let ctx = math_ctx(50);
    for _ in 0..8 {
        let e = y.exp_with_context(&ctx);
        if e.is_zero() {
            break;
        }
        y = &y + &(x / &e) - bd_from_i64(1);
    }
    Ok(y)
}

fn from_rounded_decimal(d: BigDecimal) -> Result<CalcNum, CalcError> {
    from_rounded_decimal_sig(d, STORE_SIG)
}

fn from_rounded_decimal_sig(d: BigDecimal, sig: u32) -> Result<CalcNum, CalcError> {
    if d.is_zero() {
        return Ok(CalcNum::zero());
    }
    let rounded = round_bd(&d, u64::from(sig));
    let rat = rational_from_bd(&rounded);
    finish(rat)
}

fn round_rational(v: &BigRational, sig: u32) -> BigRational {
    let n = BigDecimal::new(v.numer().clone(), 0);
    let d = BigDecimal::new(v.denom().clone(), 0);
    let q = &n / &d;
    let rounded = round_bd(&q, u64::from(sig));
    rational_from_bd(&rounded)
}

fn rational_from_bd(d: &BigDecimal) -> BigRational {
    if d.is_zero() {
        return BigRational::zero();
    }
    let norm = d.normalized();
    let (digits, scale) = norm.as_bigint_and_exponent();
    // value = digits * 10^(-scale)
    if scale >= 0 {
        BigRational::new(digits, BigInt::from(10).pow(scale as u32))
    } else {
        BigRational::from_integer(digits * BigInt::from(10).pow((-scale) as u32))
    }
}

fn round_bd(d: &BigDecimal, sig: u64) -> BigDecimal {
    if d.is_zero() {
        return BigDecimal::zero();
    }
    let n = d.normalized();
    if n.digits() > sig {
        let prec = std::num::NonZeroU64::new(sig.max(1)).expect("prec");
        n.with_precision_round(prec, RoundingMode::HalfUp)
            .normalized()
    } else {
        n
    }
}

fn order_bd(d: &BigDecimal) -> i64 {
    if d.is_zero() {
        return 0;
    }
    let n = d.normalized();
    let digits = n.digits() as i64;
    let scale = n.as_bigint_and_exponent().1;
    digits - 1 - scale
}

fn math_ctx(prec: u64) -> Context {
    Context::new(
        std::num::NonZeroU64::new(prec.max(1)).expect("prec"),
        RoundingMode::HalfUp,
    )
}

fn bd_from_i64(v: i64) -> BigDecimal {
    BigDecimal::new(BigInt::from(v), 0)
}

fn ln10_bd() -> BigDecimal {
    BigDecimal::from_str("2.3025850929940456840179914546843642076011014886288").expect("ln10")
}

pub(crate) fn order_of(d: &BigDecimal) -> i64 {
    order_bd(d)
}

pub(crate) fn round_decimal(d: &BigDecimal, sig: u64) -> BigDecimal {
    round_bd(d, sig)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> CalcNum {
        CalcNum::parse(s).unwrap()
    }

    #[test]
    fn one_tenth_plus_two_tenths_is_three_tenths() {
        let sum = n("0.1").add(&n("0.2")).unwrap();
        assert_eq!(sum, n("0.3"));
        assert!(!sum.is_negative());
    }

    #[test]
    fn one_third_times_three_is_one() {
        let third = n("1").div(&n("3")).unwrap();
        let back = third.mul(&n("3")).unwrap();
        assert_eq!(back, n("1"));
    }

    #[test]
    fn division_by_zero_is_an_error() {
        assert_eq!(n("1").div(&n("0")), Err(CalcError::DivideByZero));
        assert_eq!(n("0").recip(), Err(CalcError::DivideByZero));
    }

    #[test]
    fn parse_scientific_and_grouping() {
        assert_eq!(n("1.5e2"), n("150"));
        assert_eq!(n("1.5e-1"), n("0.15"));
        assert_eq!(n("-1,234.50"), n("-1234.5"));
        assert_eq!(n("+8"), n("8"));
        assert!(CalcNum::parse("").is_err());
        assert!(CalcNum::parse("abc").is_err());
        assert!(CalcNum::parse("1.2.3").is_err());
    }

    #[test]
    fn sqrt_and_cbrt_exact_powers() {
        assert_eq!(n("9").sqrt().unwrap(), n("3"));
        assert_eq!(n("0.25").sqrt().unwrap(), n("0.5"));
        assert_eq!(
            n("4").div(&n("9")).unwrap().sqrt().unwrap(),
            n("2").div(&n("3")).unwrap()
        );
        assert_eq!(n("-8").cbrt().unwrap(), n("-2"));
        assert_eq!(n("27").cbrt().unwrap(), n("3"));
        assert_eq!(n("-1").sqrt(), Err(CalcError::InvalidInput));
    }

    #[test]
    fn powers_and_roots() {
        assert_eq!(n("2").pow(&n("10")).unwrap(), n("1024"));
        assert_eq!(n("10").pow(&n("3")).unwrap(), n("1000"));
        assert_eq!(n("-2").pow(&n("3")).unwrap(), n("-8"));
        assert_eq!(n("-2").pow(&n("2")).unwrap(), n("4"));
        assert_eq!(n("2").pow(&n("0")).unwrap(), n("1"));
        assert_eq!(n("0").pow(&n("0")), Err(CalcError::InvalidInput));
        assert_eq!(n("0").pow(&n("-1")), Err(CalcError::DivideByZero));
        assert_eq!(n("-2").pow(&n("0.5")), Err(CalcError::InvalidInput));
        assert_eq!(n("8").yroot(&n("3")).unwrap(), n("2"));
        assert_eq!(n("81").yroot(&n("4")).unwrap(), n("3"));
        assert_eq!(n("-8").yroot(&n("3")).unwrap(), n("-2"));
        assert_eq!(n("-8").yroot(&n("2")), Err(CalcError::InvalidInput));
        assert_eq!(n("10").pow10().unwrap(), n("10000000000"));
        assert_eq!(n("-3").pow10().unwrap(), n("0.001"));
    }

    #[test]
    fn logs_and_exp() {
        assert_eq!(n("1").ln().unwrap(), n("0"));
        assert_eq!(n("1000").log10().unwrap(), n("3"));
        assert_eq!(n("0.001").log10().unwrap(), n("-3"));
        assert_eq!(n("1").log10().unwrap(), n("0"));
        assert_eq!(n("0").ln(), Err(CalcError::InvalidInput));
        assert_eq!(n("-2").log10(), Err(CalcError::InvalidInput));
        assert_eq!(n("0").exp().unwrap(), n("1"));
        let e = n("1").exp().unwrap();
        assert_eq!(e.rounded(12), CalcNum::e().rounded(12));
        assert_eq!(n("10000").pow10(), Err(CalcError::Overflow));
    }

    #[test]
    fn factorial_and_modulo_and_trunc() {
        assert_eq!(n("0").factorial().unwrap(), n("1"));
        assert_eq!(n("5").factorial().unwrap(), n("120"));
        assert_eq!(n("10").factorial().unwrap(), n("3628800"));
        assert_eq!(n("20").factorial().unwrap(), n("2432902008176640000"));
        assert_eq!(n("-1").factorial(), Err(CalcError::InvalidInput));
        assert_eq!(n("1.5").factorial(), Err(CalcError::InvalidInput));
        assert_eq!(n("10").modulo(&n("3")).unwrap(), n("1"));
        assert_eq!(n("-10").modulo(&n("3")).unwrap(), n("-1"));
        assert_eq!(n("5.5").modulo(&n("2")).unwrap(), n("1.5"));
        assert_eq!(n("3.9").trunc(), n("3"));
        assert_eq!(n("-3.9").trunc(), n("-3"));
        assert_eq!(n("1").modulo(&n("0")), Err(CalcError::DivideByZero));
    }

    #[test]
    fn dms_round_trip() {
        let dms = n("22.5").to_dms().unwrap();
        assert_eq!(dms.text, "22.3000");
        assert_eq!(dms.number.from_dms().unwrap(), n("22.5"));
        let back = n("45.3020").from_dms().unwrap();
        let again = back.to_dms().unwrap();
        assert_eq!(again.text, "45.3020");
        assert_eq!(n("-22.5").to_dms().unwrap().text, "-22.3000");
        assert!(n("22.70").from_dms().is_err());
        assert!(n("10.0060").from_dms().is_err());
    }

    #[test]
    fn sqrt_two_prefix() {
        let s = n("2").sqrt().unwrap();
        let text = super::super::format::format_number(
            &s,
            super::super::format::FormatOpts {
                sig_digits: 16,
                grouping: false,
                scientific: false,
            },
        );
        assert!(text.starts_with("1.41421356237"), "{text}");
    }
}
