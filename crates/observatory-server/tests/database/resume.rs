//! Step E1 with a database: `GET /api/v1/setup`, where setup stands for the browser that asks, and
//! the reading side of the sessions that steps D1 and D2 will start. The first four tests are one
//! per row of the plan's table ("Resuming"): check 2.4 on the server's side.
//!
//! Every statement runs as the application role, through its pool, unless the test needs a time
//! that only the owner can write, such as a session that ended a minute ago. The application
//! cannot choose a time, and the trigger `session_use` writes `last_used_at` as `now()` for every
//! role, so such a row is written whole by the owner. Every other session is started with
//! `session::start`, as steps D1 and D2 will start them.

use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::header::{COOKIE, HOST, ORIGIN};
use axum::http::{HeaderValue, Request, StatusCode};
use observatory_server::db::DbError;
use observatory_server::error::ApiError;
use observatory_server::session::{self, SessionCookie, Token as SessionToken};
use observatory_server::setup::state::Step;
use observatory_server::setup::ticket::{self, ClaimCookie, Token as TicketToken};
use observatory_server::setup::{self, Checks};
use sqlx::postgres::{PgConnection, PgPool};
use sqlx::types::Uuid;
use sqlx::{AssertSqlSafe, Connection, Executor, query, query_scalar};

use crate::claim::{Answer, app_of, call, claim, get, new_code, open_code, owners_code, with_header};
use crate::support::{
    CHECK, FOREIGN_KEY, TestDatabase, account, assert_breaks, hex, keep_the_lines_of_this_thread, organisation, person,
    person_with_account, with_database,
};

/// The path of the route.
const PATH: &str = "/api/v1/setup";

/// Row 1: not claimed, no valid ticket.
const ROW_1: &str =
    r#"{"claimed":false,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}"#;
/// Row 2: not claimed, a valid ticket.
const ROW_2: &str =
    r#"{"claimed":false,"claim_ticket":true,"signed_in":false,"organisation_name":null,"next_step":null}"#;
/// Row 3: claimed, not signed in.
const ROW_3: &str =
    r#"{"claimed":true,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}"#;
/// Row 4 in phase 2: claimed, signed in, and no step of this server open. The name is the one that
/// `support::organisation` writes.
const ROW_4: &str = r#"{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":"Northwind Freight","next_step":null}"#;

/// The request id of the tries that these tests make through `setup::try_code`.
const REQUEST: Uuid = Uuid::from_u128(0x5e55_0000_0000_4000_8000_0000_0000_00e1);

/// `GET /api/v1/setup` to `host`, with the cookie header `cookies` when it is not empty.
fn asking_at(host: &'static str, cookies: &str) -> Request<Body> {
    asking_with_bytes(host, cookies.as_bytes())
}

/// `GET /api/v1/setup` to `host`, with the cookie header of the bytes `cookies`, which need not be
/// text, when they are not empty.
fn asking_with_bytes(host: &'static str, cookies: &[u8]) -> Request<Body> {
    let mut request = with_header(get(PATH), HOST, host);
    if !cookies.is_empty() {
        request.headers_mut().insert(COOKIE, HeaderValue::from_bytes(cookies).expect("cookies are a header value"));
    }
    request
}

/// Asks `app` at `host` where setup stands with `cookies`, and asserts that the answer is
/// `expected`, as JSON that nothing may keep, and that it sets no cookie.
async fn assert_state_at(app: &Router, host: &'static str, cookies: &str, expected: &str) -> Answer {
    assert_state_with_bytes(app, host, cookies.as_bytes(), expected).await
}

/// [`assert_state_at`] with the cookie header of the bytes `cookies`.
async fn assert_state_with_bytes(app: &Router, host: &'static str, cookies: &[u8], expected: &str) -> Answer {
    let answer = call(app, asking_with_bytes(host, cookies)).await;
    let shown = String::from_utf8_lossy(cookies);
    assert_eq!((answer.status, answer.body.as_str()), (StatusCode::OK, expected), "with the cookies: {shown}");
    assert_eq!(answer.header("cache-control"), "no-store");
    assert_eq!(answer.header("content-type"), "application/json");
    assert_eq!(answer.header("set-cookie"), "", "reading where setup stands sets no cookie");
    answer
}

/// [`assert_state_at`] at `localhost`, the host of the address of `app_of` on http.
async fn assert_state(app: &Router, cookies: &str, expected: &str) -> Answer {
    assert_state_at(app, "localhost", cookies, expected).await
}

/// The claim ticket's cookie on http, as the browser sends it.
fn claim_cookie(token: &TicketToken) -> String {
    format!("{}={}", ClaimCookie::PLAIN_NAME, token.cookie_value())
}

/// The session's cookie on http, as the browser sends it.
fn session_cookie(token: &SessionToken) -> String {
    format!("{}={}", SessionCookie::PLAIN_NAME, token.cookie_value())
}

/// A valid claim ticket for the open code `code`, from a right code typed through the try.
async fn ticket_for(app: &PgPool, code: &setup::code::SetupCode) -> TicketToken {
    setup::try_code(app, &Checks::new(), &code.reveal(), REQUEST)
        .await
        .expect("the right code gives a ticket")
        .ticket
        .token
}

