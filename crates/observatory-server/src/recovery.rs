//! Recovery codes: the second proof of the emergency account while single sign-on works (step D3).
//!
//! [`make_set`] makes the codes of an account, [`RecoveryCode::read`] reads one that a person
//! typed, and [`use_up`] checks a typed one and uses it up, inside the transaction of the sign-in
//! that it belongs to ([`crate::sign_in`]). Phase 2 has no route that makes a set: phase 3 hands
//! the codes out in the recovery kit, and calls [`make_set`] for it. Until then the tests do.
//!
//! # The code
//!
//! A code is 16 symbols of the setup code's alphabet ([`ALPHABET`], Crockford's Base32, which has
//! no two symbols that look alike), shown in four groups, such as `K7QM-4XPA-9D2H-TR5W`. Each
//! symbol is 5 bits, and the 10 random bytes that make a code come from the operating system's
//! random source. A code has two parts:
//!
//! - **The first 4 symbols find it**: 20 bits. The server finds the stored code of a typed one by
//!   them, without the work of a hash.
//! - **The other 12 prove it**: 60 bits. Only the hash can tell whether they are right.
//!
//! A setup code has 8 symbols and lives for 24 hours. A recovery code lies in a kit for years, so
//! it has to hold against a stolen copy of the database for as long: with the finding part known,
//! the 60 bits that are left take half of 2^60 hashes of 19 MiB each to search, for one code. It is
//! typed from paper, perhaps once in years, by a person whose sign-in is broken, so it is no longer
//! than that needs: four groups of four.
//!
//! # A set
//!
//! [`make_set`] makes [`CODES_IN_A_SET`] codes, 10: enough that a person who used some has others
//! left before a new kit is needed, and few enough to print on one page. No two codes of a set
//! have the same finding part. A new set ends every code of the account that was left unused, as
//! a new kit replaces the old one: the table has one way to end a code, its time of use, so those
//! codes are written as used. The application may not delete a code.
//!
//! # What a person types
//!
//! [`RecoveryCode::read`] reads a typed code as [`crate::setup::code::SetupCode::read`] reads a
//! setup code, with the same functions: wide forms of ASCII are taken as ASCII; white space and
//! characters that show no letter are dropped; hyphens and dashes are dropped; small letters are
//! capitals; `O` is `0`, and `I` and `L` are `1`. At most [`LONGEST_TYPED`] characters may be left
//! once white space and the unseen characters are dropped, and what is left after the rules must be
//! 16 symbols of the alphabet.
//!
//! # The hash, and how a code is found
//!
//! The database holds only the code's hash: Argon2id, version 19, as a PHC string, which the rule
//! `recovery_code_hash_is_argon2id` asks for. The hash is of all 16 symbols. A new code is hashed
//! with the cost [`PARAMETERS`], which is the recovery code's own and not the setup code's.
//!
//! The salt of the hash is not random: it is the first 16 bytes of the SHA-256 of a fixed text, the
//! account's id and the finding part. So the server can tell, from a typed code alone, which salt
//! the stored hash of that code has, and finds the one row with that salt
//! ([`RecoveryCode::found_by`]). A salt has to differ from hash to hash, and need not be secret:
//! this one differs for every code of a set, and, by the account's id, which is random, for every
//! account and every install. What it gives away is the finding part, to someone who holds a copy
//! of the database and tries the 2^20 finding parts against a salt. That part was never counted as
//! secret: the 60 bits of the proving part are what the hash guards.
//!
//! The other way would be a column of its own for the finding part. It would hold the same, and
//! need a migration and a right of the application on it; the code would no longer be "stored only
//! as a hash" either.
//!
//! # A code outlives the cost it was made with
//!
//! A setup code lives for 24 hours, so its hash is checked only when it has exactly the cost of
//! the day. A recovery code lies in a kit for years, and the cost of new hashes will be raised in
//! that time. A code that was handed out must keep working after that, so nothing about a stored
//! code depends on [`PARAMETERS`]:
//!
//! - **It is found by its salt alone**, the fifth part of the PHC string, which does not hold the
//!   cost. The start of the string, which does, is not compared.
//! - **It is checked with the cost that its own hash names**, when that cost lies between
//!   [`LOWEST`] and [`HIGHEST`]. Below [`LOWEST`], the cost of the first codes ever handed out, no
//!   hash was ever made, so such a row is not this program's. Above [`HIGHEST`] a row is not
//!   checked either: a planted row with a memory cost of gigabytes would otherwise make each try
//!   of its code take that much memory. Such a row is a fault ([`HashError::Parameters`]), not a
//!   wrong code.
//!
//! A change of [`PARAMETERS`] therefore needs no migration, and ends no code. [`LOWEST`] must
//! never be raised, and [`HIGHEST`] never lowered below a cost that codes were made with.
//!
//! # What a wrong code costs, and why no tries are counted
//!
//! Only a sign-in whose passkey passed every check reaches [`use_up`]: the caller holds the
//! emergency account's passkey. Such a caller may send as many codes as they like:
//!
//! - **A code whose finding part matches no unused code** costs one statement that reads at most
//!   one row, and no hash. A guessed finding part matches one of 10 codes once in about a hundred
//!   thousand tries.
//! - **A code whose finding part matches** costs one check of the hash, some tens of milliseconds
//!   of one core and 19 MiB, on a thread that may wait. The sign-in holds the lock of the passkey's
//!   row and of the code's row meanwhile, so the checks of one passkey, and of one code, come one
//!   after the other. Whoever can cause these holds the passkey and knows the finding part of an
//!   unused code: the rightful person, or someone who read the kit or a copy of the database.
//!   Guessing the proving part is hopeless, one in 2^60 for each try.
//!
//! So wrong codes cannot keep the server's processors busy, and nothing counts them: no number of
//! wrong tries ends a code or closes the account. A count that did would let a person who took the
//! passkey, but has no code, keep the rightful person out of the one account that is there for the
//! day when single sign-on breaks. Each attempt is a flagged event in the audit log, up to a cap
//! of refused ones in a day ([`crate::sign_in`]), which is how a person learns of someone who
//! tries; the remedy for a passkey
//! in the wrong hands is `observatory reset-admin`.
//!
//! # Time
//!
//! A code that is found takes one check of the hash, right or wrong; a code that is not found, as
//! an unknown, a used and a replaced one, takes none. So the time of an answer tells a holder of the
//! passkey whether the first 4 symbols they sent are those of an unused code, and nothing of the
//! other 12. A typed text that cannot be read costs nothing.
//!
//! # No secret in a log
//!
//! A [`RecoveryCode`] hides itself from `Debug`, has no `Display`, and is wiped from memory when it
//! is dropped. [`RecoveryCode::reveal`] gives its text to the one caller that shows a new set to
//! its person. No statement takes a code: the lookup binds the salt of a hash, and sqlx's log of a
//! statement holds none of its values. None of these functions writes a log line or an audit
//! event; the sign-in records the use.

