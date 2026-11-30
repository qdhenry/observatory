//! The setup code itself: how it is made, shown, read back from what a person typed, hashed and
//! checked.
//!
//! # The code
//!
//! A code is 8 symbols of the alphabet [`ALPHABET`], shown as `XXXX-XXXX`, such as `K7QM-4XPA`.
//! The alphabet is Douglas Crockford's Base32: the ten digits and the capital letters without
//! `I`, `L`, `O` and `U`. It has no two symbols that look alike: `0` is in it and `O` is not, `1`
//! is in it and `I` and `L` are not. Each symbol is 5 bits, so a code is 40 bits, and the 5 random
//! bytes that make it give each symbol the same chance. They come from the operating system's
//! random source.
//!
//! # What a person types
//!
//! [`SetupCode::read`] reads what a person typed, in these steps:
//!
//! 1. It drops every space, tab and no-break space, and every hyphen and dash: `-`, the Unicode
//!    dashes from U+2010 to U+2015, and the minus sign U+2212. A person may type the code with or
//!    without its hyphen, and a text editor may turn the hyphen into a dash.
//! 2. It takes small letters as capitals.
//! 3. It reads `O` as `0`, and `I` and `L` as `1`, the symbols they look like.
//!
//! What is left must be 8 symbols of the alphabet. Anything else, such as 7 symbols or a `U`,
//! has not the form of a code, and is refused before any code is looked at.
//!
//! # The hash
//!
//! The database holds only the code's hash: Argon2id, version 19, in the PHC string form that the
//! rule `setup_code_hash_is_argon2id` asks for, with a salt of 16 random bytes. [`PARAMETERS`]
//! says why the cost is what it is. The hash is of the 8 symbols, without the hyphen.
//!
//! A [`SetupCode`] never shows itself by accident: its `Debug` form hides it, and it has no
//! `Display`. [`SetupCode::reveal`] gives its text, once, to the command that prints it.

use std::fmt;

use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{ARGON2ID_IDENT, Algorithm, Argon2, Params, PasswordHash, Version};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// The 32 symbols of a code, in the order of their values: Crockford's Base32.
pub const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// How many symbols a code has.
pub const SYMBOLS: usize = 8;

/// How many characters a code has as it is shown: the symbols and the hyphen.
pub const SHOWN: usize = 9;

/// How many symbols stand before the hyphen.
const HALF: usize = 4;

/// Where each symbol's 5 bits start in the 40 random bits, the first symbol at the top.
const SHIFTS: [u32; SYMBOLS] = [35, 30, 25, 20, 15, 10, 5, 0];

/// The most characters that [`SetupCode::read`] looks at. A code with its hyphen and a few spaces
/// is far shorter; a longer text is refused before it is read.
pub const LONGEST_TYPED: usize = 64;

/// The cost of the hash: 19 MiB of memory (19,456 KiB), 2 passes, 1 lane, and 32 bytes of output.
///
/// These are the lowest values that OWASP's guide to storing passwords recommends for Argon2id,
/// and the defaults of the `argon2` crate. A check takes some tens of milliseconds on one core of
/// a small server. The cost is chosen against two needs:
///
/// - A stolen copy of the database must not give the code back while it is of use. A code is of
///   use for 24 hours at most, and has 2^40 values. At this cost, trying half of them in a day
///   would take some millions of tries a second, each with its own 19 MiB.
/// - A wrong try must not be a way to exhaust the server. [`crate::setup`] bounds the checks: a
///   server checks one try at a time, each try that is checked is counted, also when its client
///   has gone, and the 30th wrong try cancels the code, after which no try of it is checked. So
///   wrong tries cost at most 30 checks for each code that the server makes, one at a time, and a
///   higher cost would only slow down the person with the right code.
///
/// The parameters are part of each hash. [`SetupCode::matches`] checks only a hash made with
/// exactly these: a row of the database with a memory cost of gigabytes would otherwise make each
/// try take that much memory.
pub const PARAMETERS: (u32, u32, u32, usize) = (19 * 1024, 2, 1, 32);

/// The bytes of salt of each hash.
const SALT_BYTES: usize = 16;

/// A setup code: made here, or read from what a person typed. Its `Debug` form hides it.
#[derive(Clone, PartialEq, Eq)]
pub struct SetupCode([u8; SYMBOLS]);

