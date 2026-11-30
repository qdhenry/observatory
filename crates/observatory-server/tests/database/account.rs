//! Step D1 with a database: the first org admin's account, made through the two routes of step 2,
//! `POST /api/v1/setup/account/options` and `POST /api/v1/setup/account`, with the software
//! passkey of the passkey library, called in memory. With `claim.rs` this finishes check 2.2 of the
//! plan: two claims at the same moment end with exactly one account.
//!
//! Each test plays the browser: it hands the options to the software passkey, as a page hands them
//! to `navigator.credentials.create`, and sends back what the passkey made. The software passkey
//! keeps no discoverable credential and refuses to be asked for one, so the browser of these tests
//! asks it for an ordinary one. The server cannot see the difference, as no part of the answer says
//! it; a real browser's `credProps` is tested on its own.

use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, COOKIE, HOST, ORIGIN};
use axum::http::{Method, Request, StatusCode};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use observatory_server::audit::{self, Action, Caller, Name, Origin, PersonRole, Recorded, Target, TargetKind, Value};
use observatory_server::error::ApiError;
use observatory_server::http::{ACCOUNT_BODY, ACCOUNT_OPTIONS_BODY, AppState, Readiness, router};
use observatory_server::server::{self, ServeError};
use observatory_server::settings::PublicAddress;
use observatory_server::setup::account::{ROOM, account_of};
use observatory_server::setup::code::SetupCode;
use observatory_server::setup::ticket::{ClaimCookie, Token};
use observatory_server::setup::{self, ReplaceError};
use sha2::{Digest, Sha256};
use sqlx::types::Uuid;
use sqlx::{AssertSqlSafe, Connection, Executor, query, query_as, query_scalar};
use webauthn_authenticator_rs::WebauthnAuthenticator;
use webauthn_authenticator_rs::softpasskey::SoftPasskey;
use webauthn_rs::prelude::{CreationChallengeResponse, RegisterPublicKeyCredential, Url};
use webauthn_rs_proto::{CredProps, PublicKeyCredentialCreationOptions, UserVerificationPolicy};

use crate::claim::{Answer, app_of, call, get, new_code, open_code, owners_code, with_header};
use crate::support::{Lines, TestDatabase, keep_the_lines_of_this_thread, with_database};

/// The person's name, the work email and the company's name that the browsers of these tests type.
const NAME: &str = "Ada Byron";
const EMAIL: &str = "ada@northwind.example";
const COMPANY: &str = "Northwind Freight";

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

    /// The origin of the server's pages.
    fn origin(self) -> Url {
        Url::parse(if self.secure { "https://observatory.example.com" } else { "http://localhost" })
            .expect("the address is a URL")
    }

    /// The cookie of a claim ticket.
    const fn cookie(self) -> ClaimCookie {
        ClaimCookie::new(self.secure)
    }

    /// The router of a server at this address.
    fn app(self, database: &TestDatabase) -> Router {
        app_of(database, self.secure)
    }
}

/// A `POST` of `body` to `path` at `site`, with the cookies `cookies` when there are.
fn post(site: Site, path: &str, cookies: Option<&str>, body: String) -> Request<Body> {
    let mut request = Request::builder()
        .method(Method::POST)
        .uri(path)
        .header(HOST, site.host())
        .header(CONTENT_TYPE, "application/json");
    if let Some(cookies) = cookies {
        request = request.header(COOKIE, cookies);
    }
    request.body(Body::from(body)).expect("the request is valid")
}

/// The body of a request for options with these three fields.
fn fields(name: &str, email: &str, company: &str) -> String {
    serde_json::json!({ "name": name, "email": email, "organisation_name": company }).to_string()
}

/// The body of an answer with the new passkey `credential`.
fn answer_body(credential: &RegisterPublicKeyCredential) -> String {
    serde_json::json!({ "credential": credential }).to_string()
}

/// A browser of a test: the router that it talks to, its site, and its claim ticket.
#[derive(Clone)]
struct Browser {
    app: Router,
    site: Site,
    ticket: Token,
}

impl Browser {
    /// A browser that typed the open setup code `code` at step 1, and holds the ticket it got.
    async fn with_ticket(app: &Router, site: Site, code: &SetupCode) -> Self {
        let body = serde_json::json!({ "code": code.reveal() }).to_string();
        let answer = call(app, post(site, "/api/v1/setup/claim", None, body)).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        Self { app: app.clone(), site, ticket: answer.ticket(site.cookie()) }
    }

    /// The `cookie` header of this browser: its claim ticket.
    fn cookies(&self) -> String {
        format!("{}={}", self.site.cookie().name(), self.ticket.cookie_value())
    }

    /// Asks for the options of a passkey with the fields of these tests.
    async fn options(&self) -> Answer {
        self.options_with(&fields(NAME, EMAIL, COMPANY)).await
    }

    /// Asks for the options of a passkey with the body `body`.
    async fn options_with(&self, body: &str) -> Answer {
        call(&self.app, post(self.site, "/api/v1/setup/account/options", Some(&self.cookies()), body.to_owned())).await
    }

    /// Asks for options, and makes a passkey for them as a browser at the server's own origin does.
    async fn new_passkey(&self) -> RegisterPublicKeyCredential {
        let answer = self.options().await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        make_passkey(&options_of(&answer), self.site.origin())
    }

    /// Sends the new passkey `credential`.
    async fn send(&self, credential: &RegisterPublicKeyCredential) -> Answer {
        self.send_body(answer_body(credential)).await
    }

    /// Sends `body` as the answer of the passkey.
    async fn send_body(&self, body: String) -> Answer {
        call(&self.app, post(self.site, "/api/v1/setup/account", Some(&self.cookies()), body)).await
    }
}

/// The options that the answer `answer` holds, as a browser reads them.
fn options_of(answer: &Answer) -> PublicKeyCredentialCreationOptions {
    let json: serde_json::Value = serde_json::from_str(&answer.body).expect("the answer is JSON");
    serde_json::from_value(json.get("options").cloned().expect("the answer has options"))
        .expect("the options are what a browser reads")
}

/// A new passkey that a fresh software passkey makes for `options` on a page of `origin`, as
/// `navigator.credentials.create` does, after the browser changed the options with `change`.
fn make_passkey_changed(
    options: &PublicKeyCredentialCreationOptions,
    origin: Url,
    change: impl FnOnce(&mut PublicKeyCredentialCreationOptions),
) -> RegisterPublicKeyCredential {
    let mut options = options.clone();
    // The software passkey keeps no discoverable credential: see the module documentation.
    if let Some(selection) = options.authenticator_selection.as_mut() {
        selection.require_resident_key = false;
    }
    change(&mut options);
    // `true`: the software passkey says that it checked the person when the options ask for it.
    SoftPasskey::new(true)
        .do_registration(origin, CreationChallengeResponse { public_key: options })
        .expect("the software passkey makes a passkey")
}

/// A new passkey for `options` on a page of `origin`, the options as the server gave them.
fn make_passkey(options: &PublicKeyCredentialCreationOptions, origin: Url) -> RegisterPublicKeyCredential {
    make_passkey_changed(options, origin, |_| {})
}

/// The value of the cookie `name` that the answer sets, from its `set-cookie` headers.
fn cookie_set(answer: &Answer, name: &str) -> Option<String> {
    answer
        .headers
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|value| value.starts_with(&format!("{name}=")))
        .map(str::to_owned)
}

/// The counts of the rows that a claim writes: organisations, people, accounts, passkeys, role
/// grants, steps, sessions, used setup codes and events `install.claimed`.
async fn claim_rows(database: &TestDatabase) -> [i64; 9] {
    let counts: (i64, i64, i64, i64, i64, i64, i64, i64, i64) = query_as(
        "SELECT (SELECT count(*) FROM organisation), (SELECT count(*) FROM person), (SELECT count(*) FROM account),
                (SELECT count(*) FROM passkey), (SELECT count(*) FROM role_grant), (SELECT count(*) FROM setup_step),
                (SELECT count(*) FROM session), (SELECT count(*) FROM setup_code WHERE used_at IS NOT NULL),
                (SELECT count(*) FROM audit_event WHERE action = 'install.claimed')",
    )
    .fetch_one(&database.app)
    .await
    .expect("the rows are counted");
    <[i64; 9]>::from(counts)
}

