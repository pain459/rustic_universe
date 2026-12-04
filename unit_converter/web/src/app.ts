// ─── Unit Converter Engine (TypeScript mirror of Rust) ───────────────────────

type Category =
  | "length"
  | "mass"
  | "temperature"
  | "volume"
  | "speed"
  | "time"
  | "data"
  | "area"
  | "energy"
  | "pressure";

interface UnitInfo {
  name: string;
  symbol: string;
  category: Category;
  baseFactor: number;
  baseOffset: number;
}

const CATEGORIES: Record<Category, string> = {
  length: "Length",
  mass: "Mass",
  temperature: "Temperature",
  volume: "Volume",
  speed: "Speed",
  time: "Time",
  data: "Data",
  area: "Area",
  energy: "Energy",
  pressure: "Pressure",
};

const UNITS: UnitInfo[] = [
  // Length (base: meter)
  { name: "meter", symbol: "m", category: "length", baseFactor: 1, baseOffset: 0 },
  { name: "kilometer", symbol: "km", category: "length", baseFactor: 1000, baseOffset: 0 },
  { name: "centimeter", symbol: "cm", category: "length", baseFactor: 0.01, baseOffset: 0 },
  { name: "millimeter", symbol: "mm", category: "length", baseFactor: 0.001, baseOffset: 0 },
  { name: "mile", symbol: "mi", category: "length", baseFactor: 1609.344, baseOffset: 0 },
  { name: "yard", symbol: "yd", category: "length", baseFactor: 0.9144, baseOffset: 0 },
  { name: "foot", symbol: "ft", category: "length", baseFactor: 0.3048, baseOffset: 0 },
  { name: "inch", symbol: "in", category: "length", baseFactor: 0.0254, baseOffset: 0 },
  { name: "nautical mile", symbol: "nmi", category: "length", baseFactor: 1852, baseOffset: 0 },
  { name: "parsec", symbol: "pc", category: "length", baseFactor: 3.0857e16, baseOffset: 0 },
  { name: "light year", symbol: "ly", category: "length", baseFactor: 9.4607e15, baseOffset: 0 },

  // Mass (base: kilogram)
  { name: "kilogram", symbol: "kg", category: "mass", baseFactor: 1, baseOffset: 0 },
  { name: "gram", symbol: "g", category: "mass", baseFactor: 0.001, baseOffset: 0 },
  { name: "milligram", symbol: "mg", category: "mass", baseFactor: 0.000001, baseOffset: 0 },
  { name: "ounce", symbol: "oz", category: "mass", baseFactor: 0.0283495, baseOffset: 0 },
  { name: "pound", symbol: "lb", category: "mass", baseFactor: 0.453592, baseOffset: 0 },
  { name: "ton", symbol: "t", category: "mass", baseFactor: 1000, baseOffset: 0 },
  { name: "stone", symbol: "st", category: "mass", baseFactor: 6.35029, baseOffset: 0 },

  // Temperature (special: offset + scale)
  { name: "celsius", symbol: "°C", category: "temperature", baseFactor: 1, baseOffset: 273.15 },
  { name: "fahrenheit", symbol: "°F", category: "temperature", baseFactor: 5 / 9, baseOffset: 255.372 },
  { name: "kelvin", symbol: "K", category: "temperature", baseFactor: 1, baseOffset: 0 },

  // Volume (base: liter)
  { name: "liter", symbol: "L", category: "volume", baseFactor: 1, baseOffset: 0 },
  { name: "milliliter", symbol: "mL", category: "volume", baseFactor: 0.001, baseOffset: 0 },
  { name: "gallon (US)", symbol: "gal", category: "volume", baseFactor: 3.78541, baseOffset: 0 },
  { name: "gallon (UK)", symbol: "gal (UK)", category: "volume", baseFactor: 4.54609, baseOffset: 0 },
  { name: "pint (US)", symbol: "pt", category: "volume", baseFactor: 0.473176, baseOffset: 0 },
  { name: "pint (UK)", symbol: "pt (UK)", category: "volume", baseFactor: 0.568261, baseOffset: 0 },
  { name: "cup (US)", symbol: "cup", category: "volume", baseFactor: 0.236588, baseOffset: 0 },
  { name: "tablespoon (US)", symbol: "tbsp", category: "volume", baseFactor: 0.0147868, baseOffset: 0 },
  { name: "teaspoon (US)", symbol: "tsp", category: "volume", baseFactor: 0.00492892, baseOffset: 0 },
  { name: "cubic meter", symbol: "m³", category: "volume", baseFactor: 1000, baseOffset: 0 },

  // Speed (base: m/s)
  { name: "meter/second", symbol: "m/s", category: "speed", baseFactor: 1, baseOffset: 0 },
  { name: "km/hour", symbol: "km/h", category: "speed", baseFactor: 1 / 3.6, baseOffset: 0 },
  { name: "mile/hour", symbol: "mph", category: "speed", baseFactor: 0.44704, baseOffset: 0 },
  { name: "knot", symbol: "kn", category: "speed", baseFactor: 1852 / 3600, baseOffset: 0 },
  { name: "mach", symbol: "M", category: "speed", baseFactor: 343, baseOffset: 0 },

  // Time (base: second)
  { name: "second", symbol: "s", category: "time", baseFactor: 1, baseOffset: 0 },
  { name: "minute", symbol: "min", category: "time", baseFactor: 60, baseOffset: 0 },
  { name: "hour", symbol: "h", category: "time", baseFactor: 3600, baseOffset: 0 },
  { name: "day", symbol: "d", category: "time", baseFactor: 86400, baseOffset: 0 },
  { name: "week", symbol: "wk", category: "time", baseFactor: 604800, baseOffset: 0 },
  { name: "month", symbol: "mo", category: "time", baseFactor: 2629800, baseOffset: 0 },
  { name: "year", symbol: "yr", category: "time", baseFactor: 31557600, baseOffset: 0 },

  // Data (base: byte)
  { name: "bit", symbol: "b", category: "data", baseFactor: 0.125, baseOffset: 0 },
  { name: "byte", symbol: "B", category: "data", baseFactor: 1, baseOffset: 0 },
  { name: "kilobyte", symbol: "KB", category: "data", baseFactor: 1000, baseOffset: 0 },
  { name: "megabyte", symbol: "MB", category: "data", baseFactor: 1e6, baseOffset: 0 },
  { name: "gigabyte", symbol: "GB", category: "data", baseFactor: 1e9, baseOffset: 0 },
  { name: "terabyte", symbol: "TB", category: "data", baseFactor: 1e12, baseOffset: 0 },
  { name: "petabyte", symbol: "PB", category: "data", baseFactor: 1e15, baseOffset: 0 },
  { name: "kibibyte", symbol: "KiB", category: "data", baseFactor: 1024, baseOffset: 0 },
  { name: "mebibyte", symbol: "MiB", category: "data", baseFactor: 1048576, baseOffset: 0 },
  { name: "gibibyte", symbol: "GiB", category: "data", baseFactor: 1073741824, baseOffset: 0 },
  { name: "tebibyte", symbol: "TiB", category: "data", baseFactor: 1099511627776, baseOffset: 0 },

  // Area (base: square meter)
  { name: "square meter", symbol: "m²", category: "area", baseFactor: 1, baseOffset: 0 },
  { name: "square kilometer", symbol: "km²", category: "area", baseFactor: 1e6, baseOffset: 0 },
  { name: "hectare", symbol: "ha", category: "area", baseFactor: 10000, baseOffset: 0 },
  { name: "acre", symbol: "ac", category: "area", baseFactor: 4046.86, baseOffset: 0 },
  { name: "square foot", symbol: "ft²", category: "area", baseFactor: 0.092903, baseOffset: 0 },
  { name: "square mile", symbol: "mi²", category: "area", baseFactor: 2589988, baseOffset: 0 },

  // Energy (base: joule)
  { name: "joule", symbol: "J", category: "energy", baseFactor: 1, baseOffset: 0 },
  { name: "kilojoule", symbol: "kJ", category: "energy", baseFactor: 1000, baseOffset: 0 },
  { name: "calorie", symbol: "cal", category: "energy", baseFactor: 4.184, baseOffset: 0 },
  { name: "kilocalorie", symbol: "kcal", category: "energy", baseFactor: 4184, baseOffset: 0 },
  { name: "watt-hour", symbol: "Wh", category: "energy", baseFactor: 3600, baseOffset: 0 },
  { name: "kilowatt-hour", symbol: "kWh", category: "energy", baseFactor: 3.6e6, baseOffset: 0 },
  { name: "electron-volt", symbol: "eV", category: "energy", baseFactor: 1.60218e-19, baseOffset: 0 },
  { name: "BTU", symbol: "BTU", category: "energy", baseFactor: 1055.06, baseOffset: 0 },

  // Pressure (base: pascal)
  { name: "pascal", symbol: "Pa", category: "pressure", baseFactor: 1, baseOffset: 0 },
  { name: "kilopascal", symbol: "kPa", category: "pressure", baseFactor: 1000, baseOffset: 0 },
  { name: "bar", symbol: "bar", category: "pressure", baseFactor: 100000, baseOffset: 0 },
  { name: "atmosphere", symbol: "atm", category: "pressure", baseFactor: 101325, baseOffset: 0 },
  { name: "psi", symbol: "psi", category: "pressure", baseFactor: 6894.76, baseOffset: 0 },
  { name: "torr", symbol: "Torr", category: "pressure", baseFactor: 133.322, baseOffset: 0 },
];