/// What a person typed does not have the form of a setup code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a setup code is 8 letters and digits, such as K7QM-4XPA")]
#[non_exhaustive]
pub struct Malformed;

/// The code's hash could not be made or checked.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum HashError {
    /// The system gave no random bytes.
    #[error("the system gave no random bytes for a setup code: {0}")]
    Random(getrandom::Error),
    /// The hash could not be made, or the stored hash is not one this program can check.
    #[error("the hash of a setup code could not be made or checked: {0}")]
    Hash(argon2::password_hash::Error),
    /// The thread that hashes did not come back, as when it panicked.
    #[error("the thread that hashes a setup code did not finish")]
    Thread,
    /// The stored hash is not one of Argon2id, version 19, with exactly [`PARAMETERS`], so it is not
    /// checked.
    #[error("the stored hash of the setup code was not made with this program's parameters, so it is not checked")]
    Parameters,
}

impl SetupCode {
    /// A new code from the operating system's random source.
    ///
    /// # Errors
    ///
    /// Fails when the system gives no random bytes.
    pub fn make() -> Result<Self, HashError> {
        // 40 random bits in the low 5 bytes of a number of 64 bits.
        let mut random = [0_u8; 8];
        getrandom::fill(random.get_mut(3..).unwrap_or_default()).map_err(HashError::Random)?;
        let bits = u64::from_be_bytes(random);
        let mut symbols = [0_u8; SYMBOLS];
        for (symbol, shift) in symbols.iter_mut().zip(SHIFTS) {
            let value = usize::try_from(bits.checked_shr(shift).unwrap_or(0) & 0b1_1111).unwrap_or(0);
            *symbol = ALPHABET.get(value).copied().unwrap_or(b'0');
        }
        Ok(Self(symbols))
    }

    /// The code that a person typed, read by the rules of the module documentation.
    ///
    /// # Errors
    ///
    /// Fails when the text has more than [`LONGEST_TYPED`] characters, or when what is left after
    /// the rules is not 8 symbols of the alphabet.
    pub fn read(typed: &str) -> Result<Self, Malformed> {
        if typed.chars().count() > LONGEST_TYPED {
            return Err(Malformed);
        }
        let mut symbols = [0_u8; SYMBOLS];
        let mut taken = 0_usize;
        for letter in typed.chars().filter(|letter| !is_a_separator(*letter)) {
            let symbol = symbol_of(letter).ok_or(Malformed)?;
            *symbols.get_mut(taken).ok_or(Malformed)? = symbol;
            taken = taken.saturating_add(1);
        }
        if taken == SYMBOLS { Ok(Self(symbols)) } else { Err(Malformed) }
    }

    /// The code as it is shown, `XXXX-XXXX`. The command that makes a code prints this once.
    #[must_use]
    pub fn reveal(&self) -> String {
        let (first, second) = self.0.split_at(HALF);
        let mut shown = String::with_capacity(SHOWN);
        shown.extend(first.iter().map(|symbol| char::from(*symbol)));
        shown.push('-');
        shown.extend(second.iter().map(|symbol| char::from(*symbol)));
        shown
    }

    /// The Argon2id hash of the code, as a PHC string with a new salt.
    ///
    /// It takes some tens of milliseconds of one core: call it on a thread that may wait, such as
    /// one of `tokio::task::spawn_blocking`.
    ///
    /// # Errors
    ///
    /// Fails when the system gives no random bytes for the salt.
    pub fn hash(&self) -> Result<String, HashError> {
        let mut salt = [0_u8; SALT_BYTES];
        getrandom::fill(&mut salt).map_err(HashError::Random)?;
        let hashed = hasher().hash_password_with_salt(&self.0, &salt).map_err(HashError::Hash)?;
        Ok(hashed.to_string())
    }

