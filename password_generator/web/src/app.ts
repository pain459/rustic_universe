// ─── Password Generator Engine (TypeScript mirror of Rust) ───────────────────

const UPPER = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWER = "abcdefghijklmnopqrstuvwxyz";
const DIGITS = "0123456789";
const SYMBOLS = "!@#$%^&*()_+-=[]{}|;:,.<>?";
const AMBIGUOUS = new Set(["0", "O", "1", "l", "I", "|"]);

const WORDS = [
  "abstract","amber","anchor","ancient","android","angel","animal","annual","anvil","acorn",
  "apex","apple","arch","argon","armor","arrow","atlas","atom","aurora","autumn",
  "avalanche","avatar","azure","badger","bamboo","banner","barrel","basalt","beacon","beaver",
  "bison","bitter","blaze","blender","bluff","bobcat","bolt","boulder","bramble","brass",
  "brave","breeze","brisk","brook","buckle","bunch","bureau","burrow","butter","cactus",
  "cadet","canyon","carbon","cargo","carpet","castle","cedar","cereal","chamber","charm",
  "cheese","cherry","chisel","chrome","cinder","citadel","clarity","clay","cliff","clover",
  "cobalt","cobra","coconut","cocoa","codex","copper","coral","cortex","cosmos","cotton",
  "cougar","cradle","crane","crater","crimson","crystal","cub","cucumber","dagger","daisy",
  "dawn","decimal","deer","delta","diesel","dimple","dough","dove","dragon","drift",
  "drum","dune","dusk","dynamo","eagle","ebony","echo","eclipse","eddy","elder",
  "elk","ember","emerald","engine","enigma","epic","equinox","estuary","ethos","eternity",
  "everest","fable","falcon","fathom","fawn","federation","fennel","fern","fiddle","fiord",
  "flint","flora","flux","foal","forest","fossil","fountain","frenzy","frontier","frost",
  "galaxy","gambit","garden","garlic","gauge","gecko","genesis","giant","glacier","glade",
  "glory","goblin","granite","grape","gravity","grove","grocer","guide","gulf","gust",
  "hammer","harbor","harvest","haven","hazel","heron","hollow","homage","horizon","hush",
  "iceberg","igloo","ignite","illusion","impulse","inertia","ink","iris","island","ivory",
  "jaguar","jasmine","javelin","jazz","jigsaw","jingle","jolt","jovial","jubilee","jungle",
  "kayak","keystone","kettle","knight","knot","koala","lagoon","lapis","lark","lattice",
  "ledger","lemon","lichen","lily","linen","lion","lighthouse","lilac","lotus","lunar",
  "magnet","mango","marble","marlin","matrix","meadow","medal","melon","mercury","meteor",
  "midnight","mimic","mineral","mint","mirage","mirth","moss","mountain","mule","muse",
  "nectar","nebula","needle","nimbus","noble","nomad","nova","nucleus","nylon","oak",
  "oasis","obelisk","ocean","onyx","opera","orbit","orchid","ore","osprey","otter",
  "oxford","ozone","pacific","paddle","palace","palm","panther","paper","parade","pebble",
  "pepper","perch","pewter","phoenix","piano","pinnacle","pixel","plaza","plum","polish",
  "poppy","portal","pouch","prairie","prism","pulse","puma","puzzle","quartz","quest",
  "quill","quiver","racket","radar","radiant","raven","riddle","ridge","rhythm","ribbon",
  "ripple","river","robin","rocket","rose","rubber","ruby","rune","saddle","saffron",
  "sage","salmon","sapphire","satin","scarlet","scout","sentinel","sequoia","shadow","shard",
  "shield","shrimp","silk","silver","siren","sketch","skull","slate","sleek","slip",
  "sloth","smoke","snack","snow","sonic","spark","spice","spiral","spore","spout",
  "spruce","squad","stack","stallion","star","steam","steel","stitch","stone","storm",
  "stream","stripe","study","sugar","summit","sundial","sunset","swan","sweep","swirl",
  "syrup","taffy","talon","tandem","tango","tassel","tempest","tempo","thistle","thunder",
  "timber","tinder","titan","topaz","torch","tornado","toucan","tower","trader","trail",
  "trance","trick","trident","truffle","tumble","tundra","tunnel","turret","twilight","twig",
  "umbra","under","unity","urban","utopia","vapor","velvet","verdict","verse","vessel",
  "violet","vine","viper","vision","vivid","vortex","voyage","waffle","walnut","wander",
  "warble","water","wavy","weave","whale","whisper","wild","willow","wind","wing",
  "winter","wire","wisdom","wisp","wisteria","wolf","wool","wren","yarn","year",
  "yonder","youth","zephyr","zebra","zenith","zest","zigzag","zinc","zodiac","zombie",
];

interface PasswordConfig {
  length: number;
  useUppercase: boolean;
  useLowercase: boolean;
  useDigits: boolean;
  useSymbols: boolean;
  excludeAmbiguous: boolean;
}

