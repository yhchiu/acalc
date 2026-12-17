//! Trigonometry in degrees, radians, and gradians.
//!
//! Special angles stay exact (`sin(30°) = 1/2`, `sin(π/2) = 1`). Other angles
//! use a Taylor series on a high-precision decimal.

use bigdecimal::BigDecimal;
use num_traits::Zero;

use super::error::CalcError;
use super::num::{order_of, CalcNum};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AngleMode {
    Degrees,
    Radians,
    Grads,
}

impl Default for AngleMode {
    fn default() -> Self {
        Self::Degrees
    }
}

impl CalcNum {
    pub fn sin(&self, mode: AngleMode) -> Result<Self, CalcError> {
        let deg = to_degrees(self, mode)?;
        if let Some(exact) = sin_deg_if_nice(&deg)? {
            return Ok(exact);
        }
        let rad = reduce_to_pi(&to_radians(self, mode)?)?;
        CalcNum::from_approximated(sin_taylor(&rad.to_bigdecimal(50)))
    }

    pub fn cos(&self, mode: AngleMode) -> Result<Self, CalcError> {
        let deg = to_degrees(self, mode)?;
        if let Some(exact) = cos_deg_if_nice(&deg)? {
            return Ok(exact);
        }
        let rad = reduce_to_pi(&to_radians(self, mode)?)?;
        CalcNum::from_approximated(cos_taylor(&rad.to_bigdecimal(50)))
    }

    pub fn tan(&self, mode: AngleMode) -> Result<Self, CalcError> {
        let deg = to_degrees(self, mode)?;
        if let Some(n) = nearest_deg(&deg)? {
            let m = n.rem_euclid(360);
            match m {
                90 | 270 => return Err(CalcError::InvalidInput),
                0 | 180 => return Ok(CalcNum::zero()),
                45 | 225 => return Ok(CalcNum::one()),
                135 | 315 => return Ok(CalcNum::from_i64(-1)),
                _ => {}
            }
        }
        let s = self.sin(mode)?;
        let c = self.cos(mode)?;
        if c.is_tiny() {
            return Err(CalcError::InvalidInput);
        }
        s.div(&c)
    }

    pub fn asin(&self, mode: AngleMode) -> Result<Self, CalcError> {
        if let Some(deg) = asin_deg_exact(self)? {
            return from_degrees(&deg, mode);
        }
        if self.abs().sub(&CalcNum::one())?.is_negative() == false && !self.abs().is_one() {
            return Err(CalcError::InvalidInput);
        }
        if self.abs().sub(&CalcNum::one())?.is_positive_num() {
            return Err(CalcError::InvalidInput);
        }
        // asin(x) = atan(x / sqrt(1-x^2)), in radians, then convert.
        let one = CalcNum::one();
        let under = one.sub(&self.mul(self)?)?;
        if under.is_negative() {
            return Err(CalcError::InvalidInput);
        }
        let arg = self.div(&under.sqrt()?)?;
        let rad = atan_rad(&arg)?;
        from_radians(&rad, mode)
    }

    pub fn acos(&self, mode: AngleMode) -> Result<Self, CalcError> {
        let deg = self.asin(AngleMode::Degrees)?;
        let comp = CalcNum::from_i64(90).sub(&deg)?;
        from_degrees(&comp, mode)
    }

    pub fn atan(&self, mode: AngleMode) -> Result<Self, CalcError> {
        let rad = atan_rad(self)?;
        from_radians(&rad, mode)
    }

