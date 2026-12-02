//! Step D2 with a database: signing in with a passkey and out again, and who is signed in, through
//! the routes `POST /api/v1/sign-in/options`, `POST /api/v1/sign-in`, `GET /api/v1/me` and
//! `POST /api/v1/sign-out`, with the software passkey of the passkey library, called in memory.
//!
//! Each test plays the browser, with a jar of cookies that the answers set and clear. The first
//! org admin is made by a claim through the routes of step 2, with a software passkey that the test
//! keeps. That passkey keeps no discoverable credential and sends no user handle, so the browser of
//! these tests names the credential to it, as a browser with a discoverable passkey finds it by
//! itself, and adds the user handle to the answer. The handle is not signed, so the server cannot
//! see the difference.
//!
//! The last tests are step D3's, the plan's check 2.3: the emergency rule and the recovery codes.
//! They turn the setting `single_sign_on_works` on, which phase 2 does nowhere else, and make the
//! codes with `recovery::make_set`, which phase 3 will call for the recovery kit.

use std::collections::BTreeMap;

use axum::Router;
use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, COOKIE, HOST, ORIGIN};
use axum::http::{Method, Request, StatusCode};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use observatory_server::audit::{self, Action, Caller, Name, Origin, Recorded, Target, TargetKind, Value};
use observatory_server::error::ApiError;
use observatory_server::http::{NO_FIELDS_BODY, SIGN_IN_BODY};
use observatory_server::passkey::{Assertion, RelyingParty, RequestOptions};
use observatory_server::recovery::Typed;
use observatory_server::recovery::{self, CODES_IN_A_SET, RecoveryCode};
use observatory_server::session::{self, Token as SessionToken};
use observatory_server::settings::PublicAddress;
use observatory_server::sign_in::{
    self, Cookies, LONGEST_SEALED, Presented, RECORDED_EMERGENCY_REFUSALS, RECORDED_REFUSALS, Refusal, Sealer,
    SignInError,
};
use sqlx::types::{Json, Uuid};
use sqlx::{AssertSqlSafe, Connection, PgConnection, query, query_scalar};
use webauthn_authenticator_rs::WebauthnAuthenticator;
use webauthn_authenticator_rs::softpasskey::SoftPasskey;
use webauthn_rs::prelude::{CreationChallengeResponse, RequestChallengeResponse, Url};
use webauthn_rs_proto::{AllowCredentials, PublicKeyCredentialCreationOptions, UserVerificationPolicy};

use crate::claim::{Answer, app_of, call, new_code};
use crate::support::{Lines, TestDatabase, hex, keep_the_lines_of_this_thread, with_database, with_database_alone};

/// What `GET /api/v1/me` answers for the first org admin of these tests.
const ME: &str = r#"{"name":"Ada Byron","email":"ada@northwind.example","organisation_name":"Northwind Freight","roles":["org_admin"]}"#;

/// The answer of `GET /api/v1/setup` after the claim, for a browser that is not signed in (row 3).
const ROW_3: &str =
    r#"{"claimed":true,"claim_ticket":false,"signed_in":false,"organisation_name":null,"next_step":null}"#;

/// The answer of `GET /api/v1/setup` for a browser that is signed in (row 4).
const ROW_4: &str = r#"{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":"Northwind Freight","next_step":null}"#;

/// The address of the server, as each test's router has it: `http://localhost`, or
/// `https://observatory.example.com`.
#[derive(Debug, Clone, Copy)]
struct Site {
    secure: bool,
}

/// The local trial.
const LOCAL: Site = Site { secure: false };
/// An install at an https address.
const HTTPS: Site = Site { secure: true };

impl Site {
    /// The `Host` that a browser sends.
    const fn host(self) -> &'static str {
        if self.secure { "observatory.example.com" } else { "localhost" }
    }

    /// The origin of the server's pages, as text.
    const fn origin_text(self) -> &'static str {
        if self.secure { "https://observatory.example.com" } else { "http://localhost" }
    }

    /// The origin of the server's pages.
    fn origin(self) -> Url {
        Url::parse(self.origin_text()).expect("the address is a URL")
    }

    /// The relying party of the server, as the test makes one of its own to make another passkey.
    fn party(self) -> RelyingParty {
        let address = PublicAddress::parse(self.origin_text()).expect("the address follows the rules");
        RelyingParty::for_address(&address).expect("the address has a relying party")
    }

    /// The name of the session's cookie, and of the sign-in's.
    const fn session_cookie(self) -> &'static str {
        if self.secure { "__Host-observatory-session" } else { "observatory-session" }
    }

    /// The name of the cookie of a sign-in's options.
    const fn sign_in_cookie(self) -> &'static str {
        if self.secure { "__Host-observatory-sign-in" } else { "observatory-sign-in" }
    }
}

/// A browser of a test: the router that it talks to, its site, and its cookies, which the answers
/// set and clear as a browser's are.
#[derive(Clone)]
struct Browser {
    app: Router,
    site: Site,
    cookies: BTreeMap<String, String>,
}

impl Browser {
    /// A browser at `site` with no cookie.
    fn new(app: &Router, site: Site) -> Self {
        Self { app: app.clone(), site, cookies: BTreeMap::new() }
    }

    /// The value of the cookie `name`, if the browser holds it.
    fn cookie(&self, name: &str) -> Option<&str> {
        self.cookies.get(name).map(String::as_str)
    }

    /// A request of this browser: its `Host`, an `Origin` for anything but a `GET`, its cookies,
    /// and `body` as JSON.
    fn request(&self, method: Method, path: &str, body: Option<String>) -> Request<Body> {
        let sends_an_origin = method != Method::GET;
        let mut request = Request::builder().method(method).uri(path).header(HOST, self.site.host());
        if sends_an_origin {
            request = request.header(ORIGIN, self.site.origin_text());
        }
        if !self.cookies.is_empty() {
            let pairs: Vec<String> = self.cookies.iter().map(|(name, value)| format!("{name}={value}")).collect();
            request = request.header(COOKIE, pairs.join("; "));
        }
        if body.is_some() {
            request = request.header(CONTENT_TYPE, "application/json");
        }
        request.body(body.map_or_else(Body::empty, Body::from)).expect("the request is valid")
    }

    /// Sends `request`, and keeps the cookies that its answer sets or clears.
    async fn send_request(&mut self, request: Request<Body>) -> Answer {
        // Boxed, so that the futures of the tests stay below the gate's limit of a frame.
        let answer = Box::pin(call(&self.app, request)).await;
        for set in answer.headers.get_all("set-cookie").iter().filter_map(|value| value.to_str().ok()) {
            let pair = set.split(';').next().unwrap_or_default();
            let (name, value) = pair.split_once('=').expect("a cookie has a name and a value");
            if set.contains("; Max-Age=0;") {
                self.cookies.remove(name);
            } else {
                self.cookies.insert(name.to_owned(), value.to_owned());
            }
        }
        answer
    }

    /// Sends a request of `method` to `path` with `body`.
    async fn send(&mut self, method: Method, path: &str, body: Option<String>) -> Answer {
        let request = self.request(method, path, body);
        self.send_request(request).await
    }

    /// Asks for the options of a sign-in, and gives their answer.
    async fn ask_for_options(&mut self) -> Answer {
        self.send(Method::POST, "/api/v1/sign-in/options", Some("{}".to_owned())).await
    }

    /// Asks for the options of a sign-in, and gives the options, as a page reads them.
    async fn options(&mut self) -> RequestOptions {
        let answer = self.ask_for_options().await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        let json: serde_json::Value = serde_json::from_str(&answer.body).expect("the answer is JSON");
        serde_json::from_value(json.get("options").cloned().expect("the answer has options"))
            .expect("the options are what a browser reads")
    }

    /// Sends the passkey's answer `credential`.
    async fn answer_with(&mut self, credential: &Assertion) -> Answer {
        self.answer_with_body(serde_json::json!({ "credential": credential }).to_string()).await
    }

    /// Sends the passkey's answer `credential` with the recovery code `typed`, as a person typed it.
    async fn answer_with_code(&mut self, credential: &Assertion, typed: &str) -> Answer {
        self.answer_with_body(serde_json::json!({ "credential": credential, "recovery_code": typed }).to_string()).await
    }

    /// Sends `body` as the passkey's answer.
    async fn answer_with_body(&mut self, body: String) -> Answer {
        self.send(Method::POST, "/api/v1/sign-in", Some(body)).await
    }

    /// Asks who is signed in.
    async fn me(&mut self) -> Answer {
        self.send(Method::GET, "/api/v1/me", None).await
    }

    /// Signs out.
    async fn sign_out(&mut self) -> Answer {
        self.send(Method::POST, "/api/v1/sign-out", Some("{}".to_owned())).await
    }

    /// Where setup stands for this browser.
    async fn setup_state(&mut self) -> String {
        let answer = self.send(Method::GET, "/api/v1/setup", None).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        answer.body
    }
}

/// A passkey on a device of a test: the software passkey, which keeps the key, its credential id,
/// and the account whose id is its user handle.
struct Device {
    soft: SoftPasskey,
    credential: Vec<u8>,
    account: Uuid,
}

impl Device {
    /// The answer of this passkey to `options` at `origin`, after the browser changed them with
    /// `change`, as `navigator.credentials.get` gives it.
    fn answer_changed(
        &mut self,
        options: &RequestOptions,
        origin: &Url,
        change: impl FnOnce(&mut RequestOptions),
    ) -> Assertion {
        let mut options = options.clone();
        // The browser of these tests names the credential: see the module documentation.
        options.allow_credentials =
            vec![AllowCredentials { type_: "public-key".to_owned(), id: self.credential.clone(), transports: None }];
        change(&mut options);
        let mut answer = self
            .soft
            .do_authentication(origin.clone(), RequestChallengeResponse { public_key: options, mediation: None })
            .expect("the software passkey answers");
        answer.response.user_handle = Some(self.account.as_bytes().to_vec());
        answer
    }

    /// The answer of this passkey to `options` at `origin`.
    fn answer(&mut self, options: &RequestOptions, origin: &Url) -> Assertion {
        self.answer_changed(options, origin, |_| {})
    }
}

/// Signs in with `device` on `browser`: options, the passkey's answer, and the server's answer.
async fn sign_in(device: &mut Device, browser: &mut Browser) -> Answer {
    let options = browser.options().await;
    let answer = device.answer(&options, &browser.site.origin());
    browser.answer_with(&answer).await
}