/// Claims the install with the open code as step D1 will: the organisation `Northwind Freight`, the
/// person, the emergency account, the code used, and every step of [`Step::ALL`] done. Gives back
/// the account's id.
async fn claim_as_step_d1_will(app: &PgPool) -> Uuid {
    let (person, account) = person_with_account(app).await;
    use_the_open_code(app, person).await;
    for step in Step::ALL {
        mark_done(app, step, person).await;
    }
    account
}

/// Marks the open code used by `person`, as the claim does.
async fn use_the_open_code(app: &PgPool, person: Uuid) {
    let (code, _) = open_code(app).await;
    query("UPDATE setup_code SET used_by = $2 WHERE id = $1")
        .bind(code)
        .bind(person)
        .execute(app)
        .await
        .expect("the claim marks the code used");
}

/// Marks `step` done by `person`, as the claim does for steps 1 and 2.
async fn mark_done(app: &PgPool, step: Step, person: Uuid) {
    query("INSERT INTO setup_step (step, state, changed_by) VALUES ($1, 'done', $2)")
        .bind(step.name())
        .bind(person)
        .execute(app)
        .await
        .expect("the step is marked done");
}

/// Writes on `connection` a session of `account` whose start, last use and end are the SQL
/// `started`, `used` and `ends`, and gives back its id and its token.
async fn write_session(
    connection: &mut PgConnection,
    account: Uuid,
    started: &str,
    used: &str,
    ends: &str,
) -> (Uuid, SessionToken) {
    let token = SessionToken::make().expect("the system gives random bytes");
    let id = query_scalar(AssertSqlSafe(format!(
        "INSERT INTO session (account_id, token_hash, started_at, last_used_at, expires_at)
         VALUES ($1, $2, {started}, {used}, {ends}) RETURNING id"
    )))
    .bind(account)
    .bind(token.digest().as_slice())
    .fetch_one(connection)
    .await
    .expect("the owner writes the session");
    (id, token)
}

/// [`write_session`] as the owner, logged in as itself, on a connection of its own.
async fn owners_session(database: &TestDatabase, account: Uuid, started: &str, used: &str, ends: &str) -> SessionToken {
    let mut owner = database.logged_in_as_owner().await;
    let (_, token) = write_session(&mut owner, account, started, used, ends).await;
    drop(owner.close().await);
    token
}

/// Writes, as the owner, a claim ticket for the code `code` made at the SQL `made` and expiring at
/// `expires`, and gives back its token.
async fn owners_ticket(database: &TestDatabase, code: Uuid, made: &str, expires: &str) -> TicketToken {
    let token = TicketToken::make().expect("the system gives random bytes");
    let mut owner = database.logged_in_as_owner().await;
    query(AssertSqlSafe(format!(
        "INSERT INTO claim_ticket (setup_code_id, token_hash, made_at, expires_at) VALUES ($1, $2, {made}, {expires})"
    )))
    .bind(code)
    .bind(token.digest().as_slice())
    .execute(&mut owner)
    .await
    .expect("the owner writes the ticket");
    drop(owner.close().await);
    token
}

/// How many audit events there are.
async fn audit_events(app: &PgPool) -> i64 {
    query_scalar("SELECT count(*) FROM audit_event").fetch_one(app).await.expect("the audit log is read")
}

#[tokio::test]
async fn row_1_before_the_claim_a_browser_without_a_ticket_lands_on_step_1() {
    with_database(async |database| {
        let app = app_of(database, false);
        // A fresh install whose code is not made yet, and one with an open code.
        assert_state(&app, "", ROW_1).await;
        new_code(&database.app).await;
        assert_state(&app, "", ROW_1).await;
        assert_state(&app, "other=1", ROW_1).await;
    })
    .await;
}

#[tokio::test]
async fn row_2_before_the_claim_a_browser_with_a_valid_ticket_lands_on_step_2() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        // The browser types the right code at step 1, and keeps the cookie of the answer.
        let token = call(&app, claim(&code.reveal())).await.ticket(ClaimCookie::new(false));
        assert_state(&app, &claim_cookie(&token), ROW_2).await;
        // Another browser, without the cookie, is still at step 1.
        assert_state(&app, "", ROW_1).await;
    })
    .await;
}

#[tokio::test]
async fn row_3_after_the_claim_a_browser_that_is_not_signed_in_lands_on_the_sign_in() {
    with_database(async |database| {
        let app = app_of(database, false);
        new_code(&database.app).await;
        claim_as_step_d1_will(&database.app).await;
        assert_state(&app, "", ROW_3).await;
    })
    .await;
}

#[tokio::test]
async fn row_4_a_signed_in_browser_lands_on_the_next_open_step_and_gets_the_company_s_name() {
    with_database(async |database| {
        let app = app_of(database, false);
        new_code(&database.app).await;
        let account = claim_as_step_d1_will(&database.app).await;
        let started = session::start(&database.app, account).await.expect("a session starts");
        let events = audit_events(&database.app).await;
        assert_state(&app, &session_cookie(&started.token), ROW_4).await;
        // Reading writes nothing.
        assert_eq!(audit_events(&database.app).await, events);
    })
    .await;
}