use std::fmt;

use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{ARGON2ID_IDENT, Algorithm, Argon2, Params, PasswordHash, Version};
use base64::Engine;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use sqlx::types::Uuid;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::db::DbError;
use crate::setup::code::{ALPHABET, LONGEST_TYPED};
use crate::setup::code::{is_a_dash, is_unseen, narrow, symbol_of};
use crate::setup::failed;

/// How many symbols a code has.
pub const SYMBOLS: usize = 16;

/// How many of them, the first, find the code. The others prove it.
pub const FINDING: usize = 4;

/// How many symbols stand in each group of a code as it is shown.
const GROUP: usize = 4;

/// How many characters a code has as it is shown: the symbols and three hyphens.
pub const SHOWN: usize = 19;

/// How many codes [`make_set`] makes. The module documentation says why.
pub const CODES_IN_A_SET: usize = 10;

/// The cost of the hash of a new code: 19 MiB of memory (19,456 KiB), 2 passes, 1 lane, and 32
/// bytes of output.
///
/// These are the lowest values that OWASP's guide to storing passwords recommends for Argon2id.
/// The constant is the recovery code's own, apart from the setup code's.
///
/// Only new codes take it. A code that was made under older parameters must keep working: it lies
/// in a person's kit, perhaps for years, and nothing tells the person that the cost changed. So a
/// stored code is found without this constant and checked with the cost that its own hash names,
/// between [`LOWEST`] and [`HIGHEST`]. Raise this when a higher cost is wanted for new codes, and
/// change nothing else; a test holds it between the two bounds.
pub const PARAMETERS: (u32, u32, u32, usize) = (19 * 1024, 2, 1, OUTPUT_BYTES);

/// The lowest cost of a stored hash that is checked: memory in KiB, passes and lanes.
///
/// It is the cost of the first recovery codes that this program handed out. Never raise it: every
/// code made under it would stop working.
pub const LOWEST: (u32, u32, u32) = (19 * 1024, 2, 1);

/// The highest cost of a stored hash that is checked: 256 MiB of memory, 16 passes and 4 lanes.
///
/// A row of the database with a higher cost is not checked, so that a planted row cannot make each
/// try of its code take gigabytes of memory or minutes of a core. [`PARAMETERS`] must stay at or
/// below it. Never lower it below a cost that codes were made with.
pub const HIGHEST: (u32, u32, u32) = (256 * 1024, 16, 4);

/// The bytes of output of every hash, under any cost.
const OUTPUT_BYTES: usize = 32;

/// The bytes of salt of each hash.
const SALT_BYTES: usize = 16;

/// Which part of a PHC string of Argon2 is its salt, counted as PostgreSQL's `split_part` counts
/// the parts between `$`: `$argon2id$v=19$m=…,t=…,p=…$<salt>$<hash>` has an empty first part.
const SALT_PART: i32 = 5;

