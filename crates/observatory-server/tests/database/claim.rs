//! Steps C1 and C2 with a database: the setup code and its limits, the claim ticket, and the
//! routes `GET /api/v1/status`, `POST /api/v1/setup/claim` and `GET /readyz`, called in memory.
//! Together with `program.rs` this is check 2.2 of the plan, as far as step C goes: a used or
//! expired code is refused, and so is a second claim.
//!
//! Every statement runs as the application role, through its pool, unless the test is about what
//! only the owner or a superuser can set up, such as a code that expired an hour ago.

use std::collections::BTreeSet;
use std::net::TcpListener;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, HOST, ORIGIN, SET_COOKIE};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, Request, StatusCode};
use observatory_server::audit::{self, Action, Caller, Name, Origin, Recorded, Target, TargetKind, Value};
use observatory_server::db::{self, Login, Role, Server};
use observatory_server::error::{ApiError, RULES};
use observatory_server::http::{AppState, Readiness, router};
use observatory_server::settings::PublicAddress;
use observatory_server::setup::code::SetupCode;
use observatory_server::setup::ticket::{self, ClaimCookie, Token};
use observatory_server::setup::{self, Checks, Refusal, ReplaceError, TryError};
use sqlx::postgres::PgPool;
use sqlx::types::Uuid;
use sqlx::{AssertSqlSafe, Connection, Executor, query, query_scalar};
use tower::ServiceExt;

use crate::support::{
    Lines, TestDatabase, hex, keep_the_lines_of_this_thread, person_with_account, with_database,
    with_database_without_migrations,
};

/// The fact of a wrong try's event: the code's wrong tries with this one.
const WRONG_TRIES: Name = Name::new("wrong_tries");
/// The fact of a wrong try's event: whether it cancelled the code.
const CANCELLED: Name = Name::new("cancelled");

/// The id of the `n`th request of a test that calls `setup::try_code` itself.
const fn request(n: u128) -> Uuid {
    Uuid::from_u128(0x5e55_0000_0000_4000_8000_0000_0000_0000 | n)
}

/// One answer of the router. `resume.rs` shares it, with the helpers below that say so.
pub(crate) struct Answer {
    pub(crate) status: StatusCode,
    pub(crate) headers: HeaderMap,
    pub(crate) body: String,
}

impl Answer {
    /// The one value of a header, or the empty text.
    pub(crate) fn header(&self, name: &str) -> &str {
        self.headers.get(name).and_then(|value| value.to_str().ok()).unwrap_or_default()
    }

    /// The request's id, from its header.
    fn request_id(&self) -> Uuid {
        Uuid::try_parse(self.header("x-request-id")).expect("every answer has its request id")
    }

    /// Asserts that this is the error answer of `error`.
    pub(crate) fn assert_error(&self, error: ApiError) {
        assert_eq!(self.status, error.status(), "{}", self.body);
        let id = self.header("x-request-id");
        assert_eq!(self.body, format!(r#"{{"error":{{"code":"{}","request_id":"{id}"}}}}"#, error.code()));
        assert_eq!(self.header("cache-control"), "no-store");
        assert_eq!(self.header("set-cookie"), "", "an error gives no ticket");
    }

    /// The token of the ticket that the answer's cookie carries, by the cookie of `cookie`.
    pub(crate) fn ticket(&self, cookie: ClaimCookie) -> Token {
        let set = self.header("set-cookie");
        let value = set
            .strip_prefix(cookie.name())
            .and_then(|rest| rest.strip_prefix('='))
            .and_then(|rest| rest.split(';').next())
            .expect("the answer sets the cookie of the ticket");
        Token::from_cookie_value(value).expect("the cookie holds a token")
    }
}

/// Sends `request` to `app`.
pub(crate) async fn call(app: &Router, request: Request<Body>) -> Answer {
    let response = app.clone().oneshot(request).await.expect("the router cannot fail");
    let (head, body) = response.into_parts();
    let body = axum::body::to_bytes(body, 64 * 1024).await.expect("the body is short");
    Answer { status: head.status, headers: head.headers, body: String::from_utf8(body.to_vec()).expect("UTF-8") }
}

/// `POST /api/v1/setup/claim` with the typed code `typed`.
///
/// Like every request that these helpers make, it is sent to the host `localhost`, the host of the
/// address of [`app_of`] on http, as a browser sends it there.
pub(crate) fn claim(typed: &str) -> Request<Body> {
    Request::builder()
        .method(Method::POST)
        .uri("/api/v1/setup/claim")
        .header(HOST, "localhost")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::json!({ "code": typed }).to_string()))
        .expect("the request is valid")
}

/// A `GET` request.
pub(crate) fn get(path: &str) -> Request<Body> {
    Request::builder().uri(path).header(HOST, "localhost").body(Body::empty()).expect("the request is valid")
}

/// `request` with the header `name` set to `value`, in place of any it had.
pub(crate) fn with_header(mut request: Request<Body>, name: HeaderName, value: &'static str) -> Request<Body> {
    request.headers_mut().insert(name, HeaderValue::from_static(value));
    request
}

/// `request` without the header `name`.
fn without_header(mut request: Request<Body>, name: &HeaderName) -> Request<Body> {
    request.headers_mut().remove(name);
    request
}

/// The public address `text`.
fn address(text: &str) -> PublicAddress {
    PublicAddress::parse(text).expect("the address follows the rules")
}

/// The router of a server with the test's database, at `http://localhost` unless `secure`, and
/// then at `https://observatory.example.com`.
pub(crate) fn app_of(database: &TestDatabase, secure: bool) -> Router {
    let at = if secure { "https://observatory.example.com" } else { "http://localhost" };
    router(AppState::new(Readiness::new(), database.app.clone(), address(at)).expect("the address has a relying party"))
}