/// `next_step` is the first step of the database's list that `setup_step` does not hold as done,
/// and the list is the database's: the rule `setup_step_known_step` names exactly its steps.
#[tokio::test]
async fn the_next_step_is_the_first_step_of_the_database_that_is_not_done() {
    with_database(async |database| {
        let app = app_of(database, false);
        new_code(&database.app).await;
        let (person, account) = person_with_account(&database.app).await;
        use_the_open_code(&database.app, person).await;
        let cookie = session_cookie(&session::start(&database.app, account).await.unwrap().token);
        let signed_in = |next: &str| {
            format!(
                r#"{{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":"Northwind Freight","next_step":{next}}}"#
            )
        };
        assert_state(&app, &cookie, &signed_in(r#""setup_code""#)).await;
        mark_done(&database.app, Step::SetupCode, person).await;
        assert_state(&app, &cookie, &signed_in(r#""account""#)).await;
        mark_done(&database.app, Step::Account, person).await;
        assert_state(&app, &cookie, ROW_4).await;

        // The database knows these steps and no other.
        let vault = query("INSERT INTO setup_step (step, state, changed_by) VALUES ('vault', 'done', $1)")
            .bind(person)
            .execute(&database.app)
            .await;
        assert_breaks(vault, CHECK, "setup_step_known_step");
        let rule: String =
            query_scalar("SELECT pg_get_constraintdef(oid) FROM pg_constraint WHERE conname = 'setup_step_known_step'")
                .fetch_one(&database.app)
                .await
                .unwrap();
        assert_eq!(rule.matches("::text").count(), Step::ALL.len(), "{rule}");
        for step in Step::ALL {
            assert!(rule.contains(&format!("'{}'::text", step.name())), "{rule}");
        }
    })
    .await;
}

/// A ticket claims nothing once it expired, or once its code expired, was replaced, was cancelled
/// after 30 wrong tries or was used. The browser that holds it is then at step 1, or after the
/// claim at the sign-in.
#[tokio::test]
async fn a_ticket_that_expired_or_whose_code_expired_was_replaced_cancelled_or_used_is_no_ticket() {
    with_database(async |database| {
        let app = app_of(database, false);
        // The code expired an hour ago; its ticket would last 29 more minutes.
        let expired_code =
            owners_code(database, "K7QM-4XPA", "now() - interval '25 hours'", "now() - interval '1 hour'").await;
        let of_an_expired_code =
            owners_ticket(database, expired_code, "now() - interval '1 minute'", "now() + interval '29 minutes'").await;
        assert_state(&app, &claim_cookie(&of_an_expired_code), ROW_1).await;

        // The ticket itself expired a minute ago, while its code is open; a ticket of the same code
        // that the owner wrote to last is valid, so the owner's tickets are read.
        let code = new_code(&database.app).await;
        let (open, _) = open_code(&database.app).await;
        let expired =
            owners_ticket(database, open, "now() - interval '31 minutes'", "now() - interval '1 minute'").await;
        let lasting =
            owners_ticket(database, open, "now() - interval '1 minute'", "now() + interval '29 minutes'").await;
        assert_state(&app, &claim_cookie(&expired), ROW_1).await;
        assert_state(&app, &claim_cookie(&lasting), ROW_2).await;

        // Its code was replaced.
        let of_the_old_code = ticket_for(&database.app, &code).await;
        assert_state(&app, &claim_cookie(&of_the_old_code), ROW_2).await;
        let code = new_code(&database.app).await;
        assert_state(&app, &claim_cookie(&of_the_old_code), ROW_1).await;

        // Its code was cancelled after 30 wrong tries.
        let of_a_cancelled_code = ticket_for(&database.app, &code).await;
        assert_state(&app, &claim_cookie(&of_a_cancelled_code), ROW_2).await;
        let (open, _) = open_code(&database.app).await;
        query("UPDATE setup_code SET cancelled_because = 'too_many_wrong_tries' WHERE id = $1")
            .bind(open)
            .execute(&database.app)
            .await
            .unwrap();
        assert_state(&app, &claim_cookie(&of_a_cancelled_code), ROW_1).await;

        // Its code was used: the install is claimed, and the browser is at the sign-in.
        let code = new_code(&database.app).await;
        let of_the_used_code = ticket_for(&database.app, &code).await;
        assert_state(&app, &claim_cookie(&of_the_used_code), ROW_2).await;
        claim_as_step_d1_will(&database.app).await;
        assert_state(&app, &claim_cookie(&of_the_used_code), ROW_3).await;
    })
    .await;
}

/// A session ends after its 7 days, after 12 hours without use, and when it is deleted, as a
/// sign-out and a reset delete it. Its browser is then at the sign-in, and its use finds nothing.
#[tokio::test]
async fn a_session_past_its_7_days_idle_for_12_hours_or_deleted_is_no_sign_in() {
    with_database(async |database| {
        let app = app_of(database, false);
        new_code(&database.app).await;
        let account = claim_as_step_d1_will(&database.app).await;
        let live = session::start(&database.app, account).await.unwrap();
        assert_state(&app, &session_cookie(&live.token), ROW_4).await;

        // Used two minutes ago, and its 7 days ended a minute ago.
        let past_7_days = owners_session(
            database,
            account,
            "now() - interval '168 hours' - interval '1 minute'",
            "now() - interval '2 minutes'",
            "now() - interval '1 minute'",
        )
        .await;
        // Within its 7 days, and not used for 12 hours and a minute.
        let idle = owners_session(
            database,
            account,
            "now() - interval '13 hours'",
            "now() - interval '12 hours' - interval '1 minute'",
            "now() + interval '155 hours'",
        )
        .await;
        for ended in [&past_7_days, &idle] {
            assert_state(&app, &session_cookie(ended), ROW_3).await;
            assert_eq!(session::find_live(&database.app, ended).await.unwrap(), None);
            // No row of an ended session changes, so the trigger has nothing to refuse.
            assert_eq!(session::use_live(&database.app, ended).await.unwrap(), None);
        }

        query("DELETE FROM session WHERE id = $1").bind(live.session.id).execute(&database.app).await.unwrap();
        assert_state(&app, &session_cookie(&live.token), ROW_3).await;
        assert_eq!(session::use_live(&database.app, &live.token).await.unwrap(), None);
    })
    .await;
}

/// The two ends of a session, at the very edge of each. One transaction has one `now()`, so a
/// session can end exactly at it: at its 7 days, and at 12 hours since its last use. A microsecond
/// before, it is live. The lookup and the use agree with the trigger at both edges, and a use that
/// does not ask, which the trigger refuses, shows that the trigger draws the line there too.
#[tokio::test]
async fn a_session_ends_where_the_trigger_says_to_the_microsecond_and_a_use_never_meets_the_trigger() {
    with_database(async |database| {
        let (_, account) = person_with_account(&database.app).await;
        let mut owner = database.logged_in_as_owner().await;
        let mut held = owner.begin().await.unwrap();
        // Each row is the start, the last use and the end.
        let rows = [
            // Ends now: its 7 days.
            ("now() - interval '168 hours'", "now() - interval '1 hour'", "now()"),
            // Ends a microsecond from now.
            (
                "now() - interval '168 hours' + interval '1 microsecond'",
                "now() - interval '1 hour'",
                "now() + interval '1 microsecond'",
            ),
            // Ends now: 12 hours since its last use.
            ("now() - interval '13 hours'", "now() - interval '12 hours'", "now() + interval '155 hours'"),
            // Ends a microsecond from now.
            (
                "now() - interval '13 hours'",
                "now() - interval '12 hours' + interval '1 microsecond'",
                "now() + interval '155 hours'",
            ),
        ];
        let mut sessions = Vec::new();
        for (started, used, ends) in rows {
            sessions.push(write_session(&mut held, account, started, used, ends).await);
        }
        let live = [false, true, false, true];
        for ((id, token), live) in sessions.iter().zip(live) {
            let found = session::find_live(&mut *held, token).await.unwrap();
            assert_eq!(found.map(|session| session.id), live.then_some(*id), "found {id}");
            let used = session::use_live(&mut *held, token).await.unwrap();
            assert_eq!(used.map(|session| session.id), live.then_some(*id), "used {id}");
        }
        // A use that does not ask whether the session has ended is refused by the trigger, at both edges.
        for (id, _) in sessions.iter().zip(live).filter(|(_, live)| !live).map(|(session, _)| session) {
            held.execute("SAVEPOINT before_the_use").await.unwrap();
            let bare =
                query("UPDATE session SET last_used_at = now() WHERE id = $1").bind(id).execute(&mut *held).await;
            assert_breaks(bare, CHECK, "session_has_ended");
            held.execute("ROLLBACK TO SAVEPOINT before_the_use").await.unwrap();
        }
        held.rollback().await.unwrap();
        drop(owner.close().await);
    })
    .await;
}

#[tokio::test]
async fn reading_where_setup_stands_is_no_use_of_the_session_and_a_use_is() {
    with_database(async |database| {
        let app = app_of(database, false);
        new_code(&database.app).await;
        let account = claim_as_step_d1_will(&database.app).await;
        let started = session::start(&database.app, account).await.unwrap();
        let unused = async || -> bool {
            query_scalar("SELECT last_used_at = started_at FROM session WHERE id = $1")
                .bind(started.session.id)
                .fetch_one(&database.app)
                .await
                .unwrap()
        };
        for _ in 0..3 {
            assert_state(&app, &session_cookie(&started.token), ROW_4).await;
        }
        assert!(unused().await, "reading moved the session's last use");
        assert_eq!(session::find_live(&database.app, &started.token).await.unwrap(), Some(started.session));
        assert!(unused().await, "finding moved the session's last use");
        assert_eq!(session::use_live(&database.app, &started.token).await.unwrap(), Some(started.session));
        assert!(!unused().await, "a use moves the session's last use");
    })
    .await;
}

/// What steps D1 and D2 call: a session starts with its 7 days and its digest, its cookie carries
/// the token for those 7 days, and a session started in a transaction that rolls back leaves
/// nothing.
#[tokio::test]
async fn a_session_starts_with_its_7_days_its_digest_and_its_cookie() {
    with_database(async |database| {
        let (_, account) = person_with_account(&database.app).await;
        let started = session::start(&database.app, account).await.expect("a session starts");
        assert_eq!((started.session.account, started.seconds), (account, 604_800));
        let (digest, seven_days, unused): (Vec<u8>, bool, bool) = sqlx::query_as(
            "SELECT token_hash, expires_at - started_at = interval '168 hours', last_used_at = started_at
             FROM session WHERE id = $1 AND account_id = $2",
        )
        .bind(started.session.id)
        .bind(account)
        .fetch_one(&database.app)
        .await
        .unwrap();
        assert_eq!((digest, seven_days, unused), (started.token.digest().to_vec(), true, true));
        assert_eq!(session::find_live(&database.app, &started.token).await.unwrap(), Some(started.session));
        for (secure, name, tail) in
            [(false, "observatory-session", ""), (true, "__Host-observatory-session", "; Secure")]
        {
            assert_eq!(
                SessionCookie::new(secure).set(&started.token, started.seconds),
                HeaderValue::from_str(&format!(
                    "{name}={}; Max-Age=604800; Path=/; HttpOnly; SameSite=Strict{tail}",
                    started.token.cookie_value()
                ))
                .unwrap()
            );
        }

        // A second session of the account has a token and an id of its own, and both are live.
        let second = session::start(&database.app, account).await.unwrap();
        assert_ne!(second.session.id, started.session.id);
        assert_ne!(second.token.digest(), started.token.digest());
        assert_eq!(session::find_live(&database.app, &started.token).await.unwrap(), Some(started.session));

        // No session for an account that does not exist.
        let refused = session::start(&database.app, Uuid::from_u128(1)).await.expect_err("no such account");
        let code = match &refused {
            DbError::Statement { source, .. } => source.as_database_error().and_then(sqlx::error::DatabaseError::code),
            _ => None,
        };
        assert_eq!(code.as_deref(), Some(FOREIGN_KEY), "{refused}");

        // Started in the claim's transaction, which then fails: nothing is left.
        let mut transaction = database.app.begin().await.unwrap();
        let rolled_back = session::start(&mut *transaction, account).await.unwrap();
        assert!(session::find_live(&mut *transaction, &rolled_back.token).await.unwrap().is_some());
        transaction.rollback().await.unwrap();
        assert_eq!(session::find_live(&database.app, &rolled_back.token).await.unwrap(), None);
        let count: i64 = query_scalar("SELECT count(*) FROM session").fetch_one(&database.app).await.unwrap();
        assert_eq!(count, 2);
    })
    .await;
}

#[tokio::test]
async fn a_malformed_or_foreign_cookie_is_neither_a_ticket_nor_a_session() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let ticket = ticket_for(&database.app, &code).await;
        let foreign_ticket = TicketToken::make().unwrap().cookie_value();
        let long = format!("{}A", ticket.cookie_value());
        for cookies in [
            "observatory-claim=nope".to_owned(),
            "observatory-claim=".to_owned(),
            "observatory-claim".to_owned(),
            format!("observatory-claim={foreign_ticket}"),
            format!("observatory-claim={long}"),
            format!("observatory-claim=\"{}\"", ticket.cookie_value()),
            // The ticket's token under another name: the session's, or the claim's on https.
            format!("observatory-session={}", ticket.cookie_value()),
            format!("__Host-observatory-claim={}", ticket.cookie_value()),
            format!("Observatory-Claim={}", ticket.cookie_value()),
        ] {
            assert_state(&app, &cookies, ROW_1).await;
        }
        assert_state(&app, &format!("observatory-claim=nope; {}", claim_cookie(&ticket)), ROW_2).await;

        let (person, account) = person_with_account(&database.app).await;
        use_the_open_code(&database.app, person).await;
        for step in Step::ALL {
            mark_done(&database.app, step, person).await;
        }
        let started = session::start(&database.app, account).await.unwrap();
        let foreign_session = SessionToken::make().unwrap().cookie_value();
        for cookies in [
            "observatory-session=nope".to_owned(),
            "observatory-session=".to_owned(),
            format!("observatory-session={foreign_session}"),
            // The session's token under the claim's name, and a ticket's under the session's.
            format!("observatory-claim={}", started.token.cookie_value()),
            format!("observatory-session={}", ticket.cookie_value()),
            format!("__Host-observatory-session={}", started.token.cookie_value()),
        ] {
            assert_state(&app, &cookies, ROW_3).await;
        }
        assert_state(&app, &format!("observatory-session=nope; {}", session_cookie(&started.token)), ROW_4).await;
    })
    .await;
}

/// On https only the cookies with the prefix `__Host-` count: a page of the same name on http
/// could have set the others.
#[tokio::test]
async fn on_https_only_the_cookies_with_the_host_prefix_count() {
    with_database(async |database| {
        let https = app_of(database, true);
        let host = "observatory.example.com";
        let code = new_code(&database.app).await;
        let ticket = ticket_for(&database.app, &code).await;
        assert_state_at(&https, host, &claim_cookie(&ticket), ROW_1).await;
        assert_state_at(&https, host, &format!("__Host-observatory-claim={}", ticket.cookie_value()), ROW_2).await;

        let account = claim_as_step_d1_will(&database.app).await;
        let started = session::start(&database.app, account).await.unwrap();
        assert_state_at(&https, host, &session_cookie(&started.token), ROW_3).await;
        let secure = format!("__Host-observatory-session={}", started.token.cookie_value());
        assert_state_at(&https, host, &secure, ROW_4).await;
    })
    .await;
}

/// A browser may hold both cookies: the ticket's from step 1, and the session's from the claim.
/// Before the claim only the ticket is read, and after it only the session.
#[tokio::test]
async fn with_both_cookies_the_claim_decides_which_one_is_read() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let ticket = ticket_for(&database.app, &code).await;
        let foreign_session = format!("observatory-session={}", SessionToken::make().unwrap().cookie_value());
        assert_state(&app, &format!("{foreign_session}; {}", claim_cookie(&ticket)), ROW_2).await;

        let account = claim_as_step_d1_will(&database.app).await;
        let started = session::start(&database.app, account).await.unwrap();
        let both = format!("{}; {}", claim_cookie(&ticket), session_cookie(&started.token));
        assert_state(&app, &both, ROW_4).await;
        assert_state(&app, &format!("{}; {foreign_session}", claim_cookie(&ticket)), ROW_3).await;
    })
    .await;
}

