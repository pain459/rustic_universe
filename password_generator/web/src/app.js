// src/app.ts
var UPPER = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
var LOWER = "abcdefghijklmnopqrstuvwxyz";
var DIGITS = "0123456789";
var SYMBOLS = "!@#$%^&*()_+-=[]{}|;:,.<>?";
var AMBIGUOUS = /* @__PURE__ */ new Set(["0", "O", "1", "l", "I", "|"]);
var WORDS = [
  "abstract",
  "amber",
  "anchor",
  "ancient",
  "android",
  "angel",
  "animal",
  "annual",
  "anvil",
  "acorn",
  "apex",
  "apple",
  "arch",
  "argon",
  "armor",
  "arrow",
  "atlas",
  "atom",
  "aurora",
  "autumn",
  "avalanche",
  "avatar",
  "azure",
  "badger",
  "bamboo",
  "banner",
  "barrel",
  "basalt",
  "beacon",
  "beaver",
  "bison",
  "bitter",
  "blaze",
  "blender",
  "bluff",
  "bobcat",
  "bolt",
  "boulder",
  "bramble",
  "brass",
  "brave",
  "breeze",
  "brisk",
  "brook",
  "buckle",
  "bunch",
  "bureau",
  "burrow",
  "butter",
  "cactus",
  "cadet",
  "canyon",
  "carbon",
  "cargo",
  "carpet",
  "castle",
  "cedar",
  "cereal",
  "chamber",
  "charm",
  "cheese",
  "cherry",
  "chisel",
  "chrome",
  "cinder",
  "citadel",
  "clarity",
  "clay",
  "cliff",
  "clover",
  "cobalt",
  "cobra",
  "coconut",
  "cocoa",
  "codex",
  "copper",
  "coral",
  "cortex",
  "cosmos",
  "cotton",
  "cougar",
  "cradle",
  "crane",
  "crater",
  "crimson",
  "crystal",
  "cub",
  "cucumber",
  "dagger",
  "daisy",
  "dawn",
  "decimal",
  "deer",
  "delta",
  "diesel",
  "dimple",
  "dough",
  "dove",
  "dragon",
  "drift",
  "drum",
  "dune",
  "dusk",
  "dynamo",
  "eagle",
  "ebony",
  "echo",
  "eclipse",
  "eddy",
  "elder",
  "elk",
  "ember",
  "emerald",
  "engine",
  "enigma",
  "epic",
  "equinox",
  "estuary",
  "ethos",
  "eternity",
  "everest",
  "fable",
  "falcon",
  "fathom",
  "fawn",
  "federation",
  "fennel",
  "fern",
  "fiddle",
  "fiord",
  "flint",
  "flora",
  "flux",
  "foal",
  "forest",
  "fossil",
  "fountain",
  "frenzy",
  "frontier",
  "frost",
  "galaxy",
  "gambit",
  "garden",
  "garlic",
  "gauge",
  "gecko",
  "genesis",
  "giant",
  "glacier",
  "glade",
  "glory",
  "goblin",
  "granite",
  "grape",
  "gravity",
  "grove",
  "grocer",
  "guide",
  "gulf",
  "gust",
  "hammer",
  "harbor",
  "harvest",
  "haven",
  "hazel",
  "heron",
  "hollow",
  "homage",
  "horizon",
  "hush",
  "iceberg",
  "igloo",
  "ignite",
  "illusion",
  "impulse",
  "inertia",
  "ink",
  "iris",
  "island",
  "ivory",
  "jaguar",
  "jasmine",
  "javelin",
  "jazz",
  "jigsaw",
  "jingle",
  "jolt",
  "jovial",
  "jubilee",
  "jungle",
  "kayak",
  "keystone",
  "kettle",
  "knight",
  "knot",
  "koala",
  "lagoon",
  "lapis",
  "lark",
  "lattice",
  "ledger",
  "lemon",
  "lichen",
  "lily",
  "linen",
  "lion",
  "lighthouse",
  "lilac",
  "lotus",
  "lunar",
  "magnet",
  "mango",
  "marble",
  "marlin",
  "matrix",
  "meadow",
  "medal",
  "melon",
  "mercury",
  "meteor",
  "midnight",
  "mimic",
  "mineral",
  "mint",
  "mirage",
  "mirth",
  "moss",
  "mountain",
  "mule",
  "muse",
  "nectar",
  "nebula",
  "needle",
  "nimbus",
  "noble",
  "nomad",
  "nova",
  "nucleus",
  "nylon",
  "oak",
  "oasis",
  "obelisk",
  "ocean",
  "onyx",
  "opera",
  "orbit",
  "orchid",
  "ore",
  "osprey",
  "otter",
  "oxford",
  "ozone",
  "pacific",
  "paddle",
  "palace",
  "palm",
  "panther",
  "paper",
  "parade",
  "pebble",
  "pepper",
  "perch",
  "pewter",
  "phoenix",
  "piano",
  "pinnacle",
  "pixel",
  "plaza",
  "plum",
  "polish",
  "poppy",
  "portal",
  "pouch",
  "prairie",
  "prism",
  "pulse",
  "puma",
  "puzzle",
  "quartz",
  "quest",
  "quill",
  "quiver",
  "racket",
  "radar",
  "radiant",
  "raven",
  "riddle",
  "ridge",
  "rhythm",
  "ribbon",
  "ripple",
  "river",
  "robin",
  "rocket",
  "rose",
  "rubber",
  "ruby",
  "rune",
  "saddle",
  "saffron",
  "sage",
  "salmon",
  "sapphire",
  "satin",
  "scarlet",
  "scout",
  "sentinel",
  "sequoia",
  "shadow",
  "shard",
  "shield",
  "shrimp",
  "silk",
  "silver",
  "siren",
  "sketch",
  "skull",
  "slate",
  "sleek",
  "slip",
  "sloth",
  "smoke",
  "snack",
  "snow",
  "sonic",
  "spark",
  "spice",
  "spiral",
  "spore",
  "spout",
  "spruce",
  "squad",
  "stack",
  "stallion",
  "star",
  "steam",
  "steel",
  "stitch",
  "stone",
  "storm",
  "stream",
  "stripe",
  "study",
  "sugar",
  "summit",
  "sundial",
  "sunset",
  "swan",
  "sweep",
  "swirl",
  "syrup",
  "taffy",
  "talon",
  "tandem",
  "tango",
  "tassel",
  "tempest",
  "tempo",
  "thistle",
  "thunder",
  "timber",
  "tinder",
  "titan",
  "topaz",
  "torch",
  "tornado",
  "toucan",
  "tower",
  "trader",
  "trail",
  "trance",
  "trick",
  "trident",
  "truffle",
  "tumble",
  "tundra",
  "tunnel",
  "turret",
  "twilight",
  "twig",
  "umbra",
  "under",
  "unity",
  "urban",
  "utopia",
  "vapor",
  "velvet",
  "verdict",
  "verse",
  "vessel",
  "violet",
  "vine",
  "viper",
  "vision",
  "vivid",
  "vortex",
  "voyage",
  "waffle",
  "walnut",
  "wander",
  "warble",
  "water",
  "wavy",
  "weave",
  "whale",
  "whisper",
  "wild",
  "willow",
  "wind",
  "wing",
  "winter",
  "wire",
  "wisdom",
  "wisp",
  "wisteria",
  "wolf",
  "wool",
  "wren",
  "yarn",
  "year",
  "yonder",
  "youth",
  "zephyr",
  "zebra",
  "zenith",
  "zest",
  "zigzag",
  "zinc",
  "zodiac",
  "zombie"
];
function filterAmbiguous(s) {
  if (false) return s;
  let out = "";
  for (const c of s) {
    if (!AMBIGUOUS.has(c)) out += c;
  }
  return out;
}
function buildPool(cfg) {
  let pool = "";
  if (cfg.useUppercase) pool += UPPER;
  if (cfg.useLowercase) pool += LOWER;
  if (cfg.useDigits) pool += DIGITS;
  if (cfg.useSymbols) pool += SYMBOLS;
  if (cfg.excludeAmbiguous) pool = filterAmbiguous(pool);
  return pool;
}
function randomInt(max) {
  return Math.floor(Math.random() * max);
}
function generatePassword(cfg) {
  const pool = buildPool(cfg);
  if (pool.length === 0) throw new Error("No character classes selected");
  if (cfg.length < 4) throw new Error("Length must be at least 4");
  const chars = [];
  if (cfg.useUppercase) chars.push(UPPER[randomInt(UPPER.length)]);
  if (cfg.useLowercase) chars.push(LOWER[randomInt(LOWER.length)]);
  if (cfg.useDigits) chars.push(DIGITS[randomInt(DIGITS.length)]);
  if (cfg.useSymbols) chars.push(SYMBOLS[randomInt(SYMBOLS.length)]);
  for (let i = chars.length; i < cfg.length; i++) {
    chars.push(pool[randomInt(pool.length)]);
  }
  for (let i = chars.length - 1; i > 0; i--) {
    const j = randomInt(i + 1);
    [chars[i], chars[j]] = [chars[j], chars[i]];
  }
  return chars.join("");
}
var COMMON_PATTERNS = [
  "password",
  "123456",
  "qwerty",
  "letmein",
  "admin",
  "welcome",
  "monkey",
  "dragon",
  "master",
  "hello",
  "freedom",
  "whatever",
  "qazwsx",
  "654321",
  "111111",
  "iloveyou",
  "sunshine",
  "princess"
];
function analyzePassword(pw) {
  const poolSize = buildPool({
    length: pw.length,
    useUppercase: /[A-Z]/.test(pw),
    useLowercase: /[a-z]/.test(pw),
    useDigits: /[0-9]/.test(pw),
    useSymbols: /[^a-zA-Z0-9]/.test(pw),
    excludeAmbiguous: false
  }).length;
  const entropyBits = pw.length > 0 ? pw.length * Math.log2(Math.max(poolSize, 2)) : 0;
  let hasRepeats = false;
  for (let i = 0; i < pw.length - 2; i++) {
    if (pw[i] === pw[i + 1] && pw[i + 1] === pw[i + 2]) {
      hasRepeats = true;
      break;
    }
  }
  let hasSequential = false;
  for (let i = 0; i < pw.length - 2; i++) {
    const a = pw.charCodeAt(i);
    const b = pw.charCodeAt(i + 1);
    const c = pw.charCodeAt(i + 2);
    if (b - a === 1 && c - b === 1) {
      hasSequential = true;
      break;
    }
    if (a - b === 1 && b - c === 1) {
      hasSequential = true;
      break;
    }
  }
  const lower = pw.toLowerCase();
  const commonPatterns = COMMON_PATTERNS.filter((p) => lower.includes(p));
  let level;
  if (entropyBits < 28) level = "Weak";
  else if (entropyBits < 40) level = "Fair";
  else if (entropyBits < 60) level = "Good";
  else if (entropyBits < 80) level = "Strong";
  else level = "VeryStrong";
  const guesses = Math.pow(2, entropyBits);
  const seconds = guesses / 1e10;
  let crackTime;
  if (seconds < 1) crackTime = "instantly";
  else if (seconds < 60) crackTime = `${seconds.toFixed(0)} seconds`;
  else if (seconds < 3600) crackTime = `${(seconds / 60).toFixed(0)} minutes`;
  else if (seconds < 86400) crackTime = `${(seconds / 3600).toFixed(0)} hours`;
  else if (seconds < 31557600) crackTime = `${(seconds / 86400).toFixed(0)} days`;
  else if (seconds < 31557600 * 1e3) crackTime = `${(seconds / 31557600).toFixed(0)} years`;
  else if (seconds < 31557600 * 1e6) crackTime = `${(seconds / 31557600 / 1e3).toFixed(0)} thousand years`;
  else if (seconds < 31557600 * 1e9) crackTime = `${(seconds / 31557600 / 1e6).toFixed(0)} million years`;
  else crackTime = `>${(seconds / 31557600 / 1e9).toExponential(1)} billion years`;
  return {
    level,
    entropyBits,
    hasUppercase: /[A-Z]/.test(pw),
    hasLowercase: /[a-z]/.test(pw),
    hasDigits: /[0-9]/.test(pw),
    hasSymbols: /[^a-zA-Z0-9]/.test(pw),
    hasRepeats,
    hasSequential,
    commonPatterns,
    crackTime
  };
}
function generatePassphrase(wordCount, separator) {
  const words = [];
  for (let i = 0; i < wordCount; i++) {
    words.push(WORDS[randomInt(WORDS.length)]);
  }
  let pp = words.join(separator);
  pp = pp.split(separator).map((w) => w.charAt(0).toUpperCase() + w.slice(1)).join(separator);
  pp += separator + (10 + randomInt(90));
  return pp;
}
var STRENGTH_COLORS = {
  Weak: "#f85149",
  Fair: "#ffbe5a",
  Good: "#58a6ff",
  Strong: "#7ee787",
  VeryStrong: "#56d364"
};
var STRENGTH_WIDTHS = {
  Weak: 15,
  Fair: 35,
  Good: 55,
  Strong: 75,
  VeryStrong: 95
};
function getConfig() {
  return {
    length: parseInt(document.getElementById("length").value, 10),
    useUppercase: document.getElementById("use-upper").checked,
    useLowercase: document.getElementById("use-lower").checked,
    useDigits: document.getElementById("use-digits").checked,
    useSymbols: document.getElementById("use-symbols").checked,
    excludeAmbiguous: document.getElementById("exclude-ambiguous").checked
  };
}
function updateStrength(pw) {
  const report = analyzePassword(pw);
  const fill = document.getElementById("strength-fill");
  const level = document.getElementById("strength-level");
  const analysis = document.getElementById("analysis");
  const grid = document.getElementById("analysis-grid");
  fill.style.width = `${STRENGTH_WIDTHS[report.level]}%`;
  fill.style.background = STRENGTH_COLORS[report.level];
  level.textContent = report.level;
  level.style.color = STRENGTH_COLORS[report.level];
  analysis.style.display = "block";
  grid.innerHTML = `
    <div class="analysis-item"><span>Entropy</span><span class="val">${report.entropyBits.toFixed(1)} bits</span></div>
    <div class="analysis-item"><span>Crack time</span><span class="val">${report.crackTime}</span></div>
    <div class="analysis-item"><span>Uppercase</span><span class="val ${report.hasUppercase ? "good" : "bad"}">${report.hasUppercase ? "\u2713" : "\u2717"}</span></div>
    <div class="analysis-item"><span>Lowercase</span><span class="val ${report.hasLowercase ? "good" : "bad"}">${report.hasLowercase ? "\u2713" : "\u2717"}</span></div>
    <div class="analysis-item"><span>Digits</span><span class="val ${report.hasDigits ? "good" : "bad"}">${report.hasDigits ? "\u2713" : "\u2717"}</span></div>
    <div class="analysis-item"><span>Symbols</span><span class="val ${report.hasSymbols ? "good" : "bad"}">${report.hasSymbols ? "\u2713" : "\u2717"}</span></div>
    <div class="analysis-item"><span>Repeats</span><span class="val ${report.hasRepeats ? "bad" : "good"}">${report.hasRepeats ? "\u26A0 yes" : "\u2713 none"}</span></div>
    <div class="analysis-item"><span>Sequential</span><span class="val ${report.hasSequential ? "bad" : "good"}">${report.hasSequential ? "\u26A0 yes" : "\u2713 none"}</span></div>
  `;
  if (report.commonPatterns.length > 0) {
    grid.innerHTML += `<div class="analysis-item" style="grid-column:1/-1"><span>Patterns</span><span class="val bad">${report.commonPatterns.join(", ")}</span></div>`;
  }
}
function doGenerate() {
  const cfg = getConfig();
  const pwText = document.getElementById("password-text");
  try {
    const pw = generatePassword(cfg);
    pwText.textContent = pw;
    updateStrength(pw);
  } catch (e) {
    pwText.textContent = e instanceof Error ? e.message : String(e);
    pwText.style.color = "#f85149";
  }
}
function doPassphrase() {
  const words = parseInt(document.getElementById("pp-words").value, 10);
  const sep = document.getElementById("pp-sep");
  const sepVal = sep.value === " " ? " " : sep.value;
  const pp = generatePassphrase(words, sepVal);
  const result = document.getElementById("passphrase-result");
  result.textContent = pp;
}
function init() {
  const lengthSlider = document.getElementById("length");
  const lengthVal = document.getElementById("length-val");
  const genBtn = document.getElementById("generate");
  const ppBtn = document.getElementById("passphrase-btn");
  const copyBtn = document.getElementById("copy-btn");
  lengthSlider.addEventListener("input", () => {
    lengthVal.textContent = lengthSlider.value;
  });
  genBtn.addEventListener("click", doGenerate);
  ppBtn.addEventListener("click", doPassphrase);
  copyBtn.addEventListener("click", async () => {
    const pw = document.getElementById("password-text").textContent;
    if (!pw) return;
    try {
      await navigator.clipboard.writeText(pw);
      copyBtn.classList.add("copied");
      copyBtn.textContent = "\u2713";
      setTimeout(() => {
        copyBtn.classList.remove("copied");
        copyBtn.textContent = "\u29C9";
      }, 1500);
    } catch {
    }
  });
  doGenerate();
}
if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}
export {
  WORDS,
  analyzePassword,
  buildPool,
  generatePassphrase,
  generatePassword
};