    pub fn sinh(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(CalcNum::zero());
        }
        let e = self.exp()?;
        let en = self.neg().exp()?;
        e.sub(&en)?.div(&CalcNum::from_i64(2))
    }

    pub fn cosh(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(CalcNum::one());
        }
        let e = self.exp()?;
        let en = self.neg().exp()?;
        e.add(&en)?.div(&CalcNum::from_i64(2))
    }

    pub fn tanh(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(CalcNum::zero());
        }
        self.sinh()?.div(&self.cosh()?)
    }

    pub fn asinh(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(CalcNum::zero());
        }
        let inner = self.mul(self)?.add(&CalcNum::one())?.sqrt()?;
        self.add(&inner)?.ln()
    }

    pub fn acosh(&self) -> Result<Self, CalcError> {
        if self.sub(&CalcNum::one())?.is_negative() {
            return Err(CalcError::InvalidInput);
        }
        if self.is_one() {
            return Ok(CalcNum::zero());
        }
        let inner = self.mul(self)?.sub(&CalcNum::one())?.sqrt()?;
        self.add(&inner)?.ln()
    }

    pub fn atanh(&self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(CalcNum::zero());
        }
        if !self.abs().sub(&CalcNum::one())?.is_negative() {
            return Err(CalcError::InvalidInput);
        }
        let one = CalcNum::one();
        let num = one.add(self)?;
        let den = one.sub(self)?;
        num.div(&den)?.ln()?.div(&CalcNum::from_i64(2))
    }

    fn is_tiny(&self) -> bool {
        if self.is_zero() {
            return true;
        }
        let tol = CalcNum::parse("1e-20").unwrap_or_else(|_| CalcNum::zero());
        self.abs()
            .sub(&tol)
            .map(|d| d.is_negative())
            .unwrap_or(false)
    }

    fn is_positive_num(&self) -> bool {
        !self.is_negative() && !self.is_zero()
    }
}

fn deg_tol() -> CalcNum {
    CalcNum::parse("1e-9").unwrap_or_else(|_| CalcNum::zero())
}

fn nearest_deg(deg: &CalcNum) -> Result<Option<i64>, CalcError> {
    Ok(deg.nearest_i64(&deg_tol()))
}

fn sin_deg_if_nice(deg: &CalcNum) -> Result<Option<CalcNum>, CalcError> {
    let Some(n) = nearest_deg(deg)? else {
        return Ok(None);
    };
    sin_deg_exact(n.rem_euclid(360) as i32)
}

fn cos_deg_if_nice(deg: &CalcNum) -> Result<Option<CalcNum>, CalcError> {
    let Some(n) = nearest_deg(deg)? else {
        return Ok(None);
    };
    // cos(d) = sin(90-d)
    sin_deg_exact(90 - (n.rem_euclid(360) as i32))
}

fn sin_deg_exact(d: i32) -> Result<Option<CalcNum>, CalcError> {
    let d = d.rem_euclid(360);
    let neg = d > 180;
    let mut a = if neg { 360 - d } else { d };
    if a > 90 {
        a = 180 - a;
    }
    let mag = match a {
        0 => Some(CalcNum::zero()),
        90 => Some(CalcNum::one()),
        30 => Some(CalcNum::from_ratio_i64(1, 2)?),
        60 => Some(sqrt3_over_2()?),
        45 => Some(sqrt2_over_2()?),
        15 => Some(sin15()?),
        75 => Some(sin75()?),
        _ => None,
    };
    Ok(mag.map(|v| if neg { v.neg() } else { v }))
}

fn sqrt2_over_2() -> Result<CalcNum, CalcError> {
    CalcNum::from_i64(2).sqrt()?.div(&CalcNum::from_i64(2))
}

fn sqrt3_over_2() -> Result<CalcNum, CalcError> {
    CalcNum::from_i64(3).sqrt()?.div(&CalcNum::from_i64(2))
}

fn sin15() -> Result<CalcNum, CalcError> {
    let six = CalcNum::from_i64(6).sqrt()?;
    let two = CalcNum::from_i64(2).sqrt()?;
    six.sub(&two)?.div(&CalcNum::from_i64(4))
}

fn sin75() -> Result<CalcNum, CalcError> {
    let six = CalcNum::from_i64(6).sqrt()?;
    let two = CalcNum::from_i64(2).sqrt()?;
    six.add(&two)?.div(&CalcNum::from_i64(4))
}

fn asin_deg_exact(x: &CalcNum) -> Result<Option<CalcNum>, CalcError> {
    if x.is_zero() {
        return Ok(Some(CalcNum::zero()));
    }
    if x.is_one() {
        return Ok(Some(CalcNum::from_i64(90)));
    }
    if x.neg().is_one() {
        return Ok(Some(CalcNum::from_i64(-90)));
    }
    let half = CalcNum::from_ratio_i64(1, 2)?;
    if x == &half {
        return Ok(Some(CalcNum::from_i64(30)));
    }
    if x == &half.neg() {
        return Ok(Some(CalcNum::from_i64(-30)));
    }
    let s2 = sqrt2_over_2()?;
    if nearly(x, &s2) {
        return Ok(Some(CalcNum::from_i64(45)));
    }
    if nearly(x, &s2.neg()) {
        return Ok(Some(CalcNum::from_i64(-45)));
    }
    let s3 = sqrt3_over_2()?;
    if nearly(x, &s3) {
        return Ok(Some(CalcNum::from_i64(60)));
    }
    if nearly(x, &s3.neg()) {
        return Ok(Some(CalcNum::from_i64(-60)));
    }
    Ok(None)
}