/// Asserts that `answer` is a 200 of the sign-in that sets the session's cookie and clears the
/// options'.
fn assert_signed_in(answer: &Answer, site: Site) {
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    assert_eq!(answer.body, r#"{"session_expires_in_seconds":604800}"#);
    assert_eq!(answer.header("cache-control"), "no-store");
    let set: Vec<&str> = answer.headers.get_all("set-cookie").iter().filter_map(|value| value.to_str().ok()).collect();
    let secure = if site.secure { "; Secure" } else { "" };
    let session = set.iter().find(|value| value.starts_with(&format!("{}=", site.session_cookie())));
    let session = session.expect("the answer sets the session's cookie");
    assert!(session.ends_with(&format!("; Max-Age=604800; Path=/; HttpOnly; SameSite=Strict{secure}")), "{session}");
    let cleared = format!("{}=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict{secure}", site.sign_in_cookie());
    assert!(set.contains(&cleared.as_str()), "{set:?}");
}

/// The first org admin: a claim through the routes at `site`, with a software passkey that keeps its
/// key. Gives the passkey, and the browser that claimed, which the claim signed in.
///
/// Its three parts are functions of their own, the two that send requests boxed, so that each
/// frame stays below the gate's limit.
async fn claim(database: &TestDatabase, site: Site) -> (Device, Browser) {
    let app = app_of(database, site.secure);
    let mut browser = Browser::new(&app, site);
    let options = Box::pin(account_options(database, &mut browser)).await;
    let (soft, credential, body) = make_a_passkey(&options, site);
    let account = Box::pin(create_the_account(database, &mut browser, body)).await;
    (Device { soft, credential, account }, browser)
}

/// Types a new setup code on `browser` and sends step 2's fields. Gives the body of the answer,
/// which holds the options of a passkey.
async fn account_options(database: &TestDatabase, browser: &mut Browser) -> String {
    let code = new_code(&database.app).await;
    let typed = serde_json::json!({ "code": code.reveal() }).to_string();
    let answer = browser.send(Method::POST, "/api/v1/setup/claim", Some(typed)).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    let fields = serde_json::json!({ "name": "Ada Byron", "email": "ada@northwind.example", "organisation_name": "Northwind Freight" });
    let answer = browser.send(Method::POST, "/api/v1/setup/account/options", Some(fields.to_string())).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    answer.body
}

/// Sends the new passkey in `body` from `browser`, which claims the install. Gives the id of the
/// account that the claim made.
async fn create_the_account(database: &TestDatabase, browser: &mut Browser, body: String) -> Uuid {
    let answer = browser.send(Method::POST, "/api/v1/setup/account", Some(body)).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    query_scalar("SELECT id FROM account").fetch_one(&database.app).await.expect("the account")
}

/// Makes a software passkey for the options in `answer`, the body of the answer to `POST
/// /api/v1/setup/account/options`, at `site`. Gives the passkey, its credential id, and the body
/// that `POST /api/v1/setup/account` takes.
fn make_a_passkey(answer: &str, site: Site) -> (SoftPasskey, Vec<u8>, String) {
    let json: serde_json::Value = serde_json::from_str(answer).expect("the answer is JSON");
    let mut options: Box<PublicKeyCredentialCreationOptions> =
        serde_json::from_value(json.get("options").cloned().expect("options")).expect("the options are read");
    // The software passkey keeps no discoverable credential: see the module documentation.
    if let Some(selection) = options.authenticator_selection.as_mut() {
        selection.require_resident_key = false;
    }
    let mut soft = SoftPasskey::new(true);
    let made = soft
        .do_registration(site.origin(), CreationChallengeResponse { public_key: *options })
        .expect("the software passkey makes a passkey");
    let body = serde_json::json!({ "credential": made }).to_string();
    (soft, made.raw_id.as_slice().to_vec(), body)
}

/// Another account of the install, without the emergency mark, with a passkey of its own that the
/// test writes as the claim would: for the tests that need a second account.
async fn another_account(database: &TestDatabase, site: Site) -> Device {
    let account = Box::pin(another_person_s_account(database)).await;
    let party = site.party();
    let (mut options, registration) =
        party.start_registration(account, "grace@northwind.example", "Grace Hopper").expect("options");
    if let Some(selection) = options.authenticator_selection.as_mut() {
        selection.require_resident_key = false;
    }
    let mut soft = SoftPasskey::new(true);
    let made = soft
        .do_registration(site.origin(), CreationChallengeResponse { public_key: *options })
        .expect("the software passkey makes a passkey");
    let new = party.finish_registration(&made, &registration).expect("the passkey passes");
    query("INSERT INTO passkey (account_id, credential_id, credential) VALUES ($1, $2, $3)")
        .bind(account)
        .bind(new.credential_id())
        .bind(Json(new.stored()))
        .execute(&database.app)
        .await
        .expect("the passkey is written");
    Device { soft, credential: new.credential_id().to_vec(), account }
}

/// Writes a second person of the organisation, and an account without the emergency mark, and
/// gives back the account's id.
async fn another_person_s_account(database: &TestDatabase) -> Uuid {
    let person: Uuid = query_scalar(
        "INSERT INTO person (organisation_id, name, email)
         SELECT id, 'Grace Hopper', 'grace@northwind.example' FROM organisation RETURNING id",
    )
    .fetch_one(&database.app)
    .await
    .expect("the person is written");
    query_scalar("INSERT INTO account (person_id) VALUES ($1) RETURNING id")
        .bind(person)
        .fetch_one(&database.app)
        .await
        .expect("the account is written")
}

/// The events of `action`, in order.
async fn events_of(database: &TestDatabase, action: Action) -> Vec<Recorded> {
    audit::read_after(&database.app, None, 10_000)
        .await
        .expect("the events are read")
        .into_iter()
        .map(|read| read.expect("every event is readable"))
        .filter(|recorded| recorded.event.action() == action)
        .collect()
}

/// The fact `name` of the event `recorded`.
fn fact(recorded: &Recorded, name: &'static str) -> Option<Value> {
    recorded.event.details().facts().get(&Name::new(name)).cloned()
}

/// The names of the facts of the event `recorded`.
fn facts(recorded: &Recorded) -> Vec<&str> {
    recorded.event.details().facts().keys().map(Name::as_str).collect()
}

/// The word and the flag `recorded` of each line that says that a sign-in was refused.
fn refusals(lines: &Lines) -> Vec<(String, bool)> {
    lines
        .text()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line.get("message").and_then(serde_json::Value::as_str) == Some("a sign-in was refused"))
        .map(|line| {
            let reason = line.get("reason").and_then(serde_json::Value::as_str).unwrap_or_default().to_owned();
            (reason, line.get("recorded").and_then(serde_json::Value::as_bool).unwrap_or_default())
        })
        .collect()
}

/// The words of the refusals that `lines` hold.
fn refusal_words(lines: &Lines) -> Vec<String> {
    refusals(lines).into_iter().map(|(reason, _)| reason).collect()
}

/// The id of each session, sorted.
async fn sessions(database: &TestDatabase) -> Vec<Uuid> {
    query_scalar("SELECT id FROM session ORDER BY id").fetch_all(&database.app).await.expect("the sessions are read")
}

/// The stored signature counter of the passkey of `device`.
async fn stored_counter(database: &TestDatabase, device: &Device) -> i64 {
    query_scalar("SELECT (credential #>> '{passkey,cred,counter}')::bigint FROM passkey WHERE credential_id = $1")
        .bind(&device.credential)
        .fetch_one(&database.app)
        .await
        .expect("the counter is read")
}

/// The counter that the signed authenticator data of `answer` holds.
fn counter_of(answer: &Assertion) -> i64 {
    let data = &answer.response.authenticator_data;
    let bytes: [u8; 4] = data.get(33..37).and_then(|bytes| bytes.try_into().ok()).expect("37 bytes of data");
    i64::from(u32::from_be_bytes(bytes))
}

#[tokio::test]
async fn the_first_org_admin_signs_out_signs_in_again_with_the_passkey_of_the_claim_and_the_server_says_who() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let person: Uuid = query_scalar("SELECT id FROM person").fetch_one(&database.app).await.unwrap();
        let passkey: Uuid = query_scalar("SELECT id FROM passkey").fetch_one(&database.app).await.unwrap();
        let claimed_session: Uuid = query_scalar("SELECT id FROM session").fetch_one(&database.app).await.unwrap();

        // The claim signed the browser in.
        let me = browser.me().await;
        assert_eq!((me.status, me.body.as_str()), (StatusCode::OK, ME));
        assert_eq!(me.header("cache-control"), "no-store");
        assert_eq!(browser.setup_state().await, ROW_4);

        // Sign out: the session is gone, and the cookie with it.
        let out = browser.sign_out().await;
        assert_eq!((out.status, out.body.as_str()), (StatusCode::NO_CONTENT, ""));
        assert_eq!(out.header("cache-control"), "no-store");
        assert_eq!(out.header("set-cookie"), "observatory-session=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict");
        assert_eq!(sessions(database).await.len(), 0);
        browser.me().await.assert_error(ApiError::NotSignedIn);
        assert_eq!(browser.setup_state().await, ROW_3);

        // Sign in again: the options, with their cookie, then the passkey's answer.
        let options = browser.ask_for_options().await;
        assert_eq!(options.status, StatusCode::OK, "{}", options.body);
        assert_eq!(options.header("cache-control"), "no-store");
        let set = options.header("set-cookie");
        let sealed = browser.cookie("observatory-sign-in").expect("the options' cookie").to_owned();
        // The cookie holds the options' state and the server's signature of it, 32 bytes as base64.
        let (state, signature) = sealed.split_once('.').expect("a state and its signature");
        assert_eq!(signature.len(), 43);
        assert!(!state.is_empty() && sealed.len() < LONGEST_SEALED, "{}", sealed.len());
        assert_eq!(set, format!("observatory-sign-in={sealed}; Max-Age=600; Path=/; HttpOnly; SameSite=Strict"));
        let json: serde_json::Value = serde_json::from_str(&options.body).unwrap();
        assert_eq!(json.get("expires_in_seconds"), Some(&serde_json::json!(600)));
        let read: RequestOptions = serde_json::from_value(json.get("options").cloned().unwrap()).unwrap();
        let answer = device.answer(&read, &LOCAL.origin());
        let signed_in = browser.answer_with(&answer).await;
        assert_signed_in(&signed_in, LOCAL);
        assert_eq!(browser.cookie("observatory-sign-in"), None);
        let me = browser.me().await;
        assert_eq!((me.status, me.body.as_str()), (StatusCode::OK, ME));
        assert_eq!(browser.setup_state().await, ROW_4);
        assert_eq!(stored_counter(database, &device).await, counter_of(&answer));

        // The events: from the person, in no role, on the account; neither flagged.
        let new_session = *sessions(database).await.first().expect("one session");
        let from_the_person = Caller::Person { id: person, acting_as: None };
        let outs = events_of(database, Action::SignedOut).await;
        assert_eq!(outs.len(), 1);
        let out = outs.first().unwrap();
        assert!(matches!(out.event.origin(), Origin::Api { caller, .. } if caller == from_the_person));
        assert_eq!(out.event.target(), Some(Target::new(TargetKind::Account, device.account)));
        assert_eq!((facts(out), fact(out, "session")), (vec!["session"], Some(Value::Id(claimed_session))));
        assert!(!out.event.is_flagged());
        let ins = events_of(database, Action::SignedIn).await;
        assert_eq!(ins.len(), 1);
        let signed = ins.first().unwrap();
        assert!(matches!(signed.event.origin(), Origin::Api { caller, .. } if caller == from_the_person));
        assert_eq!(signed.event.target(), Some(Target::new(TargetKind::Account, device.account)));
        assert_eq!(facts(signed), ["backed_up", "passkey", "session"]);
        assert_eq!(fact(signed, "passkey"), Some(Value::Id(passkey)));
        assert_eq!(fact(signed, "session"), Some(Value::Id(new_session)));
        assert_eq!(fact(signed, "backed_up"), Some(Value::Flag(false)));
        assert!(!signed.event.is_flagged());

        // Sign out again, and once more with no session: the same answer, and no second event.
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        browser.me().await.assert_error(ApiError::NotSignedIn);
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        assert_eq!(events_of(database, Action::SignedOut).await.len(), 2);
        assert_eq!(sessions(database).await.len(), 0);
    })
    .await;
}

#[tokio::test]
async fn on_https_the_cookies_of_the_sign_in_have_the_host_prefix_and_are_secure() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, HTTPS).await;
        let out = browser.sign_out().await;
        assert_eq!(
            out.header("set-cookie"),
            "__Host-observatory-session=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict; Secure"
        );
        let options = browser.ask_for_options().await;
        let token = browser.cookie("__Host-observatory-sign-in").expect("the options' cookie").to_owned();
        assert_eq!(
            options.header("set-cookie"),
            format!("__Host-observatory-sign-in={token}; Max-Age=600; Path=/; HttpOnly; SameSite=Strict; Secure")
        );
        // On https the name without the prefix is no cookie of the options.
        let mut plain = browser.clone();
        plain.cookies = BTreeMap::from([("observatory-sign-in".to_owned(), token)]);
        let read = browser.options().await;
        let answer = device.answer(&read, &HTTPS.origin());
        plain.answer_with(&answer).await.assert_error(ApiError::SignInExpired);
        let signed_in = browser.answer_with(&answer).await;
        // The other try named no state at all, so this browser's options were left as they were.
        assert_signed_in(&signed_in, HTTPS);
        let me = browser.me().await;
        assert_eq!((me.status, me.body.as_str()), (StatusCode::OK, ME));
    })
    .await;
}

#[tokio::test]
async fn every_failed_check_of_a_known_passkey_is_sign_in_refused_recorded_flagged_and_signs_nobody_in() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, mut browser) = claim(database, HTTPS).await;
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        let passkey: Uuid = query_scalar("SELECT id FROM passkey").fetch_one(&database.app).await.unwrap();
        let origin = HTTPS.origin();
        let start = stored_counter(database, &device).await;

        // A signature that was changed on the way.
        let options = browser.options().await;
        let mut tampered = device.answer(&options, &origin);
        if let Some(last) = tampered.response.signature.last_mut() {
            *last ^= 1;
        }
        let refused = browser.answer_with(&tampered).await;
        refused.assert_error(ApiError::SignInRefused);

        // A signature of another key, under the stored passkey's credential id.
        let mut other = another_device(HTTPS);
        let options = browser.options().await;
        let mut theirs = other.answer(&options, &origin);
        theirs.raw_id.clone_from(&device.credential);
        theirs.id = URL_SAFE_NO_PAD.encode(&device.credential);
        theirs.response.user_handle = Some(device.account.as_bytes().to_vec());
        browser.answer_with(&theirs).await.assert_error(ApiError::SignInRefused);

        // A page of another origin, which the passkey accepts and the server does not: a subdomain.
        let options = browser.options().await;
        let elsewhere = device.answer(&options, &Url::parse("https://evil.observatory.example.com").unwrap());
        browser.answer_with(&elsewhere).await.assert_error(ApiError::SignInRefused);

        // Another relying party: the parent domain, which the browser would allow the page.
        let options = browser.options().await;
        let parent = device.answer_changed(&options, &origin, |options| "example.com".clone_into(&mut options.rp_id));
        browser.answer_with(&parent).await.assert_error(ApiError::SignInRefused);

        // No check of the person: the browser asked the passkey to check only if it could.
        let options = browser.options().await;
        let unverified = device.answer_changed(&options, &origin, |options| {
            options.user_verification = UserVerificationPolicy::Preferred;
        });
        browser.answer_with(&unverified).await.assert_error(ApiError::SignInRefused);

        // A counter that goes back: two answers of two browsers, the later one first.
        let mut second = Browser::new(&browser.app, HTTPS);
        let first_options = browser.options().await;
        let second_options = second.options().await;
        let earlier = device.answer(&first_options, &origin);
        let later = device.answer(&second_options, &origin);
        assert!(counter_of(&later) > counter_of(&earlier));
        assert_signed_in(&second.answer_with(&later).await, HTTPS);
        browser.answer_with(&earlier).await.assert_error(ApiError::SignInRefused);
        assert_eq!(stored_counter(database, &device).await, counter_of(&later));
        assert!(start < counter_of(&later));

        let words = ["signature", "signature", "origin", "relying_party", "user_verification", "counter"];
        assert_eq!(refusals(&lines), words.map(|word| (word.to_owned(), true)));
        // Each refusal is a flagged event from a visitor, on the account, with the passkey and its word.
        let events = events_of(database, Action::SignInRefused).await;
        assert_eq!(events.len(), words.len());
        for (event, word) in events.iter().zip(words) {
            assert!(event.event.is_flagged());
            assert!(matches!(event.event.origin(), Origin::Api { caller: Caller::Visitor, .. }));
            assert_eq!(event.event.target(), Some(Target::new(TargetKind::Account, device.account)));
            assert_eq!(facts(event), ["passkey", "reason"]);
            assert_eq!(fact(event, "passkey"), Some(Value::Id(passkey)));
            assert_eq!(fact(event, "reason"), Some(Value::Word(Name::new(word))));
        }
        // Only the one good answer signed anyone in.
        assert_eq!(sessions(database).await.len(), 1);
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 1);
        browser.me().await.assert_error(ApiError::NotSignedIn);
    })
    .await;
}