function findUnit(name: string): UnitInfo | undefined {
  const lower = name.toLowerCase();
  return UNITS.find((u) => u.name.toLowerCase() === lower || u.symbol.toLowerCase() === lower);
}

function convert(value: number, fromName: string, toName: string): number {
  const from = findUnit(fromName);
  const to = findUnit(toName);
  if (!from || !to) throw new Error(`Unknown unit: ${!from ? fromName : toName}`);
  if (from.category !== to.category) {
    throw new Error(`Incompatible categories: ${from.category} → ${to.category}`);
  }

  if (from.category === "temperature") {
    // Convert to Kelvin (base), then to target
    let kelvin: number;
    if (from.name === "celsius") kelvin = value + 273.15;
    else if (from.name === "fahrenheit") kelvin = ((value - 32) * 5) / 9 + 273.15;
    else kelvin = value;

    if (to.name === "celsius") return kelvin - 273.15;
    if (to.name === "fahrenheit") return ((kelvin - 273.15) * 9) / 5 + 32;
    return kelvin;
  }

  const baseValue = value * from.baseFactor;
  return baseValue / to.baseFactor;
}

function listUnits(category: Category): UnitInfo[] {
  return UNITS.filter((u) => u.category === category);
}

function searchUnits(query: string): UnitInfo[] {
  const q = query.toLowerCase().trim();
  if (q === "") return [];
  return UNITS.filter(
    (u) =>
      u.name.toLowerCase().includes(q) ||
      u.symbol.toLowerCase().includes(q) ||
      u.category.toLowerCase().includes(q),
  );
}

