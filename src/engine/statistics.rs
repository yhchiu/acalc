//! Statistics mode. The keypad is the standard calculator; the dataset is separate.

use super::error::CalcError;
use super::format::{format_number, FormatOpts};
use super::num::CalcNum;
use super::standard::{StandardCalc, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Count,
    Mean,
    MeanSquare,
    Sum,
    SumSquare,
    PopStdDev,
    SampleStdDev,
}

impl Stat {
    pub fn name(self) -> &'static str {
        match self {
            Self::Count => "n",
            Self::Mean => "x̄",
            Self::MeanSquare => "x̄²",
            Self::Sum => "Σx",
            Self::SumSquare => "Σx²",
            Self::PopStdDev => "σn",
            Self::SampleStdDev => "σn-1",
        }
    }
}

#[derive(Clone, Debug)]
pub struct StatisticsCalc {
    data: Vec<CalcNum>,
    keypad: StandardCalc,
}

impl Default for StatisticsCalc {
    fn default() -> Self {
        Self::new()
    }
}

impl StatisticsCalc {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            keypad: StandardCalc::new(),
        }
    }

    pub fn keypad(&self) -> &StandardCalc {
        &self.keypad
    }

    pub fn keypad_mut(&mut self) -> &mut StandardCalc {
        &mut self.keypad
    }

    pub fn data(&self) -> &[CalcNum] {
        &self.data
    }

    pub fn add_datum(&mut self) -> Result<(), CalcError> {
        let v = self.keypad.current_value()?;
        self.data.push(v);
        Ok(())
    }

    pub fn clear_data(&mut self) {
        self.data.clear();
    }

    pub fn compute(&self, stat: Stat) -> Result<CalcNum, CalcError> {
        let n = self.data.len();
        if n == 0 {
            return Err(CalcError::InvalidInput);
        }
        if stat == Stat::Count {
            return Ok(CalcNum::from_i64(n as i64));
        }
        let sum = self.sum()?;
        let sumsq = self.sum_squares()?;
        let n_num = CalcNum::from_i64(n as i64);
        match stat {
            Stat::Count => Ok(n_num),
            Stat::Sum => Ok(sum),
            Stat::SumSquare => Ok(sumsq),
            Stat::Mean => sum.div(&n_num),
            Stat::MeanSquare => {
                let mean = sum.div(&n_num)?;
                mean.mul(&mean)
            }
            Stat::PopStdDev => {
                if n == 1 {
                    return Ok(CalcNum::zero());
                }
                let var_num = n_num.mul(&sumsq)?.sub(&sum.mul(&sum)?)?;
                let var = var_num.div(&n_num)?.div(&n_num)?;
                var.sqrt()
            }
            Stat::SampleStdDev => {
                if n < 2 {
                    return Err(CalcError::InvalidInput);
                }
                let var_num = n_num.mul(&sumsq)?.sub(&sum.mul(&sum)?)?;
                let denom = n_num.mul(&CalcNum::from_i64((n - 1) as i64))?;
                var_num.div(&denom)?.sqrt()
            }
        }
    }

    /// Show a statistic on the keypad and return a history step.
    pub fn show(&mut self, stat: Stat) -> Result<Step, CalcError> {
        let value = self.compute(stat)?;
        self.keypad.set_value(value.clone());
        let result_text = format_number(
            &value,
            FormatOpts {
                sig_digits: 16,
                grouping: false,
                scientific: false,
            },
        );
        Ok(Step {
            expression: format!("{} =", stat.name()),
            result_text,
            value,
        })
    }

    fn sum(&self) -> Result<CalcNum, CalcError> {
        let mut acc = CalcNum::zero();
        for v in &self.data {
            acc = acc.add(v)?;
        }
        Ok(acc)
    }

    fn sum_squares(&self) -> Result<CalcNum, CalcError> {
        let mut acc = CalcNum::zero();
        for v in &self.data {
            acc = acc.add(&v.mul(v)?)?;
        }
        Ok(acc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(values: &[&str]) -> StatisticsCalc {
        let mut s = StatisticsCalc::new();
        for v in values {
            s.keypad_mut().paste(v).unwrap();
            s.add_datum().unwrap();
        }
        s
    }

    #[test]
    fn classic_sample() {
        let s = load(&["2", "4", "4", "4", "5", "5", "7", "9"]);
        assert_eq!(s.compute(Stat::Count).unwrap(), CalcNum::from_i64(8));
        assert_eq!(s.compute(Stat::Sum).unwrap(), CalcNum::from_i64(40));
        assert_eq!(s.compute(Stat::Mean).unwrap(), CalcNum::from_i64(5));
        assert_eq!(s.compute(Stat::MeanSquare).unwrap(), CalcNum::from_i64(25));
        assert_eq!(s.compute(Stat::SumSquare).unwrap(), CalcNum::from_i64(232));
        assert_eq!(s.compute(Stat::PopStdDev).unwrap(), CalcNum::from_i64(2));
        let sample = s.compute(Stat::SampleStdDev).unwrap();
        let squared = sample.mul(&sample).unwrap();
        let expect = CalcNum::from_ratio_i64(32, 7).unwrap();
        assert_eq!(
            format_number(
                &squared,
                FormatOpts {
                    sig_digits: 12,
                    grouping: false,
                    scientific: false
                }
            ),
            format_number(
                &expect,
                FormatOpts {
                    sig_digits: 12,
                    grouping: false,
                    scientific: false
                }
            )
        );
    }

    #[test]
    fn empty_and_single() {
        let s = StatisticsCalc::new();
        assert_eq!(s.compute(Stat::Mean), Err(CalcError::InvalidInput));
        let mut s = load(&["4"]);
        assert_eq!(s.compute(Stat::PopStdDev).unwrap(), CalcNum::zero());
        assert_eq!(s.compute(Stat::SampleStdDev), Err(CalcError::InvalidInput));
        s.clear_data();
        assert!(s.data().is_empty());
        assert_eq!(s.keypad().display(), "4");
    }
}