/// Q's decision of 2026-11-29: the company's name goes to a browser that is signed in, and to no
/// other. Here the organisation exists before the code is used, so the install counts as claimed
/// while the ticket is still valid by itself; even then the ticket gives no name.
#[tokio::test]
async fn neither_a_visitor_nor_a_browser_with_only_a_claim_ticket_gets_the_company_s_name() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let ticket = ticket_for(&database.app, &code).await;
        let organisation = organisation(&database.app).await;
        assert!(ticket::find_valid(&database.app, &ticket).await.unwrap().is_some(), "the ticket is still valid");
        for cookies in [String::new(), claim_cookie(&ticket)] {
            let answer = assert_state(&app, &cookies, ROW_3).await;
            assert!(!answer.body.contains("Northwind"), "{}", answer.body);
        }

        // The claim ends; the old ticket, and a session that has ended, still give no name.
        let person = person(&database.app, organisation, "ada@example.com").await;
        let account = account(&database.app, person, true).await;
        use_the_open_code(&database.app, person).await;
        for step in Step::ALL {
            mark_done(&database.app, step, person).await;
        }
        let ended = owners_session(
            database,
            account,
            "now() - interval '13 hours'",
            "now() - interval '13 hours'",
            "now() + interval '155 hours'",
        )
        .await;
        for cookies in [String::new(), claim_cookie(&ticket), session_cookie(&ended)] {
            let answer = assert_state(&app, &cookies, ROW_3).await;
            assert!(!answer.body.contains("Northwind"), "{}", answer.body);
        }
        let started = session::start(&database.app, account).await.unwrap();
        assert_state(&app, &session_cookie(&started.token), ROW_4).await;
    })
    .await;
}

