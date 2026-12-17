//! Unit conversion. Factors are exact rationals. Temperature is affine.

use super::error::CalcError;
use super::num::CalcNum;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Angle,
    Area,
    Energy,
    Length,
    Power,
    Pressure,
    Temperature,
    Time,
    Velocity,
    Volume,
    Weight,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::Angle => "Angle",
            Self::Area => "Area",
            Self::Energy => "Energy",
            Self::Length => "Length",
            Self::Power => "Power",
            Self::Pressure => "Pressure",
            Self::Temperature => "Temperature",
            Self::Time => "Time",
            Self::Velocity => "Velocity",
            Self::Volume => "Volume",
            Self::Weight => "Weight/Mass",
        }
    }

    pub fn all() -> &'static [Category] {
        &ALL
    }
}

const ALL: [Category; 11] = [
    Category::Angle,
    Category::Area,
    Category::Energy,
    Category::Length,
    Category::Power,
    Category::Pressure,
    Category::Temperature,
    Category::Time,
    Category::Velocity,
    Category::Volume,
    Category::Weight,
];

#[derive(Clone, Copy, Debug)]
enum Scale {
    /// Multiply by this decimal to reach the category base.
    Mul(&'static str),
    /// Multiply by num/den.
    Ratio(i64, i64),
    /// Radians, with degrees as the angle base.
    Radian,
    Celsius,
    Fahrenheit,
    Kelvin,
}

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub category: Category,
    pub name: &'static str,
    scale: Scale,
}

pub fn units(category: Category) -> &'static [Unit] {
    match category {
        Category::Angle => &ANGLE,
        Category::Area => &AREA,
        Category::Energy => &ENERGY,
        Category::Length => &LENGTH,
        Category::Power => &POWER,
        Category::Pressure => &PRESSURE,
        Category::Temperature => &TEMPERATURE,
        Category::Time => &TIME,
        Category::Velocity => &VELOCITY,
        Category::Volume => &VOLUME,
        Category::Weight => &WEIGHT,
    }
}

pub fn find_unit(category: Category, name: &str) -> Option<&'static Unit> {
    units(category).iter().find(|u| u.name == name)
}

pub fn convert(value: &CalcNum, from: &Unit, to: &Unit) -> Result<CalcNum, CalcError> {
    if from.category != to.category {
        return Err(CalcError::InvalidInput);
    }
    if from.category == Category::Temperature {
        let celsius = match from.scale {
            Scale::Celsius => value.clone(),
            Scale::Fahrenheit => value
                .sub(&CalcNum::from_i64(32))?
                .mul(&CalcNum::from_ratio_i64(5, 9)?)?,
            Scale::Kelvin => value.sub(&CalcNum::parse("273.15")?)?,
            _ => return Err(CalcError::InvalidInput),
        };
        return match to.scale {
            Scale::Celsius => Ok(celsius),
            Scale::Fahrenheit => celsius
                .mul(&CalcNum::from_ratio_i64(9, 5)?)?
                .add(&CalcNum::from_i64(32)),
            Scale::Kelvin => celsius.add(&CalcNum::parse("273.15")?),
            _ => Err(CalcError::InvalidInput),
        };
    }
    let base = into_base(value, from)?;
    out_of_base(&base, to)
}

fn into_base(value: &CalcNum, unit: &Unit) -> Result<CalcNum, CalcError> {
    match unit.scale {
        Scale::Mul(text) => value.mul(&CalcNum::parse(text)?),
        Scale::Ratio(n, d) => value.mul(&CalcNum::from_ratio_i64(n, d)?),
        Scale::Radian => value.mul(&CalcNum::from_i64(180))?.div(&CalcNum::pi()),
        _ => Err(CalcError::InvalidInput),
    }
}

fn out_of_base(base: &CalcNum, unit: &Unit) -> Result<CalcNum, CalcError> {
    match unit.scale {
        Scale::Mul(text) => base.div(&CalcNum::parse(text)?),
        Scale::Ratio(n, d) => base.div(&CalcNum::from_ratio_i64(n, d)?),
        Scale::Radian => base.mul(&CalcNum::pi())?.div(&CalcNum::from_i64(180)),
        _ => Err(CalcError::InvalidInput),
    }
}

const ANGLE: [Unit; 3] = [
    Unit {
        category: Category::Angle,
        name: "Degrees",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Angle,
        name: "Radians",
        scale: Scale::Radian,
    },
    Unit {
        category: Category::Angle,
        name: "Grads",
        scale: Scale::Mul("0.9"),
    },
];

