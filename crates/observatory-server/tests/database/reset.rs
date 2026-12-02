//! Step D4 with a database: the reset of the first org admin, through `reset::make_code`, which
//! `admin reset-admin` calls, and the routes `POST /api/v1/reset/options` and `POST /api/v1/reset`,
//! with the software passkey of the passkey library; and the rules of the table `reset_code`.
//!
//! This module is a part of `sign_in`, whose browser, device and claim it uses: a reset ends with
//! a sign-in.

use axum::http::{Method, StatusCode};
use observatory_server::audit::{Action, Caller, Name, Origin, Target, TargetKind, Value};
use observatory_server::error::ApiError;
use observatory_server::http::{RESET_BODY, RESET_OPTIONS_BODY};
use observatory_server::passkey;
use observatory_server::reset::{self, MakeError, TRIES_PER_CODE};
use observatory_server::server;
use observatory_server::settings::PublicAddress;
use observatory_server::setup::code::SetupCode;
use sqlx::types::Uuid;
use sqlx::{AssertSqlSafe, Executor, query, query_scalar};

use super::{
    Browser, CreationChallengeResponse, Device, HTTPS, LOCAL, ME, PublicKeyCredentialCreationOptions, ROW_3, Site,
    SoftPasskey, Url, WebauthnAuthenticator, assert_signed_in, claim, events_of, fact, facts, hold_every_row_of,
    make_a_passkey, recovery_codes, sessions, sign_in, sign_in_with_code, unused_codes,
};
use crate::claim::{Answer, app_of, call};
use crate::support::{
    ARGON2ID, CHECK, FOREIGN_KEY, TestDatabase, UNIQUE, assert_breaks, keep_the_lines_of_this_thread,
    person_with_account, with_database,
};

/// A code that is never the open one: a made code has this text once in 2^40 times.
const WRONG: &str = "0000-0000";

/// Makes a reset code, as `admin reset-admin` does.
async fn new_reset_code(database: &TestDatabase) -> SetupCode {
    Box::pin(reset::make_code(&database.app)).await.expect("a reset code is made")
}

/// `POST /api/v1/reset/options` with the typed code `typed`.
async fn ask(browser: &mut Browser, typed: &str) -> Answer {
    let body = serde_json::json!({ "code": typed }).to_string();
    browser.send(Method::POST, "/api/v1/reset/options", Some(body)).await
}

/// `POST /api/v1/reset` with `body`.
async fn finish(browser: &mut Browser, body: &str) -> Answer {
    browser.send(Method::POST, "/api/v1/reset", Some(body.to_owned())).await
}

/// A new passkey on a new device, and the body that `POST /api/v1/reset` takes for it.
struct Made {
    device: Device,
    body: String,
}

/// Makes a software passkey for the options in `options`, the answer to `POST
/// /api/v1/reset/options`, at `site`, for the account `account`, and writes the body of the
/// request that resets with the typed code `typed`.
fn new_passkey(options: &Answer, site: Site, account: Uuid, typed: &str) -> Made {
    assert_eq!(options.status, StatusCode::OK, "{}", options.body);
    let (soft, credential, body) = make_a_passkey(&options.body, site);
    let mut json: serde_json::Value = serde_json::from_str(&body).expect("the body is JSON");
    json.as_object_mut().expect("the body is an object").insert("code".to_owned(), typed.into());
    Made { device: Device { soft, credential, account }, body: json.to_string() }
}

/// Asks for options with `typed` and makes a passkey for them: the two steps before a reset.
async fn prepare(browser: &mut Browser, account: Uuid, typed: &str) -> Made {
    let options = Box::pin(ask(browser, typed)).await;
    new_passkey(&options, browser.site, account, typed)
}

/// Asserts that `answer` is the 200 of a reset: `{}`, no cookie, and nothing may keep a copy.
fn assert_reset(answer: &Answer) {
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    assert_eq!(answer.body, "{}");
    assert_eq!(answer.header("cache-control"), "no-store");
    assert!(answer.headers.get("set-cookie").is_none(), "a reset starts no session and sets no cookie");
}

/// What a reset would change: the ids of the passkeys and of the sessions, whether a code is open
/// and unused, its wrong tries, and how many events `account.reset` there are.
async fn written(database: &TestDatabase) -> (Vec<Uuid>, Vec<Uuid>, Option<i32>, usize) {
    let passkeys: Vec<Uuid> =
        query_scalar("SELECT id FROM passkey ORDER BY id").fetch_all(&database.app).await.expect("the passkeys");
    let open: Option<i32> =
        query_scalar("SELECT wrong_tries FROM reset_code WHERE used_at IS NULL AND cancelled_at IS NULL")
            .fetch_optional(&database.app)
            .await
            .expect("the open code");
    let resets = events_of(database, Action::AccountReset).await.len();
    (passkeys, sessions(database).await, open, resets)
}

/// The id of the open reset code.
async fn open_code(database: &TestDatabase) -> Uuid {
    query_scalar("SELECT id FROM reset_code WHERE used_at IS NULL AND cancelled_at IS NULL")
        .fetch_one(&database.app)
        .await
        .expect("a reset code is open")
}

/// The word of a fact of an event.
const fn word(name: &'static str) -> Value {
    Value::Word(Name::new(name))
}