#[tokio::test]
async fn a_request_for_the_setup_state_must_name_the_public_address() {
    with_database(async |database| {
        let http = app_of(database, false);
        let https = app_of(database, true);
        for host in ["evil.example", "localhost:8080", "127.0.0.1", ""] {
            call(&http, asking_at(host, "")).await.assert_error(ApiError::WrongHost);
        }
        call(&https, asking_at("localhost", "")).await.assert_error(ApiError::WrongHost);
        let mut without_host = get(PATH);
        without_host.headers_mut().remove(HOST);
        call(&http, without_host).await.assert_error(ApiError::WrongHost);
        // Reading changes nothing, so another site's page may ask; its cookies do not go with it,
        // because they are `SameSite=Strict`.
        assert_state(&http, "", ROW_1).await;
        let from_elsewhere = with_header(asking_at("localhost", ""), ORIGIN, "https://evil.example");
        let answer = call(&http, from_elsewhere).await;
        assert_eq!((answer.status, answer.body.as_str()), (StatusCode::OK, ROW_1));
    })
    .await;
}

/// sqlx logs the text of each statement. Neither the log nor the audit log holds a session's
/// token, its digest, or a claim ticket's.
#[tokio::test]
async fn neither_the_log_nor_the_audit_log_holds_a_session_token() {
    with_database(async |database| {
        let app = app_of(database, false);
        let lines = keep_the_lines_of_this_thread();
        let code = new_code(&database.app).await;
        let ticket = ticket_for(&database.app, &code).await;
        assert_state(&app, &claim_cookie(&ticket), ROW_2).await;
        let account = claim_as_step_d1_will(&database.app).await;
        let started = session::start(&database.app, account).await.unwrap();
        assert_state(&app, &format!("{}; {}", claim_cookie(&ticket), session_cookie(&started.token)), ROW_4).await;
        session::use_live(&database.app, &started.token).await.unwrap();
        session::find_live(&database.app, &started.token).await.unwrap();
        session::end(&database.app, &started.token).await.unwrap();
        let text = lines.text();
        // The capture sees the statements of the session: its start, the route's one statement,
        // its use, its lookup and its end.
        for statement in [
            "INSERT INTO session",
            "EXISTS (SELECT FROM session WHERE token_hash = $2",
            "UPDATE session SET last_used_at",
            "SELECT id, account_id FROM session",
            "DELETE FROM session WHERE token_hash",
        ] {
            assert!(text.contains(statement), "{statement}: {text}");
        }
        let secrets =
            [started.token.cookie_value(), hex(&started.token.digest()), ticket.cookie_value(), hex(&ticket.digest())];
        let events: Vec<String> =
            query_scalar("SELECT to_jsonb(e)::text FROM audit_event e").fetch_all(&database.app).await.unwrap();
        for secret in &secrets {
            assert!(!text.contains(secret.as_str()), "the log holds {secret}");
            assert!(events.iter().all(|event| !event.contains(secret.as_str())), "the audit log holds {secret}");
        }
        assert_eq!(format!("{started:?}").matches("hidden").count(), 1, "{started:?}");
    })
    .await;
}