/// Asserts that no part of a claim was written.
async fn assert_nothing_claimed(database: &TestDatabase) {
    assert_eq!(claim_rows(database).await, [0; 9], "nothing of a claim is written");
}

/// Asserts that exactly one claim was written whole.
async fn assert_claimed_once(database: &TestDatabase) {
    assert_eq!(claim_rows(database).await, [1, 1, 1, 1, 1, 2, 1, 1, 1], "exactly one claim is written");
}

/// Where setup stands for the cookies `cookies`.
async fn setup_state(app: &Router, site: Site, cookies: &str) -> String {
    let mut request = with_header(get("/api/v1/setup"), HOST, site.host());
    request.headers_mut().insert(COOKIE, cookies.parse().expect("the cookies are the value of a header"));
    let answer = call(app, request).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    answer.body
}

/// The events `install.claimed`, in order.
async fn claim_events(database: &TestDatabase) -> Vec<Recorded> {
    events_of(database, Action::InstallClaimed).await
}

/// The events of `action`, in order.
async fn events_of(database: &TestDatabase, action: Action) -> Vec<Recorded> {
    audit::read_after(&database.app, None, 1000)
        .await
        .expect("the events are read")
        .into_iter()
        .map(|read| read.expect("every event is readable"))
        .filter(|recorded| recorded.event.action() == action)
        .collect()
}

/// The answer of `GET /api/v1/setup` in row 2: not claimed, and a valid ticket.
const ROW_2: &str =
    r#"{"claimed":false,"claim_ticket":true,"signed_in":false,"organisation_name":null,"next_step":null}"#;

/// Asserts that `browser`'s code still works: its ticket is valid, and a new passkey claims the
/// install with it.
async fn assert_the_code_still_works(database: &TestDatabase, browser: &Browser) {
    assert_eq!(setup_state(&browser.app, browser.site, &browser.cookies()).await, ROW_2);
    let passkey = browser.new_passkey().await;
    let answer = browser.send(&passkey).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    assert_claimed_once(database).await;
}

/// The facts of the event `install.claimed`.
const FACTS: [&str; 11] = [
    "algorithm",
    "backed_up",
    "backup_eligible",
    "claim_ticket",
    "emergency",
    "organisation",
    "passkey",
    "role",
    "role_grant",
    "session",
    "setup_code",
];

#[tokio::test]
async fn a_software_passkey_creates_the_account_through_the_routes_and_signs_the_person_in() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let (code_id, _) = open_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let ticket: Uuid = query_scalar("SELECT id FROM claim_ticket").fetch_one(&database.app).await.unwrap();

        let options = browser.options().await;
        assert_eq!(options.status, StatusCode::OK, "{}", options.body);
        assert_eq!(options.header("cache-control"), "no-store");
        let passkey = make_passkey(&options_of(&options), LOCAL.origin());
        let answer = browser.send(&passkey).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        assert_eq!(answer.body, r#"{"session_expires_in_seconds":604800}"#);
        assert_eq!(answer.header("cache-control"), "no-store");

        // The browser is signed in, and holds no claim ticket any more.
        let session = cookie_set(&answer, "observatory-session").expect("the answer sets the session's cookie");
        assert!(session.ends_with("; Max-Age=604800; Path=/; HttpOnly; SameSite=Strict"), "{session}");
        let cleared = cookie_set(&answer, "observatory-claim").expect("the answer clears the ticket's cookie");
        assert_eq!(cleared, "observatory-claim=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict");
        let session_cookie = session.split(';').next().unwrap().to_owned();
        assert_eq!(
            setup_state(&app, LOCAL, &session_cookie).await,
            r#"{"claimed":true,"claim_ticket":false,"signed_in":true,"organisation_name":"Northwind Freight","next_step":null}"#
        );
        let status = call(&app, get("/api/v1/status")).await;
        assert_eq!(status.body, r#"{"claimed":true}"#);
        assert!(matches!(setup::replace_code(&database.app).await, Err(ReplaceError::AlreadyClaimed)));

        // What the claim wrote.
        assert_claimed_once(database).await;
        let (organisation, company): (Uuid, String) =
            query_as("SELECT id, name::text FROM organisation").fetch_one(&database.app).await.unwrap();
        assert_eq!(company, COMPANY);
        let (person, person_organisation, name, email): (Uuid, Uuid, String, String) =
            query_as("SELECT id, organisation_id, name::text, email FROM person").fetch_one(&database.app).await.unwrap();
        assert_eq!((person_organisation, name.as_str(), email.as_str()), (organisation, NAME, EMAIL));
        let (account, account_person, emergency): (Uuid, Uuid, bool) =
            query_as("SELECT id, person_id, emergency FROM account").fetch_one(&database.app).await.unwrap();
        assert_eq!((account, account_person, emergency), (account_of(code_id), person, true));
        let (passkey_id, passkey_account, credential_id): (Uuid, Uuid, Vec<u8>) =
            query_as("SELECT id, account_id, credential_id FROM passkey").fetch_one(&database.app).await.unwrap();
        assert_eq!((passkey_account, credential_id.as_slice()), (account, passkey.raw_id.as_slice()));
        let role: (Uuid, String, Option<Uuid>) =
            query_as("SELECT person_id, role::text, granted_by FROM role_grant").fetch_one(&database.app).await.unwrap();
        assert_eq!(role, (person, "org_admin".to_owned(), None));
        let used: (Option<Uuid>, bool) =
            query_as("SELECT used_by, used_at IS NOT NULL FROM setup_code WHERE id = $1").bind(code_id).fetch_one(&database.app).await.unwrap();
        assert_eq!(used, (Some(person), true));
        let steps: Vec<(String, String, Uuid)> =
            query_as("SELECT step, state, changed_by FROM setup_step ORDER BY step").fetch_all(&database.app).await.unwrap();
        assert_eq!(steps, [("account".to_owned(), "done".to_owned(), person), ("setup_code".to_owned(), "done".to_owned(), person)]);
        let session_account: Uuid = query_scalar("SELECT account_id FROM session").fetch_one(&database.app).await.unwrap();
        assert_eq!(session_account, account);

        // The one event of the claim: from the new person, through the API, in no role.
        let events = claim_events(database).await;
        assert_eq!(events.len(), 1, "{events:?}");
        let event = &events.first().unwrap().event;
        assert!(event.is_flagged());
        assert_eq!(event.target(), Some(Target::new(TargetKind::Account, account)));
        let from_the_person = Caller::Person { id: person, acting_as: None };
        assert!(matches!(event.origin(), Origin::Api { caller, .. } if caller == from_the_person), "{event:?}");
        let facts: Vec<&str> = event.details().facts().keys().map(Name::as_str).collect();
        assert_eq!(facts, FACTS);
        let fact = |name: &'static str| event.details().facts().get(&Name::new(name)).cloned();
        assert_eq!(fact("organisation"), Some(Value::Id(organisation)));
        assert_eq!(fact("passkey"), Some(Value::Id(passkey_id)));
        assert_eq!(fact("claim_ticket"), Some(Value::Id(ticket)));
        assert_eq!(fact("setup_code"), Some(Value::Id(code_id)));
        assert_eq!(fact("role"), Some(Value::Word(Name::new(PersonRole::OrgAdmin.name()))));
        assert_eq!(fact("algorithm"), Some(Value::Number(-7)));
        assert_eq!(fact("emergency"), Some(Value::Flag(true)));
        // The software passkey is neither backed up nor may it be.
        assert_eq!(fact("backup_eligible"), Some(Value::Flag(false)));
        assert_eq!(fact("backed_up"), Some(Value::Flag(false)));
        // The stored form: the mark, the relying party, the library's form under `passkey`.
        let stored: serde_json::Value =
            query_scalar("SELECT credential FROM passkey").fetch_one(&database.app).await.expect("the passkey is read");
        assert_eq!(stored.get("form"), Some(&serde_json::json!(1)));
        assert_eq!(stored.get("relying_party_id"), Some(&serde_json::json!("localhost")));
        assert_eq!(stored.get("library"), Some(&serde_json::json!("webauthn-rs 0.6")));
        assert!(stored.pointer("/passkey/cred/cred_id").is_some(), "{stored}");
    })
    .await;
}