/// A software passkey that made a passkey for `site`, which no account of the install holds.
fn another_device(site: Site) -> Device {
    let party = site.party();
    let account = Uuid::from_u128(0x0bad);
    let (mut options, registration) = party.start_registration(account, "eve@example.com", "Eve").expect("options");
    if let Some(selection) = options.authenticator_selection.as_mut() {
        selection.require_resident_key = false;
    }
    let mut soft = SoftPasskey::new(true);
    let made = soft
        .do_registration(site.origin(), CreationChallengeResponse { public_key: *options })
        .expect("the software passkey makes a passkey");
    let new = party.finish_registration(&made, &registration).expect("the passkey passes");
    Device { soft, credential: new.credential_id().to_vec(), account }
}

#[tokio::test]
async fn an_unknown_credential_another_account_s_handle_a_deleted_passkey_or_no_handle_are_refused_alike_and_recorded_nowhere()
 {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let mut grace = another_account(database, LOCAL).await;
        let origin = LOCAL.origin();
        let events_before = audit::read_after(&database.app, None, 10_000).await.unwrap().len();

        // A credential id that no passkey has.
        let options = browser.options().await;
        let mut unknown = device.answer(&options, &origin);
        unknown.raw_id = vec![7; 32];
        unknown.id = URL_SAFE_NO_PAD.encode([7_u8; 32]);
        let first = browser.answer_with(&unknown).await;
        first.assert_error(ApiError::SignInRefused);
        // The passkey of the first org admin, with the user handle of another account.
        let options = browser.options().await;
        let mut handle = device.answer(&options, &origin);
        handle.response.user_handle = Some(grace.account.as_bytes().to_vec());
        browser.answer_with(&handle).await.assert_error(ApiError::SignInRefused);
        // Another account's passkey, with the first org admin's user handle.
        let options = browser.options().await;
        let mut crossed = grace.answer(&options, &origin);
        crossed.response.user_handle = Some(device.account.as_bytes().to_vec());
        browser.answer_with(&crossed).await.assert_error(ApiError::SignInRefused);
        // A user handle of an account that does not exist.
        let options = browser.options().await;
        let mut nobody = device.answer(&options, &origin);
        nobody.response.user_handle = Some(Uuid::from_u128(42).as_bytes().to_vec());
        browser.answer_with(&nobody).await.assert_error(ApiError::SignInRefused);
        // No user handle at all.
        let options = browser.options().await;
        let mut none = device.answer(&options, &origin);
        none.response.user_handle = None;
        browser.answer_with(&none).await.assert_error(ApiError::SignInRefused);
        // A passkey that was deleted.
        query("DELETE FROM passkey WHERE account_id = $1").bind(device.account).execute(&database.app).await.unwrap();
        let deleted = sign_in(&mut device, &mut browser).await;
        deleted.assert_error(ApiError::SignInRefused);
        // Each answer is the same but for its request id: nothing says which failed.
        assert_eq!(deleted.status, first.status);
        let without_id = |answer: &Answer| answer.body.replace(answer.header("x-request-id"), "");
        assert_eq!(without_id(&deleted), without_id(&first));

        let words = ["unknown", "unknown", "unknown", "unknown", "user_handle", "unknown"];
        assert_eq!(refusals(&lines), words.map(|word| (word.to_owned(), false)));
        assert_eq!(audit::read_after(&database.app, None, 10_000).await.unwrap().len(), events_before);
        // The other account still signs in with its own passkey.
        assert_signed_in(&sign_in(&mut grace, &mut Browser::new(&browser.app, LOCAL)).await, LOCAL);
    })
    .await;
}

#[tokio::test]
async fn an_answer_without_this_server_s_options_or_for_other_options_is_expired_and_options_work_once_for_a_passkey_that_passes()
 {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, mut browser) = claim(database, LOCAL).await;
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        let origin = LOCAL.origin();
        let name = LOCAL.sign_in_cookie();

        // No cookie of options at all.
        let options = browser.options().await;
        let sealed = browser.cookie(name).unwrap().to_owned();
        let answer = device.answer(&options, &origin);
        let mut stranger = Browser::new(&browser.app, LOCAL);
        stranger.answer_with(&answer).await.assert_error(ApiError::SignInExpired);
        // A cookie that this server never signed: made up, cut short, with one character changed in
        // its state or in its signature, or the state of other options under this signature.
        let (state, signature) = sealed.split_once('.').expect("a state and its signature");
        let changed_at = |at: usize| {
            let mut changed = sealed.clone().into_bytes();
            let byte = changed.get_mut(at).expect("the value is that long");
            *byte = if *byte == b'A' { b'B' } else { b'A' };
            String::from_utf8(changed).expect("ASCII")
        };
        drop(stranger.options().await);
        let others = stranger.cookie(name).unwrap().to_owned();
        let others_state = others.split_once('.').expect("a state and its signature").0;
        let not_signed = [
            URL_SAFE_NO_PAD.encode([3_u8; 32]),
            state.to_owned(),
            sealed.get(1..).expect("more than a character").to_owned(),
            changed_at(20),
            changed_at(sealed.len().saturating_sub(2)),
            format!("{others_state}.{signature}"),
        ];
        for value in not_signed {
            stranger.cookies.insert(name.to_owned(), value.clone());
            stranger.answer_with(&answer).await.assert_error(ApiError::SignInExpired);
        }
        // Another server process, as after a restart, signs with a secret of its own: it does not
        // take this cookie, before or after it signed options itself.
        let mut restarted = Browser::new(&app_of(database, false), LOCAL);
        restarted.cookies.insert(name.to_owned(), sealed.clone());
        restarted.answer_with(&answer).await.assert_error(ApiError::SignInExpired);
        drop(restarted.options().await);
        restarted.cookies.insert(name.to_owned(), sealed.clone());
        restarted.answer_with(&answer).await.assert_error(ApiError::SignInExpired);

        // Another browser with options of its own sends this browser's answer: another challenge.
        stranger.cookies.insert(name.to_owned(), others);
        stranger.answer_with(&answer).await.assert_error(ApiError::SignInExpired);
        // This browser's options were not touched by any of it.
        assert_signed_in(&browser.answer_with(&answer).await, LOCAL);
        // The same answer again with the same options, as a replay: they worked once. The passkey
        // counts, so its counter would refuse the replay: it is never asked, and nothing is recorded.
        let token = browser.cookie("observatory-session").unwrap().to_owned();
        let mut replay = Browser::new(&browser.app, LOCAL);
        replay.cookies.insert(name.to_owned(), sealed.clone());
        replay.answer_with(&answer).await.assert_error(ApiError::SignInExpired);
        assert_eq!(events_of(database, Action::SignInRefused).await.len(), 0);
        // ... and with new options of its own: another challenge.
        drop(replay.options().await);
        replay.answer_with(&answer).await.assert_error(ApiError::SignInExpired);

        // Newer options of the same browser, as another tab asks: the cookie holds the newer ones.
        let mut tab = Browser::new(&browser.app, LOCAL);
        let older = tab.options().await;
        let newer = tab.options().await;
        let for_older = device.answer(&older, &origin);
        tab.answer_with(&for_older).await.assert_error(ApiError::SignInExpired);

        // A refused answer uses nothing up: a good one for the same options signs in.
        let good = device.answer(&newer, &origin);
        let mut bad = good.clone();
        if let Some(last) = bad.response.signature.last_mut() {
            *last ^= 1;
        }
        tab.answer_with(&bad).await.assert_error(ApiError::SignInRefused);
        assert_signed_in(&tab.answer_with(&good).await, LOCAL);

        // An answer signed over a challenge that the server never made.
        let options = tab.options().await;
        let made_up = device.answer_changed(&options, &origin, |options| options.challenge = vec![9; 32]);
        tab.answer_with(&made_up).await.assert_error(ApiError::SignInExpired);

        // Each try with options of this server names the check; the ones without are not logged.
        assert_eq!(refusal_words(&lines), ["challenge", "challenge", "challenge", "signature", "challenge"]);
        // Two sign-ins in all, one refusal recorded, and the first session is the one the browser holds.
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 2);
        assert_eq!(events_of(database, Action::SignInRefused).await.len(), 1);
        let held = SessionToken::from_cookie_value(&token).unwrap();
        assert!(session::find_live(&database.app, &held).await.unwrap().is_some());
        assert_eq!(sessions(database).await.len(), 2);
    })
    .await;
}

#[tokio::test]
async fn a_sign_in_s_answer_sent_to_the_claim_and_a_new_passkey_sent_to_the_sign_in_are_refused() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let origin = LOCAL.origin();
        let options = browser.options().await;
        let answer = device.answer(&options, &origin);
        // To the claim's route: it is no new passkey.
        let body = serde_json::json!({ "credential": answer }).to_string();
        let to_the_claim = browser.send(Method::POST, "/api/v1/setup/account", Some(body)).await;
        to_the_claim.assert_error(ApiError::BadRequest);
        // The options of the sign-in were not used by it.
        assert_signed_in(&browser.answer_with(&answer).await, LOCAL);

        // A new passkey's answer to the sign-in: it has no signature.
        let party = LOCAL.party();
        let (mut creation, _) = party.start_registration(Uuid::from_u128(5), "a@example.com", "A").unwrap();
        if let Some(selection) = creation.authenticator_selection.as_mut() {
            selection.require_resident_key = false;
        }
        let made = SoftPasskey::new(true)
            .do_registration(origin.clone(), CreationChallengeResponse { public_key: *creation })
            .unwrap();
        drop(browser.options().await);
        let body = serde_json::json!({ "credential": made }).to_string();
        browser.answer_with_body(body).await.assert_error(ApiError::BadRequest);
        // The same, given the members of an assertion: its client data is a registration's.
        let options = browser.options().await;
        let mut both = serde_json::to_value(&made).unwrap();
        let mut client_data: serde_json::Value = serde_json::from_slice(
            &URL_SAFE_NO_PAD.decode(both.pointer("/response/clientDataJSON").unwrap().as_str().unwrap()).unwrap(),
        )
        .unwrap();
        client_data
            .as_object_mut()
            .expect("an object")
            .insert("challenge".to_owned(), serde_json::json!(URL_SAFE_NO_PAD.encode(&options.challenge)));
        let response = both.get_mut("response").and_then(serde_json::Value::as_object_mut).unwrap();
        response
            .insert("clientDataJSON".to_owned(), serde_json::json!(URL_SAFE_NO_PAD.encode(client_data.to_string())));
        response.insert("authenticatorData".to_owned(), serde_json::json!(URL_SAFE_NO_PAD.encode([0_u8; 37])));
        response.insert("signature".to_owned(), serde_json::json!(URL_SAFE_NO_PAD.encode([0_u8; 70])));
        response.insert("userHandle".to_owned(), serde_json::json!(URL_SAFE_NO_PAD.encode(device.account.as_bytes())));
        let body = serde_json::json!({ "credential": both }).to_string();
        browser.answer_with_body(body).await.assert_error(ApiError::SignInRefused);
        assert_eq!(refusal_words(&lines), ["malformed"]);
        assert_eq!(events_of(database, Action::SignInRefused).await.len(), 0);
    })
    .await;
}

#[tokio::test]
async fn the_answer_of_a_real_browser_s_to_json_is_taken_with_the_members_the_server_does_not_use() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let options = browser.options().await;
        let answer = device.answer(&options, &LOCAL.origin());
        // As `PublicKeyCredential.toJSON()` writes it: `clientExtensionResults`, and
        // `authenticatorAttachment`, which the server does not use.
        let mut json = serde_json::to_value(&answer).unwrap();
        let object = json.as_object_mut().unwrap();
        object.remove("extensions");
        object.insert("clientExtensionResults".to_owned(), serde_json::json!({}));
        object.insert("authenticatorAttachment".to_owned(), serde_json::json!("platform"));
        let body = serde_json::json!({ "credential": json }).to_string();
        assert_signed_in(&browser.answer_with_body(body).await, LOCAL);
    })
    .await;
}

/// Writes, as the owner, a session of `account` whose start, last use and end are the SQL
/// `started`, `used` and `ends`, and gives back its id and its token.
async fn owners_session(
    database: &TestDatabase,
    account: Uuid,
    started: &str,
    used: &str,
    ends: &str,
) -> (Uuid, SessionToken) {
    let token = SessionToken::make().expect("the system gives random bytes");
    let mut owner = database.logged_in_as_owner().await;
    let id = query_scalar(AssertSqlSafe(format!(
        "INSERT INTO session (account_id, token_hash, started_at, last_used_at, expires_at)
         VALUES ($1, $2, {started}, {used}, {ends}) RETURNING id"
    )))
    .bind(account)
    .bind(token.digest().as_slice())
    .fetch_one(&mut owner)
    .await
    .expect("the owner writes the session");
    drop(owner.close().await);
    (id, token)
}

