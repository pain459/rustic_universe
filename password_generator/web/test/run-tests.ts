import { generatePassword, analyzePassword, generatePassphrase, buildPool, WORDS } from "../src/app.ts";

const SYMBOLS_LEN = 26;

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

console.log("buildPool:");
const poolAll = buildPool({ length: 16, useUppercase: true, useLowercase: true, useDigits: true, useSymbols: true, excludeAmbiguous: false });
assertEq("full pool size", poolAll.length, 26 + 26 + 10 + SYMBOLS_LEN);

const poolUpper = buildPool({ length: 16, useUppercase: true, useLowercase: false, useDigits: false, useSymbols: false, excludeAmbiguous: false });
assertEq("upper only", poolUpper, "ABCDEFGHIJKLMNOPQRSTUVWXYZ");

const poolAmbig = buildPool({ length: 16, useUppercase: true, useLowercase: true, useDigits: true, useSymbols: true, excludeAmbiguous: true });
assert("no O in pool", !poolAmbig.includes("O"), "O should be excluded");
assert("no I in pool", !poolAmbig.includes("I"), "I should be excluded");
assert("no l in pool", !poolAmbig.includes("l"), "l should be excluded");
assert("no 0 in pool", !poolAmbig.includes("0"), "0 should be excluded");
assert("no 1 in pool", !poolAmbig.includes("1"), "1 should be excluded");

const poolEmpty = buildPool({ length: 16, useUppercase: false, useLowercase: false, useDigits: false, useSymbols: false, excludeAmbiguous: false });
assertEq("empty pool", poolEmpty, "");

console.log("generatePassword:");
const pw1 = generatePassword({ length: 16, useUppercase: true, useLowercase: true, useDigits: true, useSymbols: true, excludeAmbiguous: false });
assertEq("length 16", pw1.length, 16);
assert("has upper", /[A-Z]/.test(pw1));
assert("has lower", /[a-z]/.test(pw1));
assert("has digit", /[0-9]/.test(pw1));

const pw2 = generatePassword({ length: 8, useUppercase: true, useLowercase: false, useDigits: false, useSymbols: false, excludeAmbiguous: false });
assertEq("length 8", pw2.length, 8);
assert("upper only", /^[A-Z]+$/.test(pw2));

const pw3 = generatePassword({ length: 20, useUppercase: false, useLowercase: true, useDigits: true, useSymbols: false, excludeAmbiguous: false });
assertEq("length 20", pw3.length, 20);
assert("no upper", !/[A-Z]/.test(pw3));
assert("has lower", /[a-z]/.test(pw3));
assert("has digit", /[0-9]/.test(pw3));

const pw4 = generatePassword({ length: 12, useUppercase: true, useLowercase: true, useDigits: true, useSymbols: true, excludeAmbiguous: true });
assertEq("length 12 excl ambig", pw4.length, 12);
assert("no O", !pw4.includes("O"));
assert("no I", !pw4.includes("I"));
assert("no l", !pw4.includes("l"));
assert("no 0", !pw4.includes("0"));
assert("no 1", !pw4.includes("1"));

assert("too short throws", (() => { try { generatePassword({ length: 2, useUppercase: true, useLowercase: true, useDigits: true, useSymbols: true, excludeAmbiguous: false }); return false; } catch { return true; } })());
assert("empty pool throws", (() => { try { generatePassword({ length: 16, useUppercase: false, useLowercase: false, useDigits: false, useSymbols: false, excludeAmbiguous: false }); return false; } catch { return true; } })());

// Uniqueness check (statistical)
const set = new Set<string>();
for (let i = 0; i < 100; i++) {
  set.add(generatePassword({ length: 16, useUppercase: true, useLowercase: true, useDigits: true, useSymbols: true, excludeAmbiguous: false }));
}
assert("100 unique passwords", set.size >= 95, `got ${set.size} unique`);

console.log("analyzePassword:");
const strong = analyzePassword("aB3!xK9@mQ2#zL5&");
assert("strong or very strong", strong.level === "Strong" || strong.level === "VeryStrong");
assert("strong entropy > 50", strong.entropyBits > 50);
assert("has upper", strong.hasUppercase);
assert("has lower", strong.hasLowercase);
assert("has digits", strong.hasDigits);
assert("has symbols", strong.hasSymbols);
assert("no repeats", !strong.hasRepeats);
assert("no sequential", !strong.hasSequential);
assertEq("no common patterns", strong.commonPatterns.length, 0);

const weak = analyzePassword("123456");
assertEq("weak level", weak.level, "Weak");
assert("weak has digits", weak.hasDigits);
assert("no upper", !weak.hasUppercase);
assert("has sequential", weak.hasSequential);
assert("common pattern detected", weak.commonPatterns.includes("123456"));

const weakPw = analyzePassword("password");
assert("password pattern", weakPw.commonPatterns.includes("password"));
assert("password is weak or fair", weakPw.level === "Weak" || weakPw.level === "Fair");

const repeatPw = analyzePassword("aaabbb111");
assert("repeats detected", repeatPw.hasRepeats);

const seqPw = analyzePassword("abc123");
assert("sequential detected", seqPw.hasSequential);

const veryStrong = analyzePassword("aB3!xK9@mQ2#zL5&nR7^pW4$yT8*hF6%jD1");
assert("very strong", veryStrong.level === "VeryStrong" || veryStrong.level === "Strong");
assert("high entropy", veryStrong.entropyBits > 100);

console.log("crackTime:");
assert("crack time is string", typeof strong.crackTime === "string");
assert("crack time non-empty", strong.crackTime.length > 0);
const instantCrack = analyzePassword("a");
assert("instant crack", instantCrack.crackTime === "instantly");

console.log("generatePassphrase:");
const pp1 = generatePassphrase(4, "-");
assert("passphrase has 4 words + number", pp1.split("-").length === 5);
const pp2 = generatePassphrase(3, "_");
assert("passphrase has 3 words + number", pp2.split("_").length === 4);
const pp3 = generatePassphrase(5, " ");
assert("passphrase has 5 words + number", pp3.split(" ").length === 6);
assert("passphrase capitalized", /^[A-Z]/.test(pp1.split("-")[0]));

console.log("WORDS:");
assert("word list size >= 256", WORDS.length >= 256, `got ${WORDS.length}`);
assert("no duplicate words", new Set(WORDS).size === WORDS.length);

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);
