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

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum UnitId {
    Degrees,
    Radians,
    Grads,
    Millimeters,
    Centimeters,
    Meters,
    Kilometers,
    Inches,
    Feet,
    Yards,
    Miles,
    NauticalMiles,
    SquareCentimeters,
    SquareMeters,
    Hectares,
    SquareKilometers,
    SquareInches,
    SquareFeet,
    Acres,
    SquareMiles,
    Joules,
    Kilojoules,
    ThermalCalories,
    FoodCalories,
    BritishThermalUnits,
    KilowattHours,
    Watts,
    Kilowatts,
    Horsepower,
    Pascals,
    Kilopascals,
    Bars,
    Atmospheres,
    PoundsPerSquareInch,
    MillimetersOfMercury,
    Celsius,
    Fahrenheit,
    Kelvin,
    Microseconds,
    Milliseconds,
    Seconds,
    Minutes,
    Hours,
    Days,
    Weeks,
    Years,
    CentimetersPerSecond,
    MetersPerSecond,
    FeetPerSecond,
    KilometersPerHour,
    MilesPerHour,
    Knots,
    Mach,
    Milliliters,
    Liters,
    CubicCentimeters,
    CubicMeters,
    CubicInches,
    CubicFeet,
    GallonsUs,
    GallonsUk,
    FluidOuncesUs,
    FluidOuncesUk,
    Milligrams,
    Grams,
    Kilograms,
    Carats,
    Ounces,
    Pounds,
    Stone,
    ShortTons,
    LongTons,
    TroyOunces,
    Centigrams,
    Dekagrams,
}

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub id: UnitId,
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
        id: UnitId::Degrees,
        name: "Degrees",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Angle,
        id: UnitId::Radians,
        name: "Radians",
        scale: Scale::Radian,
    },
    Unit {
        category: Category::Angle,
        id: UnitId::Grads,
        name: "Grads",
        scale: Scale::Mul("0.9"),
    },
];

const LENGTH: [Unit; 9] = [
    Unit {
        category: Category::Length,
        id: UnitId::Millimeters,
        name: "Millimeters",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Length,
        id: UnitId::Centimeters,
        name: "Centimeters",
        scale: Scale::Mul("0.01"),
    },
    Unit {
        category: Category::Length,
        id: UnitId::Meters,
        name: "Meters",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Length,
        id: UnitId::Kilometers,
        name: "Kilometers",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Length,
        id: UnitId::Inches,
        name: "Inches",
        scale: Scale::Mul("0.0254"),
    },
    Unit {
        category: Category::Length,
        id: UnitId::Feet,
        name: "Feet",
        scale: Scale::Mul("0.3048"),
    },
    Unit {
        category: Category::Length,
        id: UnitId::Yards,
        name: "Yards",
        scale: Scale::Mul("0.9144"),
    },
    Unit {
        category: Category::Length,
        id: UnitId::Miles,
        name: "Miles",
        scale: Scale::Mul("1609.344"),
    },
    Unit {
        category: Category::Length,
        id: UnitId::NauticalMiles,
        name: "Nautical miles",
        scale: Scale::Mul("1852"),
    },
];

const AREA: [Unit; 8] = [
    Unit {
        category: Category::Area,
        id: UnitId::SquareCentimeters,
        name: "Square centimeters",
        scale: Scale::Mul("0.0001"),
    },
    Unit {
        category: Category::Area,
        id: UnitId::SquareMeters,
        name: "Square meters",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Area,
        id: UnitId::Hectares,
        name: "Hectares",
        scale: Scale::Mul("10000"),
    },
    Unit {
        category: Category::Area,
        id: UnitId::SquareKilometers,
        name: "Square kilometers",
        scale: Scale::Mul("1000000"),
    },
    Unit {
        category: Category::Area,
        id: UnitId::SquareInches,
        name: "Square inches",
        scale: Scale::Mul("0.00064516"),
    },
    Unit {
        category: Category::Area,
        id: UnitId::SquareFeet,
        name: "Square feet",
        scale: Scale::Mul("0.09290304"),
    },
    Unit {
        category: Category::Area,
        id: UnitId::Acres,
        name: "Acres",
        scale: Scale::Mul("4046.8564224"),
    },
    Unit {
        category: Category::Area,
        id: UnitId::SquareMiles,
        name: "Square miles",
        scale: Scale::Mul("2589988.110336"),
    },
];