/// A browser sends every cookie of the host in one header, also those that other sites under the
/// same registered domain set, or other servers on `localhost`. A byte that is not ASCII in one of
/// them, in UTF-8 or in Latin-1, before or after the server's own, hides neither the claim ticket
/// nor the session.
#[tokio::test]
async fn a_byte_that_is_not_ascii_in_another_cookie_hides_neither_the_ticket_nor_the_session() {
    with_database(async |database| {
        let app = app_of(database, false);
        let around = |cookie: &str| -> Vec<Vec<u8>> {
            let cookie = cookie.as_bytes();
            vec![
                [&b"pref=caf\xc3\xa9; "[..], cookie].concat(),
                [cookie, &b"; pref=caf\xc3\xa9"[..]].concat(),
                [&b"pref=caf\xe9; "[..], cookie].concat(),
                [cookie, &b"; pref=caf\xe9"[..]].concat(),
            ]
        };
        let code = new_code(&database.app).await;
        let ticket = ticket_for(&database.app, &code).await;
        for cookies in around(&claim_cookie(&ticket)) {
            assert_state_with_bytes(&app, "localhost", &cookies, ROW_2).await;
        }
        let account = claim_as_step_d1_will(&database.app).await;
        let started = session::start(&database.app, account).await.unwrap();
        for cookies in around(&session_cookie(&started.token)) {
            assert_state_with_bytes(&app, "localhost", &cookies, ROW_4).await;
        }
    })
    .await;
}