#[tokio::test]
async fn after_a_reset_the_old_passkey_and_every_session_no_longer_work_the_new_passkey_signs_in_and_the_audit_log_holds_flagged_events()
 {
    with_database(async |database| {
        let (mut old, mut first) = claim(database, LOCAL).await;
        let account = old.account;
        // A second browser of the same person, signed in with the passkey of the claim.
        let mut second = Browser::new(&first.app, LOCAL);
        assert_signed_in(&Box::pin(sign_in(&mut old, &mut second)).await, LOCAL);
        assert_eq!(sessions(database).await.len(), 2);

        let code = new_reset_code(database).await;
        let typed = code.reveal();
        // Making the code changes nothing: both sessions and the passkey still work.
        assert_eq!(first.me().await.body, ME);
        let old_passkey: Uuid = query_scalar("SELECT id FROM passkey").fetch_one(&database.app).await.unwrap();

        // A third browser, which holds nothing but the code, as after a lost device.
        let mut browser = Browser::new(&first.app, LOCAL);
        let options = Box::pin(ask(&mut browser, &typed)).await;
        assert_eq!(options.status, StatusCode::OK, "{}", options.body);
        assert_eq!(options.header("cache-control"), "no-store");
        assert!(options.headers.get("set-cookie").is_none());
        let json: serde_json::Value = serde_json::from_str(&options.body).unwrap();
        assert_eq!(json.get("expires_in_seconds").and_then(serde_json::Value::as_u64), Some(600));
        // The user handle is the account's own id, and the passkey shows the person as before.
        let user = json.pointer("/options/user").expect("the options name the user");
        let handle = uuid_as_base64(account);
        assert_eq!(user.get("id").and_then(serde_json::Value::as_str), Some(handle.as_str()));
        assert_eq!(user.get("name").and_then(serde_json::Value::as_str), Some("ada@northwind.example"));
        assert_eq!(user.get("displayName").and_then(serde_json::Value::as_str), Some("Ada Byron"));
        assert_eq!(json.pointer("/options/rp/id").and_then(serde_json::Value::as_str), Some("localhost"));
        assert_eq!(
            json.pointer("/options/authenticatorSelection/residentKey").and_then(serde_json::Value::as_str),
            Some("required")
        );
        // The options name no passkey of the account.
        assert!(json.pointer("/options/excludeCredentials").is_none_or(|list| list == &serde_json::json!([])));

        let mut made = new_passkey(&options, LOCAL, account, &typed);
        assert_reset(&Box::pin(finish(&mut browser, &made.body)).await);

        // The old sessions are gone, in both browsers, and the reset signed nobody in.
        assert_eq!(sessions(database).await, Vec::<Uuid>::new());
        first.me().await.assert_error(ApiError::NotSignedIn);
        second.me().await.assert_error(ApiError::NotSignedIn);
        browser.me().await.assert_error(ApiError::NotSignedIn);
        assert_eq!(first.setup_state().await, ROW_3);
        // The old passkey is gone: one passkey is left, the new one.
        let passkeys: Vec<Uuid> = query_scalar("SELECT id FROM passkey").fetch_all(&database.app).await.unwrap();
        assert_eq!(passkeys.len(), 1);
        assert!(!passkeys.contains(&old_passkey));
        Box::pin(sign_in(&mut old, &mut first)).await.assert_error(ApiError::SignInRefused);
        first.me().await.assert_error(ApiError::NotSignedIn);
        // The new passkey signs the person in, through the ordinary sign-in.
        assert_signed_in(&Box::pin(sign_in(&mut made.device, &mut browser)).await, LOCAL);
        assert_eq!(browser.me().await.body, ME);

        // The audit log: a reset that was asked for, and a reset that happened, both flagged.
        let resets = events_of(database, Action::AccountReset).await;
        assert_eq!(resets.len(), 2, "{resets:?}");
        let asked = resets.first().expect("the event of the code");
        let happened = resets.get(1).expect("the event of the reset");
        for recorded in [asked, happened] {
            assert!(recorded.event.is_flagged());
            assert_eq!(recorded.event.target(), Some(Target::new(TargetKind::Account, account)));
        }
        let reset_code: Uuid = query_scalar("SELECT id FROM reset_code WHERE used_at IS NOT NULL")
            .fetch_one(&database.app)
            .await
            .expect("the code is used");
        assert_eq!(asked.event.origin(), Origin::Command);
        assert_eq!(facts(asked), ["reset_code", "stage"]);
        assert_eq!(fact(asked, "stage"), Some(word("code_made")));
        assert_eq!(fact(asked, "reset_code"), Some(Value::Id(reset_code)));
        assert!(matches!(happened.event.origin(), Origin::Api { caller: Caller::Visitor, .. }));
        assert_eq!(
            facts(happened),
            [
                "algorithm",
                "backed_up",
                "backup_eligible",
                "passkey",
                "passkeys_removed",
                "reset_code",
                "sessions_ended",
                "stage"
            ]
        );
        assert_eq!(fact(happened, "stage"), Some(word("passkey_replaced")));
        assert_eq!(fact(happened, "reset_code"), Some(Value::Id(reset_code)));
        assert_eq!(fact(happened, "passkey"), passkeys.first().copied().map(Value::Id));
        assert_eq!(fact(happened, "passkeys_removed"), Some(Value::Number(1)));
        assert_eq!(fact(happened, "sessions_ended"), Some(Value::Number(2)));

        // The code worked once: it is used.
        Box::pin(ask(&mut browser, &typed)).await.assert_error(ApiError::ResetCodeExpired);
        Box::pin(finish(&mut browser, &made.body)).await.assert_error(ApiError::ResetCodeExpired);
        assert_eq!(events_of(database, Action::ResetCodeWrongTry).await.len(), 0);
    })
    .await;
}

/// The 16 bytes of `id` as base64 for URLs without padding, as the options write a user handle.
fn uuid_as_base64(id: Uuid) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(id.as_bytes())
}

#[tokio::test]
async fn before_the_claim_both_routes_are_not_found_and_reset_admin_makes_no_code() {
    with_database(async |database| {
        let app = app_of(database, false);
        let mut browser = Browser::new(&app, LOCAL);
        assert!(matches!(Box::pin(reset::make_code(&database.app)).await, Err(MakeError::NotClaimed)));
        Box::pin(ask(&mut browser, WRONG)).await.assert_error(ApiError::NotFound);
        let body = serde_json::json!({ "code": WRONG, "credential": credential_of_another_site() }).to_string();
        Box::pin(finish(&mut browser, &body)).await.assert_error(ApiError::NotFound);
        // What has not the form of a code is refused before anything is asked of the database.
        Box::pin(ask(&mut browser, "K7QM")).await.assert_error(ApiError::ResetCodeMalformed);
        let rows: i64 = query_scalar("SELECT count(*) FROM reset_code").fetch_one(&database.app).await.unwrap();
        assert_eq!(rows, 0);
        assert_eq!(events_of(database, Action::AccountReset).await.len(), 0);
    })
    .await;
}

/// A new passkey as `PublicKeyCredential.toJSON()` gives it, made for options of a relying party
/// of the test's own: a body that the route reads, for the requests that are refused before the
/// passkey is looked at.
fn credential_of_another_site() -> serde_json::Value {
    let party = HTTPS.party();
    let (options, _) = party.start_registration(Uuid::from_u128(7), "x@example.com", "X").expect("options");
    let answer = serde_json::json!({ "options": options, "expires_in_seconds": 600 }).to_string();
    let (_, _, body) = make_a_passkey(&answer, HTTPS);
    let json: serde_json::Value = serde_json::from_str(&body).expect("the body is JSON");
    json.get("credential").cloned().expect("the body has a credential")
}