#[tokio::test]
async fn me_answers_a_session_until_12_hours_without_use_and_until_its_7_days_and_moves_its_last_use() {
    with_database(async |database| {
        let (device, browser) = claim(database, LOCAL).await;
        // Each row is the start, the last use, the end, and whether the session still counts. Two
        // seconds are the margin of the requests' own time.
        let rows = [
            (
                "now() - interval '168 hours' + interval '2 seconds'",
                "now() - interval '1 hour'",
                "now() + interval '2 seconds'",
                true,
            ),
            ("now() - interval '168 hours'", "now() - interval '1 hour'", "now()", false),
            (
                "now() - interval '13 hours'",
                "now() - interval '12 hours' + interval '2 seconds'",
                "now() + interval '155 hours'",
                true,
            ),
            ("now() - interval '13 hours'", "now() - interval '12 hours'", "now() + interval '155 hours'", false),
        ];
        for (started, used, ends, live) in rows {
            let (id, token) = owners_session(database, device.account, started, used, ends).await;
            let before: (String, String) =
                sqlx::query_as("SELECT last_used_at::text, expires_at::text FROM session WHERE id = $1")
                    .bind(id)
                    .fetch_one(&database.app)
                    .await
                    .unwrap();
            let mut holder = Browser::new(&browser.app, LOCAL);
            holder.cookies.insert("observatory-session".to_owned(), token.cookie_value());
            let me = holder.me().await;
            let (used_now, expires): (bool, String) = sqlx::query_as(
                "SELECT last_used_at > now() - interval '1 minute', expires_at::text FROM session WHERE id = $1",
            )
            .bind(id)
            .fetch_one(&database.app)
            .await
            .unwrap();
            // A use never moves the end: the 7 days hold however often the session is used.
            assert_eq!(expires, before.1, "{started}");
            if live {
                assert_eq!((me.status, me.body.as_str()), (StatusCode::OK, ME), "{started} {used}");
                assert!(used_now, "a use moves the last use: {used}");
            } else {
                me.assert_error(ApiError::NotSignedIn);
                let after: String = query_scalar("SELECT last_used_at::text FROM session WHERE id = $1")
                    .bind(id)
                    .fetch_one(&database.app)
                    .await
                    .unwrap();
                assert_eq!(after, before.0, "an ended session is not used: {used}");
                assert_eq!(holder.setup_state().await, ROW_3);
            }
        }
    })
    .await;
}

#[tokio::test]
async fn a_session_ended_on_the_server_is_refused_at_once() {
    with_database(async |database| {
        let (device, mut browser) = claim(database, LOCAL).await;
        assert_eq!(browser.me().await.status, StatusCode::OK);
        // As a reset of step D4 will end them: every session of the account, on the server.
        assert_eq!(session::end_all_of(&database.app, device.account).await.unwrap(), 1);
        browser.me().await.assert_error(ApiError::NotSignedIn);
        assert_eq!(browser.setup_state().await, ROW_3);
        // A sign-out after that clears the cookie, and records nothing: no session was ended.
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        assert_eq!(events_of(database, Action::SignedOut).await.len(), 0);
        assert_eq!(browser.cookie("observatory-session"), None);
    })
    .await;
}

#[tokio::test]
async fn a_new_sign_in_ends_the_browser_s_earlier_session_and_leaves_other_browsers_alone() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let claimed: Uuid = query_scalar("SELECT id FROM session").fetch_one(&database.app).await.unwrap();
        let earlier = browser.cookie("observatory-session").unwrap().to_owned();
        let mut other = Browser::new(&browser.app, LOCAL);
        assert_signed_in(&sign_in(&mut device, &mut other).await, LOCAL);
        // The same browser signs in again, holding the claim's session.
        assert_signed_in(&sign_in(&mut device, &mut browser).await, LOCAL);
        let ins = events_of(database, Action::SignedIn).await;
        assert_eq!(ins.len(), 2);
        assert_eq!(fact(ins.first().unwrap(), "ended_session"), None);
        assert_eq!(fact(ins.last().unwrap(), "ended_session"), Some(Value::Id(claimed)));
        assert!(!sessions(database).await.contains(&claimed));
        // The earlier cookie signs nobody in any more; both browsers are signed in.
        let mut stale = Browser::new(&browser.app, LOCAL);
        stale.cookies.insert("observatory-session".to_owned(), earlier);
        stale.me().await.assert_error(ApiError::NotSignedIn);
        assert_eq!(browser.me().await.status, StatusCode::OK);
        assert_eq!(other.me().await.status, StatusCode::OK);
        assert_eq!(sessions(database).await.len(), 2);
    })
    .await;
}

#[tokio::test]
async fn refused_sign_ins_are_recorded_ten_a_day_for_an_account_and_never_keep_the_rightful_person_out() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, browser) = claim(database, LOCAL).await;
        let tries = usize::try_from(RECORDED_REFUSALS).unwrap() + 5;
        let mut stranger = Browser::new(&browser.app, LOCAL);
        for _ in 0..tries {
            forge(&mut device, &mut stranger).await;
        }
        let recorded = usize::try_from(RECORDED_REFUSALS).unwrap();
        let flags: Vec<bool> = refusals(&lines).into_iter().map(|(_, recorded)| recorded).collect();
        assert_eq!(flags, [vec![true; recorded], vec![false; tries - recorded]].concat());
        assert_eq!(events_of(database, Action::SignInRefused).await.len(), recorded);
        // The rightful person signs in at once, and again, whatever the count.
        let mut own = Browser::new(&browser.app, LOCAL);
        assert_signed_in(&sign_in(&mut device, &mut own).await, LOCAL);
        assert_signed_in(&sign_in(&mut device, &mut own).await, LOCAL);
    })
    .await;
}

/// Sends, from `stranger`, an answer of `device` whose signature was changed, as someone who holds
/// the credential id and the user handle but not the key; it is refused.
async fn forge(device: &mut Device, stranger: &mut Browser) {
    let options = stranger.options().await;
    let mut forged = device.answer(&options, &stranger.site.origin());
    if let Some(last) = forged.response.signature.last_mut() {
        *last ^= 1;
    }
    stranger.answer_with(&forged).await.assert_error(ApiError::SignInRefused);
}

/// Writes, as the owner, `count` events `account.sign_in_refused` of `account` at the SQL `at`.
async fn owners_refusals(database: &TestDatabase, account: Uuid, count: i64, at: &str) {
    let mut owner = database.logged_in_as_owner().await;
    query(AssertSqlSafe(format!(
        "INSERT INTO audit_event (action, flagged, actor, way_in, request_id, target_kind, target_id, at)
         SELECT 'account.sign_in_refused', true, 'visitor', 'api', gen_random_uuid(), 'account', $1, {at}
         FROM generate_series(1, $2)"
    )))
    .bind(account)
    .bind(count)
    .execute(&mut owner)
    .await
    .expect("the owner writes the events");
    drop(owner.close().await);
}

#[tokio::test]
async fn the_count_of_recorded_refusals_looks_back_24_hours_to_the_edge_and_counts_one_account() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, browser) = claim(database, LOCAL).await;
        let mut stranger = Browser::new(&browser.app, LOCAL);
        // A full day's count, a second too old, and a full count of another account: neither counts.
        owners_refusals(
            database,
            device.account,
            RECORDED_REFUSALS,
            "now() - interval '24 hours' - interval '1 second'",
        )
        .await;
        owners_refusals(database, Uuid::from_u128(9), RECORDED_REFUSALS, "now()").await;
        forge(&mut device, &mut stranger).await;
        // Two fewer than the count, a minute inside the day: with the one just recorded, one is left.
        owners_refusals(
            database,
            device.account,
            RECORDED_REFUSALS - 2,
            "now() - interval '24 hours' + interval '1 minute'",
        )
        .await;
        forge(&mut device, &mut stranger).await;
        forge(&mut device, &mut stranger).await;
        let flags: Vec<bool> = refusals(&lines).into_iter().map(|(_, recorded)| recorded).collect();
        assert_eq!(flags, [true, true, false]);
    })
    .await;
}

#[tokio::test]
async fn a_flood_of_options_takes_nobody_s_options_away_and_asks_nothing_of_the_database() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let options = browser.options().await;
        let answer = device.answer(&options, &LOCAL.origin());
        // More options than the server ever kept in its memory (4096, until 2026-12-01), each of a
        // browser without a cookie: none is refused, and the server keeps none of them.
        let events = audit::read_after(&database.app, None, 100).await.unwrap().len();
        let mut flood = Browser::new(&browser.app, LOCAL);
        for _ in 0..5000 {
            flood.cookies.clear();
            assert_eq!(flood.ask_for_options().await.status, StatusCode::OK);
        }
        // The person's options, the oldest of all, still work: their state is in the person's cookie.
        assert_signed_in(&browser.answer_with(&answer).await, LOCAL);
        // The flood asked nothing of the database: no row and no event came of it.
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 1);
        assert_eq!(audit::read_after(&database.app, None, 100).await.unwrap().len(), events + 1);
    })
    .await;
}

/// Holds the lock of every row of `table` in a transaction of the superuser, until it is committed.
async fn hold_every_row_of(connection: &mut PgConnection, table: &str) {
    sqlx::Executor::execute(&mut *connection, "BEGIN").await.expect("a transaction begins");
    sqlx::Executor::execute(&mut *connection, AssertSqlSafe(format!("SELECT id FROM {table} FOR UPDATE")))
        .await
        .expect("the rows are locked");
}

/// Sends the answer `answer` from `browser` in a task of its own, and gives the task.
fn spawn_answer(mut browser: Browser, answer: Assertion) -> tokio::task::JoinHandle<(Browser, Answer)> {
    tokio::spawn(async move {
        let answered = browser.answer_with(&answer).await;
        (browser, answered)
    })
}

/// Signs `browser` out in a task of its own, and gives the task.
fn spawn_sign_out(mut browser: Browser) -> tokio::task::JoinHandle<Answer> {
    tokio::spawn(async move { browser.sign_out().await })
}

#[tokio::test]
async fn two_sign_ins_at_once_with_one_passkey_take_their_turns_and_the_stored_counter_never_goes_back() {
    with_database(async |database| {
        let (mut device, browser) = claim(database, LOCAL).await;
        let origin = LOCAL.origin();
        let mut superuser = database.as_superuser().await;
        for later_first in [false, true] {
            let (mut first, mut second) = (Browser::new(&browser.app, LOCAL), Browser::new(&browser.app, LOCAL));
            let (first_options, second_options) = (first.options().await, second.options().await);
            let earlier = device.answer(&first_options, &origin);
            let later = device.answer(&second_options, &origin);
            // The two wait for the lock of the passkey, in the order chosen, and then take their turns.
            hold_every_row_of(&mut superuser, "passkey").await;
            let (one, two) = if later_first {
                ((second, later.clone()), (first, earlier.clone()))
            } else {
                ((first, earlier.clone()), (second, later.clone()))
            };
            let one = spawn_answer(one.0, one.1);
            database.until_sessions_wait_for_locks(1).await;
            let two = spawn_answer(two.0, two.1);
            database.until_sessions_wait_for_locks(2).await;
            sqlx::Executor::execute(&mut superuser, "COMMIT").await.unwrap();
            let (_, one) = one.await.unwrap();
            let (_, two) = two.await.unwrap();
            assert_signed_in(&one, LOCAL);
            if later_first {
                // The earlier answer came second: its counter is below the stored one.
                two.assert_error(ApiError::SignInRefused);
                let refused = events_of(database, Action::SignInRefused).await;
                assert_eq!(
                    refused.last().and_then(|event| fact(event, "reason")),
                    Some(Value::Word(Name::new("counter")))
                );
            } else {
                assert_signed_in(&two, LOCAL);
            }
            assert_eq!(stored_counter(database, &device).await, counter_of(&later));
        }
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 3);
    })
    .await;
}

#[tokio::test]
async fn a_sign_in_racing_a_sign_out_of_the_same_session_ends_it_once_and_keeps_the_new_one() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let mut superuser = database.as_superuser().await;
        for sign_out_first in [false, true] {
            if sign_out_first {
                // A session to race over again.
                assert_signed_in(&sign_in(&mut device, &mut browser).await, LOCAL);
            }
            let earlier: Uuid = *sessions(database).await.first().unwrap();
            let outs_before = events_of(database, Action::SignedOut).await.len();
            let options = browser.options().await;
            let answer = device.answer(&options, &LOCAL.origin());
            // Both wait for the lock of the session's row, in the order chosen.
            hold_every_row_of(&mut superuser, "session").await;
            let (sign_in_task, sign_out_task) = if sign_out_first {
                let out = spawn_sign_out(browser.clone());
                database.until_sessions_wait_for_locks(1).await;
                (spawn_answer(browser.clone(), answer), out)
            } else {
                let signing = spawn_answer(browser.clone(), answer);
                database.until_sessions_wait_for_locks(1).await;
                (signing, spawn_sign_out(browser.clone()))
            };
            database.until_sessions_wait_for_locks(2).await;
            sqlx::Executor::execute(&mut superuser, "COMMIT").await.unwrap();
            let (signed_in_browser, signed_in) = sign_in_task.await.unwrap();
            let signed_out = sign_out_task.await.unwrap();
            assert_signed_in(&signed_in, LOCAL);
            assert_eq!(signed_out.status, StatusCode::NO_CONTENT);
            // The earlier session is ended once: by the sign-out or by the sign-in, never both.
            let ended_by_the_sign_in =
                fact(events_of(database, Action::SignedIn).await.last().unwrap(), "ended_session");
            let outs = events_of(database, Action::SignedOut).await.len() - outs_before;
            if sign_out_first {
                assert_eq!((ended_by_the_sign_in, outs), (None, 1));
            } else {
                assert_eq!((ended_by_the_sign_in, outs), (Some(Value::Id(earlier)), 0));
            }
            // The new session lives, whatever the browser kept of the two answers.
            assert_eq!(sessions(database).await.len(), 1);
            assert!(!sessions(database).await.contains(&earlier));
            browser = signed_in_browser;
            assert_eq!(browser.me().await.status, StatusCode::OK);
        }
    })
    .await;
}