/// The text that starts what a salt is the digest of, so that no other digest of this program is
/// one by accident.
const SALT_OF: &[u8] = b"observatory recovery code salt\0";

/// The key of the advisory lock that [`make_set`] holds for its transaction.
///
/// Two sets made at once come one after the other, and the second ends the codes of the first. The
/// key is the ASCII text `obs-rcvr`.
pub const MAKE_LOCK: i64 = i64::from_be_bytes(*b"obs-rcvr");

/// A recovery code: made here, or read from what a person typed. Its `Debug` form hides it.
#[derive(Clone, PartialEq, Eq)]
pub struct RecoveryCode([u8; SYMBOLS]);

/// What a person typed does not have the form of a recovery code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a recovery code is 16 letters and digits, such as K7QM-4XPA-9D2H-TR5W")]
#[non_exhaustive]
pub struct Malformed;

/// A code's hash could not be made or checked.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum HashError {
    /// The system gave no random bytes.
    #[error("the system gave no random bytes for a recovery code: {0}")]
    Random(getrandom::Error),
    /// The hash could not be made, or the stored hash is not one this program can check.
    #[error("the hash of a recovery code could not be made or checked: {0}")]
    Hash(argon2::password_hash::Error),
    /// The thread that hashes did not come back, as when it panicked.
    #[error("the thread that hashes a recovery code did not finish")]
    Thread,
    /// The stored hash is not one of Argon2id, version 19, with a cost between [`LOWEST`] and
    /// [`HIGHEST`] and 32 bytes of output, so it is not checked.
    #[error("the stored hash of a recovery code has a cost outside what this program checks, so it is not checked")]
    Parameters,
}

/// A fault of the server or the database while it worked on recovery codes: no answer about a code.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Fault {
    /// A statement failed, or the database could not be reached.
    #[error(transparent)]
    Database(#[from] DbError),
    /// A hash could not be made or checked.
    #[error(transparent)]
    Hash(#[from] HashError),
}

impl RecoveryCode {
    /// A new code from the operating system's random source.
    ///
    /// # Errors
    ///
    /// Fails when the system gives no random bytes.
    pub fn make() -> Result<Self, HashError> {
        // 80 random bits in the low 10 bytes of a number of 128 bits.
        let mut random = [0_u8; 16];
        getrandom::fill(random.get_mut(6..).unwrap_or_default()).map_err(HashError::Random)?;
        let mut bits = u128::from_be_bytes(random);
        random.zeroize();
        let mut symbols = [0_u8; SYMBOLS];
        // The last symbol is the lowest 5 bits.
        for symbol in symbols.iter_mut().rev() {
            let value = usize::try_from(bits & 0b1_1111).unwrap_or(0);
            *symbol = ALPHABET.get(value).copied().unwrap_or(b'0');
            bits = bits.checked_shr(5).unwrap_or(0);
        }
        Ok(Self(symbols))
    }

    /// The code that a person typed, read by the rules of the module documentation.
    ///
    /// # Errors
    ///
    /// Fails when more than [`LONGEST_TYPED`] characters are left once white space and the
    /// characters that show no letter are dropped, or when what is left after the rules is not 16
    /// symbols of the alphabet.
    pub fn read(typed: &str) -> Result<Self, Malformed> {
        let mut code = Self([0_u8; SYMBOLS]);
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
            *code.0.get_mut(taken).ok_or(Malformed)? = symbol;
            taken = taken.saturating_add(1);
        }
        if taken == SYMBOLS { Ok(code) } else { Err(Malformed) }
    }

    /// The code as it is shown, `XXXX-XXXX-XXXX-XXXX`, for the one caller that shows a new set to
    /// its person. Wipe the text once it is shown.
    #[must_use]
    pub fn reveal(&self) -> String {
        let mut shown = String::with_capacity(SHOWN);
        for (place, group) in self.0.chunks(GROUP).enumerate() {
            if place > 0 {
                shown.push('-');
            }
            shown.extend(group.iter().map(|symbol| char::from(*symbol)));
        }
        shown
    }

    /// The part of the code that finds it: its first [`FINDING`] symbols.
    fn finding_part(&self) -> &[u8] {
        self.0.get(..FINDING).unwrap_or_default()
    }

    /// The salt of this code's hash for the account `account`. The module documentation says what
    /// it is made of, and why.
    fn salt(&self, account: Uuid) -> [u8; SALT_BYTES] {
        let mut sha = Sha256::new();
        sha.update(SALT_OF);
        sha.update(account.as_bytes());
        sha.update(self.finding_part());
        let digest = sha.finalize();
        let mut salt = [0_u8; SALT_BYTES];
        for (byte, of_the_digest) in salt.iter_mut().zip(digest.iter()) {
            *byte = *of_the_digest;
        }
        salt
    }

    /// The Argon2id hash of the code for the account `account`, as a PHC string, with the cost of
    /// new codes, [`PARAMETERS`].
    ///
    /// It takes some tens of milliseconds of one core: call it on a thread that may wait.
    ///
    /// # Errors
    ///
    /// Fails when the hash cannot be made, which the parameters do not allow.
    pub fn hash(&self, account: Uuid) -> Result<String, HashError> {
        self.hash_with(account, PARAMETERS)
    }

    /// The hash of [`RecoveryCode::hash`] with the cost `parameters` in place of [`PARAMETERS`]:
    /// memory in KiB, passes, lanes and bytes of output.
    ///
    /// # Errors
    ///
    /// Fails when `parameters` are outside Argon2's ranges.
    pub fn hash_with(&self, account: Uuid, parameters: (u32, u32, u32, usize)) -> Result<String, HashError> {
        let (memory, passes, lanes, output) = parameters;
        let params = Params::new(memory, passes, lanes, Some(output)).map_err(|error| HashError::Hash(error.into()))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let hash = argon2.hash_password_with_salt(&self.0, &self.salt(account)).map_err(HashError::Hash)?;
        Ok(hash.to_string())
    }

    /// What finds the stored hash of this code when it is a code of the account `account`: the
    /// salt of the hash, as the PHC string writes it. It costs one SHA-256, holds nothing of the
    /// part that proves the code, and does not depend on the cost that the code was hashed with.
    #[must_use]
    pub fn found_by(&self, account: Uuid) -> String {
        STANDARD_NO_PAD.encode(self.salt(account))
    }

    /// Whether this is the code whose hash is `stored`, a PHC string that [`RecoveryCode::hash`]
    /// made, now or under an older cost. The check runs with the cost that `stored` names. It takes
    /// as long whether the code is right or wrong, and compares the result in constant time. As
    /// [`RecoveryCode::hash`], it takes some tens of milliseconds of one core, and more for a
    /// higher cost.
    ///
    /// # Errors
    ///
    /// Fails when `stored` is not an Argon2 hash that this program can check, and when its cost is
    /// not between [`LOWEST`] and [`HIGHEST`]: such a hash is not checked at all.
    pub fn matches(&self, stored: &str) -> Result<bool, HashError> {
        let hash = PasswordHash::new(stored).map_err(|error| HashError::Hash(error.into()))?;
        let params = checkable(&hash).ok_or(HashError::Parameters)?;
        let hasher = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        match hasher.verify_password(&self.0, &hash) {
            Ok(()) => Ok(true),
            Err(argon2::password_hash::Error::PasswordInvalid) => Ok(false),
            Err(error) => Err(HashError::Hash(error)),
        }
    }
}

