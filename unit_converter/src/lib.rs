//! # `unit_converter`
//!
//! A pure Rust, zero-dependency unit converter library.
//!
//! Supports 9 unit categories: length, mass, temperature, volume, speed,
//! time, data, area, energy, and pressure. Conversions go through a
//! per-category base unit; temperature uses an offset+scale model.
//!
//! # Example
//!
//! ```
//! use unit_converter::{convert, list_units, search_units, Category};
//!
//! // Convert 10 miles to kilometers.
//! let km = convert(10.0, "mile", "kilometer").unwrap();
//! assert!((km - 16.09344).abs() < 1e-9);
//!
//! // Temperature conversion (offset + scale).
//! let c = convert(212.0, "fahrenheit", "celsius").unwrap();
//! assert!((c - 100.0).abs() < 1e-9);
//!
//! // List all units in a category.
//! let units = list_units(Category::Length);
//! assert!(!units.is_empty());
//!
//! // Fuzzy search across all categories.
//! let hits = search_units("km");
//! assert!(!hits.is_empty());
//! ```

use std::fmt;

/// A category of units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    /// Length (base unit: meter).
    Length,
    /// Mass (base unit: kilogram).
    Mass,
    /// Temperature (base unit: kelvin, offset conversions).
    Temperature,
    /// Volume (base unit: cubic meter).
    Volume,
    /// Speed (base unit: meter per second).
    Speed,
    /// Time (base unit: second).
    Time,
    /// Data (base unit: bit).
    Data,
    /// Area (base unit: square meter).
    Area,
    /// Energy (base unit: joule).
    Energy,
    /// Pressure (base unit: pascal).
    Pressure,
}

impl Category {
    /// Returns the category name as a string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Category::Length => "length",
            Category::Mass => "mass",
            Category::Temperature => "temperature",
            Category::Volume => "volume",
            Category::Speed => "speed",
            Category::Time => "time",
            Category::Data => "data",
            Category::Area => "area",
            Category::Energy => "energy",
            Category::Pressure => "pressure",
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An error returned by conversion and lookup operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConversionError {
    /// The unit name was not found in any category.
    UnknownUnit(String),
    /// The two units belong to different categories.
    IncompatibleCategories {
        /// The category of the source unit.
        from: Category,
        /// The category of the target unit.
        to: Category,
    },
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConversionError::UnknownUnit(name) => {
                write!(f, "unknown unit: {name}")
            }
            ConversionError::IncompatibleCategories { from, to } => {
                write!(f, "incompatible categories: {from} and {to}")
            }
        }
    }
}

impl std::error::Error for ConversionError {}

/// Public information about a unit.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitInfo {
    /// The unit name (e.g. `"kilometer"`).
    pub name: &'static str,
    /// The unit symbol (e.g. `"km"`).
    pub symbol: &'static str,
    /// The unit's category.
    pub category: Category,
    /// Multiplicative factor to the base unit.
    pub base_factor: f64,
    /// Additive offset to the base unit (temperature only).
    pub base_offset: f64,
}

/// A unit definition used internally for lookups.
#[derive(Debug, Clone, Copy)]
struct Unit {
    name: &'static str,
    symbol: &'static str,
    category: Category,
    base_factor: f64,
    base_offset: f64,
}

impl Unit {
    fn info(&self) -> UnitInfo {
        UnitInfo {
            name: self.name,
            symbol: self.symbol,
            category: self.category,
            base_factor: self.base_factor,
            base_offset: self.base_offset,
        }
    }
}

const L: Category = Category::Length;
const M: Category = Category::Mass;
const T: Category = Category::Temperature;
const V: Category = Category::Volume;
const S: Category = Category::Speed;
const TI: Category = Category::Time;
const D: Category = Category::Data;
const A: Category = Category::Area;
const E: Category = Category::Energy;
const P: Category = Category::Pressure;