#[tokio::test]
async fn while_single_sign_on_works_the_passkey_alone_never_signs_the_emergency_account_in() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let mut grace = another_account(database, LOCAL).await;
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        let counter = stored_counter(database, &device).await;
        query("UPDATE setting SET single_sign_on_works = true").execute(&database.app).await.unwrap();

        // The emergency account's passkey passes, and is not enough: it needs a recovery code too.
        let refused = sign_in(&mut device, &mut browser).await;
        refused.assert_error(ApiError::RecoveryCodeRequired);
        assert_eq!(sessions(database).await.len(), 0);
        browser.me().await.assert_error(ApiError::NotSignedIn);
        // The counter is not written until every proof has passed.
        assert_eq!(stored_counter(database, &device).await, counter);
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 0);
        let emergency = events_of(database, Action::EmergencySignIn).await;
        assert_eq!(emergency.len(), 1);
        let event = emergency.first().unwrap();
        assert!(event.event.is_flagged());
        assert!(matches!(event.event.origin(), Origin::Api { caller: Caller::Visitor, .. }));
        assert_eq!(event.event.target(), Some(Target::new(TargetKind::Account, device.account)));
        assert_eq!(facts(event), ["passkey", "reason"]);
        assert_eq!(fact(event, "reason"), Some(Value::Word(Name::new("recovery_code_needed"))));
        // Every try is an event; a passkey that fails is refused as any other.
        let options = browser.options().await;
        let again = device.answer(&options, &LOCAL.origin());
        browser.answer_with(&again).await.assert_error(ApiError::RecoveryCodeRequired);
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 2);
        // The same answer sent again is no new try: its options worked once, and no event comes of it.
        browser.answer_with(&again).await.assert_error(ApiError::SignInExpired);
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 2);
        let options = browser.options().await;
        let mut forged = device.answer(&options, &LOCAL.origin());
        forged.response.signature.clear();
        browser.answer_with(&forged).await.assert_error(ApiError::SignInRefused);
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 2);

        // An account without the emergency mark signs in with its passkey alone.
        let mut other = Browser::new(&browser.app, LOCAL);
        assert_signed_in(&sign_in(&mut grace, &mut other).await, LOCAL);
        // With the setting off again, the emergency account signs in as before.
        query("UPDATE setting SET single_sign_on_works = false").execute(&database.app).await.unwrap();
        assert_signed_in(&sign_in(&mut device, &mut browser).await, LOCAL);
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 2);
    })
    .await;
}

#[tokio::test]
async fn each_route_keeps_its_body_limit_and_the_address_checks_and_a_refused_body_uses_no_state() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        // The body `{}`, padded with white space to the limit, and one byte more.
        let fits = format!("{{}}{}", " ".repeat(NO_FIELDS_BODY - 2));
        let too_long = format!("{fits} ");
        for path in ["/api/v1/sign-in/options", "/api/v1/sign-out"] {
            let mut visitor = Browser::new(&browser.app, LOCAL);
            visitor.send(Method::POST, path, Some(too_long.clone())).await.assert_error(ApiError::BadRequest);
            let field = Some(r#"{"remember":true}"#.to_owned());
            visitor.send(Method::POST, path, field).await.assert_error(ApiError::BadRequest);
            let answer = visitor.send(Method::POST, path, Some(fits.clone())).await;
            assert!(answer.status.is_success(), "{path}: {}", answer.body);
        }
        assert_eq!(browser.me().await.status, StatusCode::OK);

        // The answer, padded inside the credential, which takes members it does not know.
        let options = browser.options().await;
        let answer = device.answer(&options, &LOCAL.origin());
        let padded = |size: usize| {
            let mut credential = serde_json::to_value(&answer).unwrap();
            credential.as_object_mut().expect("an object").insert("pad".to_owned(), serde_json::json!(""));
            let bare = serde_json::json!({ "credential": credential }).to_string().len();
            credential
                .as_object_mut()
                .expect("an object")
                .insert("pad".to_owned(), serde_json::json!("x".repeat(size - bare)));
            serde_json::json!({ "credential": credential }).to_string()
        };
        browser.answer_with_body(padded(SIGN_IN_BODY + 1)).await.assert_error(ApiError::BadRequest);
        // Another site's page, or another host: refused before anything is read.
        let mut foreign = browser.request(Method::POST, "/api/v1/sign-in", Some(padded(SIGN_IN_BODY)));
        foreign.headers_mut().insert(ORIGIN, "https://evil.example".parse().unwrap());
        browser.send_request(foreign).await.assert_error(ApiError::WrongOrigin);
        let mut elsewhere = browser.request(Method::POST, "/api/v1/sign-in", Some(padded(SIGN_IN_BODY)));
        elsewhere.headers_mut().insert(HOST, "localhost.evil.example".parse().unwrap());
        browser.send_request(elsewhere).await.assert_error(ApiError::WrongHost);
        // None of them used the state: the answer at the limit signs in.
        assert_signed_in(&browser.answer_with_body(padded(SIGN_IN_BODY)).await, LOCAL);

        // A sign-out from another site's page is refused, and the browser stays signed in.
        let mut forged = browser.request(Method::POST, "/api/v1/sign-out", Some("{}".to_owned()));
        forged.headers_mut().insert(ORIGIN, "https://evil.example".parse().unwrap());
        browser.send_request(forged).await.assert_error(ApiError::WrongOrigin);
        let mut opaque = browser.request(Method::POST, "/api/v1/sign-out", Some("{}".to_owned()));
        opaque.headers_mut().insert(ORIGIN, "null".parse().unwrap());
        browser.send_request(opaque).await.assert_error(ApiError::WrongOrigin);
        let mut elsewhere = browser.request(Method::GET, "/api/v1/me", None);
        elsewhere.headers_mut().insert(HOST, "localhost.evil.example".parse().unwrap());
        browser.send_request(elsewhere).await.assert_error(ApiError::WrongHost);
        assert_eq!(browser.me().await.status, StatusCode::OK);
        assert_eq!(sessions(database).await.len(), 1);
    })
    .await;
}

#[tokio::test]
async fn before_the_claim_options_are_given_and_every_answer_is_refused() {
    with_database(async |database| {
        let app = app_of(database, false);
        let mut browser = Browser::new(&app, LOCAL);
        let mut device = another_device(LOCAL);
        let options = browser.options().await;
        let answer = device.answer(&options, &LOCAL.origin());
        browser.answer_with(&answer).await.assert_error(ApiError::SignInRefused);
        browser.me().await.assert_error(ApiError::NotSignedIn);
        let out = browser.sign_out().await;
        assert_eq!(out.status, StatusCode::NO_CONTENT);
        assert_eq!(out.header("set-cookie"), "observatory-session=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict");
        assert_eq!(audit::read_after(&database.app, None, 10).await.unwrap().len(), 0);
    })
    .await;
}

#[tokio::test]
async fn neither_the_log_nor_the_audit_log_holds_a_challenge_credential_signature_or_token() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let options = browser.options().await;
        let sealed_options = browser.cookie("observatory-sign-in").unwrap().to_owned();
        let answer = device.answer(&options, &LOCAL.origin());
        let mut forged = answer.clone();
        if let Some(last) = forged.response.signature.last_mut() {
            *last ^= 1;
        }
        let mut stranger = Browser::new(&browser.app, LOCAL);
        let stranger_options = stranger.options().await;
        let mut forged_for_stranger = device.answer(&stranger_options, &LOCAL.origin());
        forged_for_stranger.response.signature.clone_from(&forged.response.signature);
        stranger.answer_with(&forged_for_stranger).await.assert_error(ApiError::SignInRefused);
        assert_signed_in(&browser.answer_with(&answer).await, LOCAL);
        let session_token = browser.cookie("observatory-session").unwrap().to_owned();
        assert_eq!(browser.me().await.status, StatusCode::OK);
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);

        let digest = SessionToken::from_cookie_value(&session_token).unwrap().digest();
        let secrets = [
            URL_SAFE_NO_PAD.encode(&options.challenge),
            sealed_options,
            session_token,
            hex(&digest),
            URL_SAFE_NO_PAD.encode(&device.credential),
            hex(&device.credential),
            URL_SAFE_NO_PAD.encode(&answer.response.signature),
            URL_SAFE_NO_PAD.encode(&forged.response.signature),
            URL_SAFE_NO_PAD.encode(&answer.response.client_data_json),
            URL_SAFE_NO_PAD.encode(&answer.response.authenticator_data),
        ];
        let logged = lines.text();
        assert!(logged.contains("a sign-in was refused"), "the test reads the lines");
        let audit_log: Vec<String> =
            query_scalar("SELECT a::text FROM audit_event a").fetch_all(&database.app).await.unwrap();
        let audit_log = audit_log.join("\n");
        for secret in secrets {
            assert!(!logged.contains(&secret), "the log holds {secret}");
            assert!(!audit_log.contains(&secret), "the audit log holds {secret}");
        }
        // The client data's challenge, as the browser wrote it, is the first secret above.
        let client_data: serde_json::Value = serde_json::from_slice(&answer.response.client_data_json).unwrap();
        assert_eq!(
            client_data.get("challenge").and_then(serde_json::Value::as_str),
            Some(URL_SAFE_NO_PAD.encode(&options.challenge).as_str())
        );
    })
    .await;
}

/// Signs in with `device` on `browser`, with the recovery code `typed`: new options, the passkey's
/// answer to them, and the server's answer.
async fn sign_in_with_code(device: &mut Device, browser: &mut Browser, typed: &str) -> Answer {
    let options = browser.options().await;
    let answer = device.answer(&options, &browser.site.origin());
    browser.answer_with_code(&answer, typed).await
}

/// Makes a set of recovery codes for `account`, as phase 3 will for the recovery kit, and gives
/// each as it is shown.
async fn recovery_codes(database: &TestDatabase, account: Uuid) -> Vec<String> {
    let mut transaction = database.app.begin().await.expect("a transaction begins");
    let codes = recovery::make_set(&mut transaction, account).await.expect("the set is made");
    transaction.commit().await.expect("the set is saved");
    codes.iter().map(RecoveryCode::reveal).collect()
}

/// How many recovery codes of `account` are unused.
async fn unused_codes(database: &TestDatabase, account: Uuid) -> i64 {
    query_scalar("SELECT count(*) FROM recovery_code WHERE account_id = $1 AND used_at IS NULL")
        .bind(account)
        .fetch_one(&database.app)
        .await
        .expect("the codes are counted")
}

/// How many events of the audit log are flagged.
async fn flagged_events(database: &TestDatabase) -> i64 {
    query_scalar("SELECT count(*) FROM audit_event WHERE flagged")
        .fetch_one(&database.app)
        .await
        .expect("the flagged events are counted")
}

/// The word `reason` of each event `account.emergency_sign_in`, in order, or `signed_in` for one
/// that signed the person in. Asserts that each is flagged, and comes from a visitor when it was
/// refused and from the person when it signed in.
async fn emergency_attempts(database: &TestDatabase, account: Uuid) -> Vec<String> {
    let person: Uuid = query_scalar("SELECT person_id FROM account WHERE id = $1")
        .bind(account)
        .fetch_one(&database.app)
        .await
        .expect("the account has a person");
    events_of(database, Action::EmergencySignIn)
        .await
        .iter()
        .map(|recorded| {
            assert!(recorded.event.is_flagged());
            assert_eq!(recorded.event.target(), Some(Target::new(TargetKind::Account, account)));
            match (recorded.event.origin(), fact(recorded, "reason")) {
                (Origin::Api { caller: Caller::Visitor, .. }, Some(Value::Word(reason))) => {
                    // The last refusal that is recorded in a period says so, with one fact more.
                    let own: Vec<&str> =
                        facts(recorded).into_iter().filter(|name| *name != "later_refusals_not_recorded").collect();
                    assert_eq!(own, ["passkey", "reason"]);
                    reason.as_str().to_owned()
                }
                (Origin::Api { caller: Caller::Person { id, acting_as: None }, .. }, None) => {
                    assert_eq!(id, person);
                    "signed_in".to_owned()
                }
                // A word that no reason has, so that the test that compares the words shows it.
                other => format!("{other:?}"),
            }
        })
        .collect()
}