interface StrengthReport {
  level: "Weak" | "Fair" | "Good" | "Strong" | "VeryStrong";
  entropyBits: number;
  hasUppercase: boolean;
  hasLowercase: boolean;
  hasDigits: boolean;
  hasSymbols: boolean;
  hasRepeats: boolean;
  hasSequential: boolean;
  commonPatterns: string[];
  crackTime: string;
}

function filterAmbiguous(s: string): string {
  if (!true) return s;
  let out = "";
  for (const c of s) {
    if (!AMBIGUOUS.has(c)) out += c;
  }
  return out;
}

function buildPool(cfg: PasswordConfig): string {
  let pool = "";
  if (cfg.useUppercase) pool += UPPER;
  if (cfg.useLowercase) pool += LOWER;
  if (cfg.useDigits) pool += DIGITS;
  if (cfg.useSymbols) pool += SYMBOLS;
  if (cfg.excludeAmbiguous) pool = filterAmbiguous(pool);
  return pool;
}

function randomInt(max: number): number {
  return Math.floor(Math.random() * max);
}

function generatePassword(cfg: PasswordConfig): string {
  const pool = buildPool(cfg);
  if (pool.length === 0) throw new Error("No character classes selected");
  if (cfg.length < 4) throw new Error("Length must be at least 4");

  const chars: string[] = [];

  // Guarantee at least one from each enabled class
  if (cfg.useUppercase) chars.push(UPPER[randomInt(UPPER.length)]);
  if (cfg.useLowercase) chars.push(LOWER[randomInt(LOWER.length)]);
  if (cfg.useDigits) chars.push(DIGITS[randomInt(DIGITS.length)]);
  if (cfg.useSymbols) chars.push(SYMBOLS[randomInt(SYMBOLS.length)]);

  // Fill remaining
  for (let i = chars.length; i < cfg.length; i++) {
    chars.push(pool[randomInt(pool.length)]);
  }

  // Shuffle (Fisher-Yates)
  for (let i = chars.length - 1; i > 0; i--) {
    const j = randomInt(i + 1);
    [chars[i], chars[j]] = [chars[j], chars[i]];
  }

  return chars.join("");
}

const COMMON_PATTERNS = [
  "password", "123456", "qwerty", "letmein", "admin", "welcome",
  "monkey", "dragon", "master", "hello", "freedom", "whatever",
  "qazwsx", "654321", "111111", "iloveyou", "sunshine", "princess",
];

function analyzePassword(pw: string): StrengthReport {
  const poolSize = buildPool({
    length: pw.length,
    useUppercase: /[A-Z]/.test(pw),
    useLowercase: /[a-z]/.test(pw),
    useDigits: /[0-9]/.test(pw),
    useSymbols: /[^a-zA-Z0-9]/.test(pw),
    excludeAmbiguous: false,
  }).length;

  const entropyBits = pw.length > 0 ? pw.length * Math.log2(Math.max(poolSize, 2)) : 0;

  // Check for repeats (3+ consecutive)
  let hasRepeats = false;
  for (let i = 0; i < pw.length - 2; i++) {
    if (pw[i] === pw[i + 1] && pw[i + 1] === pw[i + 2]) {
      hasRepeats = true;
      break;
    }
  }

  // Check for sequential (3+ in a row)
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

  // Common patterns
  const lower = pw.toLowerCase();
  const commonPatterns = COMMON_PATTERNS.filter((p) => lower.includes(p));

  // Strength level
  let level: StrengthReport["level"];
  if (entropyBits < 28) level = "Weak";
  else if (entropyBits < 40) level = "Fair";
  else if (entropyBits < 60) level = "Good";
  else if (entropyBits < 80) level = "Strong";
  else level = "VeryStrong";

  // Crack time estimate (10^10 guesses/sec)
  const guesses = Math.pow(2, entropyBits);
  const seconds = guesses / 1e10;
  let crackTime: string;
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
    crackTime,
  };
}

function generatePassphrase(wordCount: number, separator: string): string {
  const words: string[] = [];
  for (let i = 0; i < wordCount; i++) {
    words.push(WORDS[randomInt(WORDS.length)]);
  }
  let pp = words.join(separator);
  // Capitalize first letter of each word and add a number
  pp = pp
    .split(separator)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(separator);
  pp += separator + (10 + randomInt(90));
  return pp;
}

// ─── UI ──────────────────────────────────────────────────────────────────────

const STRENGTH_COLORS: Record<string, string> = {
  Weak: "#f85149",
  Fair: "#ffbe5a",
  Good: "#58a6ff",
  Strong: "#7ee787",
  VeryStrong: "#56d364",
};

const STRENGTH_WIDTHS: Record<string, number> = {
  Weak: 15,
  Fair: 35,
  Good: 55,
  Strong: 75,
  VeryStrong: 95,
};