/// A claim that commits while the state is read is in the answer wholly or not at all. The claim
/// here holds the table of claim tickets locked, as the review did, so the read must wait for it
/// in the middle. A read in several statements then saw "not claimed" before the claim and "no
/// valid ticket" after it: row 1, an answer that was never true, while `GET /api/v1/status` said
/// "claimed". One statement reads one moment: row 2 or row 3.
#[tokio::test]
async fn a_claim_that_commits_while_the_state_is_read_is_in_the_answer_wholly_or_not_at_all() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let ticket = ticket_for(&database.app, &code).await;
        let mut superuser = database.as_superuser().await;
        let mut claiming = superuser.begin().await.unwrap();
        claiming.execute("LOCK TABLE claim_ticket IN ACCESS EXCLUSIVE MODE").await.unwrap();
        // The claim as step D1 will write it, in the transaction that holds the lock.
        let organisation: Uuid =
            query_scalar("INSERT INTO organisation (name) VALUES ('Northwind Freight') RETURNING id")
                .fetch_one(&mut *claiming)
                .await
                .unwrap();
        let person: Uuid = query_scalar(
            "INSERT INTO person (organisation_id, name, email) VALUES ($1, 'Ada Byron', 'ada@example.com') RETURNING id",
        )
        .bind(organisation)
        .fetch_one(&mut *claiming)
        .await
        .unwrap();
        query("INSERT INTO account (person_id, emergency) VALUES ($1, true)")
            .bind(person)
            .execute(&mut *claiming)
            .await
            .unwrap();
        query("UPDATE setup_code SET used_by = $1 WHERE used_at IS NULL AND cancelled_at IS NULL")
            .bind(person)
            .execute(&mut *claiming)
            .await
            .unwrap();
        let asking = {
            let (app, cookie) = (app.clone(), claim_cookie(&ticket));
            tokio::spawn(async move { call(&app, asking_at("localhost", &cookie)).await })
        };
        database.until_a_session_waits_for_a_lock().await;
        claiming.commit().await.unwrap();
        let answer = asking.await.unwrap();
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        assert!(answer.body == ROW_2 || answer.body == ROW_3, "an answer that was never true: {}", answer.body);
        // Asked again, it says what `GET /api/v1/status` says.
        assert_state(&app, &claim_cookie(&ticket), ROW_3).await;
        assert_eq!(call(&app, get("/api/v1/status")).await.body, r#"{"claimed":true}"#);
    })
    .await;
}