    /// Whether this is the code whose hash is `stored`, a PHC string that [`SetupCode::hash`]
    /// made. The check takes as long whether the code is right or wrong, and compares the result
    /// in constant time.
    ///
    /// As [`SetupCode::hash`], it takes some tens of milliseconds of one core.
    ///
    /// # Errors
    ///
    /// Fails when `stored` is not an Argon2 hash that this program can check, and when it was not
    /// made with exactly [`PARAMETERS`]: such a hash is not checked at all.
    pub fn matches(&self, stored: &str) -> Result<bool, HashError> {
        let hash = PasswordHash::new(stored).map_err(|error| HashError::Hash(error.into()))?;
        if !has_the_parameters(&hash) {
            return Err(HashError::Parameters);
        }
        match hasher().verify_password(&self.0, &hash) {
            Ok(()) => Ok(true),
            Err(argon2::password_hash::Error::PasswordInvalid) => Ok(false),
            Err(error) => Err(HashError::Hash(error)),
        }
    }
}

impl Drop for SetupCode {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for SetupCode {}

/// Whether `hash` is of Argon2id, version 19, with exactly [`PARAMETERS`].
fn has_the_parameters(hash: &PasswordHash) -> bool {
    let (memory, passes, lanes, output) = PARAMETERS;
    hash.algorithm == ARGON2ID_IDENT
        && hash.version == Some(Version::V0x13.into())
        && Params::try_from(hash).is_ok_and(|params| {
            params.m_cost() == memory
                && params.t_cost() == passes
                && params.p_cost() == lanes
                && params.output_len() == Some(output)
        })
}

impl fmt::Debug for SetupCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SetupCode(hidden)")
    }
}

/// The hasher with [`PARAMETERS`].
fn hasher() -> Argon2<'static> {
    let (memory, passes, lanes, output) = PARAMETERS;
    // The parameters are constants inside Argon2's ranges; a unit test makes them.
    let params = Params::new(memory, passes, lanes, Some(output)).unwrap_or(Params::DEFAULT);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
}

/// Whether `letter` is dropped from what a person typed: a space, a tab, a no-break space, a
/// hyphen, a dash or a minus sign.
const fn is_a_separator(letter: char) -> bool {
    matches!(letter, ' ' | '\t' | '\u{a0}' | '-' | '\u{2010}'..='\u{2015}' | '\u{2212}')
}