function getConfig(): PasswordConfig {
  return {
    length: parseInt((document.getElementById("length") as HTMLInputElement).value, 10),
    useUppercase: (document.getElementById("use-upper") as HTMLInputElement).checked,
    useLowercase: (document.getElementById("use-lower") as HTMLInputElement).checked,
    useDigits: (document.getElementById("use-digits") as HTMLInputElement).checked,
    useSymbols: (document.getElementById("use-symbols") as HTMLInputElement).checked,
    excludeAmbiguous: (document.getElementById("exclude-ambiguous") as HTMLInputElement).checked,
  };
}

function updateStrength(pw: string): void {
  const report = analyzePassword(pw);
  const fill = document.getElementById("strength-fill") as HTMLElement;
  const level = document.getElementById("strength-level") as HTMLElement;
  const analysis = document.getElementById("analysis") as HTMLElement;
  const grid = document.getElementById("analysis-grid") as HTMLElement;

  fill.style.width = `${STRENGTH_WIDTHS[report.level]}%`;
  fill.style.background = STRENGTH_COLORS[report.level];
  level.textContent = report.level;
  level.style.color = STRENGTH_COLORS[report.level];

  analysis.style.display = "block";
  grid.innerHTML = `
    <div class="analysis-item"><span>Entropy</span><span class="val">${report.entropyBits.toFixed(1)} bits</span></div>
    <div class="analysis-item"><span>Crack time</span><span class="val">${report.crackTime}</span></div>
    <div class="analysis-item"><span>Uppercase</span><span class="val ${report.hasUppercase ? "good" : "bad"}">${report.hasUppercase ? "✓" : "✗"}</span></div>
    <div class="analysis-item"><span>Lowercase</span><span class="val ${report.hasLowercase ? "good" : "bad"}">${report.hasLowercase ? "✓" : "✗"}</span></div>
    <div class="analysis-item"><span>Digits</span><span class="val ${report.hasDigits ? "good" : "bad"}">${report.hasDigits ? "✓" : "✗"}</span></div>
    <div class="analysis-item"><span>Symbols</span><span class="val ${report.hasSymbols ? "good" : "bad"}">${report.hasSymbols ? "✓" : "✗"}</span></div>
    <div class="analysis-item"><span>Repeats</span><span class="val ${report.hasRepeats ? "bad" : "good"}">${report.hasRepeats ? "⚠ yes" : "✓ none"}</span></div>
    <div class="analysis-item"><span>Sequential</span><span class="val ${report.hasSequential ? "bad" : "good"}">${report.hasSequential ? "⚠ yes" : "✓ none"}</span></div>
  `;
  if (report.commonPatterns.length > 0) {
    grid.innerHTML += `<div class="analysis-item" style="grid-column:1/-1"><span>Patterns</span><span class="val bad">${report.commonPatterns.join(", ")}</span></div>`;
  }
}

function doGenerate(): void {
  const cfg = getConfig();
  const pwText = document.getElementById("password-text") as HTMLElement;
  try {
    const pw = generatePassword(cfg);
    pwText.textContent = pw;
    updateStrength(pw);
  } catch (e) {
    pwText.textContent = e instanceof Error ? e.message : String(e);
    pwText.style.color = "#f85149";
  }
}

function doPassphrase(): void {
  const words = parseInt((document.getElementById("pp-words") as HTMLSelectElement).value, 10);
  const sep = document.getElementById("pp-sep") as HTMLSelectElement;
  const sepVal = sep.value === " " ? " " : sep.value;
  const pp = generatePassphrase(words, sepVal);
  const result = document.getElementById("passphrase-result") as HTMLElement;
  result.textContent = pp;
}

function init(): void {
  const lengthSlider = document.getElementById("length") as HTMLInputElement;
  const lengthVal = document.getElementById("length-val") as HTMLElement;
  const genBtn = document.getElementById("generate") as HTMLButtonElement;
  const ppBtn = document.getElementById("passphrase-btn") as HTMLButtonElement;
  const copyBtn = document.getElementById("copy-btn") as HTMLButtonElement;

  lengthSlider.addEventListener("input", () => {
    lengthVal.textContent = lengthSlider.value;
  });

  genBtn.addEventListener("click", doGenerate);
  ppBtn.addEventListener("click", doPassphrase);

  copyBtn.addEventListener("click", async () => {
    const pw = (document.getElementById("password-text") as HTMLElement).textContent;
    if (!pw) return;
    try {
      await navigator.clipboard.writeText(pw);
      copyBtn.classList.add("copied");
      copyBtn.textContent = "✓";
      setTimeout(() => {
        copyBtn.classList.remove("copied");
        copyBtn.textContent = "⧉";
      }, 1500);
    } catch {
      // Clipboard API may be unavailable
    }
  });

  // Generate on load
  doGenerate();
}

if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}

export { generatePassword, analyzePassword, generatePassphrase, buildPool, WORDS };