#[tokio::test]
async fn the_options_ask_for_a_discoverable_passkey_for_the_account_of_the_ticket_on_the_install_s_address() {
    with_database(async |database| {
        for site in [LOCAL, HTTPS] {
            let app = site.app(database);
            let code = new_code(&database.app).await;
            let browser = Browser::with_ticket(&app, site, &code).await;
            let code_id: Uuid =
                query_scalar("SELECT setup_code_id FROM claim_ticket ORDER BY made_at DESC, id LIMIT 1")
                    .fetch_one(&database.app)
                    .await
                    .unwrap();
            let answer = browser.options().await;
            assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
            let json: serde_json::Value = serde_json::from_str(&answer.body).unwrap();
            let at = |pointer: &str| json.pointer(pointer).cloned().unwrap_or_default();
            assert_eq!(at("/options/rp/id"), site.host());
            assert_eq!(at("/options/rp/name"), "Observatory");
            assert_eq!(at("/options/user/id"), URL_SAFE_NO_PAD.encode(account_of(code_id).as_bytes()));
            assert_eq!(at("/options/user/name"), EMAIL);
            assert_eq!(at("/options/user/displayName"), NAME);
            assert_eq!(at("/options/authenticatorSelection/residentKey"), "required");
            assert_eq!(at("/options/authenticatorSelection/userVerification"), "required");
            assert_eq!(at("/options/attestation"), "none");
            let seconds = at("/expires_in_seconds").as_u64().unwrap();
            assert!((590..=600).contains(&seconds), "{seconds}");
            assert!(!answer.body.contains("null"), "{}", answer.body);
            // Two sets of options of one ticket name the same account.
            let again = browser.options().await;
            assert_eq!(options_of(&again).user.id, options_of(&answer).user.id);
            assert_ne!(options_of(&again).challenge, options_of(&answer).challenge);
        }
    })
    .await;
}

#[tokio::test]
async fn on_an_https_address_the_claim_sets_the_secure_cookies() {
    with_database(async |database| {
        let app = HTTPS.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, HTTPS, &code).await;
        let answer = browser.send(&browser.new_passkey().await).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        let session = cookie_set(&answer, "__Host-observatory-session").unwrap();
        assert!(session.ends_with("; Max-Age=604800; Path=/; HttpOnly; SameSite=Strict; Secure"), "{session}");
        assert_eq!(
            cookie_set(&answer, "__Host-observatory-claim").unwrap(),
            "__Host-observatory-claim=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict; Secure"
        );
        assert_claimed_once(database).await;
    })
    .await;
}

#[tokio::test]
async fn the_answer_of_a_real_browser_s_to_json_is_taken_with_the_members_the_server_does_not_use() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = browser.new_passkey().await;
        // `PublicKeyCredential.toJSON()` names the extensions `clientExtensionResults`, and adds
        // members that the library does not read.
        let mut json = serde_json::to_value(&passkey).unwrap();
        let object = json.as_object_mut().unwrap();
        object.remove("extensions");
        object.insert("clientExtensionResults".to_owned(), serde_json::json!({ "credProps": { "rk": true } }));
        object.insert("authenticatorAttachment".to_owned(), serde_json::json!("platform"));
        let response = object.get_mut("response").and_then(serde_json::Value::as_object_mut).unwrap();
        response.insert("transports".to_owned(), serde_json::json!(["internal", "hybrid"]));
        response.insert("publicKeyAlgorithm".to_owned(), serde_json::json!(-7));
        response.insert("publicKey".to_owned(), serde_json::json!("MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE"));
        response
            .insert("authenticatorData".to_owned(), serde_json::json!("SZYN5YgOjGh0NBcPZHZgW4_krrmihjLHmVzzuoMdl2M"));
        let answer = browser.send_body(serde_json::json!({ "credential": json }).to_string()).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        assert_claimed_once(database).await;
    })
    .await;
}

#[tokio::test]
async fn each_field_that_breaks_its_rules_has_its_code_and_keeps_no_options() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let long = "x".repeat(201);
        let cases = [
            (fields("", EMAIL, COMPANY), ApiError::NameMalformed),
            (fields(&long, EMAIL, COMPANY), ApiError::NameMalformed),
            (fields("Ada\u{202e}Byron", EMAIL, COMPANY), ApiError::NameMalformed),
            (fields(NAME, "ada", COMPANY), ApiError::EmailMalformed),
            (fields(NAME, "ada@localhost", COMPANY), ApiError::EmailMalformed),
            (fields(NAME, "ada byron@northwind.example", COMPANY), ApiError::EmailMalformed),
            (fields(NAME, EMAIL, " \u{3000} "), ApiError::OrganisationNameMalformed),
            (fields(NAME, EMAIL, "Northwind\nFreight"), ApiError::OrganisationNameMalformed),
        ];
        // Options with good fields, which the refused requests below must leave alone.
        let passkey = browser.new_passkey().await;
        let lines = keep_the_lines_of_this_thread();
        for (body, error) in cases {
            browser.options_with(&body).await.assert_error(error);
        }
        // No refused request kept options in place of the good ones.
        assert_eq!(browser.send(&passkey).await.status, StatusCode::OK);
        let text = lines.text();
        for typed in [long.as_str(), "Ada\u{202e}Byron", "ada byron", "Northwind\\nFreight"] {
            assert!(!text.contains(typed), "the log holds what was typed: {typed}");
        }
    })
    .await;
}

#[tokio::test]
async fn white_space_at_the_ends_of_each_field_is_dropped_before_it_is_saved() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let answer =
            browser.options_with(&fields(" Ada Byron\t", "\u{a0}ada@northwind.example ", " Northwind Freight ")).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        let options = options_of(&answer);
        assert_eq!((options.user.name.as_str(), options.user.display_name.as_str()), (EMAIL, NAME));
        assert_eq!(browser.send(&make_passkey(&options, LOCAL.origin())).await.status, StatusCode::OK);
        let saved: (String, String, String) = query_as(
            "SELECT p.name::text, p.email, o.name::text FROM person p JOIN organisation o ON o.id = p.organisation_id",
        )
        .fetch_one(&database.app)
        .await
        .unwrap();
        assert_eq!(saved, (NAME.to_owned(), EMAIL.to_owned(), COMPANY.to_owned()));
    })
    .await;
}

/// A name and an email that the server takes, the database takes; and one that the database would
/// refuse, the server refuses first, so that the claim never meets the rule.
#[tokio::test]
async fn the_server_takes_a_field_only_when_the_database_s_rule_takes_it() {
    with_database(async |database| {
        let names = [
            "Ada",
            "Zoë Ng",
            "李小龍",
            "Ada\u{200d}Byron",
            " Ada",
            "Ada ",
            "\u{3000}",
            "",
            "a\u{7f}b",
            "a\u{85}b",
            "a\u{2066}b",
            "a\u{2028}b",
            "a\tb",
        ];
        for typed in names {
            let ours = observatory_server::setup::account::plain_name(typed);
            let theirs: Result<String, _> =
                query_scalar("SELECT $1::plain_name::text").bind(ours.unwrap_or(typed)).fetch_one(&database.app).await;
            assert_eq!(ours.is_some(), theirs.is_ok(), "{typed:?}");
        }
        let emails =
            ["ada@northwind.example", "zoë@exämple.com", "a@b.c", "ada@@b.c", "a b@c.d", "a\u{2069}@b.c", "@b.c"];
        for typed in emails {
            let ours = observatory_server::setup::account::work_email(typed);
            let mut connection = database.app.acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let organisation: Uuid = query_scalar("INSERT INTO organisation (name) VALUES ('N') RETURNING id")
                .fetch_one(&mut *transaction)
                .await
                .unwrap();
            let theirs = query("INSERT INTO person (organisation_id, name, email) VALUES ($1, 'A', $2)")
                .bind(organisation)
                .bind(ours.unwrap_or(typed))
                .execute(&mut *transaction)
                .await;
            transaction.rollback().await.unwrap();
            // The server checks more than the rule: it never takes what the rule refuses.
            assert!(ours.is_none() || theirs.is_ok(), "{typed:?}");
        }
    })
    .await;
}