const LENGTH: [Unit; 9] = [
    Unit {
        category: Category::Length,
        name: "Millimeters",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Length,
        name: "Centimeters",
        scale: Scale::Mul("0.01"),
    },
    Unit {
        category: Category::Length,
        name: "Meters",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Length,
        name: "Kilometers",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Length,
        name: "Inches",
        scale: Scale::Mul("0.0254"),
    },
    Unit {
        category: Category::Length,
        name: "Feet",
        scale: Scale::Mul("0.3048"),
    },
    Unit {
        category: Category::Length,
        name: "Yards",
        scale: Scale::Mul("0.9144"),
    },
    Unit {
        category: Category::Length,
        name: "Miles",
        scale: Scale::Mul("1609.344"),
    },
    Unit {
        category: Category::Length,
        name: "Nautical miles",
        scale: Scale::Mul("1852"),
    },
];

const AREA: [Unit; 8] = [
    Unit {
        category: Category::Area,
        name: "Square centimeters",
        scale: Scale::Mul("0.0001"),
    },
    Unit {
        category: Category::Area,
        name: "Square meters",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Area,
        name: "Hectares",
        scale: Scale::Mul("10000"),
    },
    Unit {
        category: Category::Area,
        name: "Square kilometers",
        scale: Scale::Mul("1000000"),
    },
    Unit {
        category: Category::Area,
        name: "Square inches",
        scale: Scale::Mul("0.00064516"),
    },
    Unit {
        category: Category::Area,
        name: "Square feet",
        scale: Scale::Mul("0.09290304"),
    },
    Unit {
        category: Category::Area,
        name: "Acres",
        scale: Scale::Mul("4046.8564224"),
    },
    Unit {
        category: Category::Area,
        name: "Square miles",
        scale: Scale::Mul("2589988.110336"),
    },
];

const ENERGY: [Unit; 6] = [
    Unit {
        category: Category::Energy,
        name: "Joules",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Energy,
        name: "Kilojoules",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Energy,
        name: "Thermal calories",
        scale: Scale::Mul("4.184"),
    },
    Unit {
        category: Category::Energy,
        name: "Food calories",
        scale: Scale::Mul("4184"),
    },
    Unit {
        category: Category::Energy,
        name: "British thermal units",
        scale: Scale::Mul("1055.05585262"),
    },
    Unit {
        category: Category::Energy,
        name: "Kilowatt-hours",
        scale: Scale::Mul("3600000"),
    },
];

const POWER: [Unit; 3] = [
    Unit {
        category: Category::Power,
        name: "Watts",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Power,
        name: "Kilowatts",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Power,
        name: "Horsepower",
        scale: Scale::Mul("745.69987158227022"),
    },
];

const PRESSURE: [Unit; 6] = [
    Unit {
        category: Category::Pressure,
        name: "Pascals",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Pressure,
        name: "Kilopascals",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Pressure,
        name: "Bars",
        scale: Scale::Mul("100000"),
    },
    Unit {
        category: Category::Pressure,
        name: "Atmospheres",
        scale: Scale::Mul("101325"),
    },
    Unit {
        category: Category::Pressure,
        name: "Pounds per square inch",
        scale: Scale::Mul("6894.757293168361"),
    },
    Unit {
        category: Category::Pressure,
        name: "Millimeters of mercury",
        scale: Scale::Mul("133.322387415"),
    },
];

const TEMPERATURE: [Unit; 3] = [
    Unit {
        category: Category::Temperature,
        name: "Celsius",
        scale: Scale::Celsius,
    },
    Unit {
        category: Category::Temperature,
        name: "Fahrenheit",
        scale: Scale::Fahrenheit,
    },
    Unit {
        category: Category::Temperature,
        name: "Kelvin",
        scale: Scale::Kelvin,
    },
];

const TIME: [Unit; 8] = [
    Unit {
        category: Category::Time,
        name: "Microseconds",
        scale: Scale::Mul("0.000001"),
    },
    Unit {
        category: Category::Time,
        name: "Milliseconds",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Time,
        name: "Seconds",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Time,
        name: "Minutes",
        scale: Scale::Mul("60"),
    },
    Unit {
        category: Category::Time,
        name: "Hours",
        scale: Scale::Mul("3600"),
    },
    Unit {
        category: Category::Time,
        name: "Days",
        scale: Scale::Mul("86400"),
    },
    Unit {
        category: Category::Time,
        name: "Weeks",
        scale: Scale::Mul("604800"),
    },
    Unit {
        category: Category::Time,
        name: "Years",
        scale: Scale::Mul("31536000"),
    },
];

const VELOCITY: [Unit; 7] = [
    Unit {
        category: Category::Velocity,
        name: "Centimeters per second",
        scale: Scale::Mul("0.01"),
    },
    Unit {
        category: Category::Velocity,
        name: "Meters per second",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Velocity,
        name: "Feet per second",
        scale: Scale::Mul("0.3048"),
    },
    Unit {
        category: Category::Velocity,
        name: "Kilometers per hour",
        scale: Scale::Ratio(5, 18),
    },
    Unit {
        category: Category::Velocity,
        name: "Miles per hour",
        scale: Scale::Ratio(1609344, 3600000),
    },
    Unit {
        category: Category::Velocity,
        name: "Knots",
        scale: Scale::Ratio(1852, 3600),
    },
    Unit {
        category: Category::Velocity,
        name: "Mach",
        scale: Scale::Mul("340.29"),
    },
];