/// The cost that `hash` names, when it is a hash that [`RecoveryCode::matches`] may check: of
/// Argon2id, version 19, with 32 bytes of output and a cost between [`LOWEST`] and [`HIGHEST`].
fn checkable(hash: &PasswordHash) -> Option<Params> {
    if hash.algorithm != ARGON2ID_IDENT || hash.version != Some(Version::V0x13.into()) {
        return None;
    }
    let params = Params::try_from(hash).ok()?;
    let (least_memory, least_passes, least_lanes) = LOWEST;
    let (most_memory, most_passes, most_lanes) = HIGHEST;
    let within = (least_memory..=most_memory).contains(&params.m_cost())
        && (least_passes..=most_passes).contains(&params.t_cost())
        && (least_lanes..=most_lanes).contains(&params.p_cost())
        && params.output_len() == Some(OUTPUT_BYTES);
    within.then_some(params)
}

impl Drop for RecoveryCode {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for RecoveryCode {}

impl fmt::Debug for RecoveryCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RecoveryCode(hidden)")
    }
}

/// What a sign-in's request brought as its recovery code.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Typed {
    /// The request had no recovery code.
    Nothing,
    /// The request had a text that has not the form of a recovery code.
    Unreadable,
    /// The request had a text of the form of a recovery code.
    Code(RecoveryCode),
}

impl Typed {
    /// What `typed`, the text of a request's recovery code if it had one, comes to.
    #[must_use]
    pub fn read(typed: Option<&str>) -> Self {
        match typed.map(RecoveryCode::read) {
            None => Self::Nothing,
            Some(Err(Malformed)) => Self::Unreadable,
            Some(Ok(code)) => Self::Code(code),
        }
    }
}

/// [`CODES_IN_A_SET`] new codes, no two with the same finding part, so that each is found alone.
fn new_codes() -> Result<Vec<RecoveryCode>, HashError> {
    let mut codes: Vec<RecoveryCode> = Vec::with_capacity(CODES_IN_A_SET);
    while codes.len() < CODES_IN_A_SET {
        let code = RecoveryCode::make()?;
        // Two of ten share a finding part once in some twenty thousand sets.
        if codes.iter().all(|other| other.finding_part() != code.finding_part()) {
            codes.push(code);
        }
    }
    Ok(codes)
}

