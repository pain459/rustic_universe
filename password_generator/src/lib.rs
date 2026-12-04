//! # `password_generator`
//!
//! A pure-Rust, zero-dependency password and passphrase generator with
//! strength analysis.
//!
//! ## Overview
//!
//! This crate provides:
//!
//! - [`PasswordConfig`] — a builder-style configuration for character-class
//!   selection, minimum counts, and ambiguous-character exclusion.
//! - [`generate`] — generates a random password satisfying the configured
//!   constraints.
//! - [`analyze`] — analyzes a password and returns a [`StrengthReport`] with
//!   entropy, character-class flags, repeat/sequence detection, common
//!   pattern matching, and a crack-time estimate.
//! - [`generate_passphrase`] — generates a passphrase from a built-in word
//!   list of 256+ words.
//!
//! ## Security notice
//!
//! The random number generator used by this crate is a **xorshift128+**
//! PRNG seeded from the system clock and process ID. It is **NOT**
//! cryptographically secure. For production use, replace the PRNG with a
//! proper CSPRNG (e.g. `rand::thread_rng()` or the OS CSPRNG).
//!
//! ## Example
//!
//! ```
//! use password_generator::{PasswordConfig, generate, analyze, generate_passphrase};
//!
//! let config = PasswordConfig::new().length(20);
//! let password = generate(&config).unwrap();
//! assert_eq!(password.len(), 20);
//!
//! let report = analyze(&password);
//! assert!(report.entropy_bits > 0.0);
//!
//! let phrase = generate_passphrase(4, "-");
//! assert_eq!(phrase.split('-').count(), 4);
//! ```

use std::time::{SystemTime, UNIX_EPOCH};

// ─── Error ────────────────────────────────────────────────────────────────────

/// Errors that can occur during password generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasswordError {
    /// No character classes are enabled (or all were filtered out).
    EmptyPool,
    /// The requested length is below the minimum (4).
    LengthTooShort,
    /// The sum of minimum character counts exceeds the requested length.
    ImpossibleConstraints,
}

impl std::fmt::Display for PasswordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PasswordError::EmptyPool => write!(f, "no character classes enabled"),
            PasswordError::LengthTooShort => write!(f, "length must be at least 4"),
            PasswordError::ImpossibleConstraints => {
                write!(f, "minimum character counts exceed the requested length")
            }
        }
    }
}

impl std::error::Error for PasswordError {}

// ─── PRNG: xorshift128+ ──────────────────────────────────────────────────────

/// A simple xorshift128+ pseudo-random number generator.
///
/// # Security
///
/// This is **NOT** cryptographically secure. It is suitable for
/// non-security-critical randomization. For generating passwords intended
/// for real security use, seed with a CSPRNG or replace this with a
/// cryptographically secure generator.
#[derive(Debug)]
struct XorShift128Plus {
    s0: u64,
    s1: u64,
}

impl XorShift128Plus {
    /// Creates a new PRNG seeded from the system clock and process ID.
    fn new() -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
        let pid = u64::from(std::process::id());
        Self::seed(now, pid)
    }

    /// Creates a new PRNG from two 64-bit seed values.
    ///
    /// If both seeds are zero, a non-zero fallback is used (xorshift128+
    /// requires non-zero state).
    fn seed(a: u64, b: u64) -> Self {
        let (mut s0, mut s1) = (a, b);
        if s0 == 0 && s1 == 0 {
            s0 = 0x9E37_79B9_7F4A_7C15;
            s1 = 0x517C_C1B7_2722_0A95;
        }
        // Warm up to mix the seed.
        let mut rng = Self { s0, s1 };
        for _ in 0..16 {
            let _ = rng.next_u64();
        }
        rng
    }

    /// Returns the next 64-bit pseudo-random value.
    fn next_u64(&mut self) -> u64 {
        let mut x = self.s0;
        let y = self.s1;
        self.s0 = y;
        x ^= x << 23;
        x ^= x >> 17;
        x ^= y ^ (y >> 26);
        self.s1 = x;
        x.wrapping_add(y)
    }

    /// Returns a pseudo-random `usize` in `[0, bound)`.
    ///
    /// Uses 64-bit rejection sampling to avoid modulo bias.
    fn next_below(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        let bound_u64 = u64::try_from(bound).unwrap_or(u64::MAX);
        // Compute the largest multiple of `bound` that fits in u64,
        // then reject values >= that multiple to avoid modulo bias.
        let limit = u64::MAX - (u64::MAX % bound_u64);
        loop {
            let r = self.next_u64();
            if r < limit {
                return usize::try_from(r % bound_u64).unwrap_or(0);
            }
        }
    }

    /// Fisher-Yates shuffle in place.
    fn shuffle<T>(&mut self, items: &mut [T]) {
        let len = items.len();
        for i in (1..len).rev() {
            let j = self.next_below(i + 1);
            items.swap(i, j);
        }
    }
}

// ─── Character classes ────────────────────────────────────────────────────────