/// The symbol that a typed letter stands for, or `None` when it stands for none.
fn symbol_of(letter: char) -> Option<u8> {
    let capital = u8::try_from(letter.to_ascii_uppercase()).ok()?;
    let symbol = match capital {
        b'O' => b'0',
        b'I' | b'L' => b'1',
        other => other,
    };
    ALPHABET.contains(&symbol).then_some(symbol)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use argon2::Params;

    use super::{ALPHABET, HashError, Malformed, PARAMETERS, SHOWN, SetupCode};

    /// A code whose text the test knows.
    fn known() -> SetupCode {
        SetupCode::read("K7QM-4XPA").expect("the text is a code")
    }

    #[test]
    fn the_alphabet_has_32_symbols_and_no_two_that_look_alike() {
        let symbols: BTreeSet<u8> = ALPHABET.iter().copied().collect();
        assert_eq!(symbols.len(), 32);
        for absent in *b"ILOU" {
            assert!(!ALPHABET.contains(&absent), "{}", char::from(absent));
        }
        assert!(ALPHABET.iter().all(|symbol| symbol.is_ascii_digit() || symbol.is_ascii_uppercase()));
    }

    #[test]
    fn a_new_code_is_8_symbols_of_the_alphabet_shown_with_a_hyphen() {
        let code = SetupCode::make().unwrap();
        let shown = code.reveal();
        assert_eq!(shown.len(), SHOWN);
        assert_eq!(shown.chars().nth(4), Some('-'));
        assert!(shown.bytes().filter(|byte| *byte != b'-').all(|byte| ALPHABET.contains(&byte)), "{shown}");
        // What is shown reads back as the same code.
        assert_eq!(SetupCode::read(&shown), Ok(code));
    }

    #[test]
    fn new_codes_use_every_symbol_and_differ() {
        let codes: Vec<String> = (0..400).map(|_| SetupCode::make().unwrap().reveal()).collect();
        let distinct: BTreeSet<&String> = codes.iter().collect();
        assert_eq!(distinct.len(), codes.len());
        // 3,200 symbols: each of the 32 turns up about 100 times. Missing one is a fault, not chance.
        let used: BTreeSet<u8> = codes.iter().flat_map(|code| code.bytes()).filter(|byte| *byte != b'-').collect();
        assert_eq!(used.len(), 32);
    }

    #[test]
    fn a_typed_code_may_be_small_without_its_hyphen_or_with_spaces_and_dashes() {
        for typed in [
            "K7QM-4XPA",
            "k7qm-4xpa",
            "K7QM4XPA",
            "k7qm4xpa",
            " K7QM 4XPA ",
            "\tK7QM\u{a0}-\u{a0}4XPA",
            "K7QM\u{2013}4XPA",
            "K7QM\u{2212}4XPA",
            "K-7-Q-M-4-X-P-A",
        ] {
            assert_eq!(SetupCode::read(typed), Ok(known()), "{typed:?}");
        }
    }

    #[test]
    fn a_letter_that_looks_like_a_digit_is_read_as_that_digit() {
        let with_digits = SetupCode::read("0011-ABCD").unwrap();
        for typed in ["OOII-ABCD", "oOiL-abcd", "0OlI-ABCD"] {
            assert_eq!(SetupCode::read(typed), Ok(with_digits.clone()), "{typed:?}");
        }
        assert_eq!(with_digits.reveal(), "0011-ABCD");
    }

    #[test]
    fn text_that_has_not_the_form_of_a_code_is_refused() {
        let too_long = "K".repeat(65);
        for typed in [
            "",
            "-",
            "K7QM-4XP",
            "K7QM-4XPAA",
            "K7QM-4XPU",
            "K7QM-4XP!",
            "K7QM_4XPA",
            "K7QM.4XPA",
            "K7QM\n4XPA",
            "K7QM-4XP\u{c9}",
            "K7QM-4XP\u{ff21}",
            &too_long,
        ] {
            assert_eq!(SetupCode::read(typed), Err(Malformed), "{typed:?}");
        }
    }

    #[test]
    fn the_hash_is_argon2id_with_the_chosen_cost_and_checks_the_right_code_only() {
        let code = known();
        let hash = code.hash().unwrap();
        assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"), "{hash}");
        assert!(!hash.contains("K7QM") && !hash.contains("k7qm"), "{hash}");
        assert_eq!(code.matches(&hash).ok(), Some(true));
        assert_eq!(SetupCode::read("K7QM-4XPB").unwrap().matches(&hash).ok(), Some(false));
        // Each hash has its own salt.
        assert_ne!(code.hash().unwrap(), hash);
        // A stored text that is no hash is a fault, not a wrong code.
        assert!(code.matches("$argon2id$not-a-hash").is_err());
    }

    #[test]
    fn the_parameters_are_inside_argon2s_ranges() {
        let (memory, passes, lanes, output) = PARAMETERS;
        assert!(Params::new(memory, passes, lanes, Some(output)).is_ok());
    }

    #[test]
    fn a_code_hides_itself_from_debug() {
        assert_eq!(format!("{:?}", known()), "SetupCode(hidden)");
    }

    /// A row of the database could hold a hash with a memory cost of gigabytes. It must be refused
    /// before argon2 is asked to check it, which would take that memory.
    #[test]
    fn a_hash_made_with_other_parameters_is_not_checked() {
        let code = known();
        let ours = code.hash().unwrap();
        let tail = ours.strip_prefix("$argon2id$v=19$m=19456,t=2,p=1$").unwrap();
        for other in [
            format!("$argon2id$v=19$m=4194304,t=2,p=1${tail}"),
            format!("$argon2id$v=19$m=19456,t=200000,p=1${tail}"),
            format!("$argon2id$v=19$m=19456,t=2,p=16${tail}"),
            format!("$argon2id$v=16$m=19456,t=2,p=1${tail}"),
            format!("$argon2i$v=19$m=19456,t=2,p=1${tail}"),
            format!("$argon2id$v=19$m=19456,t=2,p=1${}A", tail.split('$').next().unwrap()),
        ] {
            assert!(matches!(code.matches(&other), Err(HashError::Parameters | HashError::Hash(_))), "{other}");
        }
        assert!(matches!(
            code.matches(&format!("$argon2id$v=19$m=4194304,t=2,p=1${tail}")),
            Err(HashError::Parameters)
        ));
        assert_eq!(code.matches(&ours).ok(), Some(true));
    }

    #[test]
    fn a_code_is_wiped_when_it_is_dropped() {
        fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}
        is_wiped_on_drop::<SetupCode>();
    }
}