/// Waits until `done` says so, for at most 10 seconds.
async fn eventually(done: impl AsyncFn() -> bool) {
    let mut happened = false;
    for _ in 0..500 {
        if done().await {
            happened = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(happened, "it did not happen within 10 seconds");
}

/// A code of the right form that is not `code`: its last symbol changed.
fn another_code(code: &SetupCode) -> String {
    let mut shown = code.reveal();
    let last = if shown.ends_with('0') { "1" } else { "0" };
    shown.pop();
    shown.push_str(last);
    shown
}

/// Makes a code as `admin setup-code` does.
pub(crate) async fn new_code(app: &PgPool) -> SetupCode {
    setup::replace_code(app).await.expect("a code is made")
}

/// The id and the wrong tries of the open code.
pub(crate) async fn open_code(app: &PgPool) -> (Uuid, i32) {
    sqlx::query_as("SELECT id, wrong_tries FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL")
        .fetch_one(app)
        .await
        .expect("a code is open")
}

/// The events of `action`, in order.
async fn events_of(app: &PgPool, action: Action) -> Vec<Recorded> {
    audit::read_after(app, None, 1000)
        .await
        .expect("the events are read")
        .into_iter()
        .map(|read| read.expect("every event is readable"))
        .filter(|recorded| recorded.event.action() == action)
        .collect()
}

/// The fact `name` of an event.
fn fact(recorded: &Recorded, name: &Name) -> Option<Value> {
    recorded.event.details().facts().get(name).cloned()
}

/// The counts of wrong tries that these events of wrong tries hold.
fn counts(events: &[Recorded]) -> BTreeSet<i64> {
    events
        .iter()
        .filter_map(|recorded| match fact(recorded, &WRONG_TRIES) {
            Some(Value::Number(count)) => Some(count),
            _ => None,
        })
        .collect()
}

/// Claims the install with the code `code`, as step D1 will: the organisation, the person and
/// the emergency account, and the code used by the person.
async fn claim_as_step_d1_will(app: &PgPool, code: Uuid) {
    let (person, _) = person_with_account(app).await;
    query("UPDATE setup_code SET used_by = $2 WHERE id = $1")
        .bind(code)
        .bind(person)
        .execute(app)
        .await
        .expect("the claim marks the code used");
}

/// Writes, as the owner, an open setup code for the text `typed` that the database's clock made
/// at `made` and that expires at `expires`, both SQL, and gives back its id.
pub(crate) async fn owners_code(database: &TestDatabase, typed: &str, made: &str, expires: &str) -> Uuid {
    let hash = SetupCode::read(typed).expect("the text is a code").hash().expect("the code is hashed");
    let mut owner = database.logged_in_as_owner().await;
    query_scalar(AssertSqlSafe(format!(
        "INSERT INTO setup_code (code_hash, made_at, expires_at) VALUES ($1, {made}, {expires}) RETURNING id"
    )))
    .bind(hash)
    .fetch_one(&mut owner)
    .await
    .expect("the owner writes the code")
}

/// The log lines that were kept, each as JSON.
fn json_lines(lines: &Lines) -> Vec<serde_json::Value> {
    lines.text().lines().map(|line| serde_json::from_str(line).expect("each log line is JSON")).collect()
}

/// The `reason` of each line that says the server is not ready.
fn reasons_not_ready(lines: &Lines) -> Vec<String> {
    json_lines(lines)
        .iter()
        .filter(|line| line.pointer("/message").and_then(serde_json::Value::as_str) == Some("the server is not ready"))
        .filter_map(|line| line.pointer("/reason").and_then(serde_json::Value::as_str).map(str::to_owned))
        .collect()
}

#[tokio::test]
async fn a_right_code_gives_a_ticket_in_a_cookie_and_leaves_the_code_open() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let (id, _) = open_code(&database.app).await;
        let answer = call(&app, claim(&code.reveal())).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        assert_eq!(answer.body, r#"{"ticket_expires_in_seconds":1800}"#);
        assert_eq!(answer.header("content-type"), "application/json");
        assert_eq!(answer.header(CACHE_CONTROL.as_str()), "no-store");
        let token = answer.ticket(ClaimCookie::new(false));
        assert_eq!(
            answer.header(SET_COOKIE.as_str()),
            format!("observatory-claim={}; Max-Age=1800; Path=/; HttpOnly; SameSite=Strict", token.cookie_value())
        );

        // The database holds the token's digest, for this code, and the ticket is valid.
        let found = ticket::find_valid(&database.app, &token).await.unwrap().expect("the ticket is valid");
        assert_eq!(found.setup_code, id);
        let stored: Vec<u8> = query_scalar("SELECT token_hash FROM claim_ticket WHERE id = $1")
            .bind(found.id)
            .fetch_one(&database.app)
            .await
            .unwrap();
        assert_eq!(stored, token.digest());
        // The code is not used up, and the right code is no wrong try.
        assert_eq!(open_code(&database.app).await, (id, 0));
        assert_eq!(events_of(&database.app, Action::SetupCodeWrongTry).await, Vec::<Recorded>::new());
        // One event, of a visitor through the API, with the answer's request id.
        let issued = events_of(&database.app, Action::ClaimTicketIssued).await;
        assert_eq!(issued.len(), 1);
        let event = &issued.first().unwrap().event;
        assert_eq!(event.origin(), Origin::Api { request_id: answer.request_id(), caller: Caller::Visitor });
        assert_eq!(event.target(), Some(Target::new(TargetKind::ClaimTicket, found.id)));
        assert_eq!(fact(issued.first().unwrap(), &Name::new("setup_code")), Some(Value::Id(id)));
        assert!(!event.is_flagged());
    })
    .await;
}

#[tokio::test]
async fn on_an_https_address_the_cookie_has_the_host_prefix_and_is_secure() {
    with_database(async |database| {
        let code = new_code(&database.app).await;
        let request = with_header(claim(&code.reveal()), HOST, "observatory.example.com");
        let answer = call(&app_of(database, true), request).await;
        let token = answer.ticket(ClaimCookie::new(true));
        assert_eq!(
            answer.header("set-cookie"),
            format!(
                "__Host-observatory-claim={}; Max-Age=1800; Path=/; HttpOnly; SameSite=Strict; Secure",
                token.cookie_value()
            )
        );
    })
    .await;
}

#[tokio::test]
async fn the_code_may_be_typed_in_small_letters_without_its_hyphen_and_with_look_alikes() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let shown = code.reveal();
        let look_alikes = shown.replace('0', "O").replace('1', "l");
        for typed in
            [shown.to_lowercase(), shown.replace('-', ""), format!(" {} ", shown.replace('-', " ")), look_alikes]
        {
            let answer = call(&app, claim(&typed)).await;
            assert_eq!(answer.status, StatusCode::OK, "{typed}: {}", answer.body);
        }
        assert_eq!(open_code(&database.app).await.1, 0);
    })
    .await;
}

#[tokio::test]
async fn a_second_right_code_gives_a_ticket_of_its_own_and_the_first_stays_valid() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let first = call(&app, claim(&code.reveal())).await.ticket(ClaimCookie::new(false));
        let second = call(&app, claim(&code.reveal())).await.ticket(ClaimCookie::new(false));
        assert_ne!(first.digest(), second.digest());
        for token in [&first, &second] {
            assert!(ticket::find_valid(&database.app, token).await.unwrap().is_some());
        }
        assert_eq!(events_of(&database.app, Action::ClaimTicketIssued).await.len(), 2);
    })
    .await;
}

