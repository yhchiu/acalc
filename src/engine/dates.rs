//! Gregorian dates from 1601 through 9999.
//!
//! Day numbers use Howard Hinnant's civil conversion. Adding a span applies
//! years, then months (clamping the day), then days.

use super::error::CalcError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CivilDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateSpan {
    pub years: i32,
    pub months: i32,
    pub days: i32,
    pub total_days: i64,
}

pub fn validate(date: CivilDate) -> Result<(), CalcError> {
    if !(1601..=9999).contains(&date.year) || !(1..=12).contains(&date.month) {
        return Err(CalcError::InvalidInput);
    }
    if date.day < 1 || date.day > days_in_month(date.year, date.month) {
        return Err(CalcError::InvalidInput);
    }
    Ok(())
}

pub fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Years, then months, then days. The day is clamped after years and months.
pub fn shift(date: CivilDate, years: i32, months: i32, days: i32) -> Result<CivilDate, CalcError> {
    validate(date)?;
    let with_years = add_years(date, years);
    let with_months = add_months(with_years, months);
    let shifted = add_days(with_months, i64::from(days));
    validate(shifted)?;
    Ok(shifted)
}

/// Calendar span plus the total number of days. A backwards span is negative.
pub fn difference(from: CivilDate, to: CivilDate) -> Result<DateSpan, CalcError> {
    validate(from)?;
    validate(to)?;
    let total = days_from_civil(to) - days_from_civil(from);
    if to < from {
        let span = positive_span(to, from);
        return Ok(DateSpan {
            years: -span.0,
            months: -span.1,
            days: -span.2,
            total_days: total,
        });
    }
    let (years, months, days) = positive_span(from, to);
    Ok(DateSpan {
        years,
        months,
        days,
        total_days: total,
    })
}

fn positive_span(from: CivilDate, to: CivilDate) -> (i32, i32, i32) {
    let mut years = to.year - from.year;
    let mut anchor = add_years(from, years);
    if anchor > to {
        years -= 1;
        anchor = add_years(from, years);
    }
    let mut months = 0i32;
    loop {
        let next = add_months(anchor, 1);
        if next > to {
            break;
        }
        anchor = next;
        months += 1;
        if months > 12 {
            break;
        }
    }
    let days = (days_from_civil(to) - days_from_civil(anchor)) as i32;
    (years, months, days)
}

fn add_years(date: CivilDate, years: i32) -> CivilDate {
    let year = date.year + years;
    clamp_day(year, date.month, date.day)
}

fn add_months(date: CivilDate, months: i32) -> CivilDate {
    let total = date.year * 12 + i32::from(date.month) - 1 + months;
    let year = total.div_euclid(12);
    let month = (total.rem_euclid(12) + 1) as u8;
    clamp_day(year, month, date.day)
}

fn clamp_day(year: i32, month: u8, day: u8) -> CivilDate {
    let dim = days_in_month(year, month);
    CivilDate {
        year,
        month,
        day: day.min(dim),
    }
}

fn add_days(date: CivilDate, days: i64) -> CivilDate {
    civil_from_days(days_from_civil(date) + days)
}

/// Days since 1970-01-01.
pub fn days_from_civil(date: CivilDate) -> i64 {
    let mut y = i64::from(date.year);
    let m = i64::from(date.month);
    let d = i64::from(date.day);
    if m <= 2 {
        y -= 1;
    }
    let era = if y >= 0 { y / 400 } else { (y - 399) / 400 };
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(mut z: i64) -> CivilDate {
    z += 719468;
    let era = if z >= 0 {
        z / 146097
    } else {
        (z - 146096) / 146097
    };
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    CivilDate {
        year: (y + if m <= 2 { 1 } else { 0 }) as i32,
        month: m as u8,
        day: d as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i32, month: u8, day: u8) -> CivilDate {
        CivilDate { year, month, day }
    }

    #[test]
    fn leap_days_and_range() {
        assert!(validate(d(2020, 2, 29)).is_ok());
        assert!(validate(d(2000, 2, 29)).is_ok());
        assert!(validate(d(1900, 2, 29)).is_err());
        assert!(validate(d(1600, 12, 31)).is_err());
        assert!(validate(d(1601, 1, 1)).is_ok());
        assert!(validate(d(9999, 12, 31)).is_ok());
        assert!(validate(d(10000, 1, 1)).is_err());
        assert_eq!(days_from_civil(d(1970, 1, 1)), 0);
        assert_eq!(civil_from_days(0), d(1970, 1, 1));
    }

    #[test]
    fn difference_and_shift() {
        let span = difference(d(2020, 1, 1), d(2021, 1, 1)).unwrap();
        assert_eq!(span.years, 1);
        assert_eq!(span.months, 0);
        assert_eq!(span.days, 0);
        assert_eq!(span.total_days, 366);
        let back = difference(d(2021, 1, 1), d(2020, 1, 1)).unwrap();
        assert_eq!(back.years, -1);
        assert_eq!(back.total_days, -366);
        assert_eq!(shift(d(2019, 1, 31), 0, 1, 0).unwrap(), d(2019, 2, 28));
        assert_eq!(shift(d(2020, 1, 31), 0, 1, 0).unwrap(), d(2020, 2, 29));
        assert_eq!(shift(d(2020, 1, 31), 0, 1, 1).unwrap(), d(2020, 3, 1));
        let mid = difference(d(2020, 1, 31), d(2020, 3, 1)).unwrap();
        assert_eq!((mid.years, mid.months, mid.days), (0, 1, 1));
    }
}