/// The hash of each of `codes` for the account `account` with the cost `parameters`, made on a
/// thread that may wait.
async fn hashes_of(
    codes: &[RecoveryCode],
    account: Uuid,
    parameters: (u32, u32, u32, usize),
) -> Result<Vec<String>, HashError> {
    let codes = codes.to_vec();
    tokio::task::spawn_blocking(move || codes.iter().map(|code| code.hash_with(account, parameters)).collect())
        .await
        .map_err(|_| HashError::Thread)?
}

/// Makes a new set of recovery codes for the account `account`, inside the caller's transaction.
///
/// The set is [`CODES_IN_A_SET`] codes, each stored as its hash alone. Every code of the account
/// that was left unused is ended, written as used.
///
/// The caller shows the codes to the person once ([`RecoveryCode::reveal`]) and keeps them nowhere;
/// nothing can give them back. It records the audit event of the act that hands them out in the
/// same transaction: this function records none, because it does not know who asked. It hashes
/// before its first statement, about half a second of one core on a thread that may wait, and
/// then holds the advisory lock [`MAKE_LOCK`] until the transaction ends.
///
/// # Errors
///
/// [`Fault::Hash`] when the system gives no random bytes or a hash cannot be made, and
/// [`Fault::Database`] when a statement fails, as for an account that does not exist. The caller
/// must roll its transaction back then.
pub async fn make_set(transaction: &mut PgConnection, account: Uuid) -> Result<Vec<RecoveryCode>, Fault> {
    make_set_with(transaction, account, PARAMETERS).await
}

/// What [`make_set`] does, with the cost `parameters` for the new hashes in place of
/// [`PARAMETERS`]: memory in KiB, passes, lanes and bytes of output.
///
/// [`make_set`] is the one caller in the program. A test makes a set under another cost with this,
/// as a program with another [`PARAMETERS`] would have, and checks that its codes still work.
///
/// # Errors
///
/// As [`make_set`], and [`Fault::Hash`] when `parameters` are outside Argon2's ranges.
pub async fn make_set_with(
    transaction: &mut PgConnection,
    account: Uuid,
    parameters: (u32, u32, u32, usize),
) -> Result<Vec<RecoveryCode>, Fault> {
    let codes = new_codes()?;
    let hashes = hashes_of(&codes, account, parameters).await?;
    wait_for_another_set(transaction).await?;
    end_the_unused_codes(transaction, account).await?;
    write_the_codes(transaction, account, &hashes).await?;
    Ok(codes)
}

/// Takes the advisory lock [`MAKE_LOCK`] for the transaction, waiting for a set that holds it.
async fn wait_for_another_set(transaction: &mut PgConnection) -> Result<(), DbError> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(MAKE_LOCK)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("wait for another set of recovery codes"))
}

/// Ends every unused code of the account `account`: the trigger writes the time.
async fn end_the_unused_codes(transaction: &mut PgConnection, account: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE recovery_code SET used_at = now() WHERE account_id = $1 AND used_at IS NULL")
        .bind(account)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("end the unused recovery codes"))
}

/// Writes one code of the account `account` for each of `hashes`.
async fn write_the_codes(transaction: &mut PgConnection, account: Uuid, hashes: &[String]) -> Result<(), DbError> {
    sqlx::query("INSERT INTO recovery_code (account_id, code_hash) SELECT $1, hash FROM unnest($2::text[]) AS hash")
        .bind(account)
        .bind(hashes)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("write the new recovery codes"))
}

/// Checks the typed code `code` against the unused codes of the account `account`, and uses it up
/// when it is one of them, inside the caller's transaction.
///
/// Gives the id of the code it used, or `None` for a code that is wrong, used already or replaced,
/// with nothing to tell these apart.
///
/// The row of the code it finds is locked until the transaction ends, so of two sign-ins with one
/// code at the same moment the second waits, then finds the code used, and gets `None`. A caller
/// that rolls its transaction back leaves the code unused. The module documentation says what a
/// call costs.
///
/// # Errors
///
/// [`Fault::Database`] when a statement fails, also when it waited longer for the lock of the code
/// than the transaction's `lock_timeout` allows, and [`Fault::Hash`] when the stored hash cannot be
/// checked. The caller must roll its transaction back then.
pub async fn use_up(transaction: &mut PgConnection, account: Uuid, code: RecoveryCode) -> Result<Option<Uuid>, Fault> {
    let Some((id, hash)) = find_and_lock(transaction, account, &code).await? else {
        return Ok(None);
    };
    if !is_the_code(code, hash).await? {
        return Ok(None);
    }
    write_the_use(transaction, id).await?;
    Ok(Some(id))
}

