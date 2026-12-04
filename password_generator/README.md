# Password Generator

A password generator with a pure Rust engine and a TypeScript web UI.
The engine is a zero-dependency library crate; the web UI is a standalone
TypeScript mirror of the same engine.

## Features

### Password Generation

`generate(config)` creates a random password with:
- Configurable length (4–128)
- Character classes: uppercase, lowercase, digits, symbols
- Optional exclusion of ambiguous characters (`0O1lI|`)
- Guaranteed minimum of one character from each enabled class
- Fisher-Yates shuffle for uniform distribution

> **Note:** The built-in PRNG (xorshift128+) is NOT cryptographically
> secure. For production use, replace with a proper CSPRNG.

### Strength Analysis

`analyze(password)` returns a `StrengthReport` with:
- **Strength level**: Weak → Fair → Good → Strong → VeryStrong
- **Entropy** (bits): `length × log2(pool_size)`
- Character class presence (upper, lower, digits, symbols)
- **Repeats**: 3+ consecutive identical characters
- **Sequential**: 3+ sequential characters (abc, 123)
- **Common patterns**: password, 123456, qwerty, letmein, etc.
- **Crack time estimate**: based on entropy, assuming 10¹⁰ guesses/sec

### Passphrase Generation

`generate_passphrase(word_count, separator)` picks random words from a
built-in 426-word list, capitalizes them, joins with the separator, and
appends a random number.

## Architecture

Two layers:

- **`src/lib.rs`** — pure Rust engine (no UI, no I/O, no dependencies).
  PRNG, password generation, strength analysis, passphrase generation.
  Fully unit-tested in isolation.
- **`web/src/app.ts`** — TypeScript web UI. Contains a standalone mirror of
  the Rust engine (generation, analysis, passphrase) so the web UI works
  without shelling out to a Rust CLI. Interactive controls for length,
  character classes, ambiguous exclusion. Live strength meter, analysis
  panel, copy-to-clipboard, passphrase mode.

## Run

### Web UI

```sh
cd password_generator/web
npm install
npm run build    # bundles app.ts → app.js via esbuild
npm run serve    # serves on http://localhost:8083
```

## Test

```sh
# Rust engine
cargo test -p password_generator

# TypeScript engine + UI (56 tests)
cd password_generator/web
npm test
```

## Using the Rust engine as a library

```rust
use password_generator::{generate, analyze, generate_passphrase, PasswordConfig};

// Generate a 20-char password with all character classes
let config = PasswordConfig {
    length: 20,
    use_uppercase: true,
    use_lowercase: true,
    use_digits: true,
    use_symbols: true,
    exclude_ambiguous: true,
    ..Default::default()
};
let pw = generate(&config).unwrap();
println!("{}", pw);

// Analyze strength
let report = analyze(&pw);
println!("{} ({} bits, crack time: {})", report.level, report.entropy_bits, report.crack_time);

// Generate a passphrase
let pp = generate_passphrase(4, "-");
println!("{}", pp); // e.g. "Amber-Cobalt-Dragon-42"
```