const VOLUME: [Unit; 10] = [
    Unit {
        category: Category::Volume,
        name: "Milliliters",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Volume,
        name: "Liters",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Volume,
        name: "Cubic centimeters",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Volume,
        name: "Cubic meters",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Volume,
        name: "Cubic inches",
        scale: Scale::Mul("0.016387064"),
    },
    Unit {
        category: Category::Volume,
        name: "Cubic feet",
        scale: Scale::Mul("28.316846592"),
    },
    Unit {
        category: Category::Volume,
        name: "Gallons (US)",
        scale: Scale::Mul("3.785411784"),
    },
    Unit {
        category: Category::Volume,
        name: "Gallons (UK)",
        scale: Scale::Mul("4.54609"),
    },
    Unit {
        category: Category::Volume,
        name: "Fluid ounces (US)",
        scale: Scale::Ratio(3785411784, 128000000000),
    },
    Unit {
        category: Category::Volume,
        name: "Fluid ounces (UK)",
        scale: Scale::Ratio(454609, 16000000),
    },
];

const WEIGHT: [Unit; 12] = [
    Unit {
        category: Category::Weight,
        name: "Milligrams",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Weight,
        name: "Grams",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Weight,
        name: "Kilograms",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Weight,
        name: "Carats",
        scale: Scale::Mul("0.2"),
    },
    Unit {
        category: Category::Weight,
        name: "Ounces",
        scale: Scale::Mul("28.349523125"),
    },
    Unit {
        category: Category::Weight,
        name: "Pounds",
        scale: Scale::Mul("453.59237"),
    },
    Unit {
        category: Category::Weight,
        name: "Stone",
        scale: Scale::Mul("6350.29318"),
    },
    Unit {
        category: Category::Weight,
        name: "Short tons",
        scale: Scale::Mul("907184.74"),
    },
    Unit {
        category: Category::Weight,
        name: "Long tons",
        scale: Scale::Mul("1016046.9088"),
    },
    Unit {
        category: Category::Weight,
        name: "Troy ounces",
        scale: Scale::Mul("31.1034768"),
    },
    Unit {
        category: Category::Weight,
        name: "Centigrams",
        scale: Scale::Mul("0.01"),
    },
    Unit {
        category: Category::Weight,
        name: "Dekagrams",
        scale: Scale::Mul("10"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn n(text: &str) -> CalcNum {
        CalcNum::parse(text).unwrap()
    }

    fn conv(category: Category, value: &str, from: &str, to: &str) -> CalcNum {
        let from = find_unit(category, from).unwrap();
        let to = find_unit(category, to).unwrap();
        convert(&n(value), from, to).unwrap()
    }

    #[test]
    fn exact_si_factors() {
        assert_eq!(conv(Category::Length, "1", "Inches", "Meters"), n("0.0254"));
        assert_eq!(
            conv(Category::Length, "1", "Miles", "Meters"),
            n("1609.344")
        );
        assert_eq!(
            conv(Category::Weight, "1", "Pounds", "Grams"),
            n("453.59237")
        );
        assert_eq!(
            conv(Category::Volume, "1", "Gallons (US)", "Liters"),
            n("3.785411784")
        );
        assert_eq!(
            conv(Category::Volume, "1", "Gallons (UK)", "Liters"),
            n("4.54609")
        );
        assert_eq!(conv(Category::Time, "1", "Years", "Days"), n("365"));
        assert_eq!(
            conv(Category::Velocity, "1", "Mach", "Meters per second"),
            n("340.29")
        );
        assert_eq!(
            conv(Category::Power, "1", "Horsepower", "Watts"),
            n("745.69987158227022")
        );
        assert_eq!(conv(Category::Angle, "100", "Grads", "Degrees"), n("90"));
        assert_eq!(conv(Category::Length, "12", "Inches", "Feet"), n("1"));
    }

    #[test]
    fn temperature_and_round_trip() {
        assert_eq!(
            conv(Category::Temperature, "0", "Celsius", "Fahrenheit"),
            n("32")
        );
        assert_eq!(
            conv(Category::Temperature, "100", "Celsius", "Fahrenheit"),
            n("212")
        );
        assert_eq!(
            conv(Category::Temperature, "0", "Celsius", "Kelvin"),
            n("273.15")
        );
        assert_eq!(
            conv(Category::Temperature, "32", "Fahrenheit", "Celsius"),
            n("0")
        );
        let psi = find_unit(Category::Pressure, "Pounds per square inch").unwrap();
        let pa = find_unit(Category::Pressure, "Pascals").unwrap();
        let mid = convert(&n("3"), psi, pa).unwrap();
        assert_eq!(convert(&mid, pa, psi).unwrap(), n("3"));
    }
}