fn nearly(a: &CalcNum, b: &CalcNum) -> bool {
    a.sub(b).map(|d| d.is_tiny()).unwrap_or(false)
}

fn to_degrees(x: &CalcNum, mode: AngleMode) -> Result<CalcNum, CalcError> {
    match mode {
        AngleMode::Degrees => Ok(x.clone()),
        AngleMode::Radians => x.mul(&CalcNum::from_i64(180))?.div(&CalcNum::pi()),
        AngleMode::Grads => x.mul(&CalcNum::from_ratio_i64(9, 10)?),
    }
}

fn from_degrees(deg: &CalcNum, mode: AngleMode) -> Result<CalcNum, CalcError> {
    match mode {
        AngleMode::Degrees => Ok(deg.clone()),
        AngleMode::Radians => deg.mul(&CalcNum::pi())?.div(&CalcNum::from_i64(180)),
        AngleMode::Grads => deg.mul(&CalcNum::from_ratio_i64(10, 9)?),
    }
}

fn to_radians(x: &CalcNum, mode: AngleMode) -> Result<CalcNum, CalcError> {
    let deg = to_degrees(x, mode)?;
    from_degrees(&deg, AngleMode::Radians)
}

fn from_radians(rad: &CalcNum, mode: AngleMode) -> Result<CalcNum, CalcError> {
    let deg = to_degrees(rad, AngleMode::Radians)?;
    from_degrees(&deg, mode)
}

fn reduce_to_pi(rad: &CalcNum) -> Result<CalcNum, CalcError> {
    let pi = CalcNum::pi();
    let two_pi = pi.mul(&CalcNum::from_i64(2))?;
    let r = rad.rem_euclid(&two_pi)?;
    if r.sub(&pi)?.is_negative() || r.sub(&pi)?.is_zero() {
        Ok(r)
    } else {
        r.sub(&two_pi)
    }
}

fn atan_rad(x: &CalcNum) -> Result<CalcNum, CalcError> {
    if x.is_zero() {
        return Ok(CalcNum::zero());
    }
    let neg = x.is_negative();
    let abs = x.abs();
    let one = CalcNum::one();
    let result = if abs.is_one() {
        CalcNum::pi().div(&CalcNum::from_i64(4))?
    } else if abs.sub(&one)?.is_negative() {
        atan_series(&abs)?
    } else {
        let inner = atan_series(&one.div(&abs)?)?;
        CalcNum::pi().div(&CalcNum::from_i64(2))?.sub(&inner)?
    };
    if neg {
        Ok(result.neg())
    } else {
        Ok(result)
    }
}

fn atan_series(x: &CalcNum) -> Result<CalcNum, CalcError> {
    // |x| <= 1. x - x^3/3 + x^5/5 - ...
    let bd = x.to_bigdecimal(50);
    let x2 = &bd * &bd;
    let mut term = bd.clone();
    let mut sum = bd.clone();
    for k in 1..80 {
        term = &term * &x2;
        let denom = bd_i64(2 * k + 1);
        let piece = &term / &denom;
        if k % 2 == 1 {
            sum = &sum - &piece;
        } else {
            sum = &sum + &piece;
        }
        if tiny_term(&piece, &sum) {
            break;
        }
    }
    CalcNum::from_approximated(sum)
}

fn sin_taylor(x: &BigDecimal) -> BigDecimal {
    let mut term = x.clone();
    let mut sum = x.clone();
    let neg_x2 = bd_i64(0) - (x * x);
    let mut n = 1i64;
    for _ in 0..60 {
        term = &term * &neg_x2 / bd_i64(n + 1) / bd_i64(n + 2);
        sum = &sum + &term;
        n += 2;
        if tiny_term(&term, &sum) {
            break;
        }
    }
    sum
}

fn cos_taylor(x: &BigDecimal) -> BigDecimal {
    let mut term = bd_i64(1);
    let mut sum = bd_i64(1);
    let neg_x2 = bd_i64(0) - (x * x);
    let mut n = 0i64;
    for _ in 0..60 {
        term = &term * &neg_x2 / bd_i64(n + 1) / bd_i64(n + 2);
        sum = &sum + &term;
        n += 2;
        if tiny_term(&term, &sum) {
            break;
        }
    }
    sum
}