function formatNumber(n: number): string {
  if (Number.isInteger(n) && Math.abs(n) < 1e15) return n.toString();
  if (Math.abs(n) >= 1e15 || (Math.abs(n) < 1e-9 && n !== 0)) {
    return n.toExponential(6);
  }
  return parseFloat(n.toPrecision(10)).toString();
}

// ─── UI ──────────────────────────────────────────────────────────────────────

let currentCategory: Category = "length";

function buildCategoryTabs(container: HTMLElement): void {
  for (const [key, label] of Object.entries(CATEGORIES)) {
    const btn = document.createElement("button");
    btn.className = "cat-tab" + (key === currentCategory ? " active" : "");
    btn.textContent = label;
    btn.dataset.category = key;
    btn.addEventListener("click", () => {
      currentCategory = key as Category;
      container.querySelectorAll(".cat-tab").forEach((t) => t.classList.remove("active"));
      btn.classList.add("active");
      populateUnitSelects();
      doConvert();
    });
    container.appendChild(btn);
  }
}

function populateUnitSelects(): void {
  const fromSel = document.getElementById("from-unit") as HTMLSelectElement;
  const toSel = document.getElementById("to-unit") as HTMLSelectElement;
  const units = listUnits(currentCategory);

  fromSel.innerHTML = "";
  toSel.innerHTML = "";

  for (const u of units) {
    const opt1 = document.createElement("option");
    opt1.value = u.name;
    opt1.textContent = `${u.name} (${u.symbol})`;
    fromSel.appendChild(opt1);

    const opt2 = document.createElement("option");
    opt2.value = u.name;
    opt2.textContent = `${u.name} (${u.symbol})`;
    toSel.appendChild(opt2);
  }

  // Default: first → second
  if (units.length >= 2) {
    fromSel.selectedIndex = 0;
    toSel.selectedIndex = 1;
  } else if (units.length === 1) {
    fromSel.selectedIndex = 0;
    toSel.selectedIndex = 0;
  }
}