#[tokio::test]
async fn a_browser_without_a_valid_claim_ticket_gets_neither_options_nor_an_account() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = browser.new_passkey().await;
        // No cookie at all.
        let no_cookie = |path: &str, body: String| post(LOCAL, path, None, body);
        call(&app, no_cookie("/api/v1/setup/account/options", fields(NAME, EMAIL, COMPANY)))
            .await
            .assert_error(ApiError::ClaimTicketExpired);
        call(&app, no_cookie("/api/v1/setup/account", answer_body(&passkey))).await.assert_error(ApiError::ClaimTicketExpired);
        // A token that the server never gave.
        let stranger = Browser { ticket: Token::make().unwrap(), ..browser.clone() };
        stranger.options().await.assert_error(ApiError::ClaimTicketExpired);
        stranger.send(&passkey).await.assert_error(ApiError::ClaimTicketExpired);
        // A ticket whose 30 minutes are over, after its options were given.
        let mut owner = database.logged_in_as_owner().await;
        owner
            .execute("UPDATE claim_ticket SET made_at = now() - interval '40 minutes', expires_at = now() - interval '10 minutes'")
            .await
            .unwrap();
        browser.options().await.assert_error(ApiError::ClaimTicketExpired);
        browser.send(&passkey).await.assert_error(ApiError::ClaimTicketExpired);
        assert_nothing_claimed(database).await;
    })
    .await;
}

#[tokio::test]
async fn a_claim_after_the_code_was_replaced_expired_or_cancelled_is_refused_and_writes_nothing() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        // Replaced between the options and the answer.
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = browser.new_passkey().await;
        let newer = new_code(&database.app).await;
        browser.send(&passkey).await.assert_error(ApiError::SetupCodeExpired);
        browser.options().await.assert_error(ApiError::SetupCodeExpired);
        assert_nothing_claimed(database).await;

        // Expired between the options and the answer.
        let browser = Browser::with_ticket(&app, LOCAL, &newer).await;
        let passkey = browser.new_passkey().await;
        let mut owner = database.logged_in_as_owner().await;
        owner
            .execute("UPDATE setup_code SET made_at = now() - interval '25 hours', expires_at = now() - interval '1 hour' WHERE used_at IS NULL AND cancelled_at IS NULL")
            .await
            .unwrap();
        browser.send(&passkey).await.assert_error(ApiError::SetupCodeExpired);
        assert_nothing_claimed(database).await;

        // Cancelled after 30 wrong tries between the options and the answer.
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = browser.new_passkey().await;
        let (id, _) = open_code(&database.app).await;
        for _ in 0..29 {
            query("UPDATE setup_code SET wrong_tries = wrong_tries + 1 WHERE id = $1").bind(id).execute(&database.app).await.unwrap();
        }
        query("UPDATE setup_code SET wrong_tries = wrong_tries + 1, cancelled_because = 'too_many_wrong_tries' WHERE id = $1")
            .bind(id)
            .execute(&database.app)
            .await
            .unwrap();
        browser.send(&passkey).await.assert_error(ApiError::SetupCodeExpired);
        assert_nothing_claimed(database).await;

        // A code that expires before its ticket gives options that last only until it expires.
        owners_code(database, "K7QM-4XPA", "now() - interval '23 hours 50 minutes'", "now() + interval '10 minutes'").await;
        let shown = SetupCode::read("K7QM-4XPA").unwrap();
        let browser = Browser::with_ticket(&app, LOCAL, &shown).await;
        let answer = browser.options().await;
        let json: serde_json::Value = serde_json::from_str(&answer.body).unwrap();
        let seconds = json.get("expires_in_seconds").and_then(serde_json::Value::as_u64).unwrap();
        assert!((590..=600).contains(&seconds), "{seconds}");
    })
    .await;
}

#[tokio::test]
async fn once_the_install_is_claimed_another_ticket_s_options_and_answer_are_already_claimed() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let (first, second) =
            (Browser::with_ticket(&app, LOCAL, &code).await, Browser::with_ticket(&app, LOCAL, &code).await);
        let second_passkey = second.new_passkey().await;
        assert_eq!(first.send(&first.new_passkey().await).await.status, StatusCode::OK);
        second.send(&second_passkey).await.assert_error(ApiError::AlreadyClaimed);
        second.options().await.assert_error(ApiError::AlreadyClaimed);
        assert_claimed_once(database).await;
    })
    .await;
}

/// The plan's check of step C2, finished here: the two claims are sure to overlap, because the test
/// holds the lock of the code until both wait for it.
#[tokio::test]
async fn two_claims_at_the_same_moment_with_two_tickets_of_one_code_make_exactly_one_account() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let first = Browser::with_ticket(&app, LOCAL, &code).await;
        let second = Browser::with_ticket(&app, LOCAL, &code).await;
        let (first_passkey, second_passkey) = (first.new_passkey().await, second.new_passkey().await);

        let mut holder = database.as_superuser().await;
        let mut held = holder.begin().await.unwrap();
        query("SELECT id FROM setup_code WHERE used_at IS NULL AND cancelled_at IS NULL FOR UPDATE")
            .execute(&mut *held)
            .await
            .unwrap();
        let one = tokio::spawn(async move { first.send(&first_passkey).await });
        let two = tokio::spawn(async move { second.send(&second_passkey).await });
        database.until_sessions_wait_for_locks(2).await;
        held.rollback().await.unwrap();

        let answers = [one.await.unwrap(), two.await.unwrap()];
        let won = answers.iter().filter(|answer| answer.status == StatusCode::OK).count();
        assert_eq!(won, 1, "exactly one claim wins");
        let lost = answers.iter().find(|answer| answer.status != StatusCode::OK).unwrap();
        lost.assert_error(ApiError::AlreadyClaimed);
        assert_claimed_once(database).await;
        // The claim that lost the race left one flagged event, from a visitor, on its own ticket.
        let lost_events = events_of(database, Action::ClaimLost).await;
        assert_eq!(lost_events.len(), 1, "{lost_events:?}");
        let event = &lost_events.first().expect("one event").event;
        assert!(event.is_flagged());
        assert!(matches!(event.origin(), Origin::Api { caller: Caller::Visitor, .. }));
        assert_eq!(event.target().map(Target::kind), Some(TargetKind::ClaimTicket));
        assert!(event.details().facts().contains_key(&Name::new("setup_code")));
    })
    .await;
}

#[tokio::test]
async fn an_answer_is_used_once_and_a_replay_finds_no_options() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = browser.new_passkey().await;
        // A refused answer uses the options up too: the same answer, and a good one, find none.
        let mut not_discoverable = passkey.clone();
        not_discoverable.extensions.cred_props = Some(CredProps { rk: Some(false) });
        browser.send(&not_discoverable).await.assert_error(ApiError::PasskeyNotDiscoverable);
        browser.send(&passkey).await.assert_error(ApiError::PasskeyExpired);
        assert_nothing_claimed(database).await;
        // A replay after the claim is already claimed.
        let passkey = browser.new_passkey().await;
        assert_eq!(browser.send(&passkey).await.status, StatusCode::OK);
        browser.send(&passkey).await.assert_error(ApiError::ClaimedByYou);
        assert_claimed_once(database).await;
    })
    .await;
}

#[tokio::test]
async fn options_belong_to_one_ticket_and_another_ticket_cannot_use_them() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let owner = Browser::with_ticket(&app, LOCAL, &code).await;
        let other = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = owner.new_passkey().await;
        // Another ticket without options finds none, and leaves the owner's alone.
        other.send(&passkey).await.assert_error(ApiError::PasskeyExpired);
        // Another ticket with options of its own: the answer is for another challenge.
        let lines = keep_the_lines_of_this_thread();
        assert_eq!(other.options().await.status, StatusCode::OK);
        other.send(&passkey).await.assert_error(ApiError::PasskeyRefused);
        assert_eq!(refusals(&lines), ["challenge"]);
        assert_nothing_claimed(database).await;
        // The owner's options were never touched.
        assert_eq!(owner.send(&passkey).await.status, StatusCode::OK);
        assert_claimed_once(database).await;
    })
    .await;
}

/// The words of the lines that say that a new passkey was refused.
fn refusals(lines: &Lines) -> Vec<String> {
    lines
        .text()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line.get("message").and_then(serde_json::Value::as_str) == Some("a new passkey was refused"))
        .filter_map(|line| line.get("reason").and_then(serde_json::Value::as_str).map(str::to_owned))
        .collect()
}