/// All known units, grouped by category.
const UNITS: &[Unit] = &[
    // Length (base: meter)
    Unit { name: "millimeter", symbol: "mm", category: L, base_factor: 0.001, base_offset: 0.0 },
    Unit { name: "centimeter", symbol: "cm", category: L, base_factor: 0.01, base_offset: 0.0 },
    Unit { name: "meter", symbol: "m", category: L, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "kilometer", symbol: "km", category: L, base_factor: 1000.0, base_offset: 0.0 },
    Unit { name: "inch", symbol: "in", category: L, base_factor: 0.0254, base_offset: 0.0 },
    Unit { name: "foot", symbol: "ft", category: L, base_factor: 0.3048, base_offset: 0.0 },
    Unit { name: "yard", symbol: "yd", category: L, base_factor: 0.9144, base_offset: 0.0 },
    Unit { name: "mile", symbol: "mi", category: L, base_factor: 1609.344, base_offset: 0.0 },
    Unit { name: "nautical_mile", symbol: "nmi", category: L, base_factor: 1852.0, base_offset: 0.0 },
    Unit { name: "light_year", symbol: "ly", category: L, base_factor: 9.4607e15, base_offset: 0.0 },
    Unit { name: "parsec", symbol: "pc", category: L, base_factor: 3.0857e16, base_offset: 0.0 },

    // Mass (base: kilogram)
    Unit { name: "milligram", symbol: "mg", category: M, base_factor: 0.000_001, base_offset: 0.0 },
    Unit { name: "gram", symbol: "g", category: M, base_factor: 0.001, base_offset: 0.0 },
    Unit { name: "kilogram", symbol: "kg", category: M, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "tonne", symbol: "t", category: M, base_factor: 1000.0, base_offset: 0.0 },
    Unit { name: "ounce", symbol: "oz", category: M, base_factor: 0.028_349_523_125, base_offset: 0.0 },
    Unit { name: "pound", symbol: "lb", category: M, base_factor: 0.453_592_37, base_offset: 0.0 },
    Unit { name: "stone", symbol: "st", category: M, base_factor: 6.350_293_18, base_offset: 0.0 },

    // Temperature (base: kelvin, offset + scale)
    Unit { name: "celsius", symbol: "°C", category: T, base_factor: 1.0, base_offset: 273.15 },
    Unit { name: "fahrenheit", symbol: "°F", category: T, base_factor: 5.0 / 9.0, base_offset: 459.67 * 5.0 / 9.0 },
    Unit { name: "kelvin", symbol: "K", category: T, base_factor: 1.0, base_offset: 0.0 },

    // Volume (base: cubic meter)
    Unit { name: "milliliter", symbol: "mL", category: V, base_factor: 0.000_001, base_offset: 0.0 },
    Unit { name: "liter", symbol: "L", category: V, base_factor: 0.001, base_offset: 0.0 },
    Unit { name: "cubic_meter", symbol: "m³", category: V, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "teaspoon_us", symbol: "tsp", category: V, base_factor: 0.000_004_928_92, base_offset: 0.0 },
    Unit { name: "tablespoon_us", symbol: "tbsp", category: V, base_factor: 0.000_014_786_8, base_offset: 0.0 },
    Unit { name: "cup_us", symbol: "cup", category: V, base_factor: 0.000_236_588_236_5, base_offset: 0.0 },
    Unit { name: "pint_us", symbol: "pt", category: V, base_factor: 0.000_473_176_473, base_offset: 0.0 },
    Unit { name: "gallon_us", symbol: "gal", category: V, base_factor: 0.003_785_411_784, base_offset: 0.0 },
    Unit { name: "pint_uk", symbol: "pt_uk", category: V, base_factor: 0.000_568_261_25, base_offset: 0.0 },
    Unit { name: "gallon_uk", symbol: "gal_uk", category: V, base_factor: 0.004_546_09, base_offset: 0.0 },

    // Speed (base: meter per second)
    Unit { name: "meter_per_second", symbol: "m/s", category: S, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "kilometer_per_hour", symbol: "km/h", category: S, base_factor: 0.277_777_777_777_777_8, base_offset: 0.0 },
    Unit { name: "mile_per_hour", symbol: "mph", category: S, base_factor: 0.44704, base_offset: 0.0 },
    Unit { name: "knot", symbol: "kn", category: S, base_factor: 0.514_444, base_offset: 0.0 },
    Unit { name: "mach", symbol: "ma", category: S, base_factor: 340.29, base_offset: 0.0 },

    // Time (base: second)
    Unit { name: "millisecond", symbol: "ms", category: TI, base_factor: 0.001, base_offset: 0.0 },
    Unit { name: "second", symbol: "s", category: TI, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "minute", symbol: "min", category: TI, base_factor: 60.0, base_offset: 0.0 },
    Unit { name: "hour", symbol: "h", category: TI, base_factor: 3600.0, base_offset: 0.0 },
    Unit { name: "day", symbol: "d", category: TI, base_factor: 86400.0, base_offset: 0.0 },
    Unit { name: "week", symbol: "wk", category: TI, base_factor: 604_800.0, base_offset: 0.0 },
    Unit { name: "year", symbol: "yr", category: TI, base_factor: 31_557_600.0, base_offset: 0.0 },

    // Data (base: bit)
    Unit { name: "bit", symbol: "b", category: D, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "byte", symbol: "B", category: D, base_factor: 8.0, base_offset: 0.0 },
    Unit { name: "kilobyte", symbol: "KB", category: D, base_factor: 8000.0, base_offset: 0.0 },
    Unit { name: "megabyte", symbol: "MB", category: D, base_factor: 8_000_000.0, base_offset: 0.0 },
    Unit { name: "gigabyte", symbol: "GB", category: D, base_factor: 8_000_000_000.0, base_offset: 0.0 },
    Unit { name: "terabyte", symbol: "TB", category: D, base_factor: 8e9 * 1000.0, base_offset: 0.0 },
    Unit { name: "petabyte", symbol: "PB", category: D, base_factor: 8e9 * 1_000_000.0, base_offset: 0.0 },
    Unit { name: "kibibyte", symbol: "KiB", category: D, base_factor: 8.0 * 1024.0, base_offset: 0.0 },
    Unit { name: "mebibyte", symbol: "MiB", category: D, base_factor: 8.0 * 1024.0 * 1024.0, base_offset: 0.0 },
    Unit { name: "gibibyte", symbol: "GiB", category: D, base_factor: 8.0 * 1024.0 * 1024.0 * 1024.0, base_offset: 0.0 },
    Unit { name: "tebibyte", symbol: "TiB", category: D, base_factor: 8.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0, base_offset: 0.0 },

    // Area (base: square meter)
    Unit { name: "square_meter", symbol: "m²", category: A, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "square_kilometer", symbol: "km²", category: A, base_factor: 1_000_000.0, base_offset: 0.0 },
    Unit { name: "hectare", symbol: "ha", category: A, base_factor: 10000.0, base_offset: 0.0 },
    Unit { name: "acre", symbol: "ac", category: A, base_factor: 4_046.856_422_4, base_offset: 0.0 },
    Unit { name: "square_foot", symbol: "ft²", category: A, base_factor: 0.092_903_04, base_offset: 0.0 },
    Unit { name: "square_mile", symbol: "mi²", category: A, base_factor: 2_589_988.110_336, base_offset: 0.0 },

    // Energy (base: joule)
    Unit { name: "joule", symbol: "J", category: E, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "kilojoule", symbol: "kJ", category: E, base_factor: 1000.0, base_offset: 0.0 },
    Unit { name: "calorie", symbol: "cal", category: E, base_factor: 4.184, base_offset: 0.0 },
    Unit { name: "kilocalorie", symbol: "kcal", category: E, base_factor: 4184.0, base_offset: 0.0 },
    Unit { name: "watt_hour", symbol: "Wh", category: E, base_factor: 3600.0, base_offset: 0.0 },
    Unit { name: "kilowatt_hour", symbol: "kWh", category: E, base_factor: 3_600_000.0, base_offset: 0.0 },
    Unit { name: "electron_volt", symbol: "eV", category: E, base_factor: 1.602_176_634e-19, base_offset: 0.0 },
    Unit { name: "btu", symbol: "BTU", category: E, base_factor: 1_055.055_852_62, base_offset: 0.0 },

    // Pressure (base: pascal)
    Unit { name: "pascal", symbol: "Pa", category: P, base_factor: 1.0, base_offset: 0.0 },
    Unit { name: "kilopascal", symbol: "kPa", category: P, base_factor: 1000.0, base_offset: 0.0 },
    Unit { name: "bar", symbol: "bar", category: P, base_factor: 100_000.0, base_offset: 0.0 },
    Unit { name: "atmosphere", symbol: "atm", category: P, base_factor: 101_325.0, base_offset: 0.0 },
    Unit { name: "psi", symbol: "psi", category: P, base_factor: 6_894.757_293_168, base_offset: 0.0 },
    Unit { name: "torr", symbol: "Torr", category: P, base_factor: 133.322_368_421, base_offset: 0.0 },
];