function doConvert(): void {
  const valueInput = document.getElementById("value") as HTMLInputElement;
  const fromSel = document.getElementById("from-unit") as HTMLSelectElement;
  const toSel = document.getElementById("to-unit") as HTMLSelectElement;
  const resultInput = document.getElementById("result-value") as HTMLInputElement;
  const resultDisplay = document.getElementById("result-display") as HTMLElement;
  const resultBig = document.getElementById("result-big") as HTMLElement;
  const resultUnitLabel = document.getElementById("result-unit-label") as HTMLElement;
  const resultFormula = document.getElementById("result-formula") as HTMLElement;
  const errorMsg = document.getElementById("error-msg") as HTMLElement;

  const value = parseFloat(valueInput.value);
  const fromName = fromSel.value;
  const toName = toSel.value;

  errorMsg.textContent = "";

  if (Number.isNaN(value)) {
    resultInput.value = "";
    resultDisplay.style.display = "none";
    return;
  }

  try {
    const result = convert(value, fromName, toName);
    const formatted = formatNumber(result);
    resultInput.value = formatted;

    const fromUnit = findUnit(fromName)!;
    const toUnit = findUnit(toName)!;

    resultDisplay.style.display = "block";
    resultBig.textContent = formatted;
    resultUnitLabel.textContent = `${value} ${fromUnit.symbol} = ${formatted} ${toUnit.symbol}`;
    resultFormula.textContent =
      fromUnit.category === "temperature"
        ? "Temperature conversion (offset + scale)"
        : `× ${fromUnit.baseFactor} ÷ ${toUnit.baseFactor}`;
  } catch (e) {
    resultInput.value = "";
    resultDisplay.style.display = "none";
    errorMsg.textContent = e instanceof Error ? e.message : String(e);
  }
}

function init(): void {
  const catTabs = document.getElementById("cat-tabs") as HTMLElement;
  const searchInput = document.getElementById("search") as HTMLInputElement;
  const searchResults = document.getElementById("search-results") as HTMLElement;
  const valueInput = document.getElementById("value") as HTMLInputElement;
  const fromSel = document.getElementById("from-unit") as HTMLSelectElement;
  const toSel = document.getElementById("to-unit") as HTMLSelectElement;
  const swapBtn = document.getElementById("swap") as HTMLButtonElement;

  buildCategoryTabs(catTabs);
  populateUnitSelects();

  valueInput.addEventListener("input", doConvert);
  fromSel.addEventListener("change", doConvert);
  toSel.addEventListener("change", doConvert);

  swapBtn.addEventListener("click", () => {
    const tmp = fromSel.value;
    fromSel.value = toSel.value;
    toSel.value = tmp;
    doConvert();
  });

  // Search
  searchInput.addEventListener("input", () => {
    const q = searchInput.value.trim();
    if (q === "") {
      searchResults.classList.remove("visible");
      searchResults.innerHTML = "";
      return;
    }
    const results = searchUnits(q);
    if (results.length === 0) {
      searchResults.innerHTML = '<div class="search-item" style="color:#8b949e">No matches</div>';
      searchResults.classList.add("visible");
      return;
    }
    searchResults.innerHTML = "";
    for (const u of results.slice(0, 12)) {
      const item = document.createElement("div");
      item.className = "search-item";
      item.innerHTML = `<span class="sym">${u.symbol}</span>${u.name}<span class="cat">${CATEGORIES[u.category]}</span>`;
      item.addEventListener("click", () => {
        currentCategory = u.category;
        catTabs.querySelectorAll(".cat-tab").forEach((t) => {
          t.classList.toggle("active", t.dataset.category === u.category);
        });
        populateUnitSelects();
        fromSel.value = u.name;
        doConvert();
        searchInput.value = "";
        searchResults.classList.remove("visible");
      });
      searchResults.appendChild(item);
    }
    searchResults.classList.add("visible");
  });

  searchInput.addEventListener("blur", () => {
    setTimeout(() => searchResults.classList.remove("visible"), 200);
  });

  doConvert();
}

if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}

export { convert, listUnits, searchUnits, formatNumber, UNITS, CATEGORIES };