#[tokio::test]
async fn a_wrong_code_is_refused_counted_and_recorded_with_the_request_id() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let (id, _) = open_code(&database.app).await;
        let answer = call(&app, claim(&another_code(&code))).await;
        answer.assert_error(ApiError::SetupCodeWrong);
        assert_eq!(open_code(&database.app).await, (id, 1));
        let wrong = events_of(&database.app, Action::SetupCodeWrongTry).await;
        assert_eq!(wrong.len(), 1);
        let recorded = wrong.first().unwrap();
        assert_eq!(recorded.event.origin(), Origin::Api { request_id: answer.request_id(), caller: Caller::Visitor });
        assert_eq!(recorded.event.target(), Some(Target::new(TargetKind::SetupCode, id)));
        assert_eq!(fact(recorded, &WRONG_TRIES), Some(Value::Number(1)));
        assert_eq!(fact(recorded, &CANCELLED), Some(Value::Flag(false)));
        assert_eq!(
            query_scalar::<_, i64>("SELECT count(*) FROM claim_ticket").fetch_one(&database.app).await.unwrap(),
            0
        );
    })
    .await;
}

#[tokio::test]
async fn text_that_has_not_the_form_of_a_code_is_refused_unchecked_and_is_no_wrong_try() {
    with_database(async |database| {
        let app = app_of(database, false);
        new_code(&database.app).await;
        for typed in ["", "K7QM-4XP", "K7QM-4XPAA", "K7QM-4XPU", "K7QM_4XPA", &"K".repeat(200)] {
            call(&app, claim(typed)).await.assert_error(ApiError::SetupCodeMalformed);
        }
        assert_eq!(open_code(&database.app).await.1, 0);
        assert_eq!(events_of(&database.app, Action::SetupCodeWrongTry).await, Vec::<Recorded>::new());
    })
    .await;
}

#[tokio::test]
async fn without_an_open_code_any_code_is_expired_and_no_wrong_try() {
    with_database(async |database| {
        let app = app_of(database, false);
        // No code was ever made.
        call(&app, claim("K7QM-4XPA")).await.assert_error(ApiError::SetupCodeExpired);
        assert_eq!(events_of(&database.app, Action::SetupCodeWrongTry).await, Vec::<Recorded>::new());
    })
    .await;
}

#[tokio::test]
async fn an_expired_code_is_refused_whether_it_is_right_or_wrong_and_is_no_wrong_try() {
    with_database(async |database| {
        let app = app_of(database, false);
        let id = owners_code(database, "K7QM-4XPA", "now() - interval '25 hours'", "now() - interval '1 hour'").await;
        for typed in ["K7QM-4XPA", "K7QM-4XPB"] {
            call(&app, claim(typed)).await.assert_error(ApiError::SetupCodeExpired);
        }
        assert_eq!(open_code(&database.app).await, (id, 0));
        assert_eq!(events_of(&database.app, Action::SetupCodeWrongTry).await, Vec::<Recorded>::new());
        // A code that expires in a minute still works.
        let mut owner = database.logged_in_as_owner().await;
        owner.execute("UPDATE setup_code SET cancelled_because = 'replaced', cancelled_at = now()").await.unwrap();
        owners_code(database, "K7QM-4XPA", "now() - interval '1439 minutes'", "now() + interval '1 minute'").await;
        assert_eq!(call(&app, claim("K7QM-4XPA")).await.status, StatusCode::OK);
    })
    .await;
}

/// The server checks a try against the open code alone, so a code that was replaced is a wrong
/// code, and a wrong try, while the code that replaced it is open.
#[tokio::test]
async fn a_replaced_code_is_a_wrong_code_and_the_new_one_works() {
    with_database(async |database| {
        let app = app_of(database, false);
        let old = new_code(&database.app).await;
        let new = new_code(&database.app).await;
        call(&app, claim(&old.reveal())).await.assert_error(ApiError::SetupCodeWrong);
        assert_eq!(open_code(&database.app).await.1, 1);
        assert_eq!(call(&app, claim(&new.reveal())).await.status, StatusCode::OK);
    })
    .await;
}

#[tokio::test]
async fn the_30th_wrong_try_cancels_the_code_and_then_even_the_right_code_is_expired() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let (id, _) = open_code(&database.app).await;
        // 29 wrong tries in the past, raised by hand, one at a time, as the trigger allows. The test
        // below makes them through the API.
        for _ in 0..29 {
            query("UPDATE setup_code SET wrong_tries = wrong_tries + 1 WHERE id = $1")
                .bind(id)
                .execute(&database.app)
                .await
                .unwrap();
        }
        call(&app, claim(&another_code(&code))).await.assert_error(ApiError::SetupCodeWrong);
        let (tries, reason): (i32, Option<String>) =
            sqlx::query_as("SELECT wrong_tries, cancelled_because FROM setup_code WHERE id = $1")
                .bind(id)
                .fetch_one(&database.app)
                .await
                .unwrap();
        assert_eq!((tries, reason.as_deref()), (30, Some("too_many_wrong_tries")));
        let wrong = events_of(&database.app, Action::SetupCodeWrongTry).await;
        assert_eq!(fact(wrong.last().unwrap(), &WRONG_TRIES), Some(Value::Number(30)));
        assert_eq!(fact(wrong.last().unwrap(), &CANCELLED), Some(Value::Flag(true)));
        assert!(wrong.last().unwrap().event.is_flagged(), "the try that cancels the code is flagged");
        call(&app, claim(&code.reveal())).await.assert_error(ApiError::SetupCodeExpired);
    })
    .await;
}

/// There is no limit of wrong tries in a period: 29 wrong tries in a row, each checked and counted,
/// and the right code still gets a ticket. Only the 30th wrong try cancels the code, and its event
/// alone is flagged.
#[tokio::test]
async fn twenty_nine_wrong_tries_in_a_row_leave_the_right_code_working_and_the_30th_cancels_it() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        for _ in 0..29 {
            call(&app, claim(&another_code(&code))).await.assert_error(ApiError::SetupCodeWrong);
        }
        assert_eq!(open_code(&database.app).await.1, 29);
        let wrong = events_of(&database.app, Action::SetupCodeWrongTry).await;
        assert_eq!(counts(&wrong), (1..=29).collect());
        assert!(wrong.iter().all(|recorded| !recorded.event.is_flagged()), "no try before the 30th is flagged");
        for recorded in &wrong {
            let facts: BTreeSet<&str> = recorded.event.details().facts().keys().map(Name::as_str).collect();
            assert_eq!(facts, BTreeSet::from(["cancelled", "wrong_tries"]));
        }

        assert_eq!(call(&app, claim(&code.reveal())).await.status, StatusCode::OK);
        call(&app, claim(&another_code(&code))).await.assert_error(ApiError::SetupCodeWrong);
        let last = events_of(&database.app, Action::SetupCodeWrongTry).await;
        let thirtieth = last.last().unwrap();
        assert_eq!(fact(thirtieth, &WRONG_TRIES), Some(Value::Number(30)));
        assert_eq!(fact(thirtieth, &CANCELLED), Some(Value::Flag(true)));
        assert!(thirtieth.event.is_flagged());
        call(&app, claim(&code.reveal())).await.assert_error(ApiError::SetupCodeExpired);
        // A malformed code is still refused for its form: it is no try of a code.
        call(&app, claim("nope")).await.assert_error(ApiError::SetupCodeMalformed);
    })
    .await;
}