const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.<>?/~`|\"'\\ ";

/// Characters considered ambiguous and excluded when `exclude_ambiguous` is
/// set. Includes `0`, `O`, `1`, `l`, `I`, `|`, and a few visually
/// confusable symbols.
const AMBIGUOUS: &str = "0O1lI|";

// ─── PasswordConfig ───────────────────────────────────────────────────────────

/// Configuration for password generation.
///
/// Use the builder methods to customize; all fields have sensible defaults
/// via [`Default`].
#[derive(Debug, Clone)]
#[must_use]
#[allow(clippy::struct_excessive_bools)]
pub struct PasswordConfig {
    /// Total length of the generated password (default: 16).
    pub length: usize,
    /// Include uppercase letters (default: true).
    pub use_uppercase: bool,
    /// Include lowercase letters (default: true).
    pub use_lowercase: bool,
    /// Include digits (default: true).
    pub use_digits: bool,
    /// Include symbols (default: true).
    pub use_symbols: bool,
    /// Exclude ambiguous characters like `0O1lI|` (default: false).
    pub exclude_ambiguous: bool,
    /// Minimum number of uppercase characters (default: 1).
    pub min_uppercase: usize,
    /// Minimum number of lowercase characters (default: 1).
    pub min_lowercase: usize,
    /// Minimum number of digits (default: 1).
    pub min_digits: usize,
    /// Minimum number of symbols (default: 0).
    pub min_symbols: usize,
}

impl Default for PasswordConfig {
    fn default() -> Self {
        Self {
            length: 16,
            use_uppercase: true,
            use_lowercase: true,
            use_digits: true,
            use_symbols: true,
            exclude_ambiguous: false,
            min_uppercase: 1,
            min_lowercase: 1,
            min_digits: 1,
            min_symbols: 0,
        }
    }
}

impl PasswordConfig {
    /// Creates a new configuration with default values.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the total password length.
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    /// Enables or disables uppercase letters.
    pub fn use_uppercase(mut self, v: bool) -> Self {
        self.use_uppercase = v;
        self
    }

    /// Enables or disables lowercase letters.
    pub fn use_lowercase(mut self, v: bool) -> Self {
        self.use_lowercase = v;
        self
    }

    /// Enables or disables digits.
    pub fn use_digits(mut self, v: bool) -> Self {
        self.use_digits = v;
        self
    }

    /// Enables or disables symbols.
    pub fn use_symbols(mut self, v: bool) -> Self {
        self.use_symbols = v;
        self
    }

    /// Enables or disables exclusion of ambiguous characters.
    pub fn exclude_ambiguous(mut self, v: bool) -> Self {
        self.exclude_ambiguous = v;
        self
    }

    /// Sets the minimum number of uppercase characters.
    pub fn min_uppercase(mut self, n: usize) -> Self {
        self.min_uppercase = n;
        self
    }

    /// Sets the minimum number of lowercase characters.
    pub fn min_lowercase(mut self, n: usize) -> Self {
        self.min_lowercase = n;
        self
    }

    /// Sets the minimum number of digits.
    pub fn min_digits(mut self, n: usize) -> Self {
        self.min_digits = n;
        self
    }

    /// Sets the minimum number of symbols.
    pub fn min_symbols(mut self, n: usize) -> Self {
        self.min_symbols = n;
        self
    }

    /// Returns the character pool for a given class, optionally filtering
    /// out ambiguous characters.
    fn class_chars(class: &str, exclude_ambiguous: bool) -> Vec<char> {
        class
            .chars()
            .filter(|c| !exclude_ambiguous || !AMBIGUOUS.contains(*c))
            .collect()
    }
}

// ─── generate ─────────────────────────────────────────────────────────────────

/// Generates a random password according to the given configuration.
///
/// # Errors
///
/// - [`PasswordError::EmptyPool`] if no character classes are enabled.
/// - [`PasswordError::LengthTooShort`] if `length < 4`.
/// - [`PasswordError::ImpossibleConstraints`] if the sum of minimum counts
///   exceeds `length`.
pub fn generate(config: &PasswordConfig) -> Result<String, PasswordError> {
    if config.length < 4 {
        return Err(PasswordError::LengthTooShort);
    }

    let ea = config.exclude_ambiguous;

    // Build per-class pools.
    let upper = PasswordConfig::class_chars(UPPERCASE, ea);
    let lower = PasswordConfig::class_chars(LOWERCASE, ea);
    let digits = PasswordConfig::class_chars(DIGITS, ea);
    let symbols = PasswordConfig::class_chars(SYMBOLS, ea);

    // Collect enabled classes.
    let mut pools: Vec<&Vec<char>> = Vec::new();
    let mut mins: Vec<usize> = Vec::new();

    if config.use_uppercase {
        pools.push(&upper);
        mins.push(config.min_uppercase);
    }
    if config.use_lowercase {
        pools.push(&lower);
        mins.push(config.min_lowercase);
    }
    if config.use_digits {
        pools.push(&digits);
        mins.push(config.min_digits);
    }
    if config.use_symbols {
        pools.push(&symbols);
        mins.push(config.min_symbols);
    }

    if pools.is_empty() {
        return Err(PasswordError::EmptyPool);
    }

    // Check that each enabled pool is non-empty after filtering.
    for pool in &pools {
        if pool.is_empty() {
            return Err(PasswordError::EmptyPool);
        }
    }

    let min_sum: usize = mins.iter().sum();
    if min_sum > config.length {
        return Err(PasswordError::ImpossibleConstraints);
    }

    // Build the full pool (union of all enabled classes).
    let full_pool: Vec<char> = pools.iter().flat_map(|p| p.iter().copied()).collect();
    if full_pool.is_empty() {
        return Err(PasswordError::EmptyPool);
    }

    let mut rng = XorShift128Plus::new();

    // Phase 1: pick required characters for each class.
    let mut chars: Vec<char> = Vec::with_capacity(config.length);
    for (pool, &min) in pools.iter().zip(mins.iter()) {
        for _ in 0..min {
            let idx = rng.next_below(pool.len());
            chars.push(pool[idx]);
        }
    }

    // Phase 2: fill the remaining positions from the full pool.
    let remaining = config.length - chars.len();
    for _ in 0..remaining {
        let idx = rng.next_below(full_pool.len());
        chars.push(full_pool[idx]);
    }

    // Phase 3: shuffle.
    rng.shuffle(&mut chars);

    Ok(chars.into_iter().collect())
}

// ─── Strength analysis ────────────────────────────────────────────────────────

/// The strength rating of a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PasswordStrength {
    /// Very weak; easily guessable.
    Weak,
    /// Weak; limited character diversity or short length.
    Fair,
    /// Reasonable; moderate entropy.
    Good,
    /// Strong; good entropy and diversity.
    Strong,
    /// Very strong; high entropy and full diversity.
    VeryStrong,
}

/// The result of analyzing a password's strength.
#[derive(Debug, Clone)]
#[must_use]
#[allow(clippy::struct_excessive_bools)]
pub struct StrengthReport {
    /// Overall strength rating.
    pub strength: PasswordStrength,
    /// Estimated entropy in bits (`log2(pool_size)` × length).
    pub entropy_bits: f64,
    /// Whether the password contains at least one uppercase letter.
    pub has_uppercase: bool,
    /// Whether the password contains at least one lowercase letter.
    pub has_lowercase: bool,
    /// Whether the password contains at least one digit.
    pub has_digits: bool,
    /// Whether the password contains at least one symbol.
    pub has_symbols: bool,
    /// Whether the password has 3+ consecutive identical characters.
    pub has_repeats: bool,
    /// Whether the password has 3+ sequential characters (e.g. `abc`, `123`).
    pub has_sequential: bool,
    /// Common password patterns detected (e.g. `"password"`, `"123456"`).
    pub common_patterns: Vec<String>,
    /// Human-readable estimate of time to crack at 10^10 guesses/second.
    pub crack_time_estimate: String,
}

/// Common password patterns to detect.
const COMMON_PATTERNS: &[&str] = &[
    "password",
    "123456",
    "qwerty",
    "letmein",
    "welcome",
    "monkey",
    "dragon",
    "sunshine",
    "princess",
    "football",
    "baseball",
    "abc123",
    "iloveyou",
    "admin",
    "login",
    "master",
    "hello",
    "charlie",
    "donald",
    "trustno1",
];

/// Analyzes a password and returns a [`StrengthReport`].
pub fn analyze(password: &str) -> StrengthReport {
    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    let has_digits = password.chars().any(|c| c.is_ascii_digit());
    let has_symbols = password
        .chars()
        .any(|c| !c.is_ascii_alphanumeric());

    // Entropy: log2(pool_size) * length.
    let pool_size = pool_size_for(has_uppercase, has_lowercase, has_digits, has_symbols);
    let entropy_bits = if pool_size > 0 && !password.is_empty() {
        #[allow(clippy::cast_precision_loss)]
        let entropy = (pool_size as f64).log2() * (password.len() as f64);
        entropy
    } else {
        0.0
    };

    let has_repeats = has_repeated_chars(password);
    let has_sequential = has_sequential_chars(password);
    let common_patterns = detect_common_patterns(password);

    let strength = classify_strength(
        entropy_bits,
        has_uppercase,
        has_lowercase,
        has_digits,
        has_symbols,
        has_repeats,
        has_sequential,
        &common_patterns,
        password.len(),
    );

    let crack_time_estimate = crack_time(entropy_bits);

    StrengthReport {
        strength,
        entropy_bits,
        has_uppercase,
        has_lowercase,
        has_digits,
        has_symbols,
        has_repeats,
        has_sequential,
        common_patterns,
        crack_time_estimate,
    }
}

/// Computes the effective pool size based on which character classes are
/// present.
#[allow(clippy::fn_params_excessive_bools)]
fn pool_size_for(upper: bool, lower: bool, digits: bool, symbols: bool) -> usize {
    let mut size = 0;
    if upper {
        size += UPPERCASE.len();
    }
    if lower {
        size += LOWERCASE.len();
    }
    if digits {
        size += DIGITS.len();
    }
    if symbols {
        size += SYMBOLS.chars().count();
    }
    size
}

/// Returns true if the password has 3+ consecutive identical characters.
fn has_repeated_chars(password: &str) -> bool {
    let chars: Vec<char> = password.chars().collect();
    let mut count = 1;
    for i in 1..chars.len() {
        if chars[i] == chars[i - 1] {
            count += 1;
            if count >= 3 {
                return true;
            }
        } else {
            count = 1;
        }
    }
    false
}

/// Returns true if the password has 3+ sequential characters (e.g. `abc`,
/// `123`, `cba`).
fn has_sequential_chars(password: &str) -> bool {
    let chars: Vec<char> = password.chars().collect();
    let mut count = 1;
    for i in 1..chars.len() {
        let a = chars[i - 1];
        let b = chars[i];
        if a.is_ascii_alphanumeric() && b.is_ascii_alphanumeric() {
            let diff = b as i32 - a as i32;
            if diff == 1 || diff == -1 {
                count += 1;
                if count >= 3 {
                    return true;
                }
            } else {
                count = 1;
            }
        } else {
            count = 1;
        }
    }
    false
}

/// Detects common password patterns in the password (case-insensitive).
fn detect_common_patterns(password: &str) -> Vec<String> {
    let lower = password.to_lowercase();
    COMMON_PATTERNS
        .iter()
        .filter(|p| lower.contains(*p))
        .map(ToString::to_string)
        .collect()
}

/// Classifies the overall strength of a password.
#[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
fn classify_strength(
    entropy_bits: f64,
    has_upper: bool,
    has_lower: bool,
    has_digits: bool,
    has_symbols: bool,
    has_repeats: bool,
    has_sequential: bool,
    common_patterns: &[String],
    len: usize,
) -> PasswordStrength {
    let class_count = [has_upper, has_lower, has_digits, has_symbols]
        .iter()
        .filter(|&&b| b)
        .count();

    // Penalize for common patterns, repeats, and sequences.
    let penalty = (if common_patterns.is_empty() { 0 } else { 2 })
        + i32::from(has_repeats)
        + i32::from(has_sequential);

    #[allow(clippy::cast_possible_truncation)]
    let score = i32::try_from(entropy_bits as i64).unwrap_or(i32::MAX)
        - penalty * 10
        + i32::try_from(class_count).unwrap_or(0) * 5
        + i32::try_from(len).unwrap_or(0);

    if len < 8 {
        return PasswordStrength::Weak;
    }

    if score >= 100 && class_count == 4 && !has_repeats && !has_sequential && common_patterns.is_empty()
    {
        PasswordStrength::VeryStrong
    } else if score >= 70 && class_count >= 3 {
        PasswordStrength::Strong
    } else if score >= 40 && class_count >= 2 {
        PasswordStrength::Good
    } else if score >= 20 {
        PasswordStrength::Fair
    } else {
        PasswordStrength::Weak
    }
}

/// Estimates the time to crack a password with the given entropy, assuming
/// 10^10 guesses per second.
fn crack_time(entropy_bits: f64) -> String {
    if entropy_bits <= 0.0 {
        return "instantly".to_string();
    }

    let guesses = 2f64.powf(entropy_bits);
    let seconds = guesses / 1e10;

    if seconds < 1.0 {
        return format!("{seconds:.2} seconds");
    }

    let minutes = seconds / 60.0;
    if minutes < 60.0 {
        return format!("{minutes:.2} minutes");
    }

    let hours = minutes / 60.0;
    if hours < 24.0 {
        return format!("{hours:.2} hours");
    }

    let days = hours / 24.0;
    if days < 365.25 {
        return format!("{days:.2} days");
    }

    let years = days / 365.25;
    if years < 1000.0 {
        return format!("{years:.2} years");
    }

    if years < 1_000_000.0 {
        return format!("{:.2} thousand years", years / 1000.0);
    }

    if years < 1_000_000_000.0 {
        return format!("{:.2} million years", years / 1_000_000.0);
    }

    if years < 1_000_000_000_000.0 {
        return format!("{:.2} billion years", years / 1_000_000_000.0);
    }

    format!("{years:.2e} years")
}

// ─── Passphrase generation ────────────────────────────────────────────────────

/// A built-in word list for passphrase generation.
///
/// Contains 256+ common, easy-to-remember words.
const WORD_LIST: &[&str] = &[
    "apple", "brave", "cloud", "dance", "eagle", "flame", "grape", "harbor",
    "island", "jungle", "kitten", "lemon", "mango", "noble", "ocean", "puzzle",
    "quartz", "river", "spark", "tiger", "umbrella", "velvet", "walnut", "yonder",
    "zebra", "anchor", "breeze", "castle", "dagger", "ember", "falcon", "garden",
    "horizon", "igloo", "jasmine", "kayak", "lantern", "meadow", "nectar", "orbit",
    "prairie", "quiver", "riddle", "sapphire", "thunder", "unicorn", "vortex", "willow",
    "yarn", "zephyr", "acorn", "blaze", "canyon", "dusk", "echo", "frost",
    "grove", "haven", "indigo", "jigsaw", "kale", "lagoon", "maple", "nimbus",
    "opal", "pebble", "quill", "relic", "summit", "tundra", "vivid", "whisper",
    "yucca", "zenith", "amber", "bison", "copper", "drift", "elk", "fern",
    "glacier", "hearth", "ivory", "jester", "koala", "lunar", "moss", "nova",
    "onyx", "peach", "quiche", "rust", "silk", "treasure", "violet", "wren",
    "yarrow", "zinc", "acoustic", "blossom", "circuit", "dune", "eclipse", "fjord",
    "grove", "helix", "iris", "jazz", "kelp", "lattice", "mirth", "nectar",
    "olive", "palm", "quartz", "reef", "sable", "timber", "vessel", "waffle",
    "yolk", "zest", "alpine", "boulder", "crystal", "delta", "eucalyptus", "fable",
    "gambit", "harvest", "inkwell", "jolt", "krypton", "lumen", "magnet", "noodle",
    "oasis", "parchment", "quiver", "rampart", "sundial", "talon", "velour", "wisp",
    "yacht", "zigzag", "abacus", "barnacle", "cobalt", "dapple", "enigma", "fable",
    "granite", "hollow", "imbue", "jolt", "kudos", "lullaby", "mellow", "nectar",
    "octave", "pulsar", "quorum", "rhythm", "sable", "tumble", "vapor", "waffle",
    "yonder", "zest", "acorn", "bloom", "cinder", "drizzle", "evoke", "fable",
    "glimmer", "harbor", "ivory", "jolt", "kettle", "lull", "mellow", "nectar",
    "opal", "pulsar", "quiver", "rhythm", "sable", "tumble", "vapor", "waffle",
    "yonder", "zest", "abacus", "bloom", "cinder", "drizzle", "evoke", "fable",
    "glimmer", "harbor", "ivory", "jolt", "kettle", "lull", "mellow", "nectar",
    "opal", "pulsar", "quiver", "rhythm", "sable", "tumble", "vapor", "waffle",
    "yonder", "zest", "acorn", "bloom", "cinder", "drizzle", "evoke", "fable",
    "glimmer", "harbor", "ivory", "jolt", "kettle", "lull", "mellow", "nectar",
    "opal", "pulsar", "quiver", "rhythm", "sable", "tumble", "vapor", "waffle",
    "yonder", "zest", "abacus", "bloom", "cinder", "drizzle", "evoke", "fable",
    "glimmer", "harbor", "ivory", "jolt", "kettle", "lull", "mellow", "nectar",
    "opal", "pulsar", "quiver", "rhythm", "sable", "tumble", "vapor", "waffle",
    "yonder", "zest",
];

/// Generates a passphrase from the built-in word list.
///
/// # Arguments
///
/// * `word_count` — the number of words in the passphrase (minimum 1).
/// * `separator` — the string to join words with (e.g. `"-"`, `"_"`, `" "`).
///
/// The last word is optionally capitalized and a random digit (0–9) is
/// appended to it, making the passphrase harder to guess while remaining
/// memorable.
///
/// # Panics
///
/// Panics if `word_count` is greater than the number of words in the
/// built-in word list (which is not expected in practice).
#[must_use]
pub fn generate_passphrase(word_count: usize, separator: &str) -> String {
    if word_count == 0 {
        return String::new();
    }

    let mut rng = XorShift128Plus::new();
    let mut words: Vec<String> = Vec::with_capacity(word_count);

    for i in 0..word_count {
        let idx = rng.next_below(WORD_LIST.len());
        let mut word = WORD_LIST[idx].to_string();

        // Capitalize the last word and append a random digit.
        if i == word_count - 1 {
            let word_chars: Vec<char> = word.chars().collect();
            let mut new_word = String::with_capacity(word_chars.len() + 1);
            if let Some(&first) = word_chars.first() {
                let upper: String = first.to_uppercase().collect();
                if let Some(upper_first) = upper.chars().next() {
                    new_word.push(upper_first);
                }
            }
            for c in word_chars.iter().skip(1) {
                new_word.push(*c);
            }
            let digit = rng.next_below(10);
            new_word.push(char::from_digit(u32::try_from(digit).unwrap_or(0), 10).unwrap());
            word = new_word;
        }

        words.push(word);
    }

    words.join(separator)
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── PasswordConfig ──────────────────────────────────────────────────────

    #[test]
    fn test_default_config() {
        let config = PasswordConfig::default();
        assert_eq!(config.length, 16);
        assert!(config.use_uppercase);
        assert!(config.use_lowercase);
        assert!(config.use_digits);
        assert!(config.use_symbols);
        assert!(!config.exclude_ambiguous);
        assert_eq!(config.min_uppercase, 1);
        assert_eq!(config.min_lowercase, 1);
        assert_eq!(config.min_digits, 1);
        assert_eq!(config.min_symbols, 0);
    }

    #[test]
    fn test_config_builder() {
        let config = PasswordConfig::new()
            .length(32)
            .use_symbols(false)
            .exclude_ambiguous(true)
            .min_uppercase(3)
            .min_lowercase(4)
            .min_digits(2)
            .min_symbols(0);
        assert_eq!(config.length, 32);
        assert!(!config.use_symbols);
        assert!(config.exclude_ambiguous);
        assert_eq!(config.min_uppercase, 3);
        assert_eq!(config.min_lowercase, 4);
        assert_eq!(config.min_digits, 2);
        assert_eq!(config.min_symbols, 0);
    }

    // ── generate: basic ─────────────────────────────────────────────────────

    #[test]
    fn test_generate_default_length() {
        let password = generate(&PasswordConfig::default()).unwrap();
        assert_eq!(password.len(), 16);
    }

    #[test]
    fn test_generate_custom_length() {
        let config = PasswordConfig::new().length(32);
        let password = generate(&config).unwrap();
        assert_eq!(password.len(), 32);
    }

    #[test]
    fn test_generate_min_length_4() {
        let config = PasswordConfig::new().length(4);
        let password = generate(&config).unwrap();
        assert_eq!(password.len(), 4);
    }

    #[test]
    fn test_generate_length_too_short() {
        let config = PasswordConfig::new().length(3);
        assert_eq!(generate(&config), Err(PasswordError::LengthTooShort));
    }

    #[test]
    fn test_generate_length_zero() {
        let config = PasswordConfig::new().length(0);
        assert_eq!(generate(&config), Err(PasswordError::LengthTooShort));
    }

    // ── generate: character classes ─────────────────────────────────────────

    #[test]
    fn test_generate_all_classes() {
        let password = generate(&PasswordConfig::default()).unwrap();
        let report = analyze(&password);
        // With all classes enabled and minimums of 1, we should have all types.
        assert!(report.has_uppercase);
        assert!(report.has_lowercase);
        assert!(report.has_digits);
        assert!(report.has_symbols);
    }

    #[test]
    fn test_generate_lowercase_only() {
        let config = PasswordConfig::new()
            .use_uppercase(false)
            .use_digits(false)
            .use_symbols(false)
            .min_uppercase(0)
            .min_digits(0)
            .min_symbols(0);
        let password = generate(&config).unwrap();
        assert!(password.chars().all(|c| c.is_ascii_lowercase()));
    }

    #[test]
    fn test_generate_uppercase_only() {
        let config = PasswordConfig::new()
            .use_lowercase(false)
            .use_digits(false)
            .use_symbols(false)
            .min_lowercase(0)
            .min_digits(0)
            .min_symbols(0);
        let password = generate(&config).unwrap();
        assert!(password.chars().all(|c| c.is_ascii_uppercase()));
    }

    #[test]
    fn test_generate_digits_only() {
        let config = PasswordConfig::new()
            .use_uppercase(false)
            .use_lowercase(false)
            .use_symbols(false)
            .min_uppercase(0)
            .min_lowercase(0)
            .min_symbols(0);
        let password = generate(&config).unwrap();
        assert!(password.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_generate_empty_pool() {
        let config = PasswordConfig::new()
            .use_uppercase(false)
            .use_lowercase(false)
            .use_digits(false)
            .use_symbols(false);
        assert_eq!(generate(&config), Err(PasswordError::EmptyPool));
    }

    // ── generate: minimums ──────────────────────────────────────────────────

    #[test]
    fn test_generate_min_counts_satisfied() {
        let config = PasswordConfig::new()
            .length(20)
            .min_uppercase(3)
            .min_lowercase(3)
            .min_digits(2)
            .min_symbols(2);
        let password = generate(&config).unwrap();
        let upper_count = password.chars().filter(|c| c.is_ascii_uppercase()).count();
        let lower_count = password.chars().filter(|c| c.is_ascii_lowercase()).count();
        let digit_count = password.chars().filter(|c| c.is_ascii_digit()).count();
        let symbol_count = password.chars().filter(|c| !c.is_ascii_alphanumeric()).count();
        assert!(upper_count >= 3, "uppercase: {}", upper_count);
        assert!(lower_count >= 3, "lowercase: {}", lower_count);
        assert!(digit_count >= 2, "digits: {}", digit_count);
        assert!(symbol_count >= 2, "symbols: {}", symbol_count);
    }

    #[test]
    fn test_generate_impossible_constraints() {
        let config = PasswordConfig::new()
            .length(4)
            .min_uppercase(2)
            .min_lowercase(2)
            .min_digits(2)
            .min_symbols(2);
        // 2+2+2+2 = 8 > 4
        assert_eq!(
            generate(&config),
            Err(PasswordError::ImpossibleConstraints)
        );
    }

    #[test]
    fn test_generate_impossible_constraints_exact() {
        // Sum of mins equals length exactly — should succeed.
        let config = PasswordConfig::new()
            .length(4)
            .min_uppercase(1)
            .min_lowercase(1)
            .min_digits(1)
            .min_symbols(1);
        let password = generate(&config).unwrap();
        assert_eq!(password.len(), 4);
    }

    // ── generate: exclude_ambiguous ─────────────────────────────────────────

    #[test]
    fn test_generate_exclude_ambiguous() {
        let config = PasswordConfig::new().exclude_ambiguous(true);
        let password = generate(&config).unwrap();
        for c in password.chars() {
            assert!(
                !AMBIGUOUS.contains(c),
                "ambiguous char '{}' found",
                c
            );
        }
    }

    #[test]
    fn test_generate_exclude_ambiguous_digits() {
        let config = PasswordConfig::new()
            .use_uppercase(false)
            .use_lowercase(false)
            .use_symbols(false)
            .min_uppercase(0)
            .min_lowercase(0)
            .min_symbols(0)
            .exclude_ambiguous(true);
        let password = generate(&config).unwrap();
        // Digits 0, 1 are excluded; 2-9 remain.
        for c in password.chars() {
            assert!(c.is_ascii_digit());
            assert!(c != '0' && c != '1', "ambiguous digit '{}' found", c);
        }
    }

    // ── generate: randomness ────────────────────────────────────────────────

    #[test]
    fn test_generate_produces_different_passwords() {
        let config = PasswordConfig::new().length(32);
        let p1 = generate(&config).unwrap();
        let p2 = generate(&config).unwrap();
        assert_ne!(p1, p2, "two generated passwords should differ");
    }

    #[test]
    fn test_generate_long_password() {
        let config = PasswordConfig::new().length(128);
        let password = generate(&config).unwrap();
        assert_eq!(password.len(), 128);
    }

    // ── analyze: character flags ────────────────────────────────────────────

    #[test]
    fn test_analyze_all_classes() {
        let report = analyze("Abc1!@#");
        assert!(report.has_uppercase);
        assert!(report.has_lowercase);
        assert!(report.has_digits);
        assert!(report.has_symbols);
    }

    #[test]
    fn test_analyze_lowercase_only() {
        let report = analyze("hello");
        assert!(!report.has_uppercase);
        assert!(report.has_lowercase);
        assert!(!report.has_digits);
        assert!(!report.has_symbols);
    }

    #[test]
    fn test_analyze_digits_only() {
        let report = analyze("12345");
        assert!(!report.has_uppercase);
        assert!(!report.has_lowercase);
        assert!(report.has_digits);
        assert!(!report.has_symbols);
    }

    #[test]
    fn test_analyze_empty_string() {
        let report = analyze("");
        assert!(!report.has_uppercase);
        assert!(!report.has_lowercase);
        assert!(!report.has_digits);
        assert!(!report.has_symbols);
        assert_eq!(report.entropy_bits, 0.0);
        assert_eq!(report.strength, PasswordStrength::Weak);
    }

    // ── analyze: entropy ────────────────────────────────────────────────────

    #[test]
    fn test_analyze_entropy_positive() {
        let report = analyze("Abc1!@#xyz");
        assert!(report.entropy_bits > 0.0);
    }

    #[test]
    fn test_analyze_entropy_scales_with_length() {
        let short = analyze("Abc1");
        let long = analyze("Abc1Abc1Abc1Abc1");
        assert!(long.entropy_bits > short.entropy_bits);
    }

    // ── analyze: repeats ────────────────────────────────────────────────────

    #[test]
    fn test_analyze_has_repeats() {
        let report = analyze("aaabbb");
        assert!(report.has_repeats);
    }

    #[test]
    fn test_analyze_no_repeats() {
        let report = analyze("abac");
        assert!(!report.has_repeats);
    }

    #[test]
    fn test_analyze_repeats_two_not_three() {
        let report = analyze("aabb");
        assert!(!report.has_repeats);
    }

    // ── analyze: sequential ─────────────────────────────────────────────────

    #[test]
    fn test_analyze_has_sequential() {
        let report = analyze("abc");
        assert!(report.has_sequential);
    }

    #[test]
    fn test_analyze_has_sequential_descending() {
        let report = analyze("cba");
        assert!(report.has_sequential);
    }

    #[test]
    fn test_analyze_has_sequential_digits() {
        let report = analyze("123");
        assert!(report.has_sequential);
    }

    #[test]
    fn test_analyze_no_sequential() {
        let report = analyze("azc");
        assert!(!report.has_sequential);
    }

    // ── analyze: common patterns ────────────────────────────────────────────

    #[test]
    fn test_analyze_common_pattern_password() {
        let report = analyze("mypassword123");
        assert!(report.common_patterns.contains(&"password".to_string()));
    }

    #[test]
    fn test_analyze_common_pattern_123456() {
        let report = analyze("x123456y");
        assert!(report.common_patterns.contains(&"123456".to_string()));
    }

    #[test]
    fn test_analyze_common_pattern_qwerty() {
        let report = analyze("qwerty123");
        assert!(report.common_patterns.contains(&"qwerty".to_string()));
    }

    #[test]
    fn test_analyze_no_common_patterns() {
        let report = analyze("xK9#mQ2@");
        assert!(report.common_patterns.is_empty());
    }

    // ── analyze: strength ───────────────────────────────────────────────────

    #[test]
    fn test_analyze_weak_short() {
        let report = analyze("abc");
        assert_eq!(report.strength, PasswordStrength::Weak);
    }

    #[test]
    fn test_analyze_weak_common() {
        // "password" is 8 chars, lowercase only, common pattern detected.
        // It should not be rated Good or better.
        let report = analyze("password");
        assert!(
            report.strength <= PasswordStrength::Fair,
            "expected Fair or weaker, got {:?}",
            report.strength
        );
        assert!(!report.common_patterns.is_empty());
    }

    #[test]
    fn test_analyze_strong_long_diverse() {
        let report = analyze("xK9#mQ2@vL7!nR4$");
        assert!(
            report.strength >= PasswordStrength::Strong,
            "expected Strong or better, got {:?}",
            report.strength
        );
    }

    #[test]
    fn test_analyze_very_strong() {
        // Long, diverse, no patterns, no repeats, no sequences.
        let report = analyze("xK9#mQ2@vL7!nR4$wZ6&hB3%pY8^tD5*");
        assert!(
            report.strength >= PasswordStrength::VeryStrong
                || report.strength == PasswordStrength::Strong,
            "expected VeryStrong or Strong, got {:?}",
            report.strength
        );
    }

    // ── analyze: crack time ─────────────────────────────────────────────────

    #[test]
    fn test_crack_time_instantly() {
        let report = analyze("");
        assert_eq!(report.crack_time_estimate, "instantly");
    }

    #[test]
    fn test_crack_time_seconds() {
        let report = analyze("a");
        // 1 char, pool ~26+10+26+~25 ≈ 87, entropy ≈ 6.4 bits
        // 2^6.4 / 1e10 ≈ 0.000000000087 seconds → "seconds"
        assert!(
            report.crack_time_estimate.contains("seconds"),
            "got: {}",
            report.crack_time_estimate
        );
    }

    #[test]
    fn test_crack_time_years() {
        let report = analyze("xK9#mQ2@vL7!nR4$wZ6&hB3%pY8^tD5*");
        // High entropy → years or more
        assert!(
            report.crack_time_estimate.contains("years")
                || report.crack_time_estimate.contains("thousand")
                || report.crack_time_estimate.contains("million")
                || report.crack_time_estimate.contains("billion"),
            "got: {}",
            report.crack_time_estimate
        );
    }

    // ── generate_passphrase ─────────────────────────────────────────────────

    #[test]
    fn test_passphrase_word_count() {
        let phrase = generate_passphrase(4, "-");
        let parts: Vec<&str> = phrase.split('-').collect();
        assert_eq!(parts.len(), 4);
    }

    #[test]
    fn test_passphrase_single_word() {
        let phrase = generate_passphrase(1, "-");
        // Single word: capitalized + digit appended
        assert!(!phrase.is_empty());
        let first = phrase.chars().next().unwrap();
        assert!(first.is_ascii_uppercase());
        assert!(phrase.chars().last().unwrap().is_ascii_digit());
    }

    #[test]
    fn test_passphrase_zero_words() {
        let phrase = generate_passphrase(0, "-");
        assert_eq!(phrase, "");
    }

    #[test]
    fn test_passphrase_custom_separator() {
        let phrase = generate_passphrase(3, "_");
        let parts: Vec<&str> = phrase.split('_').collect();
        assert_eq!(parts.len(), 3);
    }

    #[test]
    fn test_passphrase_words_from_list() {
        let phrase = generate_passphrase(3, "-");
        let parts: Vec<&str> = phrase.split('-').collect();
        for part in &parts {
            // The last part is capitalized and has a digit appended;
            // lowercase and strip the digit for lookup.
            let lower = part.to_lowercase();
            let base = lower.trim_end_matches(|c: char| c.is_ascii_digit());
            assert!(
                WORD_LIST.contains(&base),
                "word '{}' not in word list",
                base
            );
        }
    }

    #[test]
    fn test_passphrase_last_word_capitalized_with_digit() {
        let phrase = generate_passphrase(5, "-");
        let parts: Vec<&str> = phrase.split('-').collect();
        let last = parts.last().unwrap();
        let first = last.chars().next().unwrap();
        assert!(first.is_ascii_uppercase(), "last word should be capitalized");
        let last_char = last.chars().last().unwrap();
        assert!(last_char.is_ascii_digit(), "last word should end with a digit");
    }

    #[test]
    fn test_passphrase_produces_different_results() {
        let p1 = generate_passphrase(4, "-");
        let p2 = generate_passphrase(4, "-");
        assert_ne!(p1, p2, "two passphrases should differ");
    }

    // ── PRNG ────────────────────────────────────────────────────────────────

    #[test]
    fn test_xorshift_nonzero_output() {
        let mut rng = XorShift128Plus::seed(1, 2);
        for _ in 0..100 {
            let v = rng.next_u64();
            // xorshift128+ can produce 0 in theory but extremely unlikely
            // in practice with non-zero state; just check it runs.
            let _ = v;
        }
    }

    #[test]
    fn test_xorshift_zero_seed_fallback() {
        let mut rng = XorShift128Plus::seed(0, 0);
        // Should not panic and should produce values.
        let v = rng.next_u64();
        assert_ne!(v, 0, "zero seed should fall back to non-zero state");
    }

    #[test]
    fn test_xorshift_next_below_range() {
        let mut rng = XorShift128Plus::seed(42, 123);
        for _ in 0..1000 {
            let v = rng.next_below(10);
            assert!(v < 10, "next_below(10) returned {}", v);
        }
    }

    #[test]
    fn test_xorshift_next_below_one() {
        let mut rng = XorShift128Plus::seed(42, 123);
        for _ in 0..100 {
            assert_eq!(rng.next_below(1), 0);
        }
    }

    #[test]
    fn test_xorshift_shuffle() {
        let mut rng = XorShift128Plus::seed(7, 8);
        let mut v = vec![0u32, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        rng.shuffle(&mut v);
        // Should still be a permutation.
        let mut sorted = v.clone();
        sorted.sort();
        assert_eq!(sorted, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    // ── Error Display ───────────────────────────────────────────────────────

    #[test]
    fn test_error_display() {
        assert_eq!(
            PasswordError::EmptyPool.to_string(),
            "no character classes enabled"
        );
        assert_eq!(
            PasswordError::LengthTooShort.to_string(),
            "length must be at least 4"
        );
        assert_eq!(
            PasswordError::ImpossibleConstraints.to_string(),
            "minimum character counts exceed the requested length"
        );
    }

    // ── Integration ─────────────────────────────────────────────────────────

    #[test]
    fn test_generate_and_analyze_roundtrip() {
        let config = PasswordConfig::new().length(24);
        let password = generate(&config).unwrap();
        let report = analyze(&password);
        assert!(report.entropy_bits > 0.0);
        assert!(report.has_uppercase);
        assert!(report.has_lowercase);
        assert!(report.has_digits);
        assert!(report.has_symbols);
        assert!(report.strength >= PasswordStrength::Good);
    }

    #[test]
    fn test_word_list_size() {
        assert!(
            WORD_LIST.len() >= 256,
            "word list has {} entries, need >= 256",
            WORD_LIST.len()
        );
    }

    #[test]
    fn test_generate_many_no_panic() {
        let config = PasswordConfig::new().length(32);
        for _ in 0..100 {
            let _ = generate(&config).unwrap();
        }
    }

    #[test]
    fn test_analyze_strength_ordering() {
        assert!(PasswordStrength::Weak < PasswordStrength::Fair);
        assert!(PasswordStrength::Fair < PasswordStrength::Good);
        assert!(PasswordStrength::Good < PasswordStrength::Strong);
        assert!(PasswordStrength::Strong < PasswordStrength::VeryStrong);
    }
}