fn tiny_term(term: &BigDecimal, sum: &BigDecimal) -> bool {
    if term.is_zero() {
        return true;
    }
    if sum.is_zero() {
        return false;
    }
    order_of(term) < order_of(sum) - 45
}

fn bd_i64(v: i64) -> BigDecimal {
    use num_bigint::BigInt;
    BigDecimal::new(BigInt::from(v), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> CalcNum {
        CalcNum::parse(s).unwrap()
    }

    #[test]
    fn exact_degree_values() {
        let d = AngleMode::Degrees;
        assert_eq!(n("30").sin(d).unwrap(), n("0.5"));
        assert_eq!(n("90").sin(d).unwrap(), n("1"));
        assert_eq!(n("0").sin(d).unwrap(), n("0"));
        assert_eq!(n("180").sin(d).unwrap(), n("0"));
        assert_eq!(n("270").sin(d).unwrap(), n("-1"));
        assert_eq!(n("150").sin(d).unwrap(), n("0.5"));
        assert_eq!(n("60").cos(d).unwrap(), n("0.5"));
        assert_eq!(n("0").cos(d).unwrap(), n("1"));
        assert_eq!(n("90").cos(d).unwrap(), n("0"));
        assert_eq!(n("180").cos(d).unwrap(), n("-1"));
        assert_eq!(n("45").tan(d).unwrap(), n("1"));
        assert_eq!(n("135").tan(d).unwrap(), n("-1"));
        assert_eq!(n("0").tan(d).unwrap(), n("0"));
        assert_eq!(n("90").tan(d), Err(CalcError::InvalidInput));
    }

    #[test]
    fn radians_and_grads_use_the_same_angles() {
        let half_pi = CalcNum::pi().div(&n("2")).unwrap();
        assert_eq!(half_pi.sin(AngleMode::Radians).unwrap(), n("1"));
        assert_eq!(CalcNum::pi().sin(AngleMode::Radians).unwrap(), n("0"));
        assert_eq!(CalcNum::pi().cos(AngleMode::Radians).unwrap(), n("-1"));
        assert_eq!(half_pi.cos(AngleMode::Radians).unwrap(), n("0"));
        assert_eq!(n("100").sin(AngleMode::Grads).unwrap(), n("1"));
        assert_eq!(n("0").cos(AngleMode::Grads).unwrap(), n("1"));
    }

    #[test]
    fn inverse_trig_hits_special_angles() {
        let d = AngleMode::Degrees;
        assert_eq!(n("0.5").asin(d).unwrap(), n("30"));
        assert_eq!(n("1").asin(d).unwrap(), n("90"));
        assert_eq!(n("-1").asin(d).unwrap(), n("-90"));
        assert_eq!(n("0.5").acos(d).unwrap(), n("60"));
        assert_eq!(n("1").atan(d).unwrap(), n("45"));
        assert_eq!(n("2").asin(d), Err(CalcError::InvalidInput));
        let half_pi = CalcNum::pi().div(&n("2")).unwrap();
        assert_eq!(n("1").asin(AngleMode::Radians).unwrap(), half_pi);
        assert_eq!(n("1").asin(AngleMode::Grads).unwrap(), n("100"));
    }

    #[test]
    fn hyperbolic_identities() {
        assert_eq!(n("0").sinh().unwrap(), n("0"));
        assert_eq!(n("0").cosh().unwrap(), n("1"));
        assert_eq!(n("0").tanh().unwrap(), n("0"));
        assert_eq!(n("0").asinh().unwrap(), n("0"));
        assert_eq!(n("1").acosh().unwrap(), n("0"));
        assert_eq!(n("0").atanh().unwrap(), n("0"));
        assert!(n("0.5").acosh().is_err());
        assert!(n("1").atanh().is_err());
        assert!(n("-2").atanh().is_err());
    }

    #[test]
    fn series_sin_one_degree() {
        let s = n("1").sin(AngleMode::Degrees).unwrap();
        let text = super::super::format::format_number(
            &s,
            super::super::format::FormatOpts {
                sig_digits: 12,
                grouping: false,
                scientific: false,
            },
        );
        assert!(text.starts_with("0.0174524064"), "{text}");
    }
}