const ENERGY: [Unit; 6] = [
    Unit {
        category: Category::Energy,
        id: UnitId::Joules,
        name: "Joules",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Energy,
        id: UnitId::Kilojoules,
        name: "Kilojoules",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Energy,
        id: UnitId::ThermalCalories,
        name: "Thermal calories",
        scale: Scale::Mul("4.184"),
    },
    Unit {
        category: Category::Energy,
        id: UnitId::FoodCalories,
        name: "Food calories",
        scale: Scale::Mul("4184"),
    },
    Unit {
        category: Category::Energy,
        id: UnitId::BritishThermalUnits,
        name: "British thermal units",
        scale: Scale::Mul("1055.05585262"),
    },
    Unit {
        category: Category::Energy,
        id: UnitId::KilowattHours,
        name: "Kilowatt-hours",
        scale: Scale::Mul("3600000"),
    },
];

const POWER: [Unit; 3] = [
    Unit {
        category: Category::Power,
        id: UnitId::Watts,
        name: "Watts",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Power,
        id: UnitId::Kilowatts,
        name: "Kilowatts",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Power,
        id: UnitId::Horsepower,
        name: "Horsepower",
        scale: Scale::Mul("745.69987158227022"),
    },
];

const PRESSURE: [Unit; 6] = [
    Unit {
        category: Category::Pressure,
        id: UnitId::Pascals,
        name: "Pascals",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Pressure,
        id: UnitId::Kilopascals,
        name: "Kilopascals",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Pressure,
        id: UnitId::Bars,
        name: "Bars",
        scale: Scale::Mul("100000"),
    },
    Unit {
        category: Category::Pressure,
        id: UnitId::Atmospheres,
        name: "Atmospheres",
        scale: Scale::Mul("101325"),
    },
    Unit {
        category: Category::Pressure,
        id: UnitId::PoundsPerSquareInch,
        name: "Pounds per square inch",
        scale: Scale::Mul("6894.757293168361"),
    },
    Unit {
        category: Category::Pressure,
        id: UnitId::MillimetersOfMercury,
        name: "Millimeters of mercury",
        scale: Scale::Mul("133.322387415"),
    },
];

const TEMPERATURE: [Unit; 3] = [
    Unit {
        category: Category::Temperature,
        id: UnitId::Celsius,
        name: "Celsius",
        scale: Scale::Celsius,
    },
    Unit {
        category: Category::Temperature,
        id: UnitId::Fahrenheit,
        name: "Fahrenheit",
        scale: Scale::Fahrenheit,
    },
    Unit {
        category: Category::Temperature,
        id: UnitId::Kelvin,
        name: "Kelvin",
        scale: Scale::Kelvin,
    },
];

const TIME: [Unit; 8] = [
    Unit {
        category: Category::Time,
        id: UnitId::Microseconds,
        name: "Microseconds",
        scale: Scale::Mul("0.000001"),
    },
    Unit {
        category: Category::Time,
        id: UnitId::Milliseconds,
        name: "Milliseconds",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Time,
        id: UnitId::Seconds,
        name: "Seconds",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Time,
        id: UnitId::Minutes,
        name: "Minutes",
        scale: Scale::Mul("60"),
    },
    Unit {
        category: Category::Time,
        id: UnitId::Hours,
        name: "Hours",
        scale: Scale::Mul("3600"),
    },
    Unit {
        category: Category::Time,
        id: UnitId::Days,
        name: "Days",
        scale: Scale::Mul("86400"),
    },
    Unit {
        category: Category::Time,
        id: UnitId::Weeks,
        name: "Weeks",
        scale: Scale::Mul("604800"),
    },
    Unit {
        category: Category::Time,
        id: UnitId::Years,
        name: "Years",
        scale: Scale::Mul("31536000"),
    },
];

const VELOCITY: [Unit; 7] = [
    Unit {
        category: Category::Velocity,
        id: UnitId::CentimetersPerSecond,
        name: "Centimeters per second",
        scale: Scale::Mul("0.01"),
    },
    Unit {
        category: Category::Velocity,
        id: UnitId::MetersPerSecond,
        name: "Meters per second",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Velocity,
        id: UnitId::FeetPerSecond,
        name: "Feet per second",
        scale: Scale::Mul("0.3048"),
    },
    Unit {
        category: Category::Velocity,
        id: UnitId::KilometersPerHour,
        name: "Kilometers per hour",
        scale: Scale::Ratio(5, 18),
    },
    Unit {
        category: Category::Velocity,
        id: UnitId::MilesPerHour,
        name: "Miles per hour",
        scale: Scale::Ratio(1609344, 3600000),
    },
    Unit {
        category: Category::Velocity,
        id: UnitId::Knots,
        name: "Knots",
        scale: Scale::Ratio(1852, 3600),
    },
    Unit {
        category: Category::Velocity,
        id: UnitId::Mach,
        name: "Mach",
        scale: Scale::Mul("340.29"),
    },
];