/// The wrong tries of the install's other codes, and many recent ones, stop no try: a new code
/// starts at 0, and its right code works at once.
#[tokio::test]
async fn wrong_tries_of_earlier_codes_and_many_recent_ones_stop_no_try() {
    with_database(async |database| {
        let app = app_of(database, false);
        // Fifty wrong tries of a minute ago, which the owner writes: the application cannot choose
        // a time. A window of the whole install would count them.
        let mut owner = database.logged_in_as_owner().await;
        for _ in 0..50 {
            owner
                .execute(
                    "INSERT INTO audit_event (action, actor, way_in, request_id, at)
                     VALUES ('setup_code.wrong_try', 'visitor', 'api', gen_random_uuid(), now() - interval '1 minute')",
                )
                .await
                .unwrap();
        }
        let first = new_code(&database.app).await;
        for _ in 0..3 {
            call(&app, claim(&another_code(&first))).await.assert_error(ApiError::SetupCodeWrong);
        }
        let second = new_code(&database.app).await;
        assert_eq!(open_code(&database.app).await.1, 0, "a new code starts at 0");
        call(&app, claim(&another_code(&second))).await.assert_error(ApiError::SetupCodeWrong);
        assert_eq!(call(&app, claim(&second.reveal())).await.status, StatusCode::OK);
        assert_eq!(open_code(&database.app).await.1, 1);
    })
    .await;
}

/// Tries that arrive together wait for each other, in the server's one turn and on the lock of the
/// code, and each reads the count that the one before it raised. So 31 wrong tries at once count
/// exactly 30, the 30th cancels the code, and the 31st finds no open code.
///
/// A try that waited longer than the server lets it is refused as busy and counts nothing, as a
/// machine under load shows: on 2026-12-02, in the Linux gate's container, 12 of the 31 were. The
/// test sends each such try again, together with the others of its round, until none is busy.
#[tokio::test]
async fn thirty_one_wrong_tries_at_the_same_moment_count_30_and_the_31st_finds_the_code_cancelled() {
    with_database(async |database| {
        let pool = db::connect(&database.login(Role::App), 6).await.unwrap();
        let code = new_code(&pool).await;
        let wrong = another_code(&code);
        let checks = Checks::new();
        let mut answers = Vec::new();
        let (mut waiting, mut sent) = (31_u128, 0_u128);
        for round in 1..=10 {
            let tries: Vec<_> = (sent + 1..=sent + waiting)
                .map(|n| {
                    let (pool, wrong, checks) = (pool.clone(), wrong.clone(), checks.clone());
                    tokio::spawn(async move { setup::try_code(&pool, &checks, &wrong, request(n)).await })
                })
                .collect();
            sent += waiting;
            waiting = 0;
            for try_ in tries {
                match try_.await.unwrap() {
                    Err(TryError::Refused(Refusal::Busy)) => waiting += 1,
                    Err(TryError::Refused(refusal)) => answers.push(refusal),
                    other => unreachable!("a wrong code is refused: {other:?}"),
                }
            }
            if waiting == 0 {
                break;
            }
            assert!(round < 10, "{waiting} tries were still busy after ten rounds: {answers:?}");
        }
        let checked = answers.iter().filter(|refusal| **refusal == Refusal::Wrong).count();
        let expired = answers.iter().filter(|refusal| **refusal == Refusal::Expired).count();
        assert_eq!((checked, expired), (30, 1), "{answers:?}");
        let wrong_tries = events_of(&pool, Action::SetupCodeWrongTry).await;
        // Each counted the ones before it: the counts in the events are 1 to 30, each once.
        assert_eq!(counts(&wrong_tries), (1..=30).collect());
        let flagged: Vec<Option<Value>> = wrong_tries
            .iter()
            .filter(|recorded| recorded.event.is_flagged())
            .map(|recorded| fact(recorded, &WRONG_TRIES))
            .collect();
        assert_eq!(flagged, [Some(Value::Number(30))]);
        let reason: Option<String> =
            query_scalar("SELECT cancelled_because FROM setup_code").fetch_one(&pool).await.unwrap();
        assert_eq!(reason.as_deref(), Some("too_many_wrong_tries"));
        pool.close().await;
    })
    .await;
}

#[tokio::test]
async fn two_wrong_codes_at_the_same_moment_are_both_counted_one_after_the_other() {
    with_database(async |database| {
        let code = new_code(&database.app).await;
        let wrong = another_code(&code);
        let checks = Checks::new();
        let answers = <[_; 2]>::from(tokio::join!(
            setup::try_code(&database.app, &checks, &wrong, request(1)),
            setup::try_code(&database.app, &checks, &wrong, request(2))
        ));
        for answer in answers {
            assert!(matches!(answer, Err(TryError::Refused(Refusal::Wrong))), "{answer:?}");
        }
        assert_eq!(open_code(&database.app).await.1, 2);
        assert_eq!(counts(&events_of(&database.app, Action::SetupCodeWrongTry).await), BTreeSet::from([1, 2]));
    })
    .await;
}

#[tokio::test]
async fn two_right_codes_at_the_same_moment_each_get_a_valid_ticket() {
    with_database(async |database| {
        let code = new_code(&database.app).await;
        let shown = code.reveal();
        let checks = Checks::new();
        let (one, two) = tokio::join!(
            setup::try_code(&database.app, &checks, &shown, request(1)),
            setup::try_code(&database.app, &checks, &shown, request(2))
        );
        let (one, two) = (one.unwrap().ticket.token, two.unwrap().ticket.token);
        assert_ne!(one.digest(), two.digest());
        for token in [&one, &two] {
            assert!(ticket::find_valid(&database.app, token).await.unwrap().is_some());
        }
    })
    .await;
}