/// The unused code of the account `account` whose hash has the salt that the hash of `code` must
/// have, locked: its id and its hash. The cost in the hash is not compared, so a code is found
/// whatever cost it was made with. A set has one such code at most; of more, as after a fault of
/// the program, the newest counts.
async fn find_and_lock(
    transaction: &mut PgConnection,
    account: Uuid,
    code: &RecoveryCode,
) -> Result<Option<(Uuid, String)>, DbError> {
    sqlx::query_as(
        "SELECT id, code_hash FROM recovery_code
         WHERE account_id = $1 AND used_at IS NULL AND split_part(code_hash, '$', $3) = $2
         ORDER BY made_at DESC, id LIMIT 1 FOR UPDATE",
    )
    .bind(account)
    .bind(code.found_by(account))
    .bind(SALT_PART)
    .fetch_optional(transaction)
    .await
    .map_err(failed("find the recovery code of a sign-in"))
}

/// Whether `code` is the one whose hash is `hash`, checked on a thread that may wait.
async fn is_the_code(code: RecoveryCode, hash: String) -> Result<bool, HashError> {
    tokio::task::spawn_blocking(move || code.matches(&hash)).await.map_err(|_| HashError::Thread)?
}

/// Writes that the code `id` is used: the trigger writes the time, and keeps the code used.
async fn write_the_use(transaction: &mut PgConnection, id: Uuid) -> Result<(), DbError> {
    sqlx::query("UPDATE recovery_code SET used_at = now() WHERE id = $1")
        .bind(id)
        .execute(transaction)
        .await
        .map(drop)
        .map_err(failed("use up a recovery code"))
}