/// Asserts that neither the lines of the log, the audit log nor the table of the recovery codes
/// holds one of `texts`, codes as they are shown or typed, in any case, with hyphens, spaces or
/// neither.
async fn assert_no_code_is_kept(database: &TestDatabase, lines: &Lines, texts: impl Iterator<Item = &String>) {
    let logged = lines.text();
    assert!(!logged.is_empty(), "the test reads the lines");
    let audit_log: Vec<String> =
        query_scalar("SELECT a::text FROM audit_event a").fetch_all(&database.app).await.expect("the events are read");
    let stored: Vec<String> =
        query_scalar("SELECT c::text FROM recovery_code c").fetch_all(&database.app).await.expect("the codes are read");
    assert_eq!(stored.len(), CODES_IN_A_SET);
    let kept = [logged.to_lowercase(), audit_log.join("\n").to_lowercase(), stored.join("\n").to_lowercase()];
    for text in texts {
        let small = text.trim().to_lowercase();
        for form in [small.replace(' ', "-"), small.replace('-', " "), small.replace([' ', '-'], "")] {
            for (place, held) in ["the log", "the audit log", "the table"].into_iter().zip(&kept) {
                assert!(!held.contains(&form), "{place} holds a code");
            }
        }
    }
}

/// Check 2.3 of the plan, with the code that signs in: with the setting on, the passkey alone is
/// refused, a wrong code is refused, a used code is refused, the right one signs in, and the audit
/// log holds exactly one flagged event for each attempt, read once the requests have ended.
#[tokio::test]
async fn while_single_sign_on_works_the_emergency_account_needs_its_passkey_and_an_unused_recovery_code() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, mut browser) = claim(database, LOCAL).await;
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        let codes = Box::pin(recovery_codes(database, device.account)).await;
        let mut shown = codes.iter();
        let mut next = || shown.next().expect("a set has ten codes");
        let (first, second, third) = (next(), next(), next());
        assert_eq!(i64::try_from(codes.len()).unwrap(), unused_codes(database, device.account).await);

        // While single sign-on does not work, the passkey is every proof: a code is ignored, and
        // not used up.
        assert_signed_in(&Box::pin(sign_in_with_code(&mut device, &mut browser, first)).await, LOCAL);
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        assert_eq!(unused_codes(database, device.account).await, 10);
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 1);
        let counter = stored_counter(database, &device).await;
        // The flagged events so far are the claim's: no sign-in was an emergency sign-in.
        let flagged_before = flagged_events(database).await;
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 0);
        query("UPDATE setting SET single_sign_on_works = true").execute(&database.app).await.unwrap();

        // The passkey alone; a code that is none of the account's; the first four symbols of a code
        // with others after them; a code with one symbol changed; and texts that are no code.
        Box::pin(sign_in(&mut device, &mut browser)).await.assert_error(ApiError::RecoveryCodeRequired);
        let found_and_wrong = format!("{}-0000-0000-0000", first.get(..4).unwrap());
        let last_changed = format!("{}{}", first.get(..18).unwrap(), if first.ends_with('0') { '1' } else { '0' });
        let too_long = format!("{first}{}", "-".repeat(46));
        let wrong = [
            "ZZZZ-ZZZZ-ZZZZ-ZZZZ",
            &found_and_wrong,
            &last_changed,
            "not a code",
            "",
            first.get(..9).unwrap(),
            &too_long,
        ];
        for typed in wrong {
            let refused = Box::pin(sign_in_with_code(&mut device, &mut browser, typed)).await;
            refused.assert_error(ApiError::RecoveryCodeWrong);
        }
        // None of them signed anybody in, wrote the passkey's counter or used a code up.
        assert_eq!(sessions(database).await.len(), 0);
        browser.me().await.assert_error(ApiError::NotSignedIn);
        assert_eq!(stored_counter(database, &device).await, counter);
        assert_eq!(unused_codes(database, device.account).await, 10);

        // The passkey and an unused code, typed in small letters with spaces: signed in.
        let options = browser.options().await;
        let answer = device.answer(&options, &LOCAL.origin());
        let typed = format!("  {}  ", first.to_lowercase().replace('-', " "));
        let signed_in = browser.answer_with_code(&answer, &typed).await;
        assert_signed_in(&signed_in, LOCAL);
        assert_eq!(browser.me().await.body, ME);
        assert_eq!(stored_counter(database, &device).await, counter_of(&answer));
        assert_eq!(unused_codes(database, device.account).await, 9);
        // The same answer and code sent again are no new attempt: the options worked once.
        browser.answer_with_code(&answer, &typed).await.assert_error(ApiError::SignInExpired);

        // The event of the sign-in takes the place of `account.signed_in`, and names the code's row.
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 1);
        let emergency = events_of(database, Action::EmergencySignIn).await;
        let event = emergency.last().unwrap();
        assert_eq!(facts(event), ["backed_up", "passkey", "recovery_code", "recovery_codes_left", "session"]);
        let used: Vec<Uuid> = query_scalar("SELECT id FROM recovery_code WHERE used_at IS NOT NULL")
            .fetch_all(&database.app)
            .await
            .unwrap();
        assert_eq!(fact(event, "recovery_code").map(|id| vec![id]), Some(used.into_iter().map(Value::Id).collect()));
        assert_eq!(fact(event, "recovery_codes_left"), Some(Value::Number(9)));
        assert_eq!(fact(event, "session"), sessions(database).await.first().copied().map(Value::Id));

        // A used code is refused, however it is typed; another code of the set signs in, and the
        // sign-in ends the browser's earlier session and names it.
        for typed in [first.as_str(), typed.as_str()] {
            let refused = Box::pin(sign_in_with_code(&mut device, &mut browser, typed)).await;
            refused.assert_error(ApiError::RecoveryCodeWrong);
        }
        assert_eq!(unused_codes(database, device.account).await, 9);
        let earlier = sessions(database).await;
        assert_signed_in(&Box::pin(sign_in_with_code(&mut device, &mut browser, second)).await, LOCAL);
        assert_eq!(unused_codes(database, device.account).await, 8);
        let emergency = events_of(database, Action::EmergencySignIn).await;
        let event = emergency.last().unwrap();
        assert_eq!(fact(event, "ended_session"), earlier.first().copied().map(Value::Id));
        assert_eq!(fact(event, "recovery_codes_left"), Some(Value::Number(8)));
        assert_eq!(sessions(database).await.len(), 1);

        // An account without the emergency mark needs no code: one that it sends, a code of the
        // emergency account, is ignored and not used up.
        let mut grace = another_account(database, LOCAL).await;
        let mut other = Browser::new(&browser.app, LOCAL);
        assert_signed_in(&Box::pin(sign_in_with_code(&mut grace, &mut other, third)).await, LOCAL);
        assert_eq!(unused_codes(database, device.account).await, 8);
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 2);

        // Every request has ended: the audit log holds exactly one flagged event for each attempt
        // of the emergency account, in their order, and none for anything else.
        let mut expected = vec!["recovery_code_needed"];
        expected.extend(wrong.map(|_| "recovery_code_wrong"));
        expected.extend(["signed_in", "recovery_code_wrong", "recovery_code_wrong", "signed_in"]);
        assert_eq!(emergency_attempts(database, device.account).await, expected);
        let flagged = flagged_events(database).await.checked_sub(flagged_before);
        assert_eq!(flagged, i64::try_from(expected.len()).ok());

        // Neither the log, the audit log nor the table of the codes holds a code, or what was typed.
        let typed = [typed, found_and_wrong, last_changed];
        assert_no_code_is_kept(database, &lines, codes.iter().chain(&typed)).await;
    })
    .await;
}

/// A second passkey of the emergency account, which the test writes as a later phase would: with
/// it two sign-ins of the account do not wait for one passkey's row.
async fn second_passkey(database: &TestDatabase, account: Uuid, site: Site) -> Device {
    let party = site.party();
    let (mut options, registration) =
        party.start_registration(account, "ada@northwind.example", "Ada Byron").expect("options");
    if let Some(selection) = options.authenticator_selection.as_mut() {
        selection.require_resident_key = false;
    }
    let mut soft = SoftPasskey::new(true);
    let made = soft
        .do_registration(site.origin(), CreationChallengeResponse { public_key: *options })
        .expect("the software passkey makes a passkey");
    let new = party.finish_registration(&made, &registration).expect("the passkey passes");
    query("INSERT INTO passkey (account_id, credential_id, credential) VALUES ($1, $2, $3)")
        .bind(account)
        .bind(new.credential_id())
        .bind(Json(new.stored()))
        .execute(&database.app)
        .await
        .expect("the passkey is written");
    Device { soft, credential: new.credential_id().to_vec(), account }
}

/// Sends the answer `answer` with the recovery code `typed` from `browser`, in a task of its own.
fn spawn_answer_with_code(mut browser: Browser, answer: Assertion, typed: String) -> tokio::task::JoinHandle<Answer> {
    tokio::spawn(async move { browser.answer_with_code(&answer, &typed).await })
}

#[tokio::test]
async fn of_two_sign_ins_at_once_with_one_recovery_code_exactly_one_passes() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        let mut spare = Box::pin(second_passkey(database, device.account, LOCAL)).await;
        let codes = Box::pin(recovery_codes(database, device.account)).await;
        query("UPDATE setting SET single_sign_on_works = true").execute(&database.app).await.unwrap();
        let origin = LOCAL.origin();
        let mut superuser = database.as_superuser().await;
        // With two passkeys the two wait for the lock of the code's row; with one passkey for the
        // lock of the passkey's row, the earlier answer first, so that the counter refuses neither.
        for (code, two_passkeys) in codes.iter().zip([true, false]) {
            let (mut first, mut second) = (Browser::new(&browser.app, LOCAL), Browser::new(&browser.app, LOCAL));
            let (first_options, second_options) = (first.options().await, second.options().await);
            let earlier = device.answer(&first_options, &origin);
            let later = if two_passkeys { &mut spare } else { &mut device }.answer(&second_options, &origin);
            let before = sessions(database).await.len();
            hold_every_row_of(&mut superuser, if two_passkeys { "recovery_code" } else { "passkey" }).await;
            let one = spawn_answer_with_code(first, earlier, code.clone());
            database.until_sessions_wait_for_locks(1).await;
            let two = spawn_answer_with_code(second, later, code.clone());
            database.until_sessions_wait_for_locks(2).await;
            sqlx::Executor::execute(&mut superuser, "COMMIT").await.unwrap();
            let (one, two) = (one.await.unwrap(), two.await.unwrap());
            let (passed, refused) = if one.status == StatusCode::OK { (one, two) } else { (two, one) };
            assert_signed_in(&passed, LOCAL);
            refused.assert_error(ApiError::RecoveryCodeWrong);
            assert_eq!(sessions(database).await.len(), before + 1);
        }
        // Two codes are used, each once, and each attempt is one event.
        assert_eq!(unused_codes(database, device.account).await, 8);
        let mut attempts = emergency_attempts(database, device.account).await;
        attempts.sort_unstable();
        assert_eq!(attempts, ["recovery_code_wrong", "recovery_code_wrong", "signed_in", "signed_in"]);
        assert_eq!(events_of(database, Action::SignedIn).await.len(), 0);
    })
    .await;
}

#[tokio::test]
async fn a_new_set_ends_the_codes_left_of_the_old_one_and_a_code_is_one_account_s_and_stays_unused_after_a_rollback() {
    with_database(async |database| {
        let (device, _browser) = claim(database, LOCAL).await;
        let grace = another_account(database, LOCAL).await;
        let old = Box::pin(recovery_codes(database, device.account)).await;
        let others = Box::pin(recovery_codes(database, grace.account)).await;
        let new = Box::pin(recovery_codes(database, device.account)).await;
        // Each code is stored as an Argon2id hash alone, and the old set's are written as used.
        let hashes: i64 =
            query_scalar("SELECT count(*) FROM recovery_code WHERE code_hash LIKE '$argon2id$v=19$m=19456,t=2,p=1$%'")
                .fetch_one(&database.app)
                .await
                .unwrap();
        assert_eq!(hashes, 30);
        assert_eq!(unused_codes(database, device.account).await, 10);
        assert_eq!(unused_codes(database, grace.account).await, 10);
        let mut all: Vec<&String> = old.iter().chain(&others).chain(&new).collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 30);

        let read = |typed: &String| RecoveryCode::read(typed).expect("a code as shown reads back");
        let mut transaction = database.app.begin().await.unwrap();
        // A code of the old set, and a code of another account, are none of this account's.
        for typed in old.iter().chain(&others) {
            assert_eq!(recovery::use_up(&mut transaction, device.account, read(typed)).await.unwrap(), None);
        }
        // A code of the new set is used up once, by its account alone.
        let code = new.first().unwrap();
        assert_eq!(recovery::use_up(&mut transaction, grace.account, read(code)).await.unwrap(), None);
        let used = recovery::use_up(&mut transaction, device.account, read(code)).await.unwrap();
        assert!(used.is_some());
        assert_eq!(recovery::use_up(&mut transaction, device.account, read(code)).await.unwrap(), None);
        assert_eq!(recovery::unused(&mut transaction, device.account).await.unwrap(), 9);
        // A transaction that is rolled back, as a sign-in that fails after the use is, leaves the
        // code unused.
        transaction.rollback().await.unwrap();
        assert_eq!(unused_codes(database, device.account).await, 10);
        let mut transaction = database.app.begin().await.unwrap();
        assert_eq!(recovery::use_up(&mut transaction, device.account, read(code)).await.unwrap(), used);
        transaction.commit().await.unwrap();
        assert_eq!(unused_codes(database, device.account).await, 9);
        assert_eq!(unused_codes(database, grace.account).await, 10);

        // An account that does not exist gets no set, and a fault, not a refusal.
        let mut transaction = database.app.begin().await.unwrap();
        let made = recovery::make_set(&mut transaction, Uuid::from_u128(7)).await;
        assert!(matches!(made, Err(recovery::Fault::Database(_))), "{made:?}");
        transaction.rollback().await.unwrap();
        // No act on a code writes an audit event: the sign-in records the use.
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 0);
    })
    .await;
}
/// Makes a set of recovery codes for `account` under the cost `parameters`, as a program whose
/// constant had that cost would have, and gives each as it is shown.
async fn recovery_codes_with(
    database: &TestDatabase,
    account: Uuid,
    parameters: (u32, u32, u32, usize),
) -> Vec<String> {
    let mut transaction = database.app.begin().await.expect("a transaction begins");
    let codes = recovery::make_set_with(&mut transaction, account, parameters).await.expect("the set is made");
    transaction.commit().await.expect("the set is saved");
    codes.iter().map(RecoveryCode::reveal).collect()
}