/// What makes the race of step D1 provable: the claim locks the ticket's code, and marks it used
/// in its transaction. A second claim at the same moment waits for the lock, and then finds no
/// valid ticket, so exactly one claim makes an account.
#[tokio::test]
async fn two_claims_at_the_same_moment_wait_on_the_lock_of_the_code_and_only_the_first_finds_it() {
    with_database(async |database| {
        let code = new_code(&database.app).await;
        let shown = code.reveal();
        let checks = Checks::new();
        let first_token = setup::try_code(&database.app, &checks, &shown, request(1)).await.unwrap().ticket.token;
        let second_token = setup::try_code(&database.app, &checks, &shown, request(2)).await.unwrap().ticket.token;

        let mut first = database.app.begin().await.unwrap();
        let locked = ticket::lock_the_code_of(&mut *first, &first_token).await.unwrap().expect("the ticket is valid");
        let organisation: Uuid =
            query_scalar("INSERT INTO organisation (name) VALUES ('Northwind Freight') RETURNING id")
                .fetch_one(&mut *first)
                .await
                .unwrap();
        let person: Uuid = query_scalar(
            "INSERT INTO person (organisation_id, name, email) VALUES ($1, 'Ada Byron', 'ada@example.com') RETURNING id",
        )
        .bind(organisation)
        .fetch_one(&mut *first)
        .await
        .unwrap();
        query("UPDATE setup_code SET used_by = $2 WHERE id = $1")
            .bind(locked.setup_code)
            .bind(person)
            .execute(&mut *first)
            .await
            .unwrap();

        let pool = database.app.clone();
        let second = tokio::spawn(async move {
            let mut second = pool.begin().await.unwrap();
            let found = ticket::lock_the_code_of(&mut *second, &second_token).await.unwrap();
            let claimed = setup::is_claimed(&mut *second).await.unwrap();
            second.rollback().await.unwrap();
            (found, claimed)
        });
        database.until_a_session_waits_for_a_lock().await;
        first.commit().await.unwrap();
        assert_eq!(second.await.unwrap(), (None, true));
    })
    .await;
}

#[tokio::test]
async fn a_ticket_of_a_code_that_was_replaced_or_used_is_not_valid() {
    with_database(async |database| {
        let code = new_code(&database.app).await;
        let checks = Checks::new();
        let token = setup::try_code(&database.app, &checks, &code.reveal(), request(1)).await.unwrap().ticket.token;
        new_code(&database.app).await;
        assert_eq!(ticket::find_valid(&database.app, &token).await.unwrap(), None);

        let code = new_code(&database.app).await;
        let token = setup::try_code(&database.app, &checks, &code.reveal(), request(2)).await.unwrap().ticket.token;
        let (id, _) = open_code(&database.app).await;
        claim_as_step_d1_will(&database.app, id).await;
        assert_eq!(ticket::find_valid(&database.app, &token).await.unwrap(), None);
        assert_eq!(ticket::find_valid(&database.app, &Token::make().unwrap()).await.unwrap(), None);
    })
    .await;
}