#[tokio::test]
async fn answers_for_older_options_another_origin_another_relying_party_or_without_a_check_of_the_person_are_refused() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        for site in [LOCAL, HTTPS] {
            let app = site.app(database);
            let code = new_code(&database.app).await;
            let browser = Browser::with_ticket(&app, site, &code).await;
            // Another origin: a subdomain of the relying party's id, or another port, which the
            // passkey accepts and the server does not.
            let other_origin =
                if site.secure { "https://evil.observatory.example.com" } else { "http://localhost:8443" };
            let options = options_of(&browser.options().await);
            let made = make_passkey(&options, Url::parse(other_origin).unwrap());
            browser.send(&made).await.assert_error(ApiError::PasskeyRefused);
            assert_eq!(refusals(&lines).last().map(String::as_str), Some("origin"), "{site:?}");

            // No check of the person: the browser asked the passkey to check if it could.
            let options = options_of(&browser.options().await);
            let made = make_passkey_changed(&options, site.origin(), |options| {
                if let Some(selection) = options.authenticator_selection.as_mut() {
                    selection.user_verification = UserVerificationPolicy::Preferred;
                }
            });
            browser.send(&made).await.assert_error(ApiError::PasskeyRefused);
            assert_eq!(refusals(&lines).last().map(String::as_str), Some("user_verification"), "{site:?}");

            // Another relying party. On https, the parent domain, which the browser would allow the
            // page; `localhost` has none, so its answer is made by hand for another name.
            let options = options_of(&browser.options().await);
            let made = if site.secure {
                make_passkey_changed(&options, site.origin(), |options| "example.com".clone_into(&mut options.rp.id))
            } else {
                let mut other = options.clone();
                "other.example".clone_into(&mut other.rp.id);
                made_by_hand(&other, "http://localhost", "webauthn.create", PRESENT_VERIFIED_WITH_DATA, &ed25519_key())
            };
            browser.send(&made).await.assert_error(ApiError::PasskeyRefused);
            assert_eq!(refusals(&lines).last().map(String::as_str), Some("relying_party"), "{site:?}");
            // Options that newer options replaced.
            let older = options_of(&browser.options().await);
            assert_eq!(browser.options().await.status, StatusCode::OK);
            browser.send(&make_passkey(&older, site.origin())).await.assert_error(ApiError::PasskeyRefused);
            assert_eq!(refusals(&lines).last().map(String::as_str), Some("challenge"));
            assert_nothing_claimed(database).await;
        }
    })
    .await;
}

/// Writes `value` as CBOR, the form of an attestation object, for the few kinds that one needs.
enum Cbor<'a> {
    /// A whole number.
    Number(i64),
    /// Bytes.
    Bytes(&'a [u8]),
    /// Text.
    Text(&'a str),
    /// A map.
    Map(Vec<(Self, Self)>),
}

impl Cbor<'_> {
    /// The bytes of the value.
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write(&mut out);
        out
    }

    /// Appends the bytes of the value to `out`.
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Number(number) if *number >= 0 => head(0x00, u64::try_from(*number).expect("the number fits"), out),
            // A negative number `n` is written as `-1 - n`, which is `!n`.
            Self::Number(number) => head(0x20, u64::try_from(!*number).expect("the number fits"), out),
            Self::Bytes(bytes) => {
                head(0x40, u64::try_from(bytes.len()).expect("the number fits"), out);
                out.extend_from_slice(bytes);
            }
            Self::Text(text) => {
                head(0x60, u64::try_from(text.len()).expect("the number fits"), out);
                out.extend_from_slice(text.as_bytes());
            }
            Self::Map(entries) => {
                head(0xa0, u64::try_from(entries.len()).expect("the number fits"), out);
                for (key, value) in entries {
                    key.write(out);
                    value.write(out);
                }
            }
        }
    }
}

/// The head of a CBOR value of the major type `major` (its top three bits) with the number `value`.
fn head(major: u8, value: u64, out: &mut Vec<u8>) {
    if let Ok(small) = u8::try_from(value)
        && small < 24
    {
        out.push(major | small);
    } else if let Ok(byte) = u8::try_from(value) {
        out.extend_from_slice(&[major | 0x18, byte]);
    } else {
        out.push(major | 0x19);
        out.extend_from_slice(&u16::try_from(value).expect("the number fits").to_be_bytes());
    }
}

/// An answer made by hand, as no software passkey makes it: the attestation `none` of a credential
/// whose public key is the COSE key `key`, with the flags `flags`, for `options` on a page of
/// `origin`, whose client data has the type `kind`.
fn made_by_hand(
    options: &PublicKeyCredentialCreationOptions,
    origin: &str,
    kind: &str,
    flags: u8,
    key: &[u8],
) -> RegisterPublicKeyCredential {
    made_by_hand_with(options, &client_data_by_hand(&options.challenge, origin, kind), flags, key, &[7_u8; 16])
}

/// An answer made by hand as [`made_by_hand`] makes it, with the client data `client_data` and the
/// credential id `credential_id`.
fn made_by_hand_with(
    options: &PublicKeyCredentialCreationOptions,
    client_data: &str,
    flags: u8,
    key: &[u8],
    credential_id: &[u8],
) -> RegisterPublicKeyCredential {
    let authenticator_data = authenticator_data_by_hand(&options.rp.id, flags, credential_id, key);
    let attestation = Cbor::Map(vec![
        (Cbor::Text("fmt"), Cbor::Text("none")),
        (Cbor::Text("attStmt"), Cbor::Map(Vec::new())),
        (Cbor::Text("authData"), Cbor::Bytes(&authenticator_data)),
    ]);
    answer_by_hand(credential_id, &attestation.bytes(), client_data)
}

/// The client data of an answer made by hand: its type `kind`, the challenge and the origin.
fn client_data_by_hand(challenge: &[u8], origin: &str, kind: &str) -> String {
    let challenge = URL_SAFE_NO_PAD.encode(challenge);
    serde_json::json!({ "type": kind, "challenge": challenge, "origin": origin, "crossOrigin": false }).to_string()
}

/// The authenticator data of an answer made by hand: the hash of the relying party's id `rp_id`,
/// the flags, a counter of 0, an AAGUID of zeros, the credential id and its public key `key`.
fn authenticator_data_by_hand(rp_id: &str, flags: u8, credential_id: &[u8], key: &[u8]) -> Vec<u8> {
    let mut data = Sha256::digest(rp_id.as_bytes()).to_vec();
    data.push(flags);
    data.extend_from_slice(&[0; 4]);
    data.extend_from_slice(&[0; 16]);
    data.extend_from_slice(&u16::try_from(credential_id.len()).expect("the number fits").to_be_bytes());
    data.extend_from_slice(credential_id);
    data.extend_from_slice(key);
    data
}

/// The browser's JSON of an answer made by hand, read as the server reads it.
fn answer_by_hand(credential_id: &[u8], attestation: &[u8], client_data: &str) -> RegisterPublicKeyCredential {
    let id = URL_SAFE_NO_PAD.encode(credential_id);
    let response = serde_json::json!({
        "attestationObject": URL_SAFE_NO_PAD.encode(attestation),
        "clientDataJSON": URL_SAFE_NO_PAD.encode(client_data),
    });
    let json = serde_json::json!({
        "id": id,
        "rawId": id,
        "type": "public-key",
        "response": response,
        "clientExtensionResults": {},
    });
    serde_json::from_value(json).expect("the answer made by hand has the form of one")
}

/// The public key of the first test of RFC 8032, an Ed25519 key, as a COSE key of the algorithm
/// `EdDSA` (-8), which the options do not offer.
fn ed25519_key() -> Vec<u8> {
    const X: [u8; 32] = [
        0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64, 0x07, 0x3a, 0x0e, 0xe1,
        0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68, 0xf7, 0x07, 0x51, 0x1a,
    ];
    Cbor::Map(vec![
        (Cbor::Number(1), Cbor::Number(1)),
        (Cbor::Number(3), Cbor::Number(-8)),
        (Cbor::Number(-1), Cbor::Number(6)),
        (Cbor::Number(-2), Cbor::Bytes(&X)),
    ])
    .bytes()
}