/// Looks up a unit by name.
fn find_unit(name: &str) -> Option<&'static Unit> {
    UNITS.iter().find(|u| u.name == name)
}

/// Converts `value` from `from_unit` to `to_unit`.
///
/// Temperature conversions use an offset+scale model through kelvin:
/// `kelvin = value * factor + offset`, then the result is
/// `(kelvin - to_offset) / to_factor`.
///
/// # Errors
///
/// Returns `Err(ConversionError::UnknownUnit)` if either unit name is
/// not recognized, or `Err(ConversionError::IncompatibleCategories)` if
/// the two units belong to different categories.
pub fn convert(value: f64, from_unit: &str, to_unit: &str) -> Result<f64, ConversionError> {
    let from = find_unit(from_unit)
        .ok_or_else(|| ConversionError::UnknownUnit(from_unit.to_string()))?;
    let to = find_unit(to_unit)
        .ok_or_else(|| ConversionError::UnknownUnit(to_unit.to_string()))?;

    if from.category != to.category {
        return Err(ConversionError::IncompatibleCategories {
            from: from.category,
            to: to.category,
        });
    }

    let base = value * from.base_factor + from.base_offset;
    let result = (base - to.base_offset) / to.base_factor;
    Ok(result)
}

/// Returns all units in the given category.
pub fn list_units(category: Category) -> Vec<UnitInfo> {
    UNITS.iter().filter(|u| u.category == category).map(Unit::info).collect()
}