const VOLUME: [Unit; 10] = [
    Unit {
        category: Category::Volume,
        id: UnitId::Milliliters,
        name: "Milliliters",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::Liters,
        name: "Liters",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::CubicCentimeters,
        name: "Cubic centimeters",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::CubicMeters,
        name: "Cubic meters",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::CubicInches,
        name: "Cubic inches",
        scale: Scale::Mul("0.016387064"),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::CubicFeet,
        name: "Cubic feet",
        scale: Scale::Mul("28.316846592"),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::GallonsUs,
        name: "Gallons (US)",
        scale: Scale::Mul("3.785411784"),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::GallonsUk,
        name: "Gallons (UK)",
        scale: Scale::Mul("4.54609"),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::FluidOuncesUs,
        name: "Fluid ounces (US)",
        scale: Scale::Ratio(3785411784, 128000000000),
    },
    Unit {
        category: Category::Volume,
        id: UnitId::FluidOuncesUk,
        name: "Fluid ounces (UK)",
        scale: Scale::Ratio(454609, 16000000),
    },
];

const WEIGHT: [Unit; 12] = [
    Unit {
        category: Category::Weight,
        id: UnitId::Milligrams,
        name: "Milligrams",
        scale: Scale::Mul("0.001"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::Grams,
        name: "Grams",
        scale: Scale::Mul("1"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::Kilograms,
        name: "Kilograms",
        scale: Scale::Mul("1000"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::Carats,
        name: "Carats",
        scale: Scale::Mul("0.2"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::Ounces,
        name: "Ounces",
        scale: Scale::Mul("28.349523125"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::Pounds,
        name: "Pounds",
        scale: Scale::Mul("453.59237"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::Stone,
        name: "Stone",
        scale: Scale::Mul("6350.29318"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::ShortTons,
        name: "Short tons",
        scale: Scale::Mul("907184.74"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::LongTons,
        name: "Long tons",
        scale: Scale::Mul("1016046.9088"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::TroyOunces,
        name: "Troy ounces",
        scale: Scale::Mul("31.1034768"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::Centigrams,
        name: "Centigrams",
        scale: Scale::Mul("0.01"),
    },
    Unit {
        category: Category::Weight,
        id: UnitId::Dekagrams,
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
    fn stable_units_and_english_lookup() {
        let mut ids = std::collections::HashSet::new();
        // UnitId declaration order follows the original conversion tables.
        let mut expected = 0;
        for table in [
            &ANGLE[..],
            &LENGTH,
            &AREA,
            &ENERGY,
            &POWER,
            &PRESSURE,
            &TEMPERATURE,
            &TIME,
            &VELOCITY,
            &VOLUME,
            &WEIGHT,
        ] {
            for unit in table {
                assert_eq!(unit.id as usize, expected);
                expected += 1;
                let key: String = unit
                    .name
                    .chars()
                    .filter(char::is_ascii_alphabetic)
                    .collect();
                assert!(key.eq_ignore_ascii_case(&format!("{:?}", unit.id)));
            }
        }
        assert_eq!(Category::all().len(), 11);
        for &category in Category::all() {
            for unit in units(category) {
                assert_eq!(unit.category, category);
                assert!(ids.insert(unit.id));
                assert_eq!(find_unit(category, unit.name).unwrap().id, unit.id);
            }
        }
        assert_eq!(ids.len(), 75);
        assert_eq!(units(Category::Length)[2].id, UnitId::Meters);
        assert_eq!(units(Category::Length)[4].id, UnitId::Inches);
        assert_eq!(
            conv(Category::Volume, "128", "Fluid ounces (US)", "Gallons (US)"),
            n("1")
        );
        assert_eq!(
            conv(Category::Volume, "160", "Fluid ounces (UK)", "Gallons (UK)"),
            n("1")
        );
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