#[tokio::test]
async fn each_refusal_of_a_code_has_its_error_code_and_only_a_wrong_code_is_a_wrong_try() {
    with_database(async |database| {
        let (device, first) = claim(database, LOCAL).await;
        let account = device.account;
        let mut browser = Browser::new(&first.app, LOCAL);
        let credential = credential_of_another_site();
        let with = |typed: &str| serde_json::json!({ "code": typed, "credential": credential }).to_string();

        // No code was made.
        Box::pin(ask(&mut browser, WRONG)).await.assert_error(ApiError::ResetCodeExpired);
        Box::pin(finish(&mut browser, &with(WRONG))).await.assert_error(ApiError::ResetCodeExpired);

        let code = new_reset_code(database).await;
        let id = open_code(database).await;
        // What has not the form of a code: no wrong try.
        for typed in ["", "K7QM-4XP", "K7QM-4XPU", "K7QM-4XPAA"] {
            Box::pin(ask(&mut browser, typed)).await.assert_error(ApiError::ResetCodeMalformed);
            Box::pin(finish(&mut browser, &with(typed))).await.assert_error(ApiError::ResetCodeMalformed);
        }
        assert_eq!(written(database).await.2, Some(0));
        // A wrong code, in either request: a wrong try each, recorded and not flagged.
        Box::pin(ask(&mut browser, WRONG)).await.assert_error(ApiError::ResetCodeWrong);
        Box::pin(finish(&mut browser, &with(WRONG))).await.assert_error(ApiError::ResetCodeWrong);
        assert_eq!(written(database).await.2, Some(2));
        let tries = events_of(database, Action::ResetCodeWrongTry).await;
        assert_eq!(tries.len(), 2);
        for (count, recorded) in (1_i64..).zip(&tries) {
            assert_eq!(recorded.event.target(), Some(Target::new(TargetKind::ResetCode, id)));
            assert!(matches!(recorded.event.origin(), Origin::Api { caller: Caller::Visitor, .. }));
            assert!(!recorded.event.is_flagged());
            assert_eq!(fact(recorded, "wrong_tries"), Some(Value::Number(count)));
            assert_eq!(fact(recorded, "cancelled"), Some(Value::Flag(false)));
        }
        // The right code is read as a setup code is: small letters, no hyphen, spaces.
        let typed = code.reveal();
        let spoken = format!(" {} ", typed.replace('-', " ").to_lowercase());
        assert_eq!(Box::pin(ask(&mut browser, &spoken)).await.status, StatusCode::OK);

        // A code that was replaced is a wrong code: the code that replaced it is open.
        let newer = new_reset_code(database).await;
        Box::pin(ask(&mut browser, &typed)).await.assert_error(ApiError::ResetCodeWrong);
        assert_eq!(written(database).await.2, Some(1));
        let asked = events_of(database, Action::AccountReset).await;
        assert_eq!(asked.last().and_then(|event| fact(event, "replaced")), Some(Value::Id(id)));
        assert_eq!(asked.len(), 2);

        // An expired code: the owner writes one that ended an hour ago, as the application names no time.
        let mut owner = database.as_owner().await;
        owner.execute("UPDATE reset_code SET cancelled_because = 'replaced' WHERE cancelled_at IS NULL").await.unwrap();
        query(
            "INSERT INTO reset_code (account_id, code_hash, made_at, expires_at)
             VALUES ($1, $2, now() - interval '25 hours', now() - interval '1 hour')",
        )
        .bind(account)
        .bind(newer.hash().unwrap())
        .execute(&mut owner)
        .await
        .unwrap();
        let before = events_of(database, Action::ResetCodeWrongTry).await.len();
        Box::pin(ask(&mut browser, &newer.reveal())).await.assert_error(ApiError::ResetCodeExpired);
        Box::pin(ask(&mut browser, WRONG)).await.assert_error(ApiError::ResetCodeExpired);
        Box::pin(finish(&mut browser, &with(&newer.reveal()))).await.assert_error(ApiError::ResetCodeExpired);
        assert_eq!(written(database).await.2, Some(0), "an expired code is never checked, so it counts no try");
        assert_eq!(events_of(database, Action::ResetCodeWrongTry).await.len(), before);
    })
    .await;
}

#[tokio::test]
async fn the_30th_wrong_try_cancels_the_code_and_29_leave_the_right_code_working() {
    with_database(async |database| {
        let (device, first) = claim(database, LOCAL).await;
        let mut browser = Browser::new(&first.app, LOCAL);
        let code = new_reset_code(database).await;
        let typed = code.reveal();
        let id = open_code(database).await;
        for _ in 1..TRIES_PER_CODE {
            Box::pin(ask(&mut browser, WRONG)).await.assert_error(ApiError::ResetCodeWrong);
        }
        assert_eq!(written(database).await.2, Some(29));
        // After 29 wrong tries the right code still works.
        let made = Box::pin(prepare(&mut browser, device.account, &typed)).await;
        // The 30th cancels the code, and its event is flagged.
        Box::pin(ask(&mut browser, WRONG)).await.assert_error(ApiError::ResetCodeWrong);
        let (tries, reason): (i32, Option<String>) =
            sqlx::query_as("SELECT wrong_tries, cancelled_because FROM reset_code WHERE id = $1")
                .bind(id)
                .fetch_one(&database.app)
                .await
                .unwrap();
        assert_eq!((tries, reason.as_deref()), (30, Some("too_many_wrong_tries")));
        let events = events_of(database, Action::ResetCodeWrongTry).await;
        assert_eq!(events.len(), 30);
        let flagged: Vec<bool> = events.iter().map(|recorded| recorded.event.is_flagged()).collect();
        assert_eq!(flagged.iter().filter(|flagged| **flagged).count(), 1);
        assert_eq!(flagged.last(), Some(&true));
        assert_eq!(events.last().and_then(|event| fact(event, "cancelled")), Some(Value::Flag(true)));
        // The code is closed: the right code, and the passkey made for it, reset nothing, and no
        // further try is checked or counted.
        let before = written(database).await;
        Box::pin(ask(&mut browser, &typed)).await.assert_error(ApiError::ResetCodeExpired);
        Box::pin(finish(&mut browser, &made.body)).await.assert_error(ApiError::ResetCodeExpired);
        Box::pin(ask(&mut browser, WRONG)).await.assert_error(ApiError::ResetCodeExpired);
        assert_eq!(written(database).await, before);
        assert_eq!(events_of(database, Action::ResetCodeWrongTry).await.len(), 30);
        // A new code works, and starts at no wrong try.
        let again = new_reset_code(database).await.reveal();
        let made = Box::pin(prepare(&mut browser, device.account, &again)).await;
        assert_reset(&Box::pin(finish(&mut browser, &made.body)).await);
    })
    .await;
}