/// A recovery code lies in a kit for years, and the cost of new hashes changes in that time. A
/// code made under another cost than the program's own must be found and must sign in; a row whose
/// cost is above what the program checks must never be checked.
#[tokio::test]
async fn a_recovery_code_made_under_another_cost_than_the_program_s_still_signs_in_and_a_planted_cost_is_not_checked() {
    with_database(async |database| {
        let (mut device, mut browser) = claim(database, LOCAL).await;
        let account = device.account;
        assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
        query("UPDATE setting SET single_sign_on_works = true").execute(&database.app).await.unwrap();
        let (memory, passes, lanes, output) = recovery::PARAMETERS;
        // The cost of another day: the constant of the program that made the codes was not today's.
        let other = (memory.saturating_mul(2), passes.saturating_add(1), lanes, output);
        let mut last = Vec::new();
        for parameters in [other, recovery::PARAMETERS] {
            let codes = Box::pin(recovery_codes_with(database, account, parameters)).await;
            let (memory, passes, lanes, _) = parameters;
            let stored: i64 =
                query_scalar("SELECT count(*) FROM recovery_code WHERE used_at IS NULL AND starts_with(code_hash, $1)")
                    .bind(format!("$argon2id$v=19$m={memory},t={passes},p={lanes}$"))
                    .fetch_one(&database.app)
                    .await
                    .unwrap();
            assert_eq!(stored, 10, "{parameters:?}");
            let code = codes.first().expect("a set has ten codes");
            // The code is found whatever its cost, and its hash decides: another proving part fails.
            let found_and_wrong = format!("{}-0000-0000-0000", code.get(..4).unwrap());
            let refused = Box::pin(sign_in_with_code(&mut device, &mut browser, &found_and_wrong)).await;
            refused.assert_error(ApiError::RecoveryCodeWrong);
            assert_signed_in(&Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await, LOCAL);
            assert_eq!(unused_codes(database, account).await, 9, "{parameters:?}");
            assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
            last = codes;
        }

        // A planted row with the salt of an unused code and a memory cost of 4 GiB: the sign-in
        // ends on a fault at once, and argon2 is never asked for that memory.
        let code = last.get(1).expect("a set has ten codes");
        let salt = RecoveryCode::read(code).unwrap().found_by(account);
        query(
            "INSERT INTO recovery_code (account_id, code_hash, made_at) VALUES ($1, $2, now() + interval '1 second')",
        )
        .bind(account)
        .bind(format!("$argon2id$v=19$m=4194304,t=2,p=1${salt}${}", "A".repeat(43)))
        .execute(&mut database.as_owner().await)
        .await
        .unwrap();
        let log = keep_the_lines_of_this_thread();
        Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await.assert_error(ApiError::Internal);
        assert!(log.text().contains("a cost outside what this program checks"), "{}", log.text());
        assert_eq!(sessions(database).await.len(), 0);
    })
    .await;
}

/// The emergency account of a claimed install, signed out, with a set of recovery codes, while
/// single sign-on works: its passkey, a browser, and the codes as they are shown.
async fn emergency_account(database: &TestDatabase) -> (Device, Browser, Vec<String>) {
    let (device, mut browser) = Box::pin(claim(database, LOCAL)).await;
    assert_eq!(browser.sign_out().await.status, StatusCode::NO_CONTENT);
    let codes = Box::pin(recovery_codes(database, device.account)).await;
    query("UPDATE setting SET single_sign_on_works = true")
        .execute(&database.app)
        .await
        .expect("the setting is written");
    (device, browser, codes)
}

/// An emergency sign-in whose passkey passed must leave a flagged event also when it ends without
/// an answer about its code. Here the memory of answers that passed is full: the sign-in is busy.
#[tokio::test]
async fn an_emergency_sign_in_that_finds_the_memory_of_used_answers_full_is_busy_and_leaves_one_flagged_event() {
    with_database(async |database| {
        let (mut device, _browser, codes) = Box::pin(emergency_account(database)).await;
        let mut grace = another_account(database, LOCAL).await;
        let code = codes.first().expect("a set has ten codes");
        let party = LOCAL.party();
        // A memory with no room: every answer that passes finds it full.
        let sealer = Sealer::with_room(0);
        let attempt = async |device: &mut Device, request: u128| {
            let offered = sign_in::options(&party, &sealer).expect("options are made");
            let answer = device.answer(&offered.options, &LOCAL.origin());
            let presented = Presented::new(Box::new(answer), Typed::read(Some(code)));
            let cookies = Cookies::new(offered.sealed, None);
            Box::pin(sign_in::finish(&database.app, &party, &sealer, cookies, presented, Uuid::from_u128(request))).await
        };
        let ended = attempt(&mut device, 1).await;
        assert!(matches!(ended, Err(SignInError::Refused(Refusal::Busy))), "{ended:?}");
        assert_eq!(emergency_attempts(database, device.account).await, ["not_finished"]);
        let events = events_of(database, Action::EmergencySignIn).await;
        let event = events.first().expect("the attempt left an event");
        assert!(matches!(event.event.origin(), Origin::Api { request_id, caller: Caller::Visitor } if request_id == Uuid::from_u128(1)));
        assert_eq!(facts(event), ["passkey", "reason"]);
        // Nothing of the sign-in was written.
        assert_eq!(unused_codes(database, device.account).await, 10);
        assert_eq!(sessions(database).await.len(), 0);
        // An account without the emergency mark is busy too, and leaves no event: its sign-in was
        // no attempt on the emergency account.
        let ended = attempt(&mut grace, 2).await;
        assert!(matches!(ended, Err(SignInError::Refused(Refusal::Busy))), "{ended:?}");
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 1);
    })
    .await;
}

/// Here the sign-in waits for the lock of its recovery code for longer than it may.
#[tokio::test]
async fn an_emergency_sign_in_that_waits_too_long_for_the_lock_of_its_code_is_busy_and_leaves_one_flagged_event() {
    with_database(async |database| {
        let (mut device, mut browser, codes) = Box::pin(emergency_account(database)).await;
        let code = codes.first().expect("a set has ten codes");
        let mut superuser = database.as_superuser().await;
        hold_every_row_of(&mut superuser, "recovery_code").await;
        Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await.assert_error(ApiError::SignInBusy);
        sqlx::Executor::execute(&mut superuser, "COMMIT").await.unwrap();
        assert_eq!(emergency_attempts(database, device.account).await, ["not_finished"]);
        assert_eq!(unused_codes(database, device.account).await, 10);
        assert_eq!(sessions(database).await.len(), 0);
        // The code was not used up: it signs in, and that attempt has its own event.
        assert_signed_in(&Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await, LOCAL);
        assert_eq!(emergency_attempts(database, device.account).await, ["not_finished", "signed_in"]);
    })
    .await;
}

/// Here a statement of the sign-in fails after the code passed, and then the commit does. Last,
/// the audit log itself takes no event: the answer stays what it was, and the log names both
/// failures.
#[tokio::test]
async fn an_emergency_sign_in_that_fails_at_a_statement_or_at_its_commit_leaves_one_flagged_event_each() {
    with_database(async |database| {
        let (mut device, mut browser, codes) = Box::pin(emergency_account(database)).await;
        let code = codes.first().expect("a set has ten codes");
        for (kind, events) in [("INSERT", 1), ("COMMIT", 2)] {
            reset::fail_at(database, "session", kind).await;
            Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await.assert_error(ApiError::Internal);
            reset::fail_no_more(database, "session").await;
            assert_eq!(emergency_attempts(database, device.account).await, ["not_finished"].repeat(events), "{kind}");
            // The sign-in rolled back: the code is unused, and nobody is signed in.
            assert_eq!(unused_codes(database, device.account).await, 10, "{kind}");
            assert_eq!(sessions(database).await.len(), 0, "{kind}");
        }

        reset::fail_at(database, "audit_event", "INSERT").await;
        let lines = keep_the_lines_of_this_thread();
        Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await.assert_error(ApiError::Internal);
        reset::fail_no_more(database, "audit_event").await;
        let logged = lines.text();
        assert!(logged.contains("a request failed on a fault"), "{logged}");
        assert!(logged.contains("an emergency sign-in did not finish"), "{logged}");
        assert!(logged.contains("its audit event could not be recorded"), "{logged}");
        assert!(!logged.contains(code.as_str()), "the log holds the code");
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 2);
        assert_eq!(unused_codes(database, device.account).await, 10);

        // The code still signs in.
        assert_signed_in(&Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await, LOCAL);
        let expected = ["not_finished", "not_finished", "signed_in"];
        assert_eq!(emergency_attempts(database, device.account).await, expected);
    })
    .await;
}

/// A name of a standby that the test's server never has. A commit that asks for a synchronous
/// standby (`synchronous_commit = on`) then waits for it for good, after the transaction is saved
/// on this server.
const NO_STANDBY: &str = "a_standby_that_is_never_there";

/// Makes the commit of every transaction that adds a row to `session` succeed on the database and
/// then wait, with its answer unsent, until [`lose_the_answer_of_the_waiting_commit`] ends its
/// connection: the commit that succeeded with an answer that never came.
///
/// PostgreSQL saves a transaction locally before it waits for a synchronous standby, and a
/// connection that is ended during that wait gets no answer, while the transaction stays saved.
/// So the server is told of a standby that does not exist, every session is told not to wait for
/// it (`synchronous_commit = local`, which changes nothing for the tests: there is no standby
/// either way), and a trigger of the test makes the one transaction of the sign-in wait.
///
/// The two settings are the whole server's, so the test runs alone (`with_database_alone`), and
/// [`wait_for_no_standby`] sets them right again. Says whether the server took the settings: when
/// it did not, they are set right again already.
async fn make_the_sign_in_s_commit_wait(database: &TestDatabase, superuser: &mut PgConnection) -> bool {
    let execute = async |connection: &mut PgConnection, statement: String| {
        sqlx::Executor::execute(connection, AssertSqlSafe(statement))
            .await
            .expect("the superuser changes the test's server");
    };
    execute(
        superuser,
        "CREATE FUNCTION test_waits_at_commit() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN PERFORM set_config('synchronous_commit', 'on', true); RETURN NEW; END $$"
            .to_owned(),
    )
    .await;
    execute(
        superuser,
        "CREATE TRIGGER test_waits_at_commit BEFORE INSERT ON session
         FOR EACH ROW EXECUTE FUNCTION test_waits_at_commit()"
            .to_owned(),
    )
    .await;
    execute(superuser, "ALTER SYSTEM SET synchronous_commit = 'local'".to_owned()).await;
    execute(superuser, format!("ALTER SYSTEM SET synchronous_standby_names = '{NO_STANDBY}'")).await;
    execute(superuser, "SELECT pg_reload_conf()".to_owned()).await;
    // The server takes the settings a moment after the reload. A probe says when: a commit of the
    // superuser that asks for the standby, which is seen to wait, and is then let go.
    let mut probe = database.as_superuser().await;
    execute(&mut probe, "SET synchronous_commit = on".to_owned()).await;
    let pid: i32 = query_scalar("SELECT pg_backend_pid()").fetch_one(&mut probe).await.expect("the probe has a pid");
    for _ in 0..200 {
        let probing = tokio::spawn(async move {
            // Only a transaction that wrote something waits at its commit: this one writes a
            // message that nothing reads.
            drop(
                sqlx::Executor::execute(&mut probe, "SELECT pg_logical_emit_message(true, 'observatory-test', '')")
                    .await,
            );
            probe
        });
        let mut waits = false;
        for _ in 0..25 {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            waits = waits_for_a_standby(superuser, Some(pid)).await.is_some();
            if waits || probing.is_finished() {
                break;
            }
        }
        if waits {
            // A cancelled wait lets the commit answer: the probe's transaction is saved locally.
            query("SELECT pg_cancel_backend($1)")
                .bind(pid)
                .execute(&mut *superuser)
                .await
                .expect("the probe is let go");
            drop(probing.await);
            return true;
        }
        probe = probing.await.expect("the probe's task ends");
    }
    wait_for_no_standby(superuser).await;
    false
}

/// The pid of a session of this database whose commit waits for a synchronous standby: the one of
/// `pid`, or any.
async fn waits_for_a_standby(superuser: &mut PgConnection, pid: Option<i32>) -> Option<i32> {
    query_scalar(
        "SELECT pid FROM pg_stat_activity
         WHERE datname = current_database() AND wait_event = 'SyncRep' AND ($1::int IS NULL OR pid = $1)",
    )
    .bind(pid)
    .fetch_optional(superuser)
    .await
    .expect("the superuser reads the sessions")
}