/// The generator point of P-521, a public key that the library takes, as a COSE key of the
/// algorithm ES512 (-36), which the options do not offer. The test checked that the point lies on
/// the curve.
fn p521_key() -> Vec<u8> {
    const X: [u8; 66] = [
        0x00, 0xc6, 0x85, 0x8e, 0x06, 0xb7, 0x04, 0x04, 0xe9, 0xcd, 0x9e, 0x3e, 0xcb, 0x66, 0x23, 0x95, 0xb4, 0x42,
        0x9c, 0x64, 0x81, 0x39, 0x05, 0x3f, 0xb5, 0x21, 0xf8, 0x28, 0xaf, 0x60, 0x6b, 0x4d, 0x3d, 0xba, 0xa1, 0x4b,
        0x5e, 0x77, 0xef, 0xe7, 0x59, 0x28, 0xfe, 0x1d, 0xc1, 0x27, 0xa2, 0xff, 0xa8, 0xde, 0x33, 0x48, 0xb3, 0xc1,
        0x85, 0x6a, 0x42, 0x9b, 0xf9, 0x7e, 0x7e, 0x31, 0xc2, 0xe5, 0xbd, 0x66,
    ];
    const Y: [u8; 66] = [
        0x01, 0x18, 0x39, 0x29, 0x6a, 0x78, 0x9a, 0x3b, 0xc0, 0x04, 0x5c, 0x8a, 0x5f, 0xb4, 0x2c, 0x7d, 0x1b, 0xd9,
        0x98, 0xf5, 0x44, 0x49, 0x57, 0x9b, 0x44, 0x68, 0x17, 0xaf, 0xbd, 0x17, 0x27, 0x3e, 0x66, 0x2c, 0x97, 0xee,
        0x72, 0x99, 0x5e, 0xf4, 0x26, 0x40, 0xc5, 0x50, 0xb9, 0x01, 0x3f, 0xad, 0x07, 0x61, 0x35, 0x3c, 0x70, 0x86,
        0xa2, 0x72, 0xc2, 0x40, 0x88, 0xbe, 0x94, 0x76, 0x9f, 0xd1, 0x66, 0x50,
    ];
    Cbor::Map(vec![
        (Cbor::Number(1), Cbor::Number(2)),
        (Cbor::Number(3), Cbor::Number(-36)),
        (Cbor::Number(-1), Cbor::Number(3)),
        (Cbor::Number(-2), Cbor::Bytes(&X)),
        (Cbor::Number(-3), Cbor::Bytes(&Y)),
    ])
    .bytes()
}

/// The flags of an answer in which the person was present (1) and verified (4), with the data of a
/// credential (64).
const PRESENT_VERIFIED_WITH_DATA: u8 = 0x45;

#[tokio::test]
async fn an_answer_with_a_key_of_an_algorithm_not_offered_or_that_cannot_be_read_is_refused() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let lines = keep_the_lines_of_this_thread();
        let origin = "http://localhost";
        let key = ed25519_key();
        let p521 = p521_key();
        let cases: [(&str, u8, &[u8], &str); 5] = [
            // A key that the library reads, of an algorithm that the options do not offer.
            ("webauthn.create", PRESENT_VERIFIED_WITH_DATA, &p521, "algorithm"),
            // A key that the library cannot check at all.
            ("webauthn.create", PRESENT_VERIFIED_WITH_DATA, &key, "algorithm"),
            // Present, verified, and no credential data.
            ("webauthn.create", 0x05, &key, "malformed"),
            // An answer to a sign-in, and not to the making of a passkey.
            ("webauthn.get", PRESENT_VERIFIED_WITH_DATA, &key, "malformed"),
            // Bytes that are no COSE key.
            ("webauthn.create", PRESENT_VERIFIED_WITH_DATA, &[0xa0], "malformed"),
        ];
        for (kind, flags, key, word) in cases {
            let options = options_of(&browser.options().await);
            browser
                .send(&made_by_hand(&options, origin, kind, flags, key))
                .await
                .assert_error(ApiError::PasskeyRefused);
            assert_eq!(refusals(&lines).last().map(String::as_str), Some(word), "{kind} {flags}");
        }
        // A body that is no answer at all is a request that cannot be read.
        assert_eq!(browser.options().await.status, StatusCode::OK);
        browser.send_body(r#"{"credential":{"id":"x"}}"#.to_owned()).await.assert_error(ApiError::BadRequest);
        browser.send_body("{}".to_owned()).await.assert_error(ApiError::BadRequest);
        assert_nothing_claimed(database).await;
    })
    .await;
}

#[tokio::test]
async fn each_route_of_step_2_limits_its_body_and_checks_the_address() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        // The longest fields, every character a pair of escapes, still fit.
        let astral = "\\ud83d\\ude00";
        let name = astral.repeat(200);
        let email = format!("{}@{}.example", astral.repeat(120), astral.repeat(125));
        let longest = format!(r#"{{"name":"{name}","email":"{email}","organisation_name":"{name}"}}"#);
        assert!(longest.len() <= ACCOUNT_OPTIONS_BODY, "{}", longest.len());
        assert_eq!(browser.options_with(&longest).await.status, StatusCode::OK);
        let too_long = format!(
            r#"{{"name":"{}","email":"{EMAIL}","organisation_name":"{COMPANY}"}}"#,
            "a".repeat(ACCOUNT_OPTIONS_BODY)
        );
        browser.options_with(&too_long).await.assert_error(ApiError::BadRequest);
        let passkey = browser.new_passkey().await;
        // The answer padded with a member that the server does not read, to the limit and past it.
        let padded = |length: usize| {
            let mut json = serde_json::to_value(&passkey).unwrap();
            json.as_object_mut().unwrap().insert("padding".to_owned(), serde_json::json!(""));
            let short = serde_json::json!({ "credential": json }).to_string();
            let fill = "a".repeat(length.saturating_sub(short.len()));
            json.as_object_mut().unwrap().insert("padding".to_owned(), serde_json::json!(fill));
            serde_json::json!({ "credential": json }).to_string()
        };
        let past = padded(ACCOUNT_BODY.saturating_add(1));
        assert_eq!(past.len(), ACCOUNT_BODY.saturating_add(1));
        browser.send_body(past).await.assert_error(ApiError::BadRequest);

        let mut elsewhere = post(LOCAL, "/api/v1/setup/account", Some(&browser.cookies()), answer_body(&passkey));
        elsewhere.headers_mut().insert(ORIGIN, "https://attacker.example".parse().unwrap());
        call(&app, elsewhere).await.assert_error(ApiError::WrongOrigin);
        let mut wrong_host =
            post(LOCAL, "/api/v1/setup/account/options", Some(&browser.cookies()), fields(NAME, EMAIL, COMPANY));
        wrong_host.headers_mut().insert(HOST, "observatory.attacker.example".parse().unwrap());
        call(&app, wrong_host).await.assert_error(ApiError::WrongHost);
        // None of these was read, so the options are still there for the answer at the limit.
        let at_the_limit = padded(ACCOUNT_BODY);
        assert_eq!(at_the_limit.len(), ACCOUNT_BODY);
        assert_eq!(browser.send_body(at_the_limit).await.status, StatusCode::OK);
    })
    .await;
}

/// The statements of the claim, each of which a test makes fail: the table and the kind of the
/// statement. The commit fails through a check that waits for it.
const POINTS: [(&str, &str); 9] = [
    ("organisation", "INSERT"),
    ("person", "INSERT"),
    ("account", "INSERT"),
    ("passkey", "INSERT"),
    ("role_grant", "INSERT"),
    ("setup_code", "UPDATE"),
    ("setup_step", "INSERT"),
    ("session", "INSERT"),
    ("audit_event", "INSERT"),
];

