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
//! [`SetupCode::read`] reads what a person typed or pasted, in these steps:
//!
//! 1. It takes the wide forms of ASCII, U+FF01 to U+FF5E, as the ASCII characters they stand for:
//!    `Ａ` as `A`, `７` as `7` and `－` as `-`. An input method for Chinese, Japanese or Korean types
//!    them.
//! 2. It drops every character that is white space or shows no letter of its own, wherever it
//!    stands: Unicode's white space (spaces, tabs, line breaks, the no-break space, the wide space),
//!    and its format characters and default-ignorable code points as of Unicode 17.0 (the zero-width
//!    space, the byte order mark, the soft hyphen, the direction marks, the variation selectors, the
//!    Hangul fillers and the like). These are not counted: at most [`LONGEST_TYPED`] characters may
//!    be left.
//! 3. It drops every hyphen and dash: `-`, the dashes from U+2010 to U+2015, the minus sign U+2212,
//!    and the small and vertical forms of dashes (U+FE31, U+FE32, U+FE58, U+FE63). A person may type
//!    the code with or without its hyphen, and a text editor may turn the hyphen into a dash.
//! 4. It takes small letters as capitals.
//! 5. It reads `O` as `0`, and `I` and `L` as `1`, the symbols they look like.
//!
//! What is left must be 8 symbols of the alphabet. Anything else, such as 7 symbols or a `U`,
//! has not the form of a code, and is refused before any code is looked at.
//!
//! No step turns one symbol of the alphabet into another, and each drops only characters that are
//! no symbol. So no two different codes read the same, and a code reads as itself as it is shown.
//!
//! The wide forms of step 1 are the same letters in another width, and each stands for exactly one
//! character. The server does not apply the whole of Unicode's compatibility folding (NFKC), as the
//! app does before it sends a code: that needs Unicode's tables, and it also folds characters that
//! are not the same letter in another width, such as circled letters, mathematical digits and
//! ligatures, one of which (`™`) becomes two symbols. No one types those for a code.
//!
//! The app prepares what was typed in the same way before it sends it (`prepareCode` in
//! `app/api/claim.ts`). One file holds the cases and the characters of the reading,
//! `app/api/setup-code-reading.json`: the tests below check this reading against it, and the app's
//! tests check `prepareCode` against it. So the server drops every character that the app drops.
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

/// The most characters that [`SetupCode::read`] takes.
///
/// It counts them once it has dropped white space and the characters that show no letter. A code
/// with its hyphen is far shorter, and a text with more is refused. The app counts in the same way
/// (`LONGEST_TYPED` in `app/api/claim.ts`).
pub const LONGEST_TYPED: usize = 64;

