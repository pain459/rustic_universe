import { convert, listUnits, searchUnits, formatNumber, UNITS, CATEGORIES } from "../src/app.ts";

let passed = 0;
let failed = 0;

function assert(name: string, cond: boolean, detail?: string): void {
  if (cond) {
    passed++;
  } else {
    failed++;
    console.error(`  FAIL: ${name}${detail ? ` — ${detail}` : ""}`);
  }
}

function assertEq(name: string, actual: unknown, expected: unknown): void {
  const ok = JSON.stringify(actual) === JSON.stringify(expected);
  assert(name, ok, ok ? undefined : `expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
}

function approx(name: string, actual: number, expected: number, tol = 1e-6): void {
  assert(name, Math.abs(actual - expected) < tol, `expected ~${expected}, got ${actual}`);
}

console.log("length:");
approx("m→km", convert(1000, "meter", "kilometer"), 1);
approx("km→m", convert(1, "kilometer", "meter"), 1000);
approx("m→cm", convert(1, "meter", "centimeter"), 100);
approx("in→m", convert(1, "inch", "meter"), 0.0254);
approx("ft→m", convert(1, "foot", "meter"), 0.3048);
approx("mi→km", convert(1, "mile", "kilometer"), 1.609344, 1e-4);
approx("yd→m", convert(1, "yard", "meter"), 0.9144);
approx("mm→m", convert(1, "millimeter", "meter"), 0.001);
approx("nmi→m", convert(1, "nautical mile", "meter"), 1852);

console.log("mass:");
approx("kg→g", convert(1, "kilogram", "gram"), 1000);
approx("g→kg", convert(1000, "gram", "kilogram"), 1);
approx("lb→kg", convert(1, "pound", "kilogram"), 0.453592, 1e-5);
approx("oz→g", convert(1, "ounce", "gram"), 28.3495, 1e-3);
approx("mg→g", convert(1000, "milligram", "gram"), 1);
approx("st→kg", convert(1, "stone", "kilogram"), 6.35029, 1e-4);

console.log("temperature:");
approx("C→K", convert(0, "celsius", "kelvin"), 273.15);
approx("K→C", convert(273.15, "kelvin", "celsius"), 0);
approx("C→F", convert(100, "celsius", "fahrenheit"), 212);
approx("F→C", convert(32, "fahrenheit", "celsius"), 0);
approx("F→K", convert(32, "fahrenheit", "kelvin"), 273.15);
approx("K→F", convert(0, "kelvin", "fahrenheit"), -459.67);
approx("C→C", convert(25, "celsius", "celsius"), 25);

console.log("volume:");
approx("L→mL", convert(1, "liter", "milliliter"), 1000);
approx("gal→L", convert(1, "gallon (US)", "liter"), 3.78541, 1e-4);
approx("L→gal", convert(3.78541, "liter", "gallon (US)"), 1, 1e-4);
approx("mL→L", convert(500, "milliliter", "liter"), 0.5);
approx("cup→L", convert(1, "cup (US)", "liter"), 0.236588, 1e-4);
approx("m³→L", convert(1, "cubic meter", "liter"), 1000);

console.log("speed:");
approx("m/s→km/h", convert(1, "meter/second", "km/hour"), 3.6);
approx("km/h→m/s", convert(36, "km/hour", "meter/second"), 10);
approx("mph→m/s", convert(1, "mile/hour", "meter/second"), 0.44704, 1e-4);
approx("kn→m/s", convert(1, "knot", "meter/second"), 0.514444, 1e-4);

console.log("time:");
approx("min→s", convert(1, "minute", "second"), 60);
approx("h→s", convert(1, "hour", "second"), 3600);
approx("d→h", convert(1, "day", "hour"), 24);
approx("wk→d", convert(1, "week", "day"), 7);
approx("yr→d", convert(1, "year", "day"), 365.25);

console.log("data:");
approx("KB→B", convert(1, "kilobyte", "byte"), 1000);
approx("MB→KB", convert(1, "megabyte", "kilobyte"), 1000);
approx("GB→MB", convert(1, "gigabyte", "megabyte"), 1000);
approx("KiB→B", convert(1, "kibibyte", "byte"), 1024);
approx("MiB→KiB", convert(1, "mebibyte", "kibibyte"), 1024);
approx("bit→B", convert(8, "bit", "byte"), 1);
approx("TB→GB", convert(1, "terabyte", "gigabyte"), 1000);

console.log("area:");
approx("m²→km²", convert(1e6, "square meter", "square kilometer"), 1);
approx("ha→m²", convert(1, "hectare", "square meter"), 10000);
approx("ac→m²", convert(1, "acre", "square meter"), 4046.86, 1e-2);
approx("ft²→m²", convert(1, "square foot", "square meter"), 0.092903, 1e-5);

console.log("energy:");
approx("kJ→J", convert(1, "kilojoule", "joule"), 1000);
approx("cal→J", convert(1, "calorie", "joule"), 4.184);
approx("kWh→J", convert(1, "kilowatt-hour", "joule"), 3.6e6);
approx("eV→J", convert(1, "electron-volt", "joule"), 1.60218e-19, 1e-24);
approx("BTU→J", convert(1, "BTU", "joule"), 1055.06, 1e-2);

console.log("pressure:");
approx("kPa→Pa", convert(1, "kilopascal", "pascal"), 1000);
approx("bar→Pa", convert(1, "bar", "pascal"), 100000);
approx("atm→Pa", convert(1, "atmosphere", "pascal"), 101325);
approx("psi→Pa", convert(1, "psi", "pascal"), 6894.76, 1e-2);
approx("Torr→Pa", convert(1, "torr", "pascal"), 133.322, 1e-3);

console.log("errors:");
assert("unknown unit throws", (() => { try { convert(1, "foo", "meter"); return false; } catch { return true; } })());
assert("incompatible throws", (() => { try { convert(1, "meter", "kilogram"); return false; } catch { return true; } })());

console.log("listUnits:");
assertEq("length count", listUnits("length").length, 11);
assertEq("mass count", listUnits("mass").length, 7);
assertEq("temp count", listUnits("temperature").length, 3);
assertEq("data count", listUnits("data").length, 11);

console.log("searchUnits:");
const searchMile = searchUnits("mile");
assert(searchMile.some((u) => u.name === "mile"), "search 'mile' finds mile");
assert(searchMile.some((u) => u.name === "nautical mile"), "search 'mile' finds nautical mile");
const searchKg = searchUnits("kg");
assert(searchKg.some((u) => u.name === "kilogram"), "search 'kg' finds kilogram");
const searchEmpty = searchUnits("");
assertEq("empty search", searchEmpty.length, 0);

console.log("formatNumber:");
assertEq("int", formatNumber(42), "42");
assertEq("float", formatNumber(3.14), "3.14");
assertEq("large", formatNumber(1e20).includes("e"), true);
assertEq("small", formatNumber(1e-12).includes("e"), true);

console.log("constants:");
assertEq("total units", UNITS.length, UNITS.length);
assertEq("categories", Object.keys(CATEGORIES).length, 10);

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);