#[tokio::test]
async fn once_the_install_is_claimed_every_try_is_already_claimed_and_the_status_says_so() {
    with_database(async |database| {
        let app = app_of(database, false);
        let status = call(&app, get("/api/v1/status")).await;
        assert_eq!((status.status, status.body.as_str()), (StatusCode::OK, r#"{"claimed":false}"#));
        assert_eq!(status.header("cache-control"), "no-store");

        let code = new_code(&database.app).await;
        let (id, _) = open_code(&database.app).await;
        claim_as_step_d1_will(&database.app, id).await;
        for typed in [code.reveal(), another_code(&code)] {
            call(&app, claim(&typed)).await.assert_error(ApiError::AlreadyClaimed);
        }
        assert_eq!(events_of(&database.app, Action::SetupCodeWrongTry).await, Vec::<Recorded>::new());
        assert_eq!(call(&app, get("/api/v1/status")).await.body, r#"{"claimed":true}"#);
        // The organisation alone means a claim too.
        assert!(setup::is_claimed(&database.app).await.unwrap());
    })
    .await;
}

#[tokio::test]
async fn admin_setup_code_cancels_the_open_code_records_each_code_and_refuses_once_claimed() {
    with_database(async |database| {
        let first = new_code(&database.app).await;
        let (first_id, _) = open_code(&database.app).await;
        let second = new_code(&database.app).await;
        let (second_id, _) = open_code(&database.app).await;
        assert_ne!(first.reveal(), second.reveal());
        let reason: Option<String> = query_scalar("SELECT cancelled_because FROM setup_code WHERE id = $1")
            .bind(first_id)
            .fetch_one(&database.app)
            .await
            .unwrap();
        assert_eq!(reason.as_deref(), Some("replaced"));
        // The stored hash is of the code that was given back, and of no other.
        let hash: String = query_scalar("SELECT code_hash FROM setup_code WHERE id = $1")
            .bind(second_id)
            .fetch_one(&database.app)
            .await
            .unwrap();
        assert_eq!((second.matches(&hash).ok(), first.matches(&hash).ok()), (Some(true), Some(false)));

        let made = events_of(&database.app, Action::SetupCodeMade).await;
        assert_eq!(made.len(), 2);
        let (one, two) = (made.first().unwrap(), made.last().unwrap());
        assert_eq!(one.event.origin(), Origin::Command);
        assert_eq!(one.event.target(), Some(Target::new(TargetKind::SetupCode, first_id)));
        assert_eq!(one.event.details().facts().len(), 0, "the first code replaced none");
        assert_eq!(two.event.target(), Some(Target::new(TargetKind::SetupCode, second_id)));
        assert_eq!(fact(two, &Name::new("replaced")), Some(Value::Id(first_id)));

        claim_as_step_d1_will(&database.app, second_id).await;
        assert!(matches!(setup::replace_code(&database.app).await, Err(ReplaceError::AlreadyClaimed)));
        let codes: i64 = query_scalar("SELECT count(*) FROM setup_code").fetch_one(&database.app).await.unwrap();
        assert_eq!(codes, 2, "the refused run wrote nothing");
    })
    .await;
}

/// The two runs meet for certain: a session holds the lock of the open code, so both wait, one
/// on that lock and one on the advisory lock of the runs, before either can write. Without the
/// advisory lock, both would wait on the code's lock, and the second would then write a second
/// open code and fail on `setup_code_one_open`.
#[tokio::test]
async fn two_runs_of_admin_setup_code_at_the_same_moment_leave_one_open_code() {
    with_database(async |database| {
        new_code(&database.app).await;
        let mut superuser = database.as_superuser().await;
        let mut held = superuser.begin().await.unwrap();
        held.execute("SELECT id FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL FOR UPDATE")
            .await
            .unwrap();
        let runs: Vec<_> = (0..2)
            .map(|_| {
                let pool = database.app.clone();
                tokio::spawn(async move { setup::replace_code(&pool).await })
            })
            .collect();
        database.until_sessions_wait_for_locks(2).await;
        held.rollback().await.unwrap();
        let mut made = Vec::new();
        for run in runs {
            made.push(run.await.unwrap().expect("each run makes a code"));
        }
        assert_eq!(made.len(), 2);
        let open: i64 = query_scalar("SELECT count(*) FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL")
            .fetch_one(&database.app)
            .await
            .unwrap();
        assert_eq!(open, 1);
        let (_, hash): (Uuid, String) =
            sqlx::query_as("SELECT id, code_hash FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL")
                .fetch_one(&database.app)
                .await
                .unwrap();
        let open_ones = made.iter().filter(|code| code.matches(&hash).unwrap()).count();
        assert_eq!(open_ones, 1);
    })
    .await;
}

#[tokio::test]
async fn a_stored_hash_that_cannot_be_checked_is_internal_and_logged_and_counts_nothing() {
    with_database(async |database| {
        let app = app_of(database, false);
        let lines = keep_the_lines_of_this_thread();
        let mut owner = database.logged_in_as_owner().await;
        owner.execute("INSERT INTO setup_code (code_hash) VALUES ('$argon2id$not-a-hash')").await.unwrap();
        call(&app, claim("K7QM-4XPA")).await.assert_error(ApiError::Internal);
        assert_eq!(open_code(&database.app).await.1, 0);
        // A hash whose memory cost is not the program's is not checked either: 4 GiB here.
        owner.execute("UPDATE setup_code SET cancelled_because = 'replaced', cancelled_at = now()").await.unwrap();
        let hash = SetupCode::read("K7QM-4XPA").unwrap().hash().unwrap().replace("m=19456", "m=4194304");
        query("INSERT INTO setup_code (code_hash) VALUES ($1)").bind(hash).execute(&mut owner).await.unwrap();
        let started = std::time::Instant::now();
        call(&app, claim("K7QM-4XPA")).await.assert_error(ApiError::Internal);
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "the try took {:?}: was the hash checked?",
            started.elapsed()
        );
        assert_eq!(open_code(&database.app).await.1, 0);
        assert_eq!(events_of(&database.app, Action::SetupCodeWrongTry).await, Vec::<Recorded>::new());
        let faults: Vec<serde_json::Value> = json_lines(&lines)
            .into_iter()
            .filter(|line| {
                line.pointer("/message").and_then(serde_json::Value::as_str) == Some("a request failed on a fault")
            })
            .collect();
        assert_eq!(faults.len(), 2);
        assert_eq!(faults.first().unwrap().pointer("/level").and_then(serde_json::Value::as_str), Some("ERROR"));
        let last = faults.last().unwrap().pointer("/fault").and_then(serde_json::Value::as_str).unwrap_or_default();
        assert!(last.contains("not made with this program's parameters"), "{last}");
    })
    .await;
}

#[tokio::test]
async fn readyz_with_a_database_whose_audit_log_is_as_migrated_is_ready() {
    with_database(async |database| {
        let answer = call(&app_of(database, false), get("/readyz")).await;
        assert_eq!((answer.status, answer.body.as_str()), (StatusCode::OK, r#"{"status":"ready"}"#));
    })
    .await;
}

#[tokio::test]
async fn readyz_with_a_changed_audit_log_is_not_ready_and_says_which_change() {
    with_database(async |database| {
        let app = app_of(database, false);
        let lines = keep_the_lines_of_this_thread();
        let mut owner = database.logged_in_as_owner().await;
        owner.execute("ALTER TABLE audit_event DISABLE TRIGGER audit_event_refuse_update").await.unwrap();
        call(&app, get("/readyz")).await.assert_error(ApiError::NotReady);
        assert_eq!(
            reasons_not_ready(&lines),
            ["the triggers of the audit log are not the three of migration 2, each always on, for every change"]
        );
        owner.execute("ALTER TABLE audit_event ENABLE ALWAYS TRIGGER audit_event_refuse_update").await.unwrap();
        assert_eq!(call(&app, get("/readyz")).await.status, StatusCode::OK);
    })
    .await;
}

#[tokio::test]
async fn readyz_while_the_database_refuses_the_server_is_not_ready_and_ready_again_after() {
    with_database(async |database| {
        let app = app_of(database, false);
        let lines = keep_the_lines_of_this_thread();
        let name = database.name().as_str();
        let mut superuser = database.as_superuser().await;
        // The database goes away for the server: no new connection, and its open ones end.
        superuser
            .execute(AssertSqlSafe(format!("REVOKE CONNECT ON DATABASE \"{name}\" FROM observatory_app")))
            .await
            .unwrap();
        superuser
            .execute(
                "SELECT pg_terminate_backend(pid) FROM pg_stat_activity
                 WHERE datname = current_database() AND usename = 'observatory_app'",
            )
            .await
            .unwrap();
        call(&app, get("/readyz")).await.assert_error(ApiError::NotReady);
        call(&app, get("/api/v1/status")).await.assert_error(ApiError::NotReady);
        let reasons = reasons_not_ready(&lines);
        assert_eq!(reasons.len(), 1, "{reasons:?}");
        assert!(reasons.first().unwrap().contains("permission denied for database"), "{reasons:?}");
        superuser
            .execute(AssertSqlSafe(format!("GRANT CONNECT ON DATABASE \"{name}\" TO observatory_app")))
            .await
            .unwrap();
        assert_eq!(call(&app, get("/readyz")).await.status, StatusCode::OK);
    })
    .await;
}

#[tokio::test]
async fn readyz_while_nothing_listens_at_the_database_s_address_is_not_ready_after_the_wait() {
    with_database(async |database| {
        // A port that nobody listens on.
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let login =
            Login::new(&Server::new("127.0.0.1", port), database.name(), Role::App, database.password(Role::App));
        let app = router(
            AppState::new(Readiness::new(), db::connect_lazily(&login, 1), address("http://localhost"))
                .expect("the address has a relying party"),
        );
        let lines = keep_the_lines_of_this_thread();
        let started = std::time::Instant::now();
        call(&app, get("/readyz")).await.assert_error(ApiError::NotReady);
        let waited = started.elapsed();
        assert!(
            (db::ACQUIRE_WAIT..db::ACQUIRE_WAIT.saturating_add(Duration::from_secs(5))).contains(&waited),
            "{waited:?}"
        );
        let reasons = reasons_not_ready(&lines);
        assert!(reasons.first().is_some_and(|reason| reason.contains("pool timed out")), "{reasons:?}");
    })
    .await;
}

#[tokio::test]
async fn each_rule_that_names_an_error_code_is_a_rule_of_the_schema() {
    with_database(async |database| {
        for (name, _) in RULES {
            let found: bool = query_scalar(
                "SELECT EXISTS (SELECT FROM pg_constraint WHERE conname = $1)
                     OR EXISTS (SELECT FROM pg_class WHERE relname = $1 AND relkind = 'i')",
            )
            .bind(name)
            .fetch_one(&database.app)
            .await
            .unwrap();
            assert!(found, "{name}");
        }
    })
    .await;
}

/// No log line holds the code or the token, in any form, also at the most detailed level, where
/// sqlx logs the text of each statement. The audit log holds neither either.
#[tokio::test]
async fn neither_the_log_nor_the_audit_log_holds_a_code_or_a_token() {
    with_database(async |database| {
        let app = app_of(database, false);
        let lines = keep_the_lines_of_this_thread();
        let code = new_code(&database.app).await;
        let wrong = another_code(&code);
        call(&app, claim(&wrong.to_lowercase().replace('-', ""))).await.assert_error(ApiError::SetupCodeWrong);
        let answer = call(&app, claim(&code.reveal())).await;
        let token = answer.ticket(ClaimCookie::new(false));
        call(&app, get("/api/v1/status")).await;
        let text = lines.text();
        // The capture sees the statements of the try and of the ticket.
        for statement in
            ["FOR UPDATE", "INSERT INTO claim_ticket", "UPDATE setup_code SET wrong_tries", "INSERT INTO setup_code"]
        {
            assert!(text.contains(statement), "{statement}: {text}");
        }
        let digest = hex(&token.digest());
        let mut secrets = vec![token.cookie_value(), digest];
        for shown in [code.reveal(), wrong] {
            secrets.extend([
                shown.clone(),
                shown.replace('-', ""),
                shown.to_lowercase(),
                shown.to_lowercase().replace('-', ""),
            ]);
        }
        let events: Vec<String> =
            query_scalar("SELECT to_jsonb(e)::text FROM audit_event e").fetch_all(&database.app).await.unwrap();
        for secret in &secrets {
            assert!(!text.contains(secret.as_str()), "the log holds {secret}");
            assert!(events.iter().all(|event| !event.contains(secret.as_str())), "the audit log holds {secret}");
        }
    })
    .await;
}

/// The client closes its connection after the hash of its wrong code was checked, and before the
/// try was recorded: a lock on the audit log holds the record back, and the request is dropped
/// then, as the server drops a request whose client went away. The try still runs to its end, and
/// is counted and recorded.
#[tokio::test]
async fn a_try_whose_request_is_dropped_after_its_check_is_still_counted_and_recorded() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let mut superuser = database.as_superuser().await;
        let mut held = superuser.begin().await.unwrap();
        // A read of the audit log passes this lock; the insert of the try's event waits for it.
        held.execute("LOCK TABLE audit_event IN SHARE MODE").await.unwrap();
        let wrong = another_code(&code);
        let request = {
            let app = app.clone();
            tokio::spawn(async move { call(&app, claim(&wrong)).await })
        };
        database.until_a_session_waits_for_a_lock().await;
        request.abort();
        assert!(request.await.is_err_and(|ended| ended.is_cancelled()), "the request was dropped");
        held.rollback().await.unwrap();
        eventually(async || open_code(&database.app).await.1 == 1).await;
        let wrong_tries = events_of(&database.app, Action::SetupCodeWrongTry).await;
        assert_eq!(wrong_tries.len(), 1);
        assert_eq!(fact(wrong_tries.first().unwrap(), &WRONG_TRIES), Some(Value::Number(1)));
    })
    .await;
}

/// Tries that wait for the lock of the code wait for their turn first, without a connection, so
/// the pool keeps one for `/readyz`. Here the pool has three; without the turns, three tries
/// would hold all three, and `/readyz` would wait 5 seconds and say not ready.
#[tokio::test]
async fn tries_that_wait_for_the_lock_of_the_code_leave_the_pool_to_readyz() {
    with_database(async |database| {
        let pool = db::connect_lazily(&database.login(Role::App), 3);
        let app = router(
            AppState::new(Readiness::new(), pool, address("http://localhost"))
                .expect("the address has a relying party"),
        );
        let code = new_code(&database.app).await;
        let mut superuser = database.as_superuser().await;
        let mut held = superuser.begin().await.unwrap();
        held.execute("SELECT id FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL FOR UPDATE")
            .await
            .unwrap();
        let wrong = another_code(&code);
        let tries: Vec<_> = (0..8)
            .map(|_| {
                let (app, wrong) = (app.clone(), wrong.clone());
                tokio::spawn(async move { call(&app, claim(&wrong)).await })
            })
            .collect();
        database.until_a_session_waits_for_a_lock().await;
        let started = std::time::Instant::now();
        let ready = call(&app, get("/readyz")).await;
        assert_eq!((ready.status, ready.body.as_str()), (StatusCode::OK, r#"{"status":"ready"}"#));
        assert!(started.elapsed() < Duration::from_secs(2), "/readyz waited {:?}", started.elapsed());
        held.rollback().await.unwrap();
        for try_ in tries {
            let answer = try_.await.unwrap();
            answer.assert_error(ApiError::SetupCodeWrong);
        }
        assert_eq!(open_code(&database.app).await.1, 8);
    })
    .await;
}

/// A try waits at most 5 seconds for the lock of the code, as a claim or a run of setup-code holds
/// it, and is then refused as busy, unchecked and not counted.
#[tokio::test]
async fn a_try_that_waits_too_long_for_the_lock_of_the_code_is_busy_and_not_counted() {
    with_database(async |database| {
        let app = app_of(database, false);
        let code = new_code(&database.app).await;
        let mut superuser = database.as_superuser().await;
        let mut held = superuser.begin().await.unwrap();
        held.execute("SELECT id FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL FOR UPDATE")
            .await
            .unwrap();
        let started = std::time::Instant::now();
        call(&app, claim(&another_code(&code))).await.assert_error(ApiError::Busy);
        let waited = started.elapsed();
        assert!(
            (setup::LOCK_WAIT..setup::LOCK_WAIT.saturating_add(Duration::from_secs(3))).contains(&waited),
            "{waited:?}"
        );
        held.rollback().await.unwrap();
        assert_eq!(open_code(&database.app).await.1, 0);
        assert_eq!(events_of(&database.app, Action::SetupCodeWrongTry).await, Vec::<Recorded>::new());
    })
    .await;
}

/// A run of setup-code while a try holds the lock of the code waits until the try has counted its
/// wrong code, and only then cancels the code. Here the try is held between its check and its
/// record by a lock on the audit log.
#[tokio::test]
async fn a_replacement_while_a_try_holds_the_lock_of_the_code_waits_for_the_try() {
    with_database(async |database| {
        let app = app_of(database, false);
        let old = new_code(&database.app).await;
        let (old_id, _) = open_code(&database.app).await;
        let mut superuser = database.as_superuser().await;
        let mut held = superuser.begin().await.unwrap();
        held.execute("LOCK TABLE audit_event IN SHARE MODE").await.unwrap();
        let wrong = another_code(&old);
        let try_ = {
            let app = app.clone();
            tokio::spawn(async move { call(&app, claim(&wrong)).await })
        };
        database.until_a_session_waits_for_a_lock().await;
        let replacement = {
            let pool = database.app.clone();
            tokio::spawn(async move { setup::replace_code(&pool).await })
        };
        // The try waits for the audit log, and the replacement for the lock of the code.
        database.until_sessions_wait_for_locks(2).await;
        held.rollback().await.unwrap();
        try_.await.unwrap().assert_error(ApiError::SetupCodeWrong);
        let new = replacement.await.unwrap().expect("the replacement makes a code");
        let (tries, reason): (i32, Option<String>) =
            sqlx::query_as("SELECT wrong_tries, cancelled_because FROM setup_code WHERE id = $1")
                .bind(old_id)
                .fetch_one(&database.app)
                .await
                .unwrap();
        assert_eq!((tries, reason.as_deref()), (1, Some("replaced")));
        let (_, open_tries) = open_code(&database.app).await;
        assert_eq!(open_tries, 0);
        assert_eq!(call(&app, claim(&new.reveal())).await.status, StatusCode::OK);
    })
    .await;
}

/// The checks of the address: the `Host` of every request of the API, and the `Origin` of one
/// that changes something. Behind the https front, which passes the browser's `Host` on.
#[tokio::test]
async fn a_request_of_the_api_must_name_the_public_address() {
    with_database(async |database| {
        let https = app_of(database, true);
        new_code(&database.app).await;
        let status = |host: &'static str| with_header(get("/api/v1/status"), HOST, host);
        for host in ["observatory.example.com", "Observatory.Example.COM", "observatory.example.com:443"] {
            assert_eq!(call(&https, status(host)).await.status, StatusCode::OK, "{host}");
        }
        for host in ["localhost", "observatory.example.com:8443", "evil.example", "observatory.example.com.", ""] {
            call(&https, status(host)).await.assert_error(ApiError::WrongHost);
        }
        call(&https, without_header(get("/api/v1/status"), &HOST)).await.assert_error(ApiError::WrongHost);
        // A wrong host is refused before the body is read or the code is looked at.
        call(&https, claim("nope")).await.assert_error(ApiError::WrongHost);

        let to_https = |origin: &'static str| {
            with_header(with_header(claim("nope"), HOST, "observatory.example.com"), ORIGIN, origin)
        };
        // A page of the install itself, or no page at all: the request goes on, here to the
        // refusal of its malformed code.
        call(&https, to_https("https://observatory.example.com")).await.assert_error(ApiError::SetupCodeMalformed);
        call(&https, with_header(claim("nope"), HOST, "observatory.example.com"))
            .await
            .assert_error(ApiError::SetupCodeMalformed);
        for origin in
            ["https://evil.example", "http://observatory.example.com", "https://observatory.example.com:8443", "null"]
        {
            call(&https, to_https(origin)).await.assert_error(ApiError::WrongOrigin);
        }
        // Reading the status changes nothing, so another page may ask it.
        let read = with_header(status("observatory.example.com"), ORIGIN, "https://evil.example");
        assert_eq!(call(&https, read).await.status, StatusCode::OK);
        // The health addresses are asked at the server's own address, and check no host.
        let health = with_header(get("/readyz"), HOST, "127.0.0.1:8080");
        assert_eq!(call(&https, health).await.status, StatusCode::OK);

        // The local trial with a port: the host names the port.
        let local = router(
            AppState::new(Readiness::new(), database.app.clone(), address("http://localhost:8080"))
                .expect("the address has a relying party"),
        );
        let at = |host: &'static str| with_header(get("/api/v1/status"), HOST, host);
        assert_eq!(call(&local, at("localhost:8080")).await.status, StatusCode::OK);
        call(&local, at("localhost")).await.assert_error(ApiError::WrongHost);
        call(&local, at("127.0.0.1:8080")).await.assert_error(ApiError::WrongHost);
        let from =
            |origin: &'static str| with_header(with_header(claim("nope"), HOST, "localhost:8080"), ORIGIN, origin);
        call(&local, from("http://localhost:8080")).await.assert_error(ApiError::SetupCodeMalformed);
        call(&local, from("http://localhost")).await.assert_error(ApiError::WrongOrigin);
    })
    .await;
}

/// `/readyz` says why a database is not this program's: older, as one that a migration has not
/// reached, or newer, as one that a newer program migrated.
#[tokio::test]
async fn readyz_on_a_database_older_or_newer_than_the_program_is_not_ready_and_says_why() {
    with_database(async |database| {
        let app = app_of(database, false);
        let lines = keep_the_lines_of_this_thread();
        assert_eq!(db::schema(&mut database.app.acquire().await.unwrap()).await.unwrap(), db::Schema::Current);
        let mut owner = database.logged_in_as_owner().await;
        owner
            .execute(
                "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
                 VALUES (9999, 'from a newer program', true, '\\x00', 1)",
            )
            .await
            .unwrap();
        assert_eq!(db::schema(&mut database.app.acquire().await.unwrap()).await.unwrap(), db::Schema::Newer);
        call(&app, get("/readyz")).await.assert_error(ApiError::NotReady);
        owner.execute("DELETE FROM _sqlx_migrations WHERE version IN (4, 9999)").await.unwrap();
        // Without migration 4 the application may not read the versions: the database is older.
        owner.execute("REVOKE SELECT (version) ON _sqlx_migrations FROM observatory_app").await.unwrap();
        assert_eq!(db::schema(&mut database.app.acquire().await.unwrap()).await.unwrap(), db::Schema::Older);
        call(&app, get("/readyz")).await.assert_error(ApiError::NotReady);
        assert_eq!(
            reasons_not_ready(&lines),
            [
                "a newer program migrated the database, so this program is older than the database; run the program that migrated it",
                "the database has not had every migration of this program; run observatory-server admin migrate",
            ]
        );
    })
    .await;
}

/// A database that was prepared and not migrated: older than the program, a request of the API is
/// not ready, and a failed statement says what PostgreSQL said without its place in its own source.
#[tokio::test]
async fn a_database_that_is_not_migrated_is_older_and_its_faults_name_no_line_of_postgresql() {
    with_database_without_migrations(async |database| {
        assert_eq!(db::schema(&mut database.app.acquire().await.unwrap()).await.unwrap(), db::Schema::Older);
        let failed = setup::is_claimed(&database.app).await.unwrap_err();
        let sentence = failed.to_string();
        assert!(sentence.contains(r#"relation "setup_code" does not exist"#), "{sentence}");
        assert!(!sentence.contains(" at line "), "{sentence}");
        assert_eq!(ApiError::for_database(&failed), ApiError::NotReady);
    })
    .await;
}