/// Makes the statement `kind` on `table` fail, for every role, until [`fail_no_more`]: a trigger of
/// the test raises an error before it. With `kind` `COMMIT`, the commit of a transaction that
/// wrote a session fails instead.
async fn fail_at(database: &TestDatabase, table: &str, kind: &str) {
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
async fn fail_no_more(database: &TestDatabase, table: &str) {
    let mut superuser = database.as_superuser().await;
    superuser
        .execute(AssertSqlSafe(format!("DROP TRIGGER test_fails_here ON {table}")))
        .await
        .expect("the superuser changes the test's database");
}

/// The plan's check of step D1 at one point: when the statement `kind` on `table` fails, nothing is
/// written, and the code still works with the same ticket.
async fn a_failure_at(table: &'static str, kind: &'static str) {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = browser.new_passkey().await;
        fail_at(database, table, kind).await;
        let lines = keep_the_lines_of_this_thread();
        browser.send(&passkey).await.assert_error(ApiError::Internal);
        assert!(lines.text().contains("a request failed on a fault"), "{table} {kind}");
        assert_nothing_claimed(database).await;
        // The answer used its options up; a replay finds none.
        browser.send(&passkey).await.assert_error(ApiError::PasskeyExpired);
        fail_no_more(database, table).await;
        assert_the_code_still_works(database, &browser).await;
    })
    .await;
}

#[tokio::test]
async fn a_failure_at_each_statement_of_the_claim_writes_nothing_and_the_code_still_works() {
    for (table, kind) in POINTS {
        a_failure_at(table, kind).await;
    }
}

#[tokio::test]
async fn a_failure_at_the_commit_writes_nothing_and_the_code_still_works() {
    a_failure_at("session", "COMMIT").await;
}

#[tokio::test]
async fn a_claim_that_waits_too_long_for_the_lock_of_the_code_is_busy_and_writes_nothing() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = browser.new_passkey().await;
        let mut holder = database.as_superuser().await;
        let mut held = holder.begin().await.unwrap();
        query("SELECT id FROM setup_code FOR UPDATE").execute(&mut *held).await.unwrap();
        let started = std::time::Instant::now();
        browser.send(&passkey).await.assert_error(ApiError::PasskeyBusy);
        assert!(started.elapsed() >= Duration::from_secs(5), "{:?}", started.elapsed());
        held.rollback().await.unwrap();
        assert_nothing_claimed(database).await;
        assert_the_code_still_works(database, &browser).await;
    })
    .await;
}

#[tokio::test]
async fn neither_the_log_nor_the_audit_log_holds_a_typed_value_a_challenge_a_credential_or_a_token() {
    with_database(async |database| {
        let lines = keep_the_lines_of_this_thread();
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let mut secrets = vec![browser.ticket.cookie_value(), code.reveal()];
        // A refused answer and a good one, so that the library had both to log, at the level `trace`.
        let refused = make_passkey(&options_of(&browser.options().await), Url::parse("http://localhost:1").unwrap());
        browser.send(&refused).await.assert_error(ApiError::PasskeyRefused);
        let options = browser.options().await;
        let challenge = URL_SAFE_NO_PAD.encode(&options_of(&options).challenge);
        let passkey = make_passkey(&options_of(&options), LOCAL.origin());
        let answer = browser.send(&passkey).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        let session = cookie_set(&answer, "observatory-session").unwrap();
        let session = session.split(';').next().and_then(|cookie| cookie.split_once('=')).unwrap().1.to_owned();
        secrets.extend([
            challenge,
            session,
            passkey.id.clone(),
            URL_SAFE_NO_PAD.encode(&passkey.response.client_data_json),
            URL_SAFE_NO_PAD.encode(&passkey.response.attestation_object),
            NAME.to_owned(),
            EMAIL.to_owned(),
            COMPANY.to_owned(),
        ]);
        let text = lines.text();
        assert!(text.contains("request finished"), "the lines were kept");
        assert!(!text.contains("webauthn"), "no line of the passkey library is written");
        let events: Vec<String> =
            query_scalar("SELECT row_to_json(e)::text FROM audit_event e").fetch_all(&database.app).await.unwrap();
        for secret in &secrets {
            assert!(!text.contains(secret.as_str()), "the log holds {secret}");
            for event in &events {
                assert!(!event.contains(secret.as_str()), "an event holds {secret}: {event}");
            }
        }
        // The challenge is no part of what is stored either.
        let stored: String =
            query_scalar("SELECT credential::text FROM passkey").fetch_one(&database.app).await.unwrap();
        assert!(!stored.contains(&URL_SAFE_NO_PAD.encode(&options_of(&options).challenge)));
    })
    .await;
}

/// The x and y of the generator of P-256, a public key that the library takes.
const P256_X: [u8; 32] = [
    0x6b, 0x17, 0xd1, 0xf2, 0xe1, 0x2c, 0x42, 0x47, 0xf8, 0xbc, 0xe6, 0xe5, 0x63, 0xa4, 0x40, 0xf2, 0x77, 0x03, 0x7d,
    0x81, 0x2d, 0xeb, 0x33, 0xa0, 0xf4, 0xa1, 0x39, 0x45, 0xd8, 0x98, 0xc2, 0x96,
];
const P256_Y: [u8; 32] = [
    0x4f, 0xe3, 0x42, 0xe2, 0xfe, 0x1a, 0x7f, 0x9b, 0x8e, 0xe7, 0xeb, 0x4a, 0x7c, 0x0f, 0x9e, 0x16, 0x2b, 0xce, 0x33,
    0x57, 0x6b, 0x31, 0x5e, 0xce, 0xcb, 0xb6, 0x40, 0x68, 0x37, 0xbf, 0x51, 0xf5,
];

/// The x and y of the generator of P-384. The test checked that both points lie on their curves.
const P384_X: [u8; 48] = [
    0xaa, 0x87, 0xca, 0x22, 0xbe, 0x8b, 0x05, 0x37, 0x8e, 0xb1, 0xc7, 0x1e, 0xf3, 0x20, 0xad, 0x74, 0x6e, 0x1d, 0x3b,
    0x62, 0x8b, 0xa7, 0x9b, 0x98, 0x59, 0xf7, 0x41, 0xe0, 0x82, 0x54, 0x2a, 0x38, 0x55, 0x02, 0xf2, 0x5d, 0xbf, 0x55,
    0x29, 0x6c, 0x3a, 0x54, 0x5e, 0x38, 0x72, 0x76, 0x0a, 0xb7,
];
const P384_Y: [u8; 48] = [
    0x36, 0x17, 0xde, 0x4a, 0x96, 0x26, 0x2c, 0x6f, 0x5d, 0x9e, 0x98, 0xbf, 0x92, 0x92, 0xdc, 0x29, 0xf8, 0xf4, 0x1d,
    0xbd, 0x28, 0x9a, 0x14, 0x7c, 0xe9, 0xda, 0x31, 0x13, 0xb5, 0xf0, 0xb8, 0xc0, 0x0a, 0x60, 0xb1, 0xce, 0x1d, 0x7e,
    0x81, 0x9d, 0x7a, 0x43, 0x1d, 0x7c, 0x90, 0xea, 0x0e, 0x5f,
];

/// A COSE key of the kind EC2 with the algorithm `algorithm`, on the curve `curve`, at `x` and `y`.
fn ec2_key(algorithm: i64, curve: i64, x: &[u8], y: &[u8]) -> Vec<u8> {
    Cbor::Map(vec![
        (Cbor::Number(1), Cbor::Number(2)),
        (Cbor::Number(3), Cbor::Number(algorithm)),
        (Cbor::Number(-1), Cbor::Number(curve)),
        (Cbor::Number(-2), Cbor::Bytes(x)),
        (Cbor::Number(-3), Cbor::Bytes(y)),
    ])
    .bytes()
}

#[tokio::test]
async fn while_a_claim_runs_options_and_answers_without_options_are_busy_and_after_it_already_claimed() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let first = Browser::with_ticket(&app, LOCAL, &code).await;
        let second = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = first.new_passkey().await;
        let again = passkey.clone();
        let mut holder = database.as_superuser().await;
        let mut held = holder.begin().await.unwrap();
        query("SELECT id FROM setup_code FOR UPDATE").execute(&mut *held).await.unwrap();
        let claiming = first.clone();
        let claim = tokio::spawn(async move { claiming.send(&passkey).await });
        database.until_a_session_waits_for_a_lock().await;
        // A second tab of the same ticket, and another ticket, get no new options meanwhile; a
        // second press of the same answer, which finds no options, is busy too.
        first.options().await.assert_error(ApiError::PasskeyBusy);
        second.options().await.assert_error(ApiError::PasskeyBusy);
        first.send(&again).await.assert_error(ApiError::PasskeyBusy);
        held.rollback().await.unwrap();
        assert_eq!(claim.await.unwrap().status, StatusCode::OK);
        second.options().await.assert_error(ApiError::AlreadyClaimed);
        assert_claimed_once(database).await;
    })
    .await;
}

