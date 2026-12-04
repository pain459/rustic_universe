# Unit Converter

A unit converter with a pure Rust engine and a TypeScript web UI.
The engine is a zero-dependency library crate; the web UI is a standalone
TypeScript mirror of the same engine.

## Features

### Unit Categories

| Category | Units | Base Unit |
|---|---|---|
| Length | meter, kilometer, centimeter, millimeter, mile, yard, foot, inch, nautical mile, parsec, light year | meter |
| Mass | kilogram, gram, milligram, ounce, pound, ton, stone | kilogram |
| Temperature | celsius, fahrenheit, kelvin | kelvin (offset + scale) |
| Volume | liter, milliliter, gallon (US/UK), pint (US/UK), cup, tablespoon, teaspoon, cubic meter | liter |
| Speed | m/s, km/h, mph, knot, mach | m/s |
| Time | second, minute, hour, day, week, month, year | second |
| Data | bit, byte, KB, MB, GB, TB, PB, KiB, MiB, GiB, TiB | byte |
| Area | m², km², hectare, acre, ft², mi² | m² |
| Energy | joule, kJ, calorie, kcal, Wh, kWh, eV, BTU | joule |
| Pressure | Pa, kPa, bar, atm, psi, Torr | pascal |

**74 units** across **10 categories**.

### Conversion

`convert(value, from_unit, to_unit)` converts via the category's base unit.
Temperature uses offset + scale (not a simple multiplier). Returns an error
for unknown units or incompatible categories.

### Search

`search_units(query)` does fuzzy matching on unit names, symbols, and
category names. Type "mile" to find both "mile" and "nautical mile".

### List

`list_units(category)` returns all units in a category with name, symbol,
and base-unit conversion factor.

## Architecture

Two layers:

- **`src/lib.rs`** — pure Rust engine (no UI, no I/O, no dependencies).
  Unit table, conversion logic, search. Fully unit-tested in isolation.
- **`web/src/app.ts`** — TypeScript web UI. Contains a standalone mirror of
  the Rust engine (unit table, conversion, search) so the web UI works
  without shelling out to a Rust CLI. Category tabs, unit search, from/to
  selects, swap button, live result display.

## Run

### Web UI

```sh
cd unit_converter/web
npm install
npm run build    # bundles app.ts → app.js via esbuild
npm run serve    # serves on http://localhost:8082
```

## Test

```sh
# Rust engine
cargo test -p unit_converter

# TypeScript engine + UI (74 tests)
cd unit_converter/web
npm test
```

## Using the Rust engine as a library

```rust
use unit_converter::{convert, list_units, search_units};

// Convert 1 mile to kilometers
let km = convert(1.0, "mile", "kilometer").unwrap();
println!("1 mi = {} km", km); // 1.609344

// Temperature (special handling)
let f = convert(100.0, "celsius", "fahrenheit").unwrap();
println!("100°C = {}°F", f); // 212

// List all length units
for u in list_units("length") {
    println!("{} ({})", u.name, u.symbol);
}

// Search
for u in search_units("gal") {
    println!("{} — {} ({})", u.name, u.symbol, u.category);
}
```