/// A use in a transaction that began before another use, and that is saved after it, keeps the
/// later time: the last use never moves back (migration 5). Before migration 5 the trigger wrote
/// the earlier transaction's `now()`, and the session could end too early.
#[tokio::test]
async fn a_use_never_moves_the_last_use_back() {
    with_database(async |database| {
        let (_, account) = person_with_account(&database.app).await;
        let started = session::start(&database.app, account).await.unwrap();
        let last_use = async || -> String {
            query_scalar("SELECT last_used_at::text FROM session WHERE id = $1")
                .bind(started.session.id)
                .fetch_one(&database.app)
                .await
                .unwrap()
        };
        let mut connection = database.app.acquire().await.unwrap();
        let mut earlier = connection.begin().await.unwrap();
        let began: String = query_scalar("SELECT now()::text").fetch_one(&mut *earlier).await.unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(session::use_live(&database.app, &started.token).await.unwrap().is_some());
        let later = last_use().await;
        let in_order: bool = query_scalar("SELECT $1::timestamptz < $2::timestamptz")
            .bind(&began)
            .bind(&later)
            .fetch_one(&database.app)
            .await
            .unwrap();
        assert!(in_order, "the earlier transaction began at {began}, the later use was at {later}");
        assert!(session::use_live(&mut *earlier, &started.token).await.unwrap().is_some());
        earlier.commit().await.unwrap();
        assert_eq!(last_use().await, later, "the use of the transaction that began at {began} moved the last use back");
    })
    .await;
}

/// A use holds the session's row until its transaction ends, and a second use of the same session
/// waits for it. So a route calls `use_live` on the pool, where each use is a transaction of its
/// own, and not inside a longer transaction of the request.
#[tokio::test]
async fn a_use_holds_the_session_s_row_until_its_transaction_ends() {
    with_database(async |database| {
        let (_, account) = person_with_account(&database.app).await;
        let started = session::start(&database.app, account).await.unwrap();
        let mut first = database.app.begin().await.unwrap();
        assert!(session::use_live(&mut *first, &started.token).await.unwrap().is_some());
        let second = {
            let (pool, token) = (database.app.clone(), started.token.clone());
            tokio::spawn(async move { session::use_live(&pool, &token).await })
        };
        database.until_a_session_waits_for_a_lock().await;
        assert!(!second.is_finished(), "the second use waits for the first's transaction");
        first.commit().await.unwrap();
        assert_eq!(second.await.unwrap().unwrap(), Some(started.session));
        // On the pool, one use after another, none waits.
        for _ in 0..3 {
            assert_eq!(session::use_live(&database.app, &started.token).await.unwrap(), Some(started.session));
        }
    })
    .await;
}

/// What steps D2 and D4 will call: a sign-out ends its own session and no other, and a reset ends
/// every session of the account, those that had ended too, and no other account's.
#[tokio::test]
async fn a_sign_out_ends_one_session_and_a_reset_every_session_of_the_account() {
    with_database(async |database| {
        let app = app_of(database, false);
        new_code(&database.app).await;
        let account = claim_as_step_d1_will(&database.app).await;
        let signing_out = session::start(&database.app, account).await.unwrap();
        let other = session::start(&database.app, account).await.unwrap();
        let idle = "now() - interval '13 hours'";
        let ended_already = owners_session(database, account, idle, idle, "now() + interval '155 hours'").await;

        assert_eq!(session::end(&database.app, &signing_out.token).await.unwrap(), Some(signing_out.session));
        assert_state(&app, &session_cookie(&signing_out.token), ROW_3).await;
        assert_state(&app, &session_cookie(&other.token), ROW_4).await;
        // A second sign-out, and one with a token that has no session, end nothing.
        assert_eq!(session::end(&database.app, &signing_out.token).await.unwrap(), None);
        assert_eq!(session::end(&database.app, &SessionToken::make().unwrap()).await.unwrap(), None);
        // A session that had ended is removed too, as a sign-out of it would.
        assert!(session::find_live(&database.app, &ended_already).await.unwrap().is_none());

        let organisation: Uuid = query_scalar("SELECT id FROM organisation").fetch_one(&database.app).await.unwrap();
        let grace = person(&database.app, organisation, "grace@example.com").await;
        let graces_account = crate::support::account(&database.app, grace, false).await;
        let someone_else = session::start(&database.app, graces_account).await.unwrap();
        assert_eq!(session::end_all_of(&database.app, account).await.unwrap(), 2);
        assert_state(&app, &session_cookie(&other.token), ROW_3).await;
        assert!(session::find_live(&database.app, &someone_else.token).await.unwrap().is_some());
        assert_eq!(session::end_all_of(&database.app, account).await.unwrap(), 0);
        let left: i64 = query_scalar("SELECT count(*) FROM session").fetch_one(&database.app).await.unwrap();
        assert_eq!(left, 1);
    })
    .await;
}