#[tokio::test]
async fn the_options_of_a_replaced_code_keep_no_room_from_the_new_code() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let mut old = Vec::new();
        for _ in 0..ROOM {
            let browser = Browser::with_ticket(&app, LOCAL, &code).await;
            assert_eq!(browser.options().await.status, StatusCode::OK);
            old.push(browser);
        }
        // The store is full for this code.
        Browser::with_ticket(&app, LOCAL, &code).await.options().await.assert_error(ApiError::PasskeyBusy);
        // The operator makes a new code; the rightful person's options find room, and drop the old.
        let newer = new_code(&database.app).await;
        let rightful = Browser::with_ticket(&app, LOCAL, &newer).await;
        let passkey = rightful.new_passkey().await;
        let stale = old.first().unwrap();
        let stale_passkey = make_passkey(&options_of(&rightful.options().await), LOCAL.origin());
        stale.send(&stale_passkey).await.assert_error(ApiError::SetupCodeExpired);
        // The rightful person's newest options replaced the ones of `passkey`: ask once more.
        rightful.send(&passkey).await.assert_error(ApiError::PasskeyRefused);
        assert_eq!(rightful.send(&rightful.new_passkey().await).await.status, StatusCode::OK);
    })
    .await;
}

#[tokio::test]
async fn a_claim_drops_every_state_and_a_ticket_that_comes_later_records_no_lost_claim() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let (first, second) =
            (Browser::with_ticket(&app, LOCAL, &code).await, Browser::with_ticket(&app, LOCAL, &code).await);
        let second_passkey = second.new_passkey().await;
        assert_eq!(first.send(&first.new_passkey().await).await.status, StatusCode::OK);
        // The second ticket's options were dropped with the claim: its answer comes too late, and
        // is no lost race.
        second.send(&second_passkey).await.assert_error(ApiError::AlreadyClaimed);
        assert_eq!(events_of(database, Action::ClaimLost).await, []);
        assert_claimed_once(database).await;
    })
    .await;
}

#[tokio::test]
async fn hand_made_answers_with_a_top_origin_a_credential_id_out_of_bounds_or_a_curve_of_another_algorithm_are_refused()
{
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let lines = keep_the_lines_of_this_thread();
        let client = |options: &PublicKeyCredentialCreationOptions| {
            client_data_by_hand(&options.challenge, "http://localhost", "webauthn.create")
        };
        let p256 = ec2_key(-7, 1, &P256_X, &P256_Y);
        let cases: [(Vec<u8>, usize, bool, &str); 5] = [
            (p256.clone(), 0, false, "malformed"),
            (p256.clone(), 1024, false, "malformed"),
            (p256.clone(), 16, true, "origin"),
            // ES256 on P-384, and ES384 on P-256.
            (ec2_key(-7, 2, &P384_X, &P384_Y), 16, false, "algorithm"),
            (ec2_key(-35, 1, &P256_X, &P256_Y), 16, false, "algorithm"),
        ];
        for (key, length, framed, word) in cases {
            let options = options_of(&browser.options().await);
            let data = if framed {
                serde_json::json!({
                    "type": "webauthn.create",
                    "challenge": URL_SAFE_NO_PAD.encode(&options.challenge),
                    "origin": "http://localhost",
                    "crossOrigin": false,
                    "topOrigin": "https://evil.example",
                })
                .to_string()
            } else {
                client(&options)
            };
            let made = made_by_hand_with(&options, &data, PRESENT_VERIFIED_WITH_DATA, &key, &vec![9_u8; length]);
            browser.send(&made).await.assert_error(ApiError::PasskeyRefused);
            assert_eq!(refusals(&lines).last().map(String::as_str), Some(word), "{length} {framed}");
        }
        assert_nothing_claimed(database).await;
        // The longest credential id, 1023 bytes, is taken and stored.
        let options = options_of(&browser.options().await);
        let made = made_by_hand_with(&options, &client(&options), PRESENT_VERIFIED_WITH_DATA, &p256, &[9_u8; 1023]);
        assert_eq!(browser.send(&made).await.status, StatusCode::OK);
        let stored: i32 =
            query_scalar("SELECT octet_length(credential_id) FROM passkey").fetch_one(&database.app).await.unwrap();
        assert_eq!(stored, 1023);
    })
    .await;
}

#[tokio::test]
async fn a_lost_answer_is_claimed_by_you_for_the_claiming_ticket_alone_and_within_its_30_minutes() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let claiming = Browser::with_ticket(&app, LOCAL, &code).await;
        let other = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = claiming.new_passkey().await;
        // The answer is lost: the browser keeps its claim ticket's cookie.
        assert_eq!(claiming.send(&passkey).await.status, StatusCode::OK);
        claiming.options().await.assert_error(ApiError::ClaimedByYou);
        claiming.send(&passkey).await.assert_error(ApiError::ClaimedByYou);
        other.options().await.assert_error(ApiError::AlreadyClaimed);
        other.send(&passkey).await.assert_error(ApiError::AlreadyClaimed);
        let stranger = Browser { ticket: Token::make().unwrap(), ..other.clone() };
        stranger.options().await.assert_error(ApiError::AlreadyClaimed);
        call(&app, post(LOCAL, "/api/v1/setup/account", None, answer_body(&passkey)))
            .await
            .assert_error(ApiError::ClaimTicketExpired);
        // Past the ticket's own 30 minutes, it is one ticket among others.
        let mut owner = database.logged_in_as_owner().await;
        owner
            .execute("UPDATE claim_ticket SET made_at = now() - interval '40 minutes', expires_at = now() - interval '10 minutes'")
            .await
            .unwrap();
        claiming.options().await.assert_error(ApiError::AlreadyClaimed);
        assert_claimed_once(database).await;
    })
    .await;
}

#[tokio::test]
async fn the_passkeys_keep_their_host_and_a_server_of_another_host_is_refused_at_start_and_not_ready() {
    with_database(async |database| {
        let at = |text: &str| PublicAddress::parse(text).unwrap();
        // Before the claim, any host fits.
        assert!(server::passkeys_fit(&database.app, &at("https://observatory.example.com")).await.is_ok());
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        assert_eq!(browser.send(&browser.new_passkey().await).await.status, StatusCode::OK);
        // Another port fits; another host does not.
        assert!(server::passkeys_fit(&database.app, &at("http://localhost:8080")).await.is_ok());
        let refused = server::passkeys_fit(&database.app, &at("https://observatory.example.com")).await;
        assert!(
            matches!(refused, Err(ServeError::OtherRelyingParty { ref ids, .. }) if ids == "localhost"),
            "{refused:?}"
        );
        let lines = keep_the_lines_of_this_thread();
        call(&HTTPS.app(database), get("/readyz")).await.assert_error(ApiError::NotReady);
        assert!(lines.text().contains("the install's passkeys were made for localhost"), "{}", lines.text());
        let moved = router(AppState::new(Readiness::new(), database.app.clone(), at("http://localhost:8080")).unwrap());
        assert_eq!(call(&moved, get("/readyz")).await.status, StatusCode::OK);
    })
    .await;
}

/// The statements of `lines` that name the table `claim_ticket`, as sqlx logs each statement.
fn ticket_statements(lines: &Lines) -> usize {
    lines
        .text()
        .lines()
        .filter(|line| line.contains("\"target\":\"sqlx::query\"") && line.contains("claim_ticket"))
        .count()
}

#[tokio::test]
async fn a_caller_with_a_cookie_but_no_ticket_costs_each_route_one_statement() {
    with_database(async |database| {
        let app = LOCAL.app(database);
        let code = new_code(&database.app).await;
        let browser = Browser::with_ticket(&app, LOCAL, &code).await;
        let passkey = browser.new_passkey().await;
        let stranger = Browser { ticket: Token::make().unwrap(), ..browser.clone() };
        let lines = keep_the_lines_of_this_thread();
        stranger.options().await.assert_error(ApiError::ClaimTicketExpired);
        assert_eq!(ticket_statements(&lines), 1, "{}", lines.text());
        stranger.send(&passkey).await.assert_error(ApiError::ClaimTicketExpired);
        assert_eq!(ticket_statements(&lines), 2, "{}", lines.text());
    })
    .await;
}