/// Searches for units whose name or symbol contains `query`
/// (case-insensitive).
pub fn search_units(query: &str) -> Vec<UnitInfo> {
    let q = query.to_ascii_lowercase();
    UNITS.iter()
        .filter(|u| {
            u.name.to_ascii_lowercase().contains(&q)
                || u.symbol.to_ascii_lowercase().contains(&q)
        })
        .map(Unit::info)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    // Length
    #[test]
    fn test_length_meter_to_kilometer() {
        assert!(approx(convert(1000.0, "meter", "kilometer").unwrap(), 1.0));
    }

    #[test]
    fn test_length_mile_to_kilometer() {
        assert!(approx(convert(10.0, "mile", "kilometer").unwrap(), 16.09344));
    }

    #[test]
    fn test_length_inch_to_meter() {
        assert!(approx(convert(1.0, "inch", "meter").unwrap(), 0.0254));
    }

    #[test]
    fn test_length_foot_to_meter() {
        assert!(approx(convert(1.0, "foot", "meter").unwrap(), 0.3048));
    }

    #[test]
    fn test_length_nautical_mile_to_meter() {
        assert!(approx(convert(1.0, "nautical_mile", "meter").unwrap(), 1852.0));
    }

    // Mass
    #[test]
    fn test_mass_kilogram_to_gram() {
        assert!(approx(convert(1.0, "kilogram", "gram").unwrap(), 1000.0));
    }

    #[test]
    fn test_mass_pound_to_kilogram() {
        assert!(approx(convert(1.0, "pound", "kilogram").unwrap(), 0.45359237));
    }

    #[test]
    fn test_mass_ounce_to_gram() {
        assert!(approx(convert(1.0, "ounce", "gram").unwrap(), 28.349523125));
    }

    // Temperature
    #[test]
    fn test_temperature_celsius_to_kelvin() {
        assert!(approx(convert(0.0, "celsius", "kelvin").unwrap(), 273.15));
    }

    #[test]
    fn test_temperature_fahrenheit_to_celsius() {
        assert!(approx(convert(212.0, "fahrenheit", "celsius").unwrap(), 100.0));
    }

    #[test]
    fn test_temperature_kelvin_to_celsius() {
        assert!(approx(convert(273.15, "kelvin", "celsius").unwrap(), 0.0));
    }

    // Volume
    #[test]
    fn test_volume_liter_to_cubic_meter() {
        assert!(approx(convert(1.0, "liter", "cubic_meter").unwrap(), 0.001));
    }

    #[test]
    fn test_volume_gallon_us_to_liter() {
        assert!(approx(convert(1.0, "gallon_us", "liter").unwrap(), 3.785411784));
    }

    // Speed
    #[test]
    fn test_speed_kmh_to_mps() {
        assert!(approx(convert(36.0, "kilometer_per_hour", "meter_per_second").unwrap(), 10.0));
    }

    #[test]
    fn test_speed_mph_to_mps() {
        assert!(approx(convert(1.0, "mile_per_hour", "meter_per_second").unwrap(), 0.44704));
    }

    // Time
    #[test]
    fn test_time_hour_to_second() {
        assert!(approx(convert(1.0, "hour", "second").unwrap(), 3600.0));
    }

    #[test]
    fn test_time_day_to_hour() {
        assert!(approx(convert(1.0, "day", "hour").unwrap(), 24.0));
    }

    // Data
    #[test]
    fn test_data_byte_to_bit() {
        assert!(approx(convert(1.0, "byte", "bit").unwrap(), 8.0));
    }

    #[test]
    fn test_data_kilobyte_to_byte() {
        assert!(approx(convert(1.0, "kilobyte", "byte").unwrap(), 1000.0));
    }

    #[test]
    fn test_data_kibibyte_to_byte() {
        assert!(approx(convert(1.0, "kibibyte", "byte").unwrap(), 1024.0));
    }

    // Area
    #[test]
    fn test_area_hectare_to_square_meter() {
        assert!(approx(convert(1.0, "hectare", "square_meter").unwrap(), 10000.0));
    }

    #[test]
    fn test_area_acre_to_square_meter() {
        assert!(approx(convert(1.0, "acre", "square_meter").unwrap(), 4046.8564224));
    }

    // Energy
    #[test]
    fn test_energy_kilowatt_hour_to_joule() {
        assert!(approx(convert(1.0, "kilowatt_hour", "joule").unwrap(), 3_600_000.0));
    }

    #[test]
    fn test_energy_calorie_to_joule() {
        assert!(approx(convert(1.0, "calorie", "joule").unwrap(), 4.184));
    }

    // Pressure
    #[test]
    fn test_pressure_atmosphere_to_pascal() {
        assert!(approx(convert(1.0, "atmosphere", "pascal").unwrap(), 101325.0));
    }

    #[test]
    fn test_pressure_psi_to_bar() {
        assert!(approx(convert(14.503773773022, "psi", "bar").unwrap(), 1.0));
    }

    // Error cases
    #[test]
    fn test_unknown_unit_from() {
        assert!(matches!(
            convert(1.0, "not_a_unit", "meter"),
            Err(ConversionError::UnknownUnit(_))
        ));
    }

    #[test]
    fn test_unknown_unit_to() {
        assert!(matches!(
            convert(1.0, "meter", "not_a_unit"),
            Err(ConversionError::UnknownUnit(_))
        ));
    }

    #[test]
    fn test_incompatible_categories() {
        assert!(matches!(
            convert(1.0, "meter", "kilogram"),
            Err(ConversionError::IncompatibleCategories { .. })
        ));
    }

    // Identity conversion
    #[test]
    fn test_identity_conversion() {
        assert!(approx(convert(42.0, "meter", "meter").unwrap(), 42.0));
    }

    // Negative values
    #[test]
    fn test_negative_temperature() {
        assert!(approx(convert(-40.0, "celsius", "fahrenheit").unwrap(), -40.0));
    }

    // list_units
    #[test]
    fn test_list_units_length() {
        let units = list_units(Category::Length);
        assert_eq!(units.len(), 11);
        assert!(units.iter().all(|u| u.category == Category::Length));
    }

    #[test]
    fn test_list_units_data() {
        let units = list_units(Category::Data);
        assert_eq!(units.len(), 11);
    }

    #[test]
    fn test_list_units_empty_for_other_category() {
        let units = list_units(Category::Pressure);
        assert_eq!(units.len(), 6);
    }

    // search_units
    #[test]
    fn test_search_units_by_name() {
        let hits = search_units("kilometer");
        assert!(hits.iter().any(|u| u.name == "kilometer"));
    }

    #[test]
    fn test_search_units_by_symbol() {
        let hits = search_units("km");
        assert!(hits.iter().any(|u| u.symbol == "km"));
    }

    #[test]
    fn test_search_units_case_insensitive() {
        let hits = search_units("KM");
        assert!(hits.iter().any(|u| u.symbol == "km"));
    }

    #[test]
    fn test_search_units_no_match() {
        let hits = search_units("zzzz_not_a_unit");
        assert!(hits.is_empty());
    }

    #[test]
    fn test_search_units_empty_query_matches_all() {
        let hits = search_units("");
        assert!(!hits.is_empty());
    }
}