/// How far below its wide form an ASCII character stands: `Ａ` is U+FF21 and `A` is U+0041.
const WIDE_OFFSET: u32 = 0xfee0;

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
    /// Fails when more than [`LONGEST_TYPED`] characters are left once white space and the
    /// characters that show no letter are dropped, or when what is left after the rules is not 8
    /// symbols of the alphabet.
    pub fn read(typed: &str) -> Result<Self, Malformed> {
        let mut symbols = [0_u8; SYMBOLS];
        let mut taken = 0_usize;
        let mut counted = 0_usize;
        for letter in typed.chars().map(narrow).filter(|letter| !is_unseen(*letter)) {
            counted = counted.saturating_add(1);
            if counted > LONGEST_TYPED {
                return Err(Malformed);
            }
            if is_a_dash(letter) {
                continue;
            }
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
pub(crate) fn has_the_parameters(hash: &PasswordHash) -> bool {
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
pub(crate) fn hasher() -> Argon2<'static> {
    let (memory, passes, lanes, output) = PARAMETERS;
    // The parameters are constants inside Argon2's ranges; a unit test makes them.
    let params = Params::new(memory, passes, lanes, Some(output)).unwrap_or(Params::DEFAULT);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
}

/// The ASCII character that a wide form of ASCII stands for, and any other character as it is.
pub(crate) fn narrow(letter: char) -> char {
    if ('\u{ff01}'..='\u{ff5e}').contains(&letter) {
        u32::from(letter).checked_sub(WIDE_OFFSET).and_then(char::from_u32).unwrap_or(letter)
    } else {
        letter
    }
}

/// Whether `letter` is dropped from what a person typed and not counted: white space, or a
/// character that shows no letter of its own.
pub(crate) const fn is_unseen(letter: char) -> bool {
    letter.is_whitespace() || is_format_or_ignorable(letter)
}

/// Whether `letter` is one of Unicode's format characters (the general category `Cf`) or one of
/// its default-ignorable code points, as of Unicode 17.0. Most show nothing, such as the zero-width
/// space; a few show a mark over the digits after them, such as the Arabic number sign U+0600.
/// None is a symbol of a code.
const fn is_format_or_ignorable(letter: char) -> bool {
    matches!(
        letter,
        '\u{ad}'
            | '\u{34f}'
            | '\u{600}'..='\u{605}'
            | '\u{61c}'
            | '\u{6dd}'
            | '\u{70f}'
            | '\u{890}'..='\u{891}'
            | '\u{8e2}'
            | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{fff0}'..='\u{fffb}'
            | '\u{110bd}'
            | '\u{110cd}'
            | '\u{13430}'..='\u{1343f}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}'
    )
}

/// Whether `letter` is a hyphen, a dash or a minus sign, which are dropped from what a person
/// typed but counted.
pub(crate) const fn is_a_dash(letter: char) -> bool {
    matches!(letter, '-' | '\u{2010}'..='\u{2015}' | '\u{2212}' | '\u{fe31}' | '\u{fe32}' | '\u{fe58}' | '\u{fe63}')
}

/// The symbol that a typed letter stands for, or `None` when it stands for none.
pub(crate) fn symbol_of(letter: char) -> Option<u8> {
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

    use super::{
        ALPHABET, HashError, LONGEST_TYPED, Malformed, PARAMETERS, SHOWN, SetupCode, WIDE_OFFSET, is_a_dash,
        is_format_or_ignorable, is_unseen, narrow,
    };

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
            "K7QM\n4XPA",
            "K7QM-4XP\u{ff21}",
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
            "K7QM-4XP\u{c9}",
            "K7QM-4XP\u{ff35}",
            &too_long,
        ] {
            assert_eq!(SetupCode::read(typed), Err(Malformed), "{typed:?}");
        }
    }

    /// The file of cases and characters that the server's tests and the app's tests both read.
    const SHARED: &str = include_str!("../../../../app/api/setup-code-reading.json");

    /// The first and the last code point of a range, in hexadecimal, as the shared file writes them.
    type Range = (String, String);

    /// What the shared file holds; its `about` says what each part is.
    #[derive(serde::Deserialize)]
    struct Shared {
        alphabet: String,
        longest: usize,
        wide: Range,
        white_space: Vec<Range>,
        format_and_ignorable: Vec<Range>,
        dashes: Vec<Range>,
        cases: Vec<Case>,
    }

    /// A text as typed, and the 8 symbols that the server reads from it, or none.
    #[derive(serde::Deserialize)]
    struct Case {
        typed: String,
        code: Option<String>,
        why: String,
    }

    fn shared() -> Shared {
        serde_json::from_str(SHARED).expect("app/api/setup-code-reading.json is the shared file")
    }

    fn point(hex: &str) -> u32 {
        u32::from_str_radix(hex, 16).expect("a code point in hexadecimal")
    }

    fn holds(ranges: &[Range], letter: char) -> bool {
        ranges.iter().any(|(first, last)| (point(first)..=point(last)).contains(&u32::from(letter)))
    }

    #[test]
    fn the_shared_file_has_the_alphabet_and_the_longest_text() {
        let shared = shared();
        assert_eq!(shared.alphabet.as_bytes(), ALPHABET);
        assert_eq!(shared.longest, LONGEST_TYPED);
    }

    #[test]
    fn every_case_of_the_shared_file_reads_as_it_says() {
        let shared = shared();
        assert!(shared.cases.len() > 40);
        for case in shared.cases {
            let read = SetupCode::read(&case.typed).ok().map(|code| code.reveal().replace('-', ""));
            assert_eq!(read, case.code, "{}: {:?}", case.why, case.typed);
        }
    }

    /// For every code point: the lists of the shared file are what the reading drops and folds, and a
    /// code point between the two halves of a code is read as the lists say.
    #[test]
    fn every_code_point_is_dropped_or_folded_as_the_shared_file_says() {
        let shared = shared();
        let wide = point(&shared.wide.0)..=point(&shared.wide.1);
        let mut dropped = 0_u32;
        for letter in (0..=0x10_ffff).filter_map(char::from_u32) {
            assert_eq!(letter.is_whitespace(), holds(&shared.white_space, letter), "{letter:?}");
            assert_eq!(is_format_or_ignorable(letter), holds(&shared.format_and_ignorable, letter), "{letter:?}");
            assert_eq!(is_a_dash(letter), holds(&shared.dashes, letter), "{letter:?}");
            let folded = if wide.contains(&u32::from(letter)) {
                char::from_u32(u32::from(letter).saturating_sub(WIDE_OFFSET))
            } else {
                Some(letter)
            };
            assert_eq!(Some(narrow(letter)), folded, "{letter:?}");
            let read = SetupCode::read(&format!("K7QM{letter}4XPA"));
            let narrowed = narrow(letter);
            let drops = is_unseen(narrowed) || is_a_dash(narrowed);
            assert_eq!(read == Ok(known()), drops, "{letter:?}");
            dropped = dropped.saturating_add(u32::from(drops));
        }
        assert!(dropped > 4000, "{dropped}");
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