#[tokio::test]
async fn an_answer_without_options_or_with_a_refused_passkey_writes_nothing_and_the_code_still_works() {
    with_database(async |database| {
        let (device, mut first) = claim(database, LOCAL).await;
        let account = device.account;
        let mut browser = Browser::new(&first.app, LOCAL);
        let typed = new_reset_code(database).await.reveal();
        let before = written(database).await;
        let lines = keep_the_lines_of_this_thread();

        // The right code, and no options asked for.
        let body = serde_json::json!({ "code": typed, "credential": credential_of_another_site() }).to_string();
        Box::pin(finish(&mut browser, &body)).await.assert_error(ApiError::PasskeyExpired);

        // A passkey made at another origin than the install's.
        let options = Box::pin(ask(&mut browser, &typed)).await;
        let wrong_origin = passkey_at_another_port(&options.body, &typed);
        Box::pin(finish(&mut browser, &wrong_origin)).await.assert_error(ApiError::PasskeyRefused);
        assert!(lines.text().contains("the new passkey of a reset was refused"), "{}", lines.text());
        assert!(lines.text().contains(r#""reason":"origin""#), "{}", lines.text());

        // The refused answer used the options up: a good passkey for them finds none.
        let made = new_passkey(&options, LOCAL, account, &typed);
        Box::pin(finish(&mut browser, &made.body)).await.assert_error(ApiError::PasskeyExpired);

        // An answer for older options than the newest of the code.
        let older = Box::pin(prepare(&mut browser, account, &typed)).await;
        let newest = Box::pin(prepare(&mut browser, account, &typed)).await;
        Box::pin(finish(&mut browser, &older.body)).await.assert_error(ApiError::PasskeyRefused);
        Box::pin(finish(&mut browser, &newest.body)).await.assert_error(ApiError::PasskeyExpired);

        // Nothing was written, no try was counted, and the old session still works.
        assert_eq!(written(database).await, before);
        assert_eq!(first.me().await.body, ME);
        // The code still works.
        let made = Box::pin(prepare(&mut browser, account, &typed)).await;
        assert_reset(&Box::pin(finish(&mut browser, &made.body)).await);
        // Neither the log nor the audit log holds the code.
        let symbols = typed.replace('-', "");
        let events = format!("{:?}", events_of(database, Action::AccountReset).await);
        for text in [lines.text(), events] {
            assert!(!text.contains(&typed) && !text.contains(&symbols), "{text}");
        }
    })
    .await;
}

/// The body of a reset with the typed code `typed` and a passkey made for the options in
/// `options` by a page at another port of the install's host, which is another origin.
fn passkey_at_another_port(options: &str, typed: &str) -> String {
    let json: serde_json::Value = serde_json::from_str(options).expect("the answer is JSON");
    let mut options: Box<PublicKeyCredentialCreationOptions> =
        serde_json::from_value(json.get("options").cloned().expect("options")).expect("the options are read");
    if let Some(selection) = options.authenticator_selection.as_mut() {
        selection.require_resident_key = false;
    }
    let origin = Url::parse("http://localhost:8081").expect("the address is a URL");
    let made = SoftPasskey::new(true)
        .do_registration(origin, CreationChallengeResponse { public_key: *options })
        .expect("the software passkey makes a passkey");
    serde_json::json!({ "code": typed, "credential": made }).to_string()
}

/// The statements of the reset, each of which a test makes fail: the table and the kind of the
/// statement. The commit fails through a check that waits for it.
const POINTS: [(&str, &str); 6] = [
    ("passkey", "DELETE"),
    ("session", "DELETE"),
    ("passkey", "INSERT"),
    ("reset_code", "UPDATE"),
    ("audit_event", "INSERT"),
    ("passkey", "COMMIT"),
];

/// Makes the statement `kind` on `table` fail, for every role, until [`fail_no_more`]: a trigger of
/// the test raises an error before it. With `kind` `COMMIT`, the commit of a transaction that
/// added a row to `table` fails instead.
pub(super) async fn fail_at(database: &TestDatabase, table: &str, kind: &str) {
    let mut superuser = database.as_superuser().await;
    superuser
        .execute(
            "CREATE OR REPLACE FUNCTION test_fails_here() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'the test makes this statement fail'; END $$",
        )
        .await
        .expect("the superuser makes the function");
    let trigger = if kind == "COMMIT" {
        format!(
            "CREATE CONSTRAINT TRIGGER test_fails_here AFTER INSERT ON {table} DEFERRABLE INITIALLY DEFERRED
             FOR EACH ROW EXECUTE FUNCTION test_fails_here()"
        )
    } else {
        format!(
            "CREATE TRIGGER test_fails_here BEFORE {kind} ON {table} FOR EACH ROW EXECUTE FUNCTION test_fails_here()"
        )
    };
    superuser.execute(AssertSqlSafe(trigger)).await.expect("the superuser changes the test's database");
}

/// Takes the trigger of [`fail_at`] off `table` again.
pub(super) async fn fail_no_more(database: &TestDatabase, table: &str) {
    let mut superuser = database.as_superuser().await;
    superuser
        .execute(AssertSqlSafe(format!("DROP TRIGGER test_fails_here ON {table}")))
        .await
        .expect("the superuser changes the test's database");
}

/// The plan's check at one point: when the statement `kind` on `table` fails, nothing is written,
/// the old passkey and session still work, and the code still works.
async fn a_failure_at(table: &'static str, kind: &'static str) {
    with_database(async |database| {
        let (mut old, mut first) = Box::pin(claim(database, LOCAL)).await;
        let mut browser = Browser::new(&first.app, LOCAL);
        let typed = new_reset_code(database).await.reveal();
        let made = Box::pin(prepare(&mut browser, old.account, &typed)).await;
        Box::pin(fails_and_writes_nothing(database, &mut browser, &made.body, table, kind)).await;
        Box::pin(the_old_ones_still_work(&mut first, &mut old)).await;
        Box::pin(the_code_still_works(&mut first, &mut browser, old.account, &typed)).await;
    })
    .await;
}

/// The session of `first` and the passkey of `old` still work, as before a reset that failed.
async fn the_old_ones_still_work(first: &mut Browser, old: &mut Device) {
    assert_eq!(Box::pin(first.me()).await.body, ME);
    let mut other = Browser::new(&first.app, LOCAL);
    assert_signed_in(&Box::pin(sign_in(old, &mut other)).await, LOCAL);
}

/// The reset code `typed` still resets the account `account` from `browser`, with new options: the
/// new passkey then signs in, and the session of `first` is gone.
async fn the_code_still_works(first: &mut Browser, browser: &mut Browser, account: Uuid, typed: &str) {
    let mut again = Box::pin(prepare(browser, account, typed)).await;
    assert_reset(&Box::pin(finish(browser, &again.body)).await);
    assert_signed_in(&Box::pin(sign_in(&mut again.device, browser)).await, LOCAL);
    Box::pin(first.me()).await.assert_error(ApiError::NotSignedIn);
}

/// Sends the reset `body` from `browser` while the statement `kind` on `table` fails: the answer
/// is `internal`, with a line of the fault, nothing is written, and the options are used up.
async fn fails_and_writes_nothing(
    database: &TestDatabase,
    browser: &mut Browser,
    body: &str,
    table: &'static str,
    kind: &'static str,
) {
    let before = written(database).await;
    fail_at(database, table, kind).await;
    let lines = keep_the_lines_of_this_thread();
    Box::pin(finish(browser, body)).await.assert_error(ApiError::Internal);
    assert!(lines.text().contains("a request failed on a fault"), "{table} {kind}");
    assert_eq!(written(database).await, before, "{table} {kind}");
    // The answer used its options up; a replay finds none.
    Box::pin(finish(browser, body)).await.assert_error(ApiError::PasskeyExpired);
    fail_no_more(database, table).await;
}

#[tokio::test]
async fn a_failure_at_each_statement_of_the_reset_and_at_its_commit_writes_nothing_and_the_code_still_works() {
    for (table, kind) in POINTS {
        Box::pin(a_failure_at(table, kind)).await;
    }
}

/// Sends `body` to `POST /api/v1/reset` from `browser` in a task of its own, and gives the task.
fn spawn_finish(mut browser: Browser, body: String) -> tokio::task::JoinHandle<Answer> {
    tokio::spawn(async move { Box::pin(finish(&mut browser, &body)).await })
}

#[tokio::test]
async fn two_resets_at_once_with_one_code_end_with_exactly_one() {
    with_database(async |database| {
        let (device, first) = claim(database, LOCAL).await;
        let account = device.account;
        let typed = new_reset_code(database).await.reveal();

        // In one server: the same answer twice. The state of the options is taken once.
        let mut browser = Browser::new(&first.app, LOCAL);
        let made = Box::pin(prepare(&mut browser, account, &typed)).await;
        let (one, two) = (spawn_finish(browser.clone(), made.body.clone()), spawn_finish(browser.clone(), made.body));
        let answers = [one.await.unwrap(), two.await.unwrap()];
        let passed = answers.iter().filter(|answer| answer.status == StatusCode::OK).count();
        assert_eq!(passed, 1, "{:?}", answers.iter().map(|answer| answer.body.as_str()).collect::<Vec<_>>());
        let lost = answers.iter().find(|answer| answer.status != StatusCode::OK).expect("one lost");
        let codes = [ApiError::PasskeyExpired, ApiError::PasskeyBusy, ApiError::ResetCodeExpired];
        assert!(
            codes.iter().any(|error| lost.status == error.status() && lost.body.contains(error.code())),
            "{}",
            lost.body
        );
        assert_eq!(written(database).await.0.len(), 1);

        // In two servers on one database, each with options of its own: both pass their checks, and
        // the lock of the code orders their transactions. The second finds the code used.
        let typed = new_reset_code(database).await.reveal();
        let mut here = Browser::new(&app_of(database, false), LOCAL);
        let mut there = Browser::new(&app_of(database, false), LOCAL);
        let ours = Box::pin(prepare(&mut here, account, &typed)).await;
        let theirs = Box::pin(prepare(&mut there, account, &typed)).await;
        let mut superuser = database.as_superuser().await;
        hold_every_row_of(&mut superuser, "reset_code").await;
        let (one, two) = (spawn_finish(here, ours.body), spawn_finish(there, theirs.body));
        database.until_sessions_wait_for_locks(2).await;
        superuser.execute("COMMIT").await.unwrap();
        let answers = [one.await.unwrap(), two.await.unwrap()];
        let passed = answers.iter().filter(|answer| answer.status == StatusCode::OK).count();
        assert_eq!(passed, 1);
        answers
            .iter()
            .find(|answer| answer.status != StatusCode::OK)
            .expect("one lost")
            .assert_error(ApiError::ResetCodeExpired);
        assert_eq!(written(database).await.0.len(), 1);
        let resets = events_of(database, Action::AccountReset).await;
        let happened = resets.iter().filter(|event| fact(event, "stage") == Some(word("passkey_replaced"))).count();
        assert_eq!(happened, 2, "one for each code");
    })
    .await;
}

#[tokio::test]
async fn a_sign_in_that_waited_for_a_reset_that_committed_finds_no_passkey_and_is_refused() {
    with_database(async |database| {
        let (mut old, mut first) = claim(database, LOCAL).await;
        let typed = new_reset_code(database).await.reveal();
        let mut browser = Browser::new(&first.app, LOCAL);
        let made = Box::pin(prepare(&mut browser, old.account, &typed)).await;
        // The old passkey's answer to options of a second browser, ready to be sent.
        let mut second = Browser::new(&first.app, LOCAL);
        let options = second.options().await;
        let answer = old.answer(&options, &LOCAL.origin());

        // The reset deletes the passkey, then waits for the lock of the session's row, which the
        // test holds: its transaction is open, with the passkey's row deleted and not yet saved.
        let mut superuser = database.as_superuser().await;
        hold_every_row_of(&mut superuser, "session").await;
        let reset = spawn_finish(browser.clone(), made.body);
        database.until_sessions_wait_for_locks(1).await;
        // The sign-in waits for the lock of the passkey's row, which the reset holds.
        let signing_in = tokio::spawn(async move { second.answer_with(&answer).await });
        database.until_sessions_wait_for_locks(2).await;
        superuser.execute("COMMIT").await.unwrap();

        assert_reset(&reset.await.unwrap());
        // The reset committed: the sign-in finds no passkey, as for an unknown credential.
        signing_in.await.unwrap().assert_error(ApiError::SignInRefused);
        assert_eq!(sessions(database).await, Vec::<Uuid>::new());
        first.me().await.assert_error(ApiError::NotSignedIn);
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 0);
    })
    .await;
}

#[tokio::test]
async fn a_reset_that_waits_too_long_for_the_lock_of_a_passkey_is_busy_and_writes_nothing() {
    with_database(async |database| {
        let (old, mut first) = claim(database, LOCAL).await;
        let typed = new_reset_code(database).await.reveal();
        let mut browser = Browser::new(&first.app, LOCAL);
        let made = Box::pin(prepare(&mut browser, old.account, &typed)).await;
        let before = written(database).await;
        // A sign-in holds the lock of its passkey's row; here the test does, for longer than a
        // reset waits.
        let mut superuser = database.as_superuser().await;
        hold_every_row_of(&mut superuser, "passkey").await;
        Box::pin(finish(&mut browser, &made.body)).await.assert_error(ApiError::PasskeyBusy);
        superuser.execute("COMMIT").await.unwrap();
        assert_eq!(written(database).await, before);
        assert_eq!(first.me().await.body, ME);
        // The code still works, with new options.
        let again = Box::pin(prepare(&mut browser, old.account, &typed)).await;
        assert_reset(&Box::pin(finish(&mut browser, &again.body)).await);
    })
    .await;
}

/// `POST /api/v1/reset/options` with `typed` from `browser`, in a task of its own.
fn spawn_ask(mut browser: Browser, typed: String) -> tokio::task::JoinHandle<Answer> {
    tokio::spawn(async move { Box::pin(ask(&mut browser, &typed)).await })
}

/// Two tabs with one code. The first sends its new passkey; while the server checks that
/// request's code, the second asks for new options. Options answered then would make a second
/// passkey of the same user handle, which the device keeps in place of the first, the one that the
/// reset stores: the person would hold a passkey that the server does not know, and a used code.
#[tokio::test]
async fn options_asked_while_a_reset_s_code_is_checked_are_refused_once_the_reset_is_under_way() {
    with_database(async |database| {
        let (old, first) = claim(database, LOCAL).await;
        let typed = new_reset_code(database).await.reveal();
        let mut browser = Browser::new(&first.app, LOCAL);
        let mut made = Box::pin(prepare(&mut browser, old.account, &typed)).await;

        // The test holds the table of the codes, so the reset waits inside the check of its code,
        // in its turn; and the rows of the sessions, so the reset later waits inside its transaction.
        let mut table = database.as_superuser().await;
        table.execute("BEGIN").await.unwrap();
        table.execute("LOCK TABLE reset_code IN ACCESS EXCLUSIVE MODE").await.unwrap();
        let mut rows = database.as_superuser().await;
        hold_every_row_of(&mut rows, "session").await;
        let reset = spawn_finish(browser.clone(), made.body.clone());
        database.until_sessions_wait_for_locks(1).await;
        // The second tab asks for options now: no reset is under way yet, and it waits for its turn.
        let asked = spawn_ask(browser.clone(), typed.clone());
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        // The reset's check passes, and its transaction waits for the sessions. The options' check
        // then reads the code, which is still open, and passes too.
        table.execute("COMMIT").await.unwrap();
        asked.await.unwrap().assert_error(ApiError::PasskeyBusy);

        // The reset is still under way. Only a correct code is told so: what has not the form of
        // a code is refused as at any other time, in both requests.
        database.until_sessions_wait_for_locks(1).await;
        Box::pin(ask(&mut browser, &typed)).await.assert_error(ApiError::PasskeyBusy);
        let credential = credential_of_another_site();
        for malformed in ["", "K7QM", "K7QM-4XPU"] {
            Box::pin(ask(&mut browser, malformed)).await.assert_error(ApiError::ResetCodeMalformed);
            let body = serde_json::json!({ "code": malformed, "credential": credential }).to_string();
            Box::pin(finish(&mut browser, &body)).await.assert_error(ApiError::ResetCodeMalformed);
        }

        rows.execute("COMMIT").await.unwrap();
        assert_reset(&reset.await.unwrap());
        // The reset committed: the code is used, so it gives no options, and the passkey that the
        // server stored is the one that the device holds.
        Box::pin(ask(&mut browser, &typed)).await.assert_error(ApiError::ResetCodeExpired);
        assert_signed_in(&Box::pin(sign_in(&mut made.device, &mut browser)).await, LOCAL);
        assert_eq!(events_of(database, Action::ResetCodeWrongTry).await.len(), 0);
    })
    .await;
}

/// Q's decision of 2026-12-01: a reset leaves the account's unused recovery codes as they are.
#[tokio::test]
async fn a_recovery_code_made_before_a_reset_still_signs_the_emergency_account_in_after_it_with_the_new_passkey() {
    with_database(async |database| {
        let (mut old, first) = claim(database, LOCAL).await;
        let account = old.account;
        let codes = Box::pin(recovery_codes(database, account)).await;
        let code = codes.first().expect("a set has ten codes");
        query("UPDATE setting SET single_sign_on_works = true").execute(&database.app).await.unwrap();

        let typed = new_reset_code(database).await.reveal();
        let mut browser = Browser::new(&first.app, LOCAL);
        let mut made = Box::pin(prepare(&mut browser, account, &typed)).await;
        assert_reset(&Box::pin(finish(&mut browser, &made.body)).await);
        // The reset used no recovery code up, and ended none.
        assert_eq!(unused_codes(database, account).await, 10);

        // The new passkey alone is not enough while single sign-on works; with the old code it is.
        Box::pin(sign_in(&mut made.device, &mut browser)).await.assert_error(ApiError::RecoveryCodeRequired);
        assert_signed_in(&Box::pin(sign_in_with_code(&mut made.device, &mut browser, code)).await, LOCAL);
        assert_eq!(browser.me().await.body, ME);
        assert_eq!(unused_codes(database, account).await, 9);
        // The old passkey is gone, with or without a code.
        let mut other = Browser::new(&first.app, LOCAL);
        let second = codes.get(1).expect("a set has ten codes");
        Box::pin(sign_in_with_code(&mut old, &mut other, second)).await.assert_error(ApiError::SignInRefused);
        assert_eq!(unused_codes(database, account).await, 9);
    })
    .await;
}

#[tokio::test]
async fn each_route_of_a_reset_limits_its_body_checks_the_address_and_refuses_an_unknown_field() {
    with_database(async |database| {
        let (device, first) = claim(database, LOCAL).await;
        let typed = new_reset_code(database).await.reveal();
        let mut browser = Browser::new(&first.app, LOCAL);
        let made = Box::pin(prepare(&mut browser, device.account, &typed)).await;
        let before = written(database).await;

        // A body over the route's limit, padded with white space, which JSON allows.
        for (path, limit, body) in [
            ("/api/v1/reset/options", RESET_OPTIONS_BODY, serde_json::json!({ "code": typed }).to_string()),
            ("/api/v1/reset", RESET_BODY, made.body.clone()),
        ] {
            let padded = format!("{body}{}", " ".repeat(limit));
            browser.send(Method::POST, path, Some(padded)).await.assert_error(ApiError::BadRequest);
            // A field that the body does not have, and a body without its code.
            let mut json: serde_json::Value = serde_json::from_str(&body).unwrap();
            json.as_object_mut().unwrap().insert("remember".to_owned(), true.into());
            browser.send(Method::POST, path, Some(json.to_string())).await.assert_error(ApiError::BadRequest);
            browser.send(Method::POST, path, Some("{}".to_owned())).await.assert_error(ApiError::BadRequest);
            // Another host, and another site's page.
            let mut request = browser.request(Method::POST, path, Some(body.clone()));
            request.headers_mut().insert("host", "evil.example".parse().unwrap());
            Box::pin(call(&browser.app, request)).await.assert_error(ApiError::WrongHost);
            let mut request = browser.request(Method::POST, path, Some(body.clone()));
            request.headers_mut().insert("origin", "https://evil.example".parse().unwrap());
            Box::pin(call(&browser.app, request)).await.assert_error(ApiError::WrongOrigin);
            // The routes take a POST alone.
            browser.send(Method::GET, path, None).await.assert_error(ApiError::MethodNotAllowed);
        }
        // None of these used the options, counted a try or wrote anything.
        assert_eq!(written(database).await, before);
        assert_reset(&Box::pin(finish(&mut browser, &made.body)).await);
    })
    .await;
}

/// `GET /readyz` of the server at `site` on the test's database: whether it is ready.
async fn ready(database: &TestDatabase, site: Site) -> bool {
    let app = app_of(database, site.secure);
    let request = Browser::new(&app, site).request(Method::GET, "/readyz", None);
    Box::pin(call(&app, request)).await.status == StatusCode::OK
}

#[tokio::test]
async fn an_install_whose_host_name_changed_starts_with_an_open_reset_code_and_the_reset_gives_it_a_passkey_of_the_new_host()
 {
    with_database(async |database| {
        // Claimed at http://localhost. The install then moves to https://observatory.example.com.
        let (old, _) = claim(database, LOCAL).await;
        let moved = PublicAddress::parse(HTTPS.origin_text()).unwrap();
        let ids = || async { passkey::relying_party_ids(&database.app).await.unwrap() };
        assert_eq!(ids().await, ["localhost"]);
        // Without a reset code, the server refuses the new address at its start, and is not ready.
        let lines = keep_the_lines_of_this_thread();
        assert!(matches!(
            server::passkeys_fit(&database.app, &moved).await,
            Err(server::ServeError::OtherRelyingParty { .. })
        ));
        assert!(!Box::pin(ready(database, HTTPS)).await);
        assert!(
            lines.text().contains("or run observatory reset-admin for a new passkey at this host"),
            "{}",
            lines.text()
        );
        assert!(Box::pin(ready(database, LOCAL)).await);

        // The address changed first; then `reset-admin`, which needs the database alone.
        let typed = new_reset_code(database).await.reveal();
        assert_eq!(ids().await, Vec::<String>::new(), "the passkeys that the reset removes are left out");
        assert!(server::passkeys_fit(&database.app, &moved).await.is_ok());
        assert!(Box::pin(ready(database, HTTPS)).await);

        // The reset at the new address: the new passkey is of the new host.
        let app = app_of(database, true);
        let mut browser = Browser::new(&app, HTTPS);
        let mut made = Box::pin(prepare(&mut browser, old.account, &typed)).await;
        assert_reset(&Box::pin(finish(&mut browser, &made.body)).await);
        assert_eq!(ids().await, ["observatory.example.com"]);
        assert!(server::passkeys_fit(&database.app, &moved).await.is_ok());
        assert!(Box::pin(ready(database, HTTPS)).await);
        assert_signed_in(&Box::pin(sign_in(&mut made.device, &mut browser)).await, HTTPS);
        assert_eq!(browser.me().await.body, ME);
    })
    .await;
}

#[tokio::test]
async fn a_reset_code_that_ended_unused_no_longer_lets_another_host_start() {
    with_database(async |database| {
        let (old, _) = claim(database, LOCAL).await;
        let moved = PublicAddress::parse(HTTPS.origin_text()).unwrap();
        // A code that expired an hour ago, a cancelled one and a used one: none is open.
        let mut owner = database.as_owner().await;
        for (times, mark) in [
            ("now() - interval '25 hours', now() - interval '1 hour'", None),
            ("now(), now() + interval '24 hours'", Some("cancelled_because = 'replaced'")),
            ("now(), now() + interval '24 hours'", Some("used_at = now()")),
        ] {
            let insert =
                format!("INSERT INTO reset_code (account_id, code_hash, made_at, expires_at) VALUES ($1, $2, {times})");
            query(AssertSqlSafe(insert)).bind(old.account).bind(ARGON2ID).execute(&mut owner).await.unwrap();
            let close = |mark: &str| {
                AssertSqlSafe(format!("UPDATE reset_code SET {mark} WHERE used_at IS NULL AND cancelled_at IS NULL"))
            };
            if let Some(mark) = mark {
                owner.execute(close(mark)).await.unwrap();
            }
            assert_eq!(passkey::relying_party_ids(&database.app).await.unwrap(), ["localhost"], "{times} {mark:?}");
            assert!(server::passkeys_fit(&database.app, &moved).await.is_err());
            // The expired code is still open: close it, so that the next one can be written.
            owner.execute(close("cancelled_because = 'replaced'")).await.unwrap();
        }
    })
    .await;
}

/// Writes a reset code for `account` as the application does, and gives back its id.
async fn reset_code_row(app: &sqlx::PgPool, account: Uuid) -> Uuid {
    query_scalar("INSERT INTO reset_code (account_id, code_hash) VALUES ($1, $2) RETURNING id")
        .bind(account)
        .bind(ARGON2ID)
        .fetch_one(app)
        .await
        .expect("the application writes a reset code")
}

#[tokio::test]
async fn reset_code_keeps_a_row_that_the_application_writes_counts_cancels_and_uses() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let first = reset_code_row(app, account).await;
        // The database gave the code its time and its 24 hours, and no wrong try.
        let (hash, tries, made_already, lasts_a_day): (String, i32, bool, bool) = sqlx::query_as(
            "SELECT code_hash, wrong_tries, made_at <= now(), expires_at - made_at = interval '24 hours'
             FROM reset_code WHERE id = $1",
        )
        .bind(first)
        .fetch_one(app)
        .await
        .unwrap();
        assert_eq!((hash.as_str(), tries, made_already, lasts_a_day), (ARGON2ID, 0, true, true));
        // Only one code is open, and a hash is of Argon2id.
        assert_breaks(
            query("INSERT INTO reset_code (account_id, code_hash) VALUES ($1, $2)")
                .bind(account)
                .bind(ARGON2ID)
                .execute(app)
                .await,
            UNIQUE,
            "reset_code_one_open",
        );
        // The wrong tries rise one at a time.
        let raise = |by: i32| {
            query("UPDATE reset_code SET wrong_tries = wrong_tries + $2 WHERE id = $1")
                .bind(first)
                .bind(by)
                .execute(app)
        };
        raise(1).await.unwrap();
        assert_breaks(raise(2).await, CHECK, "reset_code_wrong_tries_only_rise");
        assert_breaks(raise(-1).await, CHECK, "reset_code_wrong_tries_only_rise");
        // A cancel has its reason, and the database writes its time.
        assert_breaks(
            query("UPDATE reset_code SET cancelled_because = 'bored' WHERE id = $1").bind(first).execute(app).await,
            CHECK,
            "reset_code_known_cancel_reason",
        );
        let cancelled_now: bool = query_scalar(
            "UPDATE reset_code SET cancelled_because = 'replaced' WHERE id = $1 RETURNING cancelled_at = now()",
        )
        .bind(first)
        .fetch_one(app)
        .await
        .unwrap();
        assert!(cancelled_now);
        // A cancelled code never changes again.
        for change in ["wrong_tries = wrong_tries + 1", "cancelled_because = NULL", "used_at = now()"] {
            let update = format!("UPDATE reset_code SET {change} WHERE id = $1");
            assert_breaks(
                query(AssertSqlSafe(update)).bind(first).execute(app).await,
                CHECK,
                "reset_code_closed_for_good",
            );
        }
        // The next code is used: the database writes the time, whatever the statement gave.
        let second = reset_code_row(app, account).await;
        let used_now: bool = query_scalar(
            "UPDATE reset_code SET used_at = now() - interval '3 hours' WHERE id = $1 RETURNING used_at = now()",
        )
        .bind(second)
        .fetch_one(app)
        .await
        .unwrap();
        assert!(used_now);
        // A used code never changes again, and many codes may be used: a reset may happen again.
        assert_breaks(
            query("UPDATE reset_code SET used_at = NULL WHERE id = $1").bind(second).execute(app).await,
            CHECK,
            "reset_code_closed_for_good",
        );
        let third = reset_code_row(app, account).await;
        query("UPDATE reset_code SET used_at = now() WHERE id = $1").bind(third).execute(app).await.unwrap();
        let used: i64 =
            query_scalar("SELECT count(*) FROM reset_code WHERE used_at IS NOT NULL").fetch_one(app).await.unwrap();
        assert_eq!(used, 2);
    })
    .await;
}