/// Waits until a commit of this database waits for the standby, and ends its connection: the
/// transaction is saved, and its answer never comes. Says whether a commit waited within 20 seconds.
async fn lose_the_answer_of_the_waiting_commit(superuser: &mut PgConnection) -> bool {
    for _ in 0..1000 {
        if let Some(pid) = waits_for_a_standby(superuser, None).await {
            query("SELECT pg_terminate_backend($1)")
                .bind(pid)
                .execute(&mut *superuser)
                .await
                .expect("the session is ended");
            return true;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    false
}

/// Sets the server's two settings right again, and takes the test's trigger off.
async fn wait_for_no_standby(superuser: &mut PgConnection) {
    for statement in [
        "ALTER SYSTEM RESET synchronous_standby_names",
        "ALTER SYSTEM RESET synchronous_commit",
        "SELECT pg_reload_conf()",
        "DROP TRIGGER test_waits_at_commit ON session",
    ] {
        sqlx::Executor::execute(&mut *superuser, statement).await.expect("the superuser sets the test's server right");
    }
}

/// The commit of an emergency sign-in succeeds on the database, and its answer is lost: the
/// connection ends while the server waits for it. The server takes the sign-in as not finished,
/// yet its transaction is saved, with its event. The attempt must leave that one event, and no
/// second one that says it did not finish.
///
/// The commit really succeeds and really reports a failure here, which the triggers of
/// `reset::fail_at` cannot do: they make a commit fail, and then nothing is saved.
#[tokio::test]
async fn an_emergency_sign_in_whose_commit_succeeded_and_whose_answer_was_lost_leaves_one_event_not_two() {
    with_database_alone(async |database| {
        let (mut device, mut browser, codes) = Box::pin(emergency_account(database)).await;
        let code = codes.first().expect("a set has ten codes").clone();
        let options = browser.options().await;
        let answer = device.answer(&options, &LOCAL.origin());
        let mut superuser = database.as_superuser().await;
        let waits = Box::pin(make_the_sign_in_s_commit_wait(database, &mut superuser)).await;
        assert!(waits, "the test's server never made a commit wait for the standby that does not exist");

        let flagged_before = flagged_events(database).await;
        let lines = keep_the_lines_of_this_thread();
        let signing_in = spawn_answer_with_code(browser.clone(), answer, code);
        let lost = lose_the_answer_of_the_waiting_commit(&mut superuser).await;
        let answered = signing_in.await.expect("the sign-in's task ends");
        wait_for_no_standby(&mut superuser).await;
        assert!(lost, "the sign-in's commit never waited: {} {}", answered.status, answered.body);

        // The server knows of no sign-in: the answer is a fault, logged, and sets no session.
        answered.assert_error(ApiError::NotReady);
        assert!(lines.text().contains("a request failed on a fault"), "{}", lines.text());
        // The database saved it all the same: the session, the code used up, and the event.
        assert_eq!(sessions(database).await.len(), 1);
        assert_eq!(unused_codes(database, device.account).await, 9);
        // One attempt, one event: the one that the sign-in's own transaction saved.
        assert_eq!(emergency_attempts(database, device.account).await, ["signed_in"]);
        assert_eq!(flagged_events(database).await, flagged_before.saturating_add(1));

        // A sign-in that truly saved nothing still leaves its event, beside that one.
        let second = codes.get(1).expect("a set has ten codes");
        reset::fail_at(database, "session", "COMMIT").await;
        Box::pin(sign_in_with_code(&mut device, &mut browser, second)).await.assert_error(ApiError::Internal);
        reset::fail_no_more(database, "session").await;
        assert_eq!(emergency_attempts(database, device.account).await, ["signed_in", "not_finished"]);
    })
    .await;
}

/// Beyond the cap of recorded refusals, an emergency sign-in whose passkey passed and which did
/// not finish leaves no event. It leaves the line of a refusal instead, with the word
/// `not_finished` and `recorded` false: its answer, `sign_in_busy`, has no line of its own.
#[tokio::test]
async fn beyond_the_cap_an_emergency_sign_in_that_did_not_finish_is_a_log_line_with_its_word_and_no_event() {
    with_database(async |database| {
        let (mut device, mut browser, codes) = Box::pin(emergency_account(database)).await;
        let code = codes.first().expect("a set has ten codes");
        let recorded = async || -> i64 {
            query_scalar("SELECT count(*) FROM audit_event WHERE action = 'account.emergency_sign_in'")
                .fetch_one(&database.app)
                .await
                .expect("the events are counted")
        };
        let lines = keep_the_lines_of_this_thread();
        let mut superuser = database.as_superuser().await;

        // Within the cap: the event, and no line.
        hold_every_row_of(&mut superuser, "recovery_code").await;
        Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await.assert_error(ApiError::SignInBusy);
        sqlx::Executor::execute(&mut superuser, "COMMIT").await.unwrap();
        assert_eq!(emergency_attempts(database, device.account).await, ["not_finished"]);
        assert_eq!(refusals(&lines), []);

        // The cap is reached: no event, and the line in its place.
        owners_emergency_sign_ins(database, device.account, None, RECORDED_EMERGENCY_REFUSALS - 1, "now()").await;
        assert_eq!(recorded().await, RECORDED_EMERGENCY_REFUSALS);
        hold_every_row_of(&mut superuser, "recovery_code").await;
        Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await.assert_error(ApiError::SignInBusy);
        sqlx::Executor::execute(&mut superuser, "COMMIT").await.unwrap();
        assert_eq!(recorded().await, RECORDED_EMERGENCY_REFUSALS);
        assert_eq!(refusals(&lines), [("not_finished".to_owned(), false)]);
        // The line names its request, and holds nothing that the browser sent.
        let logged = lines.text();
        let line = logged.lines().find(|line| line.contains("a sign-in was refused")).expect("the line is there");
        assert!(line.contains("\"request_id\""), "{line}");
        assert!(!logged.contains(code.as_str()), "the log holds the code");

        // A sign-in that ends on a fault beyond the cap has the same line, beside the fault's.
        reset::fail_at(database, "session", "INSERT").await;
        Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await.assert_error(ApiError::Internal);
        reset::fail_no_more(database, "session").await;
        assert_eq!(recorded().await, RECORDED_EMERGENCY_REFUSALS);
        assert_eq!(refusals(&lines), vec![("not_finished".to_owned(), false); 2]);
    })
    .await;
}

/// A code that is none of the account's.
const NO_CODE_OF_THE_ACCOUNT: &str = "ZZZZ-ZZZZ-ZZZZ-ZZZZ";

/// Q's decision of 2026-12-01: refused emergency sign-ins are recorded ten a day for an account,
/// the tenth says that later ones are not, and one that passes is always recorded.
#[tokio::test]
async fn refused_emergency_sign_ins_are_recorded_ten_a_day_the_tenth_says_so_and_one_that_passes_is_always_recorded() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, mut browser, codes) = Box::pin(emergency_account(database)).await;
        let code = codes.first().expect("a set has ten codes");
        // One refusal: without a code, or with a wrong one.
        let mut refuse = async |with_a_code: bool| {
            if with_a_code {
                let refused = Box::pin(sign_in_with_code(&mut device, &mut browser, NO_CODE_OF_THE_ACCOUNT)).await;
                refused.assert_error(ApiError::RecoveryCodeWrong);
            } else {
                Box::pin(sign_in(&mut device, &mut browser)).await.assert_error(ApiError::RecoveryCodeRequired);
            }
        };
        let said_so = |recorded: &Recorded| fact(recorded, "later_refusals_not_recorded");
        for with_a_code in [false, true, false, true, false, true, false, true, false] {
            refuse(with_a_code).await;
        }
        let events = events_of(database, Action::EmergencySignIn).await;
        assert_eq!(events.len(), 9);
        assert!(events.iter().all(|recorded| said_so(recorded).is_none()));

        // The tenth is recorded, and says that later ones of the period are not.
        refuse(true).await;
        let events = events_of(database, Action::EmergencySignIn).await;
        assert_eq!(events.len(), 10);
        let tenth = events.last().expect("the tenth is recorded");
        assert!(tenth.event.is_flagged());
        assert_eq!(facts(tenth), ["later_refusals_not_recorded", "passkey", "reason"]);
        assert_eq!(said_so(tenth), Some(Value::Flag(true)));
        assert_eq!(fact(tenth, "reason"), Some(Value::Word(Name::new("recovery_code_wrong"))));

        // The eleventh and the twelfth are refused as before, and are a log line only.
        refuse(false).await;
        refuse(true).await;
        assert_eq!(events_of(database, Action::EmergencySignIn).await.len(), 10);
        let logged = refusals(&lines);
        assert_eq!(logged.len(), 12);
        let recorded: Vec<bool> = logged.iter().map(|(_, recorded)| *recorded).collect();
        assert_eq!(recorded, [[true].repeat(10), [false].repeat(2)].concat());
        assert_eq!(logged.last().map(|(reason, _)| reason.as_str()), Some("recovery_code_wrong"));
        assert_eq!(logged.first().map(|(reason, _)| reason.as_str()), Some("recovery_code_needed"));

        // No count keeps the rightful person out, and a sign-in that passes is always recorded.
        drop(refuse);
        assert_signed_in(&Box::pin(sign_in_with_code(&mut device, &mut browser, code)).await, LOCAL);
        let events = events_of(database, Action::EmergencySignIn).await;
        assert_eq!(events.len(), 11);
        let signed_in = events.last().expect("the sign-in is recorded");
        assert!(signed_in.event.is_flagged());
        assert!(matches!(signed_in.event.origin(), Origin::Api { caller: Caller::Person { .. }, .. }));
        assert_eq!(fact(signed_in, "recovery_codes_left"), Some(Value::Number(9)));
        // And so is the next one, while a refusal after them still is not.
        let second = codes.get(1).expect("a set has ten codes");
        assert_signed_in(&Box::pin(sign_in_with_code(&mut device, &mut browser, second)).await, LOCAL);
        Box::pin(sign_in(&mut device, &mut browser)).await.assert_error(ApiError::RecoveryCodeRequired);
        let mut expected = ["recovery_code_needed", "recovery_code_wrong"].repeat(5);
        expected.extend(["signed_in", "signed_in"]);
        assert_eq!(emergency_attempts(database, device.account).await, expected);
    })
    .await;
}

/// Writes, as the owner, `count` events `account.emergency_sign_in` on `account` at the SQL `at`:
/// from a visitor, as a refused one is, or from the person `person`, as one that signed in is.
async fn owners_emergency_sign_ins(database: &TestDatabase, account: Uuid, person: Option<Uuid>, count: i64, at: &str) {
    let mut owner = database.logged_in_as_owner().await;
    query(AssertSqlSafe(format!(
        "INSERT INTO audit_event (action, flagged, actor, person_id, way_in, request_id, target_kind, target_id, at)
         SELECT 'account.emergency_sign_in', true, CASE WHEN $3::uuid IS NULL THEN 'visitor' ELSE 'person' END, $3,
                'api', gen_random_uuid(), 'account', $1, {at}
         FROM generate_series(1, $2)"
    )))
    .bind(account)
    .bind(count)
    .bind(person)
    .execute(&mut owner)
    .await
    .expect("the owner writes the events");
    drop(owner.close().await);
}

#[tokio::test]
async fn the_count_of_refused_emergency_sign_ins_looks_back_24_hours_counts_one_account_and_no_sign_in_that_passed() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let (mut device, mut browser, _codes) = Box::pin(emergency_account(database)).await;
        let account = device.account;
        let person: Uuid = query_scalar("SELECT person_id FROM account WHERE id = $1")
            .bind(account)
            .fetch_one(&database.app)
            .await
            .unwrap();
        let a_second_too_old = "now() - interval '24 hours' - interval '1 second'";
        // A full count a second too old, a full count of another account, and a full count of
        // sign-ins that passed today: none of them counts.
        owners_emergency_sign_ins(database, account, None, RECORDED_EMERGENCY_REFUSALS, a_second_too_old).await;
        owners_emergency_sign_ins(database, Uuid::from_u128(9), None, RECORDED_EMERGENCY_REFUSALS, "now()").await;
        owners_emergency_sign_ins(database, account, Some(person), RECORDED_EMERGENCY_REFUSALS, "now()").await;
        Box::pin(sign_in(&mut device, &mut browser)).await.assert_error(ApiError::RecoveryCodeRequired);
        // Two fewer than the count, a minute inside the day: with the one just recorded, one is left.
        let inside = "now() - interval '24 hours' + interval '1 minute'";
        owners_emergency_sign_ins(database, account, None, RECORDED_EMERGENCY_REFUSALS - 2, inside).await;
        Box::pin(sign_in(&mut device, &mut browser)).await.assert_error(ApiError::RecoveryCodeRequired);
        Box::pin(sign_in(&mut device, &mut browser)).await.assert_error(ApiError::RecoveryCodeRequired);
        let flags: Vec<bool> = refusals(&lines).into_iter().map(|(_, recorded)| recorded).collect();
        assert_eq!(flags, [true, true, false]);
        // The second of the three was the tenth of its day, and says so; the first does not.
        let said_so: Vec<bool> = query_scalar(
            "SELECT details ? 'later_refusals_not_recorded' FROM audit_event
             WHERE action = 'account.emergency_sign_in' AND details ? 'reason' ORDER BY id",
        )
        .fetch_all(&database.app)
        .await
        .unwrap();
        assert_eq!(said_so, [false, true]);
    })
    .await;
}

/// The reset of the first org admin (step D4), which uses this module's browser and passkey.
#[path = "reset.rs"]
mod reset;