/// How many unused codes the account `account` has.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn unused(transaction: &mut PgConnection, account: Uuid) -> Result<i64, DbError> {
    sqlx::query_scalar("SELECT count(*) FROM recovery_code WHERE account_id = $1 AND used_at IS NULL")
        .bind(account)
        .fetch_one(transaction)
        .await
        .map_err(failed("count the unused recovery codes"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use sqlx::types::Uuid;

    use argon2::Params;

    use super::{
        CODES_IN_A_SET, FINDING, HIGHEST, HashError, LOWEST, MAKE_LOCK, Malformed, PARAMETERS, RecoveryCode, SHOWN,
        SYMBOLS, Typed, new_codes,
    };
    use crate::setup::code::{ALPHABET, SetupCode};

    /// An account's id that the tests know.
    const ACCOUNT: Uuid = Uuid::from_u128(0x0123_4567_89ab_4def_8123_4567_89ab_cdef);

    /// A code whose text the test knows.
    fn known() -> RecoveryCode {
        RecoveryCode::read("K7QM-4XPA-9D2H-TR5W").expect("the text is a code")
    }

    #[test]
    fn a_new_code_is_16_symbols_of_the_alphabet_shown_in_four_groups() {
        let code = RecoveryCode::make().unwrap();
        let shown = code.reveal();
        assert_eq!(shown.len(), SHOWN);
        let groups: Vec<&str> = shown.split('-').collect();
        assert_eq!(groups.len(), 4);
        assert!(groups.iter().all(|group| group.len() == 4 && group.bytes().all(|byte| ALPHABET.contains(&byte))));
        // What is shown reads back as the same code.
        assert_eq!(RecoveryCode::read(&shown), Ok(code));
        assert_eq!(known().reveal(), "K7QM-4XPA-9D2H-TR5W");
    }

    #[test]
    fn new_codes_use_every_symbol_in_every_place_and_differ() {
        let codes: Vec<String> = (0..800).map(|_| RecoveryCode::make().unwrap().reveal().replace('-', "")).collect();
        let distinct: BTreeSet<&String> = codes.iter().collect();
        assert_eq!(distinct.len(), codes.len());
        // 800 codes: each of the 32 symbols turns up about 25 times in each place. A place that
        // misses one, as a shift that lost its bits would, is a fault and not chance.
        for place in 0..SYMBOLS {
            let used: BTreeSet<u8> = codes.iter().filter_map(|code| code.as_bytes().get(place).copied()).collect();
            assert_eq!(used.len(), 32, "place {place}");
        }
    }

    #[test]
    fn a_set_has_ten_codes_and_no_two_with_the_same_finding_part() {
        let codes = new_codes().unwrap();
        assert_eq!(codes.len(), CODES_IN_A_SET);
        let finding: BTreeSet<String> =
            codes.iter().map(|code| code.reveal().chars().take(FINDING).collect()).collect();
        assert_eq!(finding.len(), CODES_IN_A_SET);
    }

    #[test]
    fn a_typed_code_is_read_as_forgivingly_as_a_setup_code() {
        for typed in [
            "K7QM-4XPA-9D2H-TR5W",
            "k7qm-4xpa-9d2h-tr5w",
            "K7QM4XPA9D2HTR5W",
            " k7qm 4xpa 9d2h tr5w ",
            "\tK7QM\u{a0}-\u{a0}4XPA \u{2013} 9D2H\u{2212}TR5W\n",
            "K-7-Q-M-4-X-P-A-9-D-2-H-T-R-5-W",
            "K7QM\u{200b}4XPA\u{feff}9D2H\u{ad}TR5W",
            "\u{ff2b}\u{ff17}\u{ff31}\u{ff2d}\u{ff0d}4XPA-9D2H-TR5W",
        ] {
            assert_eq!(RecoveryCode::read(typed), Ok(known()), "{typed:?}");
        }
        // A letter that looks like a digit is read as that digit.
        let with_digits = RecoveryCode::read("0011-ABCD-0011-ABCD").unwrap();
        for typed in ["OOII-ABCD-oOiL-abcd", "0OlI-ABCD-0O1L-ABCD"] {
            assert_eq!(RecoveryCode::read(typed), Ok(with_digits.clone()), "{typed:?}");
        }
        // Each rule is the setup code's: a text of two setup codes reads as their symbols.
        let halves = format!("{}{}", SetupCode::read("K7QM-4XPA").unwrap().reveal(), "-9D2H-TR5W");
        assert_eq!(RecoveryCode::read(&halves), Ok(known()));
    }

    #[test]
    fn text_that_has_not_the_form_of_a_code_is_refused_and_a_request_s_text_is_one_of_three() {
        let too_long = format!("K7QM-4XPA-9D2H-TR5W{}", "-".repeat(46));
        let just_fits = format!("K7QM-4XPA-9D2H-TR5W{}", "-".repeat(45));
        assert_eq!(RecoveryCode::read(&just_fits), Ok(known()));
        for typed in [
            "",
            "-",
            "K7QM-4XPA",
            "K7QM-4XPA-9D2H-TR5",
            "K7QM-4XPA-9D2H-TR5WW",
            "K7QM-4XPA-9D2H-TR5U",
            "K7QM-4XPA-9D2H-TR5!",
            "K7QM_4XPA_9D2H_TR5W",
            "K7QM-4XPA-9D2H-TR5\u{c9}",
            &too_long,
        ] {
            assert_eq!(RecoveryCode::read(typed), Err(Malformed), "{typed:?}");
            assert_eq!(Typed::read(Some(typed)), Typed::Unreadable, "{typed:?}");
        }
        assert_eq!(Typed::read(None), Typed::Nothing);
        assert_eq!(Typed::read(Some("k7qm 4xpa 9d2h tr5w")), Typed::Code(known()));
    }

    #[test]
    fn the_hash_is_argon2id_with_the_chosen_cost_and_checks_the_right_code_only() {
        let code = known();
        let hash = code.hash(ACCOUNT).unwrap();
        assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"), "{hash}");
        for part in ["K7QM", "k7qm", "4XPA", "TR5W"] {
            assert!(!hash.contains(part), "{hash}");
        }
        assert_eq!(code.matches(&hash).ok(), Some(true));
        // One other symbol in the proving part, and in the finding part.
        assert_eq!(RecoveryCode::read("K7QM-4XPA-9D2H-TR5X").unwrap().matches(&hash).ok(), Some(false));
        assert_eq!(RecoveryCode::read("K7QN-4XPA-9D2H-TR5W").unwrap().matches(&hash).ok(), Some(false));
        // A stored text that is no hash is a fault and not a wrong code.
        assert!(matches!(code.matches("$argon2id$not-a-hash"), Err(HashError::Hash(_))));
    }

    #[test]
    fn the_cost_of_new_codes_lies_between_the_lowest_and_the_highest_that_are_checked() {
        let (memory, passes, lanes, output) = PARAMETERS;
        assert!(Params::new(memory, passes, lanes, Some(output)).is_ok());
        let (least_memory, least_passes, least_lanes) = LOWEST;
        let (most_memory, most_passes, most_lanes) = HIGHEST;
        assert!((least_memory..=most_memory).contains(&memory));
        assert!((least_passes..=most_passes).contains(&passes));
        assert!((least_lanes..=most_lanes).contains(&lanes));
        // The lowest cost is that of the first codes handed out. It never rises.
        assert_eq!(LOWEST, (19 * 1024, 2, 1));
        assert!(Params::new(most_memory, most_passes, most_lanes, Some(output)).is_ok());
    }

    /// A code lies in a kit for years. One that was made under the cost of its day must pass after
    /// the cost of new codes was raised, and one made under a raised cost must pass too.
    #[test]
    fn a_code_made_under_another_cost_than_today_s_is_found_and_checked_with_its_own() {
        let code = known();
        let (memory, passes, lanes, output) = PARAMETERS;
        let found_by = code.found_by(ACCOUNT);
        let raised = (memory.saturating_mul(2), passes.saturating_add(1), lanes.saturating_add(1), output);
        for parameters in [PARAMETERS, raised] {
            let hash = code.hash_with(ACCOUNT, parameters).unwrap();
            let (memory, passes, lanes, _) = parameters;
            assert!(hash.starts_with(&format!("$argon2id$v=19$m={memory},t={passes},p={lanes}$")), "{hash}");
            // The salt, by which the code is found, is the same under every cost.
            assert_eq!(hash.split('$').nth(4), Some(found_by.as_str()), "{hash}");
            assert_eq!(code.matches(&hash).ok(), Some(true), "{hash}");
            assert_eq!(RecoveryCode::read("K7QM-4XPA-9D2H-TR5X").unwrap().matches(&hash).ok(), Some(false));
        }
    }

    /// A row of the database could hold a hash with a memory cost of gigabytes. It must be refused
    /// before argon2 is asked to check it, which would take that memory. A cost below the lowest
    /// that codes were ever made with is not this program's either.
    #[test]
    fn a_hash_whose_cost_is_outside_the_bounds_is_not_checked() {
        let code = known();
        let ours = code.hash(ACCOUNT).unwrap();
        let tail = ours.strip_prefix("$argon2id$v=19$m=19456,t=2,p=1$").unwrap();
        let (most_memory, most_passes, most_lanes) = HIGHEST;
        for cost in [
            format!("m={},t=2,p=1", most_memory.saturating_add(1)),
            "m=4194304,t=2,p=1".to_owned(),
            format!("m=19456,t={},p=1", most_passes.saturating_add(1)),
            format!("m=19456,t=2,p={}", most_lanes.saturating_add(1)),
            "m=19455,t=2,p=1".to_owned(),
            "m=19456,t=1,p=1".to_owned(),
            "m=8,t=1,p=1".to_owned(),
        ] {
            let other = format!("$argon2id$v=19${cost}${tail}");
            assert!(matches!(code.matches(&other), Err(HashError::Parameters)), "{other}");
        }
        // Another algorithm, another version and another length of output are not checked either.
        let short = tail.split('$').next().unwrap();
        for other in [
            format!("$argon2i$v=19$m=19456,t=2,p=1${tail}"),
            format!("$argon2id$v=16$m=19456,t=2,p=1${tail}"),
            format!("$argon2id$v=19$m=19456,t=2,p=1${short}$AAAAAAAAAAAAAAAAAAAAAA"),
        ] {
            assert!(matches!(code.matches(&other), Err(HashError::Parameters | HashError::Hash(_))), "{other}");
        }
        // Today's own hash is checked.
        assert_eq!(code.matches(&ours).ok(), Some(true));
    }

    #[test]
    fn a_code_is_found_by_the_salt_of_its_hash_which_its_first_four_symbols_and_its_account_give() {
        let code = known();
        let salt = code.found_by(ACCOUNT);
        let hash = code.hash(ACCOUNT).unwrap();
        // The salt is the fifth part of the hash, as `split_part` counts: `$argon2id$v=19$m=…$<salt>$…`.
        let parts: Vec<&str> = hash.split('$').collect();
        assert_eq!(parts.len(), 6, "{hash}");
        assert_eq!(
            usize::try_from(super::SALT_PART).ok().and_then(|part| parts.get(part.saturating_sub(1))),
            Some(&salt.as_str())
        );
        // The same code hashes the same for its account, so the salt can be told beforehand.
        assert_eq!(code.hash(ACCOUNT).unwrap(), hash);
        // Another proving part is found by the same salt; another finding part or account is not.
        let same_finding = RecoveryCode::read("K7QM-0000-0000-0000").unwrap();
        assert_eq!(same_finding.found_by(ACCOUNT), salt);
        assert_ne!(same_finding.hash(ACCOUNT).unwrap(), hash);
        assert_ne!(RecoveryCode::read("K7QN-4XPA-9D2H-TR5W").unwrap().found_by(ACCOUNT), salt);
        assert_ne!(code.found_by(Uuid::from_u128(1)), salt);
        // The salt has no `$`, which would move the parts, and nothing of the code.
        assert!(salt.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"+/".contains(&byte)), "{salt}");
        assert_eq!(salt.len(), 22);
        assert!(!salt.contains("K7QM"));
    }

    #[test]
    fn a_code_hides_itself_from_debug_and_is_wiped_when_it_is_dropped() {
        fn is_wiped_on_drop<T: zeroize::ZeroizeOnDrop>() {}
        is_wiped_on_drop::<RecoveryCode>();
        assert_eq!(format!("{:?}", known()), "RecoveryCode(hidden)");
        assert_eq!(format!("{:?}", Typed::Code(known())), "Code(RecoveryCode(hidden))");
    }

    #[test]
    fn the_lock_key_spells_its_name() {
        assert_eq!(MAKE_LOCK.to_be_bytes(), *b"obs-rcvr");
    }
}