#[tokio::test]
async fn a_reset_code_is_a_hash_for_an_account_cancelled_at_30_tries_never_used_once_expired_and_kept_as_made() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let insert = |account: Uuid, hash: &'static str| {
            query("INSERT INTO reset_code (account_id, code_hash) VALUES ($1, $2)").bind(account).bind(hash).execute(app)
        };
        assert_breaks(insert(account, "K7QM4XPA").await, CHECK, "reset_code_hash_is_argon2id");
        assert_breaks(insert(Uuid::from_u128(9), ARGON2ID).await, FOREIGN_KEY, "reset_code_account_exists");
        // The 30th wrong try and the cancel are one change.
        let id = reset_code_row(app, account).await;
        for _ in 1..30 {
            query("UPDATE reset_code SET wrong_tries = wrong_tries + 1 WHERE id = $1").bind(id).execute(app).await.unwrap();
        }
        assert_breaks(
            query("UPDATE reset_code SET wrong_tries = wrong_tries + 1 WHERE id = $1").bind(id).execute(app).await,
            CHECK,
            "reset_code_cancelled_at_30_wrong_tries",
        );
        query("UPDATE reset_code SET wrong_tries = wrong_tries + 1, cancelled_because = 'too_many_wrong_tries' WHERE id = $1")
            .bind(id)
            .execute(app)
            .await
            .unwrap();
        // The owner too cannot change what a code was made with, nor open a closed one, and a code
        // lasts 24 hours at most.
        let mut owner = database.as_owner().await;
        let open = reset_code_row(app, account).await;
        for change in ["code_hash = code_hash || 'x'", "expires_at = expires_at - interval '1 hour'", "made_at = made_at - interval '1 hour'", "account_id = gen_random_uuid()"] {
            let update = format!("UPDATE reset_code SET {change} WHERE id = $1");
            assert_breaks(
                query(AssertSqlSafe(update)).bind(open).execute(&mut owner).await,
                CHECK,
                "reset_code_keeps_what_it_was_made_with",
            );
        }
        owner.execute("UPDATE reset_code SET cancelled_because = 'replaced' WHERE cancelled_at IS NULL").await.unwrap();
        assert_breaks(
            query("INSERT INTO reset_code (account_id, code_hash, expires_at) VALUES ($1, $2, now() + interval '25 hours')")
                .bind(account)
                .bind(ARGON2ID)
                .execute(&mut owner)
                .await,
            CHECK,
            "reset_code_lasts_at_most_24_hours",
        );
        // An expired code cannot be marked used.
        let expired: Uuid = query_scalar(
            "INSERT INTO reset_code (account_id, code_hash, made_at, expires_at)
             VALUES ($1, $2, now() - interval '25 hours', now() - interval '1 hour') RETURNING id",
        )
        .bind(account)
        .bind(ARGON2ID)
        .fetch_one(&mut owner)
        .await
        .unwrap();
        assert_breaks(
            query("UPDATE reset_code SET used_at = now() WHERE id = $1").bind(expired).execute(app).await,
            CHECK,
            "reset_code_used_before_it_expires",
        );
    })
    .await;
}
