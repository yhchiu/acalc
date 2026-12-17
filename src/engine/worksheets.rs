//! Mortgage, vehicle lease, and fuel-economy worksheets.
//!
//! Any one field can be the unknown. The others are inputs.

use super::error::CalcError;
use super::num::CalcNum;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MortgageField {
    Price,
    Down,
    Years,
    Rate,
    Payment,
}

#[derive(Clone, Debug)]
pub struct MortgageInput {
    pub price: CalcNum,
    pub down: CalcNum,
    pub years: CalcNum,
    pub rate_percent: CalcNum,
    pub payment: CalcNum,
}

pub fn mortgage_solve(input: &MortgageInput, unknown: MortgageField) -> Result<CalcNum, CalcError> {
    match unknown {
        MortgageField::Payment => {
            let principal = loan_principal(&input.price, &input.down)?;
            let n = months(&input.years)?;
            let r = monthly_rate(&input.rate_percent)?;
            payment_from(&principal, &r, &n)
        }
        MortgageField::Price => {
            let n = months(&input.years)?;
            let r = monthly_rate(&input.rate_percent)?;
            let principal = principal_from(&input.payment, &r, &n)?;
            principal.add(&input.down)
        }
        MortgageField::Down => {
            let n = months(&input.years)?;
            let r = monthly_rate(&input.rate_percent)?;
            let principal = principal_from(&input.payment, &r, &n)?;
            input.price.sub(&principal)
        }
        MortgageField::Years => {
            let principal = loan_principal(&input.price, &input.down)?;
            let r = monthly_rate(&input.rate_percent)?;
            let n = term_months(&principal, &r, &input.payment)?;
            n.div(&CalcNum::from_i64(12))
        }
        MortgageField::Rate => {
            let principal = loan_principal(&input.price, &input.down)?;
            let n = months(&input.years)?;
            annual_rate(&principal, &input.payment, &n)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaseField {
    Value,
    Residual,
    Term,
    Rate,
    Payment,
}

#[derive(Clone, Debug)]
pub struct LeaseInput {
    pub value: CalcNum,
    pub residual: CalcNum,
    pub term_months: CalcNum,
    pub rate_percent: CalcNum,
    pub payment: CalcNum,
}

pub fn lease_solve(input: &LeaseInput, unknown: LeaseField) -> Result<CalcNum, CalcError> {
    let v = &input.value;
    let residual = &input.residual;
    let term = &input.term_months;
    let payment = &input.payment;
    match unknown {
        LeaseField::Payment => {
            let n = positive(term)?;
            let mf = money_factor(&input.rate_percent)?;
            depreciation(v, residual, &n)?.add(&rent(v, residual, &mf)?)
        }
        LeaseField::Value => {
            let n = positive(term)?;
            let mf = money_factor(&input.rate_percent)?;
            // payment = (V-R)/N + (V+R)*mf
            // payment = V*(1/N+mf) + R*(mf-1/N)
            let inv_n = CalcNum::one().div(&n)?;
            let left_coef = inv_n.add(&mf)?;
            let right_coef = mf.sub(&inv_n)?;
            payment.sub(&residual.mul(&right_coef)?)?.div(&left_coef)
        }
        LeaseField::Residual => {
            let n = positive(term)?;
            let mf = money_factor(&input.rate_percent)?;
            let inv_n = CalcNum::one().div(&n)?;
            let left_coef = inv_n.add(&mf)?;
            let right_coef = mf.sub(&inv_n)?;
            if right_coef.is_zero() {
                return Err(CalcError::InvalidInput);
            }
            payment.sub(&v.mul(&left_coef)?)?.div(&right_coef)
        }
        LeaseField::Term => {
            let mf = money_factor(&input.rate_percent)?;
            let charge = v.add(residual)?.mul(&mf)?;
            let spread = v.sub(residual)?;
            let per_month = payment.sub(&charge)?;
            if per_month.is_zero() {
                return Err(CalcError::InvalidInput);
            }
            spread.div(&per_month)
        }
        LeaseField::Rate => {
            let n = positive(term)?;
            let sum = v.add(residual)?;
            if sum.is_zero() {
                return Err(CalcError::InvalidInput);
            }
            let depreciation = depreciation(v, residual, &n)?;
            let mf = payment.sub(&depreciation)?.div(&sum)?;
            mf.mul(&CalcNum::from_i64(2400))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FuelField {
    Distance,
    Fuel,
    Economy,
}

pub fn mpg_solve(
    distance: &CalcNum,
    gallons: &CalcNum,
    mpg: &CalcNum,
    unknown: FuelField,
) -> Result<CalcNum, CalcError> {
    match unknown {
        FuelField::Economy => {
            if !gallons.is_positive_num() {
                return Err(CalcError::InvalidInput);
            }
            distance.div(gallons)
        }
        FuelField::Distance => mpg.mul(gallons),
        FuelField::Fuel => {
            if !mpg.is_positive_num() {
                return Err(CalcError::InvalidInput);
            }
            distance.div(mpg)
        }
    }
}

pub fn liters_per_100_solve(
    distance_km: &CalcNum,
    liters: &CalcNum,
    economy: &CalcNum,
    unknown: FuelField,
) -> Result<CalcNum, CalcError> {
    let hundred = CalcNum::from_i64(100);
    match unknown {
        FuelField::Economy => {
            if !distance_km.is_positive_num() {
                return Err(CalcError::InvalidInput);
            }
            liters.div(distance_km)?.mul(&hundred)
        }
        FuelField::Fuel => economy.mul(distance_km)?.div(&hundred),
        FuelField::Distance => {
            if !economy.is_positive_num() {
                return Err(CalcError::InvalidInput);
            }
            liters.mul(&hundred)?.div(economy)
        }
    }
}

fn loan_principal(price: &CalcNum, down: &CalcNum) -> Result<CalcNum, CalcError> {
    let principal = price.sub(down)?;
    if principal.is_negative() {
        return Err(CalcError::InvalidInput);
    }
    Ok(principal)
}

fn months(years: &CalcNum) -> Result<CalcNum, CalcError> {
    if !years.is_positive_num() {
        return Err(CalcError::InvalidInput);
    }
    years.mul(&CalcNum::from_i64(12))
}

fn monthly_rate(apr_percent: &CalcNum) -> Result<CalcNum, CalcError> {
    if apr_percent.is_negative() {
        return Err(CalcError::InvalidInput);
    }
    apr_percent.div(&CalcNum::from_i64(1200))
}

fn payment_from(principal: &CalcNum, monthly: &CalcNum, n: &CalcNum) -> Result<CalcNum, CalcError> {
    if monthly.is_zero() {
        return principal.div(n);
    }
    let one_plus = CalcNum::one().add(monthly)?;
    let grown = one_plus.pow(n)?;
    principal
        .mul(monthly)?
        .mul(&grown)?
        .div(&grown.sub(&CalcNum::one())?)
}

fn principal_from(payment: &CalcNum, monthly: &CalcNum, n: &CalcNum) -> Result<CalcNum, CalcError> {
    if monthly.is_zero() {
        return payment.mul(n);
    }
    let one_plus = CalcNum::one().add(monthly)?;
    let grown = one_plus.pow(n)?;
    payment
        .mul(&grown.sub(&CalcNum::one())?)?
        .div(&monthly.mul(&grown)?)
}

fn term_months(
    principal: &CalcNum,
    monthly: &CalcNum,
    payment: &CalcNum,
) -> Result<CalcNum, CalcError> {
    if !payment.is_positive_num() {
        return Err(CalcError::InvalidInput);
    }
    if monthly.is_zero() {
        return principal.div(payment);
    }
    let interest = principal.mul(monthly)?;
    let gap = payment.sub(&interest)?;
    if !gap.is_positive_num() {
        return Err(CalcError::InvalidInput);
    }
    let ratio = payment.div(&gap)?;
    let ln_ratio = ratio.ln()?;
    let ln_base = CalcNum::one().add(monthly)?.ln()?;
    ln_ratio.div(&ln_base)
}

fn annual_rate(principal: &CalcNum, payment: &CalcNum, n: &CalcNum) -> Result<CalcNum, CalcError> {
    if principal.is_zero() {
        return Ok(CalcNum::zero());
    }
    if !payment.is_positive_num() {
        return Err(CalcError::InvalidInput);
    }
    let mut rate = CalcNum::parse("0.005")?;
    let step = CalcNum::parse("0.000000001")?;
    for _ in 0..24 {
        let here = payment_from(principal, &rate, n)?;
        let miss = here.sub(payment)?;
        let up = payment_from(principal, &rate.add(&step)?, n)?;
        let down = payment_from(principal, &rate.sub(&step)?, n)?;
        let slope = up.sub(&down)?.div(&step)?.div(&CalcNum::from_i64(2))?;
        if slope.is_zero() {
            break;
        }
        let delta = miss.div(&slope)?;
        rate = rate.sub(&delta)?;
        if rate.is_negative() {
            rate = CalcNum::zero();
        }
    }
    rate.mul(&CalcNum::from_i64(1200))
}

fn positive(n: &CalcNum) -> Result<CalcNum, CalcError> {
    if !n.is_positive_num() {
        return Err(CalcError::InvalidInput);
    }
    Ok(n.clone())
}

fn money_factor(apr_percent: &CalcNum) -> Result<CalcNum, CalcError> {
    if apr_percent.is_negative() {
        return Err(CalcError::InvalidInput);
    }
    apr_percent.div(&CalcNum::from_i64(2400))
}

fn depreciation(value: &CalcNum, residual: &CalcNum, term: &CalcNum) -> Result<CalcNum, CalcError> {
    value.sub(residual)?.div(term)
}

fn rent(value: &CalcNum, residual: &CalcNum, factor: &CalcNum) -> Result<CalcNum, CalcError> {
    value.add(residual)?.mul(factor)
}

trait SignExt {
    fn is_positive_num(&self) -> bool;
}

impl SignExt for CalcNum {
    fn is_positive_num(&self) -> bool {
        !self.is_negative() && !self.is_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::format::{format_number, FormatOpts};

    fn n(text: &str) -> CalcNum {
        CalcNum::parse(text).unwrap()
    }

    fn plain(v: &CalcNum) -> String {
        format_number(
            v,
            FormatOpts {
                sig_digits: 10,
                grouping: false,
                scientific: false,
            },
        )
    }

    #[test]
    fn mortgage_known_cases() {
        let input = MortgageInput {
            price: n("160000"),
            down: n("0"),
            years: n("30"),
            rate_percent: n("6"),
            payment: n("0"),
        };
        let payment = mortgage_solve(&input, MortgageField::Payment).unwrap();
        assert!(plain(&payment).starts_with("959.28"), "{}", plain(&payment));

        let mut priced = input.clone();
        priced.payment = payment.clone();
        let price = mortgage_solve(&priced, MortgageField::Price).unwrap();
        assert!(plain(&price).starts_with("160000"), "{}", plain(&price));

        let rate = mortgage_solve(&priced, MortgageField::Rate).unwrap();
        assert!(plain(&rate).starts_with("6"), "{}", plain(&rate));

        let zero = MortgageInput {
            price: n("12000"),
            down: n("0"),
            years: n("1"),
            rate_percent: n("0"),
            payment: n("0"),
        };
        assert_eq!(
            mortgage_solve(&zero, MortgageField::Payment).unwrap(),
            n("1000")
        );
    }

    #[test]
    fn lease_and_fuel_round_trip() {
        let lease = LeaseInput {
            value: n("30000"),
            residual: n("15000"),
            term_months: n("36"),
            rate_percent: n("4"),
            payment: n("0"),
        };
        let payment = lease_solve(&lease, LeaseField::Payment).unwrap();
        let mut known = lease.clone();
        known.payment = payment;
        assert_eq!(lease_solve(&known, LeaseField::Value).unwrap(), n("30000"));
        assert_eq!(
            lease_solve(&known, LeaseField::Residual).unwrap(),
            n("15000")
        );
        assert_eq!(lease_solve(&known, LeaseField::Term).unwrap(), n("36"));
        assert_eq!(plain(&lease_solve(&known, LeaseField::Rate).unwrap()), "4");

        assert_eq!(
            mpg_solve(&n("300"), &n("10"), &n("0"), FuelField::Economy).unwrap(),
            n("30")
        );
        assert!(mpg_solve(&n("300"), &n("0"), &n("0"), FuelField::Economy).is_err());
        assert_eq!(
            liters_per_100_solve(&n("100"), &n("8"), &n("0"), FuelField::Economy).unwrap(),
            n("8")
        );
        assert!(liters_per_100_solve(&n("0"), &n("8"), &n("0"), FuelField::Economy).is_err());
    }
}
