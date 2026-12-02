//! The audit log: who did what, acting as what, to what, where it came from, and what changed.
//!
//! [`record`] is the one function that writes an event. [`read_after`] reads events back in the
//! order of their ids, [`count_within`] counts the recent events of one action, and
//! [`table_faults`] checks that the table is still as the migrations made it.
//!
//! # Where an event is recorded
//!
//! Each function takes the pool or one connection. Given `&mut *transaction`, an event is part of
//! that transaction: it is saved or dropped with the rest of it. Record an event in the
//! transaction of the act it records, so that both are saved or neither is.
//!
//! A limit of tries in a period, counted from the events, is the case that matters most. It locks
//! the record that the tries share, counts the recent tries with [`count_within`], records the try,
//! and raises its count, all in one transaction. The example shows it on a setup code, as the first
//! version of step C1 counted; Q dropped C1's limit in a period on 2026-11-29, and a limit of wrong
//! sign-ins (step D2) may follow the example:
//!
//! ```no_run
//! use std::time::Duration;
//!
//! use observatory_server::audit::{self, Action, Caller, Event, Origin, Target, TargetKind};
//! use sqlx::types::Uuid;
//!
//! # async fn example(pool: &sqlx::PgPool, request_id: Uuid, code: Uuid) -> Result<(), Box<dyn std::error::Error>> {
//! let mut transaction = pool.begin().await?;
//! sqlx::query("SELECT id FROM setup_code WHERE id = $1 FOR UPDATE").bind(code).execute(&mut *transaction).await?;
//! let wrong_tries = audit::count_within(&mut *transaction, Action::SetupCodeWrongTry, Duration::from_mins(15)).await?;
//! // ... refuse the try when `wrong_tries` is 5 or more ...
//! let wrong_try = Event::new(Action::SetupCodeWrongTry, Origin::Api { request_id, caller: Caller::Visitor })
//!     .on(Target::new(TargetKind::SetupCode, code));
//! audit::record(&mut *transaction, &wrong_try).await?;
//! sqlx::query("UPDATE setup_code SET wrong_tries = wrong_tries + 1 WHERE id = $1").bind(code).execute(&mut *transaction).await?;
//! transaction.commit().await?;
//! # Ok(())
//! # }
//! ```
//!
//! The next request that types a code waits for the lock of the code, and its count, made once it
//! holds the lock, sees this event. Recorded on the pool after the commit instead, the event would
//! come too late for a request that counted in between, and a crash between the commit and the
//! record would lose it. Record on the pool, after the transaction has ended, only an event whose
//! own transaction rolls back, such as a claim that failed or an emergency sign-in that was
//! refused.
//!
//! When [`record`] fails inside a transaction, PostgreSQL aborts that transaction: every later
//! statement of it fails until it is rolled back. That is meant. An act whose event cannot be
//! recorded must not be saved, so the function sets no savepoint that would let the act go on
//! without its event.
//!
//! # An event
//!
//! | Part | In an [`Event`] | Columns of `audit_event` |
//! |---|---|---|
//! | What happened | an [`Action`] | `action` |
//! | Who | the [`Origin`], and its [`Caller`] | `actor`, `person_id` |
//! | Acting as what | the [`PersonRole`] of a [`Caller::Person`] | `acting_as` |
//! | Where it came from | the [`Origin`]: the API with the request's id, or a command on the server | `way_in`, `request_id` |
//! | To what | a [`Target`] | `target_kind`, `target_id` |
//! | Whether a person must see it | the flag | `flagged` |
//! | The facts, and what changed as before and after | the [`Details`] | `details` |
//! | Its place in the order, and when | given by the database, read back in [`Recorded`] | `id`, `at` |
//!
//! The types hold only the events that the database takes. A command on the server has no
//! request id and no person, because whoever runs it acts as the server. A request to the API has
//! its id, and comes from a person or a visitor. Only a person acts in a role. Each of these is the
//! shape of a type, so an event that breaks one does not compile.
//!
//! The database checks every new event again with its own rules (`migrations/0002_audit_log.sql`).
//! It refuses every event that these types cannot write, but for one whose action or kind of
//! target this program does not know: it checks the form of those names, not the list. It also
//! refuses some that the types can write: a person who does not exist, a request id that is the
//! nil UUID, details of more than 8192 bytes as text, and a change whose before and after are the
//! same. And it takes events that are wrong in fact: a person acting in a role that they do not
//! hold, and a target that does not exist.
//!
//! The request id is the server's own id of the request, which [`crate::http`] makes: a UUID, in
//! the `x-request-id` header of the answer and in the log lines of the request.
//!
//! # The order of the events
//!
//! The ids order the events by the moment the database took each id, as its insert ran, and not by
//! the moment it became visible to others, at the commit of its transaction. So a transaction that
//! takes an id and commits later leaves a lower id behind events that others can already read, and
//! an id that a rolled-back transaction took is never used. Times order events no better: `at` is
//! the time the writing transaction began.
//!
//! [`read_after`] is complete for a reader that reads once every transaction that writes events
//! has ended: the tests, and the checks of step D3 after their requests have finished. A reader of
//! the tail of a live log, such as the Logs page of a later phase, needs a lock that writers take,
//! or a mark of what is visible, such as `pg_snapshot_xmin(pg_current_snapshot())`. Phase 2 builds
//! neither.
//!
//! # No secret
//!
//! An event holds no setup code, no token of a session or a claim ticket, no recovery code, no
//! password and no key of a passkey. People read the audit log for years, and it cannot be
//! changed, so a secret written there could never be taken out.
//!
//! The types make that hard to get wrong. [`Details`] holds only yes or no, whole numbers, ids and
//! words. A [`Name`], and so a word, is made by [`Name::new`] from a `&'static str`, so no text
//! that comes in as a `String`, as all text from a person, a browser or a file does, becomes a name
//! by accident; the database refuses free text in the details too. The rule still rests on review,
//! because the types are no wall: `String::leak` makes any text `'static`, and the form of a name,
//! one small word, lets through a setup code in small letters, and a number or an id can be made
//! from a secret's bytes. So give [`Name::new`] only text written in the source, and never put the
//! bytes of a secret into an id or a number.
//!
//! None of these functions writes a log line. The statement log of sqlx (level `debug`) holds the
//! text of each statement, which has no values in it.
//!
//! # What the database's rules stop, and what they cannot
//!
//! The application cannot change or remove an event: it has no right to, and the triggers would
//! refuse it if it had. The triggers refuse an UPDATE, a DELETE, a MERGE and a TRUNCATE of an event
//! from the owner and from a superuser too.
//!
//! The owner, which owns the table, can change the table's definition in any way, and no trigger
//! fires for that. For example, it can turn on row security with a policy that hides events from
//! the application and from [`count_within`]; make a child table, whose rows a read without `ONLY`
//! includes and no trigger guards; add a rule that drops every new event; turn a trigger off or
//! replace its function; drop or rewrite a column; make the table unlogged; restart the ids; add an
//! event with any id and time; or drop the table. A superuser can do all of that and more. Nothing
//! shows such a change afterwards: that is the sealed chain of the spec (feature G8), which phase 2
//! does not build. So the owner's password stays with the one command that migrates.
//!
//! Against some of these, the reads and the count of this module read the table `ONLY`, without
//! its child tables, and [`table_faults`] finds the changes that hide, add or drop events without
//! an error, for `/readyz` and for a check by hand.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::ser::{Serialize, SerializeMap, Serializer};
use sqlx::postgres::PgExecutor;
use sqlx::types::{Json, JsonValue, Uuid};

use crate::db::DbError;

/// Makes an enum whose every variant has one name in the database, from one list: the type, its
/// list `ALL`, `name` and `from_name`. Nothing else names the variants, so none of these can go
/// out of step with another. The documentation of each variant is in the list too.
macro_rules! enum_of_names {
    (
        $(#[doc = $doc:literal])*
        pub enum $kind:ident {
            $( $(#[doc = $variant_doc:literal])* $variant:ident => $name:literal, )+
        }
    ) => {
        $(#[doc = $doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $kind {
            $( $(#[doc = $variant_doc])* $variant, )+
        }

        impl $kind {
            /// Every one, once each, in the order of the list.
            pub const ALL: [Self; [$($name),+].len()] = [$(Self::$variant),+];

            /// The name that the database stores.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }

            /// The one of this name, if there is one.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                Self::ALL.into_iter().find(|one| one.name() == name)
            }
        }
    };
}

/// Makes [`Action`] from one list: the type, its names and its list through [`enum_of_names`], and
/// [`Action::is_always_flagged`] from the mark `always_flagged` after a name.
macro_rules! actions {
    (@flagged always_flagged) => {
        true
    };
    (@flagged) => {
        false
    };
    (
        $(#[doc = $doc:literal])*
        pub enum Action {
            $( $(#[doc = $variant_doc:literal])* $variant:ident => $name:literal $(, $flagged:ident)?; )+
        }
    ) => {
        enum_of_names! {
            $(#[doc = $doc])*
            pub enum Action {
                $( $(#[doc = $variant_doc])* $variant => $name, )+
            }
        }

        impl Action {
            /// Whether every event of this action is flagged, as one that a person must see.
            ///
            /// [`Event::new`] flags such an event itself, and no event of it can be unflagged. The
            /// database refuses one that is not flagged (`audit_event_always_flagged_action_is_flagged`),
            /// and a test holds its list to this one. Another event is flagged by [`Event::flag`]
            /// when its own facts call for it.
            #[must_use]
            pub const fn is_always_flagged(self) -> bool {
                match self {
                    $(Self::$variant => actions!(@flagged $($flagged)?),)+
                }
            }
        }
    };
}

actions! {
    /// What happened.
    ///
    /// Each action has a name of the form `<thing>.<what_happened>`, at most 100 characters, as the
    /// database checks (`audit_event_action_form`). A name of another form stops the build: a
    /// constant below checks every name when the program is compiled.
    ///
    /// These are the actions of phase 2, each with the step that first writes it: the five that
    /// the plan names, one that step C1 added, one of step C2, one of step D1, three of step D2 and
    /// one of step D4. A step adds its own in the one list that makes this type: the variant, its name, and the
    /// mark `always_flagged` when every event of it is flagged. An action that is always flagged
    /// goes into the rule `audit_event_always_flagged_action_is_flagged` of a new migration too.
    /// The step that first writes an action may still rename it or change its flag, because no
    /// event of it is stored before then. Once one is stored, its name stays: an event never
    /// changes.
    pub enum Action {
        /// `setup_code.wrong_try`: a visitor typed a wrong setup code, the target. Step C1. The fact
        /// `wrong_tries` is the code's wrong tries with this one, and `cancelled` says whether this
        /// try cancelled the code, as the 30th does; that event is flagged.
        SetupCodeWrongTry => "setup_code.wrong_try";
        /// `install.claimed`: the setup code claimed the install, and the first account was made,
        /// in one transaction. Step D1. It comes from the new person, in no role, and its target is
        /// the account. Its facts are the ids `setup_code`, `claim_ticket`, `organisation`,
        /// `passkey`, `role_grant` and `session`, the word `role` (`org_admin`), the number
        /// `algorithm` of the passkey's key, and the flags `emergency`, `backup_eligible` and
        /// `backed_up`; the last two say whether the passkey may be, and is, kept on other devices
        /// too. It is flagged.
        InstallClaimed => "install.claimed";
        /// `account.emergency_sign_in`: an attempt to sign in with the emergency account while
        /// single sign-on works, whether or not it succeeded. Always flagged. Steps D2 and D3: one
        /// for each sign-in of that account whose passkey passed. Refused for its recovery code, it
        /// comes from a visitor, with the id `passkey` and the word `reason`; signed in, from the
        /// person, with the facts of `account.signed_in` and the code's row ([`crate::sign_in`]).
        EmergencySignIn => "account.emergency_sign_in", always_flagged;
        /// `account.reset`: a reset of the first org admin, the target being the account. Always
        /// flagged (spec decision O19). Step D4 records it twice, and the word `stage` says which:
        /// `code_made` when `admin reset-admin` made the one-time code, from the server by a command,
        /// with the id `reset_code` and the id `replaced` of an open code that it cancelled; and
        /// `passkey_replaced` when the code was used, from a visitor, with the ids `reset_code` and
        /// `passkey`, the numbers `passkeys_removed`, `sessions_ended` and `algorithm`, and the flags
        /// `backup_eligible` and `backed_up` (`crate::reset`).
        AccountReset => "account.reset", always_flagged;
        /// `setting.changed`: an org admin changed a setting of the install, with its value before
        /// and after. The first is `single_sign_on_works`, which phase 3 turns on; phase 2 has no
        /// way to change a setting yet.
        SettingChanged => "setting.changed";
        /// `claim_ticket.issued`: a visitor typed the right setup code and got a claim ticket, the
        /// target, for 30 minutes. The fact `setup_code` is the id of the code. Step C2.
        ClaimTicketIssued => "claim_ticket.issued";
        /// `setup_code.made`: `admin setup-code` made a new setup code, the target. When it
        /// cancelled an open code to do so, the fact `replaced` is that code's id. Step C1.
        SetupCodeMade => "setup_code.made";
        /// `reset_code.wrong_try`: a visitor typed a wrong reset code, the target. Step D4. The fact
        /// `wrong_tries` is the code's wrong tries with this one, and `cancelled` says whether this
        /// try cancelled the code, as the 30th does; that event is flagged.
        ResetCodeWrongTry => "reset_code.wrong_try";
        /// `install.claim_lost`: a visitor's claim, whose passkey passed its checks, found in its
        /// transaction that another claim had won the race, and wrote nothing. Step D1, by Q's
        /// decision of 2026-11-30. Its target is the claim ticket, and the fact `setup_code` is the
        /// id of the code. It is recorded on the pool after the rollback, and flagged.
        ClaimLost => "install.claim_lost";
        /// `account.signed_in`: a person signed in with a passkey, the target being the account.
        /// Step D2. It comes from the person, in no role. Its facts are the ids `passkey` and
        /// `session`, the id `ended_session` when the browser's earlier session was ended by it,
        /// and the flag `backed_up` of the passkey's answer. It is not flagged.
        SignedIn => "account.signed_in";
        /// `account.sign_in_refused`: a passkey of the account, the target, failed a check of its
        /// sign-in. Step D2. It comes from a visitor, as nobody was signed in. Its facts are the id
        /// `passkey` and the word `reason`, the check that failed. It is flagged. At most 10 are
        /// recorded for one account in any 24 hours (`crate::sign_in`).
        SignInRefused => "account.sign_in_refused";
        /// `account.signed_out`: a person ended their session, the fact `session`, by signing out;
        /// the target is the account. Step D2. It comes from the person, in no role. It is not
        /// flagged.
        SignedOut => "account.signed_out";
    }
}

impl Action {
    /// The most characters an action's name has, as the database checks.
    pub const LONGEST: usize = 100;
}

enum_of_names! {
    /// A role that a person holds and acts in: the type `person_role` of the database, which
    /// `role_grant.role` and `audit_event.acting_as` share. Phase 2 knows one role.
    ///
    /// A later phase adds a role as a pair, in one change: a name in this list, and the role in the
    /// rule `person_role_known` of a new migration, which `migrations/0002_audit_log.sql` says how to
    /// change without a lock. The database tests record an event in each role of
    /// [`PersonRole::ALL`], so a role added only here fails them. A role that any event names can
    /// never be removed or renamed.
    pub enum PersonRole {
        /// `org_admin`: the org admin. The claim grants it to the first person.
        OrgAdmin => "org_admin",
    }
}

// The three examples below must not compile. They name no error code, because the stable rustdoc
// of the pinned toolchain does not check one: on 1.99.1 an example with a wrong code passed. So each
// passes for any error, and its one line is kept short so that the error can only be the one meant:
// E0559 (no such field) for the first two, E0599 (no such variant) for the third.
/// Where an event came from, and who it came from.
///
/// A command carries no request id, a visitor acts in no role, and the server sends no request to
/// the API, so none of these compiles:
///
/// ```compile_fail
/// # use observatory_server::audit::Origin;
/// # use sqlx::types::Uuid;
/// let _ = Origin::Command { request_id: Uuid::nil() };
/// ```
///
/// ```compile_fail
/// # use observatory_server::audit::{Caller, PersonRole};
/// let _ = Caller::Visitor { acting_as: Some(PersonRole::OrgAdmin) };
/// ```
///
/// ```compile_fail
/// # use observatory_server::audit::Caller;
/// let _ = Caller::Server;
/// ```
///
/// A later phase in which the server acts by itself, such as on a schedule, adds a variant here
/// and changes two rules of the database in one migration: `audit_event_known_way_in` gains the
/// way in, and `audit_event_server_acts_by_command` lets the server act by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Origin {
    /// A request to the API (`way_in` `api`).
    Api {
        /// The server's own id of the request: the UUID in its `x-request-id` header. The
        /// database refuses the nil UUID.
        request_id: Uuid,
        /// Who sent the request.
        caller: Caller,
    },
    /// A command on the server, such as `admin reset-admin` (`way_in` `command`). Whoever runs it
    /// acts as the server (`actor` `server`), in no role, because the command line knows no
    /// signed-in person.
    Command,
}

/// Who sent a request to the API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Caller {
    /// A person whom the server knows the request came from (`actor` `person`).
    Person {
        /// The person's id.
        id: Uuid,
        /// The role the person acted in, or `None` when they acted in no role, as at a sign-in.
        /// Nothing checks that the person holds it.
        acting_as: Option<PersonRole>,
    },
    /// Someone who has not signed in, such as the person who types the setup code (`actor`
    /// `visitor`). A visitor acts in no role.
    Visitor,
}

enum_of_names! {
    /// The kind of record that an event is about: the name of its table. Each table whose rows
    /// have a `uuid` id is one, and a database test holds the two to each other.
    pub enum TargetKind {
        /// `organisation`.
        Organisation => "organisation",
        /// `person`.
        Person => "person",
        /// `account`.
        Account => "account",
        /// `passkey`.
        Passkey => "passkey",
        /// `role_grant`.
        RoleGrant => "role_grant",
        /// `setup_code`.
        SetupCode => "setup_code",
        /// `claim_ticket`.
        ClaimTicket => "claim_ticket",
        /// `session`.
        Session => "session",
        /// `recovery_code`.
        RecoveryCode => "recovery_code",
        /// `reset_code`.
        ResetCode => "reset_code",
    }
}

impl TargetKind {
    /// The most characters a kind's name has, as the database checks (`audit_event_target_kind_form`).
    pub const LONGEST: usize = 63;
}

/// The record that an event is about: its kind and its id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Target {
    kind: TargetKind,
    id: Uuid,
}

impl Target {
    /// The record of `kind` with `id`.
    #[must_use]
    pub const fn new(kind: TargetKind, id: Uuid) -> Self {
        Self { kind, id }
    }

    /// The kind of the record.
    #[must_use]
    pub const fn kind(self) -> TargetKind {
        self.kind
    }

    /// The id of the record.
    #[must_use]
    pub const fn id(self) -> Uuid {
        self.id
    }
}

/// The name of a fact, or of a field that changed, in the [`Details`] of an event; and a word that
/// a fact holds, such as the reason of a cancel.
///
/// A name is a small ASCII letter, then small letters, digits and `_`, at most 63 characters in
/// all, and neither `before` nor `after`, which the details keep for what changed. It is made by
/// [`Name::new`] from a `&'static str`, which the module's section on secrets says what it keeps
/// out, and what it does not.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(Cow<'static, str>);

impl Name {
    /// The most characters a name has.
    pub const LONGEST: usize = 63;

    /// The name `name`, which must be text written in the source.
    ///
    /// Make it in a constant, such as `const REASON: Name = Name::new("reason");`. A name that
    /// breaks the rules then stops the build.
    ///
    /// # Panics
    ///
    /// When `name` breaks the rules above and the call runs when the program runs.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        assert!(
            is_a_name(name),
            "a name in the details of an audit event is a small letter, then small letters, digits and '_', at most 63 characters, and neither before nor after"
        );
        Self(Cow::Borrowed(name))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name `text` that the database gave back, when it follows the rules above.
    fn read(text: &str) -> Option<Self> {
        is_a_name(text).then(|| Self(Cow::Owned(text.to_owned())))
    }
}

/// The value of a fact, or of one side of a change, in the [`Details`] of an event.
///
/// There is no kind for free text, nor for bytes: see the module's section on secrets. The rule
/// `audit_event_details_have_their_form` of the database takes these four kinds alone.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Value {
    /// Yes or no: JSON `true` or `false`.
    Flag(bool),
    /// A whole number, such as a count of wrong tries: a JSON number.
    Number(i64),
    /// The id of a record: a JSON string, in the UUID's form with hyphens and small letters.
    Id(Uuid),
    /// One of a fixed set of words, such as the reason `replaced`: a JSON string.
    Word(Name),
}

impl Value {
    /// The value of a JSON value that [`Value`]'s own form wrote.
    fn read(json: &JsonValue) -> Option<Self> {
        match json {
            JsonValue::Bool(flag) => Some(Self::Flag(*flag)),
            JsonValue::Number(number) => number.as_i64().map(Self::Number),
            // A word has no hyphen, so a text with one is an id.
            JsonValue::String(text) if text.contains('-') => Uuid::try_parse(text).ok().map(Self::Id),
            JsonValue::String(text) => Name::read(text).map(Self::Word),
            JsonValue::Null | JsonValue::Array(_) | JsonValue::Object(_) => None,
        }
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Flag(flag) => serializer.serialize_bool(*flag),
            Self::Number(number) => serializer.serialize_i64(*number),
            Self::Id(id) => serializer.collect_str(id),
            Self::Word(word) => serializer.serialize_str(word.as_str()),
        }
    }
}

/// One field that changed: its value before, and its value after.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Change {
    /// The value before, or `None` when the field was empty, as before a record was made.
    pub before: Option<Value>,
    /// The value after, or `None` when the field is empty, as after a record was removed.
    pub after: Option<Value>,
}

/// The facts of an event, and what changed as before and after: the `details` object.
///
/// In the database, each fact is a key of the object, and the changes are two objects under the
/// keys `before` and `after`, which name the same fields. They come together, or not at all:
///
/// ```json
/// {"reason": "replaced", "before": {"single_sign_on_works": false}, "after": {"single_sign_on_works": true}}
/// ```
///
/// A fact or a change of a name that is there already replaces it. Name only the fields that
/// changed. The database refuses a change whose `before` and `after` are the same
/// (`audit_event_before_differs_from_after`), and details of more than 8192 bytes as text
/// (`audit_event_details_at_most_8192_bytes`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details {
    facts: BTreeMap<Name, Value>,
    changes: BTreeMap<Name, Change>,
}

/// The key of the details that holds each field's value before the change.
const BEFORE: &str = "before";
/// The key of the details that holds each field's value after the change.
const AFTER: &str = "after";

impl Details {
    /// No facts and no change: the details `{}`.
    #[must_use]
    pub const fn new() -> Self {
        Self { facts: BTreeMap::new(), changes: BTreeMap::new() }
    }

    /// These details and the fact `name`, which holds `value`.
    #[must_use]
    pub fn fact(mut self, name: Name, value: Value) -> Self {
        self.facts.insert(name, value);
        self
    }

    /// These details and the change of the field `name`, from `before` to `after`. `None` is an
    /// empty field: the value before a record was made, or after it was removed.
    #[must_use]
    pub fn change(mut self, name: Name, before: Option<Value>, after: Option<Value>) -> Self {
        self.changes.insert(name, Change { before, after });
        self
    }

    /// The facts, by name.
    #[must_use]
    pub const fn facts(&self) -> &BTreeMap<Name, Value> {
        &self.facts
    }

    /// The fields that changed, by name.
    #[must_use]
    pub const fn changes(&self) -> &BTreeMap<Name, Change> {
        &self.changes
    }

    /// The details of a JSON object that [`Details`]'s own form wrote.
    fn read(json: &JsonValue) -> Option<Self> {
        let JsonValue::Object(object) = json else { return None };
        let mut details = Self::new();
        let (mut before, mut after) = (None, None);
        for (key, value) in object {
            match key.as_str() {
                BEFORE => before = Some(value),
                AFTER => after = Some(value),
                _ => {
                    details.facts.insert(Name::read(key)?, Value::read(value)?);
                }
            }
        }
        let side = |json: &JsonValue| if json.is_null() { Some(None) } else { Value::read(json).map(Some) };
        match (before, after) {
            (None, None) => Some(details),
            (Some(JsonValue::Object(before)), Some(JsonValue::Object(after)))
                if !before.is_empty() && before.len() == after.len() =>
            {
                for (key, was) in before {
                    let change = Change { before: side(was)?, after: side(after.get(key)?)? };
                    details.changes.insert(Name::read(key)?, change);
                }
                Some(details)
            }
            _ => None,
        }
    }
}

impl Serialize for Details {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut object = serializer.serialize_map(None)?;
        for (name, value) in &self.facts {
            object.serialize_entry(name.as_str(), value)?;
        }
        if !self.changes.is_empty() {
            object.serialize_entry(BEFORE, &Side { changes: &self.changes, after: false })?;
            object.serialize_entry(AFTER, &Side { changes: &self.changes, after: true })?;
        }
        object.end()
    }
}

/// One side of the changes of [`Details`]: the object under `before`, or the one under `after`.
struct Side<'a> {
    changes: &'a BTreeMap<Name, Change>,
    after: bool,
}

impl Serialize for Side<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut object = serializer.serialize_map(Some(self.changes.len()))?;
        for (name, change) in self.changes {
            object.serialize_entry(name.as_str(), if self.after { &change.after } else { &change.before })?;
        }
        object.end()
    }
}

/// One event of the audit log, before the database gives it its id and its time.
///
/// Make it with [`Event::new`], then add what it has: [`Event::on`] its target, [`Event::flag`]
/// the flag, [`Event::with_details`] its details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    action: Action,
    origin: Origin,
    target: Option<Target>,
    flagged: bool,
    details: Details,
}

impl Event {
    /// The event `action`, from `origin`: no target, no details, and flagged when the action is
    /// always flagged.
    #[must_use]
    pub const fn new(action: Action, origin: Origin) -> Self {
        Self { action, origin, target: None, flagged: action.is_always_flagged(), details: Details::new() }
    }

    /// This event, about `target`.
    #[must_use]
    pub const fn on(mut self, target: Target) -> Self {
        self.target = Some(target);
        self
    }

    /// This event, flagged as one that a person must see.
    #[must_use]
    pub const fn flag(mut self) -> Self {
        self.flagged = true;
        self
    }

    /// This event, with `details` in place of the details it had.
    #[must_use]
    pub fn with_details(mut self, details: Details) -> Self {
        self.details = details;
        self
    }

    /// What happened.
    #[must_use]
    pub const fn action(&self) -> Action {
        self.action
    }

    /// Where it came from, and who it came from.
    #[must_use]
    pub const fn origin(&self) -> Origin {
        self.origin
    }

    /// The record it is about, if any.
    #[must_use]
    pub const fn target(&self) -> Option<Target> {
        self.target
    }

    /// Whether a person must see it.
    #[must_use]
    pub const fn is_flagged(&self) -> bool {
        self.flagged
    }

    /// Its facts, and what changed.
    #[must_use]
    pub const fn details(&self) -> &Details {
        &self.details
    }
}

/// The id of a recorded event: the moment the database took it, as the module's section on the
/// order of the events says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId(i64);

impl EventId {
    /// The id as the database stores it.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

/// An event as the audit log holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Recorded {
    /// Its id, which the database gave it.
    pub id: EventId,
    /// Its time, `at`, which the database gave it: the time that the writing transaction began, to
    /// the microsecond.
    pub at: SystemTime,
    /// The event.
    pub event: Event,
}

/// A stored event that this program cannot read back: an older program wrote it, or a newer one,
/// or somebody wrote it by hand.
///
/// [`read_after`] gives it in the place of the event, and goes on with the next ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the audit event {} cannot be read: {why}", id.get())]
#[non_exhaustive]
pub struct Unreadable {
    /// The event's id. `read_after(.., Some(id), ..)` reads on after it.
    pub id: EventId,
    /// Why, in words. It quotes nothing that the event holds.
    pub why: &'static str,
}

/// The columns of an event that say who, acting as what, and where it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Source<'a> {
    actor: &'a str,
    person_id: Option<Uuid>,
    acting_as: Option<&'a str>,
    /// Empty only in an event that was written before migration 2.
    way_in: Option<&'a str>,
    request_id: Option<Uuid>,
}

impl Source<'static> {
    /// The columns of `origin`.
    const fn of(origin: Origin) -> Self {
        match origin {
            Origin::Api { request_id, caller: Caller::Person { id, acting_as } } => Self {
                actor: "person",
                person_id: Some(id),
                acting_as: match acting_as {
                    Some(role) => Some(role.name()),
                    None => None,
                },
                way_in: Some("api"),
                request_id: Some(request_id),
            },
            Origin::Api { request_id, caller: Caller::Visitor } => Self {
                actor: "visitor",
                person_id: None,
                acting_as: None,
                way_in: Some("api"),
                request_id: Some(request_id),
            },
            Origin::Command => {
                Self { actor: "server", person_id: None, acting_as: None, way_in: Some("command"), request_id: None }
            }
        }
    }
}

impl Source<'_> {
    /// The origin these columns hold, or why they hold none that this program writes.
    fn origin(self) -> Result<Origin, &'static str> {
        match (self.way_in, self.actor, self.person_id, self.acting_as, self.request_id) {
            (None, ..) => Err("it was written before the way in of an event was recorded"),
            (Some("command"), "server", None, None, None) => Ok(Origin::Command),
            (Some("api"), "visitor", None, None, Some(request_id)) => {
                Ok(Origin::Api { request_id, caller: Caller::Visitor })
            }
            (Some("api"), "person", Some(id), role, Some(request_id)) => {
                let acting_as = role
                    .map(|name| PersonRole::from_name(name).ok_or("its role is not one this program knows"))
                    .transpose()?;
                Ok(Origin::Api { request_id, caller: Caller::Person { id, acting_as } })
            }
            _ => Err("its actor and its way in are not a pair this program writes"),
        }
    }
}

/// The statement of [`record`].
const RECORD: &str = "INSERT INTO audit_event (action, flagged, actor, person_id, acting_as, way_in, request_id, target_kind, target_id, details)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
     RETURNING id";

/// The statement of [`read_after`]. `ONLY`: no child table's rows. The time is the number of
/// microseconds since the start of 1970, because the `sqlx` dependency has no feature for time
/// types.
const READ_AFTER: &str =
    "SELECT id, (extract(epoch FROM at) * 1000000)::bigint, action, flagged, actor, person_id, acting_as, way_in,
            request_id, target_kind, target_id, details
     FROM ONLY audit_event
     WHERE $1::bigint IS NULL OR id > $1
     ORDER BY id
     LIMIT $2";

/// The statement that [`count_within`] sends. `ONLY`: no child table's rows. The index
/// `audit_event_action_at` serves it; it is public so that a test can check that on its plan.
pub const COUNT_WITHIN: &str =
    "SELECT count(*) FROM ONLY audit_event WHERE action = $1 AND at > now() - make_interval(secs => $2)";

/// The statement that [`count_on_within`] sends: [`COUNT_WITHIN`], for one target. The index
/// `audit_event_action_at` serves it; the events of one action in a period are few.
pub const COUNT_ON_WITHIN: &str = "SELECT count(*) FROM ONLY audit_event WHERE action = $1 AND target_kind = $2 \
     AND target_id = $3 AND at > now() - make_interval(secs => $4)";

/// The statement that [`count_by_a_visitor_on_within`] sends: [`COUNT_ON_WITHIN`], for the events
/// of a visitor alone. The index `audit_event_action_at` serves it as it serves the others.
pub const COUNT_BY_A_VISITOR_ON_WITHIN: &str = "SELECT count(*) FROM ONLY audit_event WHERE action = $1 \
     AND target_kind = $2 AND target_id = $3 AND actor = 'visitor' AND at > now() - make_interval(secs => $4)";

/// The statement that [`recorded_in_request_within`] sends: whether an event of one action came
/// from one request of the API.
///
/// The index `audit_event_action_at` serves it as it serves the counts: it reads the events of
/// the action in the period, which are few, and looks at the request's id of each. No index holds
/// the request's id.
pub const RECORDED_IN_REQUEST_WITHIN: &str = "SELECT EXISTS (SELECT FROM ONLY audit_event WHERE action = $1 \
     AND request_id = $2 AND at > now() - make_interval(secs => $3))";

/// Records `event` in the audit log, and gives back its id. The database gives the event its
/// time, `now()`, which in a transaction is the time the transaction began.
///
/// `executor` is the pool, or one connection: `&mut *transaction` makes the event part of that
/// transaction, saved or dropped with the rest of it. The module's section on where an event is
/// recorded says which to give.
///
/// It writes no log line, and the statement it sends holds no value of the event. The event holds
/// no secret: see the module's section on secrets.
///
/// # Errors
///
/// Fails when the statement fails: the database cannot be reached, the transaction has failed
/// already, or the event breaks a rule of the database, such as a person that does not exist. The
/// error names the rule. A failure inside a transaction aborts that transaction: every later
/// statement of it fails until it is rolled back.
pub async fn record<'c>(executor: impl PgExecutor<'c>, event: &Event) -> Result<EventId, DbError> {
    let source = Source::of(event.origin);
    let target = event.target;
    sqlx::query_scalar(RECORD)
        .bind(event.action.name())
        .bind(event.flagged)
        .bind(source.actor)
        .bind(source.person_id)
        .bind(source.acting_as)
        .bind(source.way_in)
        .bind(source.request_id)
        .bind(target.map(|target| target.kind.name()))
        .bind(target.map(|target| target.id))
        .bind(Json(&event.details))
        .fetch_one(executor)
        .await
        .map(EventId)
        .map_err(|source| DbError::Statement { task: "record an audit event", source })
}

/// The events with an id after `after`, or from the first when it is `None`, in the order of their
/// ids: at most `at_most` of them, each read back, or [`Unreadable`] in its place.
///
/// It reads what the statement can see. An event of a transaction that is still running when it
/// reads can later become visible with an id below one that it gave, and a read after that id
/// never gives it. So it gives every event once only to a reader that reads after every
/// transaction that writes events has ended: the tests, and the checks of step D3, such as that
/// each attempt with the emergency account left one flagged event, up to the cap of refused ones. The module's section on the
/// order of the events says what a reader of a live log needs.
///
/// An event that this program cannot read is one written before migration 2, which has no way in,
/// or one whose action, role, kind of target, pair of actor and way in, flag, time or details this
/// program does not write. Its [`Unreadable`] holds its id, so a reader can name it and read on.
///
/// # Errors
///
/// Fails when the statement fails.
pub async fn read_after<'c>(
    executor: impl PgExecutor<'c>,
    after: Option<EventId>,
    at_most: u32,
) -> Result<Vec<Result<Recorded, Unreadable>>, DbError> {
    let rows: Vec<Columns> = sqlx::query_as(READ_AFTER)
        .bind(after.map(EventId::get))
        .bind(i64::from(at_most))
        .fetch_all(executor)
        .await
        .map_err(|source| DbError::Statement { task: "read the audit events", source })?;
    Ok(rows.into_iter().map(recorded).collect())
}

/// The columns of one event, in the order of [`READ_AFTER`].
type Columns = (
    i64,
    i64,
    String,
    bool,
    String,
    Option<Uuid>,
    Option<String>,
    Option<String>,
    Option<Uuid>,
    Option<String>,
    Option<Uuid>,
    Json<JsonValue>,
);

/// The event of one row of [`READ_AFTER`].
fn recorded(columns: Columns) -> Result<Recorded, Unreadable> {
    let (
        id,
        at,
        action,
        flagged,
        actor,
        person_id,
        acting_as,
        way_in,
        request_id,
        target_kind,
        target_id,
        Json(details),
    ) = columns;
    let unreadable = |why: &'static str| Unreadable { id: EventId(id), why };
    let action = Action::from_name(&action).ok_or_else(|| unreadable("its action is not one this program knows"))?;
    let source =
        Source { actor: &actor, person_id, acting_as: acting_as.as_deref(), way_in: way_in.as_deref(), request_id };
    let origin = source.origin().map_err(unreadable)?;
    let target = match (target_kind.as_deref(), target_id) {
        (None, None) => None,
        (Some(kind), Some(target_id)) => Some(Target::new(
            TargetKind::from_name(kind)
                .ok_or_else(|| unreadable("its target is of a kind this program does not know"))?,
            target_id,
        )),
        _ => return Err(unreadable("its target has a kind without an id, or an id without a kind")),
    };
    if action.is_always_flagged() && !flagged {
        return Err(unreadable("its action is always flagged, and it is not"));
    }
    let at = time_of(at).ok_or_else(|| unreadable("its time is out of the range of this system's clock"))?;
    let details = Details::read(&details)
        .ok_or_else(|| unreadable("its details have a form that this program does not write"))?;
    Ok(Recorded { id: EventId(id), at, event: Event { action, origin, target, flagged, details } })
}

/// The time `micros` microseconds after the start of 1970, or before it when below zero, if the
/// system's clock can hold it.
fn time_of(micros: i64) -> Option<SystemTime> {
    let span = Duration::from_micros(micros.unsigned_abs());
    if micros < 0 { UNIX_EPOCH.checked_sub(span) } else { UNIX_EPOCH.checked_add(span) }
}

/// How many events of `action` the audit log holds from the last `within`, by the database's
/// clock: those after `now() - within`. In a transaction, `now()` is the time it began.
///
/// A limit of tries in a period counts with it, inside the transaction that holds the lock of what
/// the tries share, as the module's section on where an event is recorded shows. Step C1 counted
/// its wrong setup codes with it until Q dropped that limit on 2026-11-29; nothing calls it today
/// but the tests. It sends [`COUNT_WITHIN`].
///
/// # Errors
///
/// Fails when the statement fails, also when `within` reaches back before the earliest time that
/// PostgreSQL holds, in 4714 BC: more than about 6,700 years.
pub async fn count_within<'c>(executor: impl PgExecutor<'c>, action: Action, within: Duration) -> Result<i64, DbError> {
    sqlx::query_scalar(COUNT_WITHIN)
        .bind(action.name())
        .bind(within.as_secs_f64())
        .fetch_one(executor)
        .await
        .map_err(|source| DbError::Statement { task: "count the audit events", source })
}

/// How many events of `action` on the target `target` the audit log holds from the last `within`,
/// by the database's clock, as [`count_within`] counts. It sends [`COUNT_ON_WITHIN`].
///
/// The sign-in of step D2 counts its refused sign-ins of one account with it, inside the
/// transaction that holds the lock of the account's passkey, so that no two sign-ins count the same
/// place ([`crate::sign_in`]).
///
/// # Errors
///
/// Fails when the statement fails, as [`count_within`] does.
pub async fn count_on_within<'c>(
    executor: impl PgExecutor<'c>,
    action: Action,
    target: Target,
    within: Duration,
) -> Result<i64, DbError> {
    sqlx::query_scalar(COUNT_ON_WITHIN)
        .bind(action.name())
        .bind(target.kind().name())
        .bind(target.id())
        .bind(within.as_secs_f64())
        .fetch_one(executor)
        .await
        .map_err(|source| DbError::Statement { task: "count the audit events on a target", source })
}

/// How many events of `action` on the target `target` that came from a visitor
/// ([`Caller::Visitor`]) the audit log holds from the last `within`, as [`count_on_within`] counts.
/// It sends [`COUNT_BY_A_VISITOR_ON_WITHIN`].
///
/// The sign-in counts the refused emergency sign-ins of one account with it, under the lock of the
/// account's passkey ([`crate::sign_in`]): a refused one and one that signed the person in share
/// the action `account.emergency_sign_in`, and only the refused one comes from a visitor.
///
/// # Errors
///
/// Fails when the statement fails, as [`count_within`] does.
pub async fn count_by_a_visitor_on_within<'c>(
    executor: impl PgExecutor<'c>,
    action: Action,
    target: Target,
    within: Duration,
) -> Result<i64, DbError> {
    sqlx::query_scalar(COUNT_BY_A_VISITOR_ON_WITHIN)
        .bind(action.name())
        .bind(target.kind().name())
        .bind(target.id())
        .bind(within.as_secs_f64())
        .fetch_one(executor)
        .await
        .map_err(|source| DbError::Statement { task: "count a visitor's audit events on a target", source })
}

/// Whether the audit log holds an event of `action` that came from the request `request_id` of the
/// API, from the last `within`.
///
/// The period is by the database's clock, as [`count_within`] counts. It sends
/// [`RECORDED_IN_REQUEST_WITHIN`].
///
/// It sees what its statement can see: an event of a transaction that has been saved, and none of
/// one that is still running. The sign-in asks it before it records that an emergency sign-in did
/// not finish ([`crate::sign_in`]): when the answer to a commit is lost, the transaction may have
/// been saved all the same, with its event, and a second event would say that one attempt was two.
///
/// # Errors
///
/// Fails when the statement fails, as [`count_within`] does.
pub async fn recorded_in_request_within<'c>(
    executor: impl PgExecutor<'c>,
    action: Action,
    request_id: Uuid,
    within: Duration,
) -> Result<bool, DbError> {
    sqlx::query_scalar(RECORDED_IN_REQUEST_WITHIN)
        .bind(action.name())
        .bind(request_id)
        .bind(within.as_secs_f64())
        .fetch_one(executor)
        .await
        .map_err(|source| DbError::Statement { task: "look for the audit event of a request", source })
}

/// A change of the table `audit_event` that lets events be hidden, added or dropped without an
/// error, and that [`table_faults`] finds. Its message says what the change can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum TableFault {
    /// Row security is on or forced, or the table has a policy.
    #[error("the audit log has row security or a policy, which can hide events from the server and from its counts")]
    RowSecurity,
    /// The table has a rule.
    #[error("the audit log has a rule, which can change or drop the statements that write it")]
    Rule,
    /// The table has a child table.
    #[error("the audit log has a child table, whose rows a read of it can include and no trigger guards")]
    ChildTable,
    /// The table is not logged.
    #[error("the audit log is not logged, so a crash of the database empties it")]
    Unlogged,
    /// The triggers are not exactly the three of migration 2: each enabled ALWAYS, with no
    /// condition and no list of columns, calling the function of migration 2.
    #[error("the triggers of the audit log are not the three of migration 2, each always on, for every change")]
    Triggers,
    /// The function of the triggers is missing, or not the one of migration 2.
    #[error("the function of the audit log's triggers is not the one of migration 2")]
    Function,
}

/// The body of the function `audit_event_refuse_change` as migration 2 makes it, which
/// [`table_faults`] compares with the database's. A unit test finds it in the migration.
const REFUSE_CHANGE_BODY: &str = "
BEGIN
    RAISE EXCEPTION 'an audit event is kept as it was written, so % is refused', TG_OP
        USING ERRCODE = 'check_violation', CONSTRAINT = 'audit_event_kept_for_good', TABLE = 'audit_event';
END
";

/// The statement of [`table_faults`]: one column for each [`TableFault`], in its order, true when
/// the table has the fault. Every catalog that it reads may be read by every role.
const TABLE_FAULTS: &str = "
SELECT
    c.relrowsecurity OR c.relforcerowsecurity
        OR EXISTS (SELECT FROM pg_catalog.pg_policy p WHERE p.polrelid = c.oid),
    EXISTS (SELECT FROM pg_catalog.pg_rewrite r WHERE r.ev_class = c.oid),
    EXISTS (SELECT FROM pg_catalog.pg_inherits i WHERE i.inhparent = c.oid),
    c.relpersistence <> 'p',
    (SELECT coalesce(array_agg(t.tgname::text ORDER BY t.tgname), '{}')
     FROM pg_catalog.pg_trigger t WHERE t.tgrelid = c.oid AND NOT t.tgisinternal)
        IS DISTINCT FROM ARRAY['audit_event_refuse_delete', 'audit_event_refuse_truncate', 'audit_event_refuse_update']
    OR EXISTS (
        SELECT FROM pg_catalog.pg_trigger t
        WHERE t.tgrelid = c.oid AND NOT t.tgisinternal AND NOT coalesce(
            t.tgenabled = 'A'
            AND t.tgfoid = pg_catalog.to_regprocedure('public.audit_event_refuse_change()')
            AND t.tgqual IS NULL AND t.tgnargs = 0 AND t.tgattr::text = ''
            -- BEFORE (2) and FOR EACH ROW (1) with UPDATE (16) or DELETE (8); BEFORE with TRUNCATE (32).
            AND t.tgtype = CASE t.tgname
                WHEN 'audit_event_refuse_update' THEN 19
                WHEN 'audit_event_refuse_delete' THEN 11
                WHEN 'audit_event_refuse_truncate' THEN 34
            END,
            false)
    ),
    NOT EXISTS (
        SELECT FROM pg_catalog.pg_proc f JOIN pg_catalog.pg_language l ON l.oid = f.prolang
        WHERE f.oid = pg_catalog.to_regprocedure('public.audit_event_refuse_change()')
            AND l.lanname = 'plpgsql' AND NOT f.prosecdef
            AND f.proconfig = ARRAY['search_path=pg_catalog'] AND f.prosrc = $1
    )
FROM pg_catalog.pg_class c
WHERE c.oid = 'public.audit_event'::regclass";

/// The faults of the table `audit_event`: the changes of its definition, since migration 2, that
/// let events be hidden, added or dropped without an error. None when it is as migrated.
///
/// It finds row security or a policy, a rule, a child table, an unlogged table, triggers that are
/// not the three of migration 2 each enabled ALWAYS, and a changed function of the triggers. It
/// does not find every change that the owner can make; the module's section on the rules says
/// which it cannot. Any role may run it: step C2's `/readyz` and a check by hand on the server.
///
/// # Errors
///
/// Fails when the statement fails, also when the table does not exist.
pub async fn table_faults<'c>(executor: impl PgExecutor<'c>) -> Result<Vec<TableFault>, DbError> {
    let found: (bool, bool, bool, bool, bool, bool) = sqlx::query_as(TABLE_FAULTS)
        .bind(REFUSE_CHANGE_BODY)
        .fetch_one(executor)
        .await
        .map_err(|source| DbError::Statement { task: "check the table of the audit log", source })?;
    let (row_security, rule, child_table, unlogged, triggers, function) = found;
    Ok([
        (row_security, TableFault::RowSecurity),
        (rule, TableFault::Rule),
        (child_table, TableFault::ChildTable),
        (unlogged, TableFault::Unlogged),
        (triggers, TableFault::Triggers),
        (function, TableFault::Function),
    ]
    .into_iter()
    .filter_map(|(found, fault)| found.then_some(fault))
    .collect())
}

/// Takes a word from the start of `bytes`: a small ASCII letter, then small letters, digits and
/// `_`. Gives back what follows it, or `None` when `bytes` does not start with a word.
const fn take_word(bytes: &[u8]) -> Option<&[u8]> {
    let Some((first, mut rest)) = bytes.split_first() else { return None };
    if !first.is_ascii_lowercase() {
        return None;
    }
    while let Some((letter, after)) = rest.split_first() {
        if !(letter.is_ascii_lowercase() || letter.is_ascii_digit() || *letter == b'_') {
            break;
        }
        rest = after;
    }
    Some(rest)
}

/// Whether `bytes` is one word, and nothing else.
const fn is_a_word(bytes: &[u8]) -> bool {
    matches!(take_word(bytes), Some([]))
}

/// Whether `name` follows the rules of [`Name`].
const fn is_a_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() <= Name::LONGEST && is_a_word(bytes) && !matches!(bytes, b"before" | b"after")
}

/// Whether `name` has the form of an action's name: a word, a `.`, and a word.
const fn is_an_action_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.len() > Action::LONGEST {
        return false;
    }
    let Some(rest) = take_word(bytes) else { return false };
    let Some((&b'.', rest)) = rest.split_first() else { return false };
    is_a_word(rest)
}

// Every action's name and every kind's name has the form that the database checks. A name of
// another form stops the build here.
const _: () = {
    let mut actions = Action::ALL.as_slice();
    while let Some((action, rest)) = actions.split_first() {
        assert!(is_an_action_name(action.name()), "an action's name has the form <thing>.<what_happened>");
        actions = rest;
    }
    let mut kinds = TargetKind::ALL.as_slice();
    while let Some((kind, rest)) = kinds.split_first() {
        let name = kind.name().as_bytes();
        assert!(name.len() <= TargetKind::LONGEST && is_a_word(name), "a kind of target's name is one word");
        kinds = rest;
    }
};

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::panic;
    use std::time::{Duration, UNIX_EPOCH};

    use serde_json::json;
    use sqlx::types::Uuid;

    use super::{
        Action, Caller, Details, Event, Name, Origin, PersonRole, REFUSE_CHANGE_BODY, Source, Target, TargetKind,
        Value, is_a_name, is_an_action_name, time_of,
    };

    const REQUEST: Uuid = Uuid::from_u128(0x0b9f_6c1e_5d0a_4f43_9d0c_2f3f_6f0d_7c11);
    const ADA: Uuid = Uuid::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);
    const SETTING: Name = Name::new("single_sign_on_works");
    const REASON: Name = Name::new("reason");

    /// The second migration, which makes the function whose body [`REFUSE_CHANGE_BODY`] copies.
    const MIGRATION_2: &str = include_str!("../migrations/0002_audit_log.sql");

    #[test]
    fn each_action_has_a_name_of_its_own_in_the_form_the_database_checks() {
        let names: HashSet<&str> = Action::ALL.iter().map(|action| action.name()).collect();
        assert_eq!(names.len(), Action::ALL.len());
        for action in Action::ALL {
            assert!(is_an_action_name(action.name()), "{action:?}");
            assert_eq!(Action::from_name(action.name()), Some(action));
        }
        assert_eq!(Action::ALL.first(), Some(&Action::SetupCodeWrongTry));
        assert_eq!(Action::from_name("setup_code.wrong_try"), Some(Action::SetupCodeWrongTry));
        assert_eq!(Action::from_name("setup_code.renamed"), None);
    }

    #[test]
    fn the_form_of_an_action_is_a_word_a_dot_and_a_word() {
        for name in ["install.claimed", "a.b", "setup_code.wrong_try", "a9.b_9"] {
            assert!(is_an_action_name(name), "{name}");
        }
        let too_long = format!("setup_code.{}", "a".repeat(90));
        for name in [
            "",
            "claimed",
            "Install.claimed",
            "install.Claimed",
            "install.",
            ".claimed",
            "install.claimed.again",
            "install-x.claimed",
            "install claimed",
            "9install.claimed",
            "install._claimed",
            &too_long,
        ] {
            assert!(!is_an_action_name(name), "{name}");
        }
    }

    #[test]
    fn only_the_emergency_sign_in_and_the_reset_are_always_flagged_and_stay_so() {
        let always: Vec<Action> = Action::ALL.into_iter().filter(|action| action.is_always_flagged()).collect();
        assert_eq!(always, [Action::EmergencySignIn, Action::AccountReset]);
        for action in Action::ALL {
            let event = Event::new(action, Origin::Command);
            assert_eq!(event.is_flagged(), action.is_always_flagged(), "{action:?}");
            assert!(event.flag().is_flagged(), "{action:?}");
        }
    }

    #[test]
    fn the_roles_and_the_kinds_of_target_have_their_names() {
        assert_eq!(PersonRole::ALL, [PersonRole::OrgAdmin]);
        assert_eq!(PersonRole::OrgAdmin.name(), "org_admin");
        assert_eq!(PersonRole::from_name("org_admin"), Some(PersonRole::OrgAdmin));
        assert_eq!(PersonRole::from_name("Org_admin"), None);
        let names: HashSet<&str> = TargetKind::ALL.iter().map(|kind| kind.name()).collect();
        assert_eq!(names.len(), TargetKind::ALL.len());
        assert_eq!(TargetKind::ALL.len(), 10);
        for kind in TargetKind::ALL {
            assert_eq!(TargetKind::from_name(kind.name()), Some(kind));
        }
        let target = Target::new(TargetKind::SetupCode, ADA);
        assert_eq!((target.kind(), target.id()), (TargetKind::SetupCode, ADA));
    }

    #[test]
    fn a_name_is_one_small_word_and_never_before_or_after() {
        for name in ["a", "reason", "wrong_tries", "sso2", &"a".repeat(Name::LONGEST)] {
            assert!(is_a_name(name), "{name}");
        }
        // A setup code, a token in base64, a hex digest, a sentence, and the two keys of the changes.
        for name in [
            "",
            "K7QM-4XPA",
            "k7qm4xpa-",
            "dGhpcyBpcyBhIHRva2Vu+/=",
            "9f86d081884c7d65",
            "Reason",
            "a reason",
            "_reason",
            "r\u{e9}sum\u{e9}",
            "before",
            "after",
            &"a".repeat(Name::LONGEST + 1),
        ] {
            assert!(!is_a_name(name), "{name}");
            assert_eq!(Name::read(name), None, "{name}");
        }
        // What the form does not keep out, as the module's section on secrets says: a setup code
        // in small letters without its hyphen.
        assert!(is_a_name("k7qm4xpa"));
        assert_eq!(Name::read("reason"), Some(REASON));
        assert_eq!(REASON.as_str(), "reason");
    }

    #[test]
    fn a_name_that_breaks_the_rules_panics_when_it_is_made_as_the_program_runs() {
        let names: [&'static str; 3] = ["Bad", "before", "a-b"];
        for name in names {
            let made = panic::catch_unwind(|| Name::new(name));
            assert!(made.is_err(), "{name}");
        }
    }

    #[test]
    fn the_details_are_one_object_of_facts_with_before_and_after_beside_them() {
        let details = Details::new()
            .fact(REASON, Value::Word(Name::new("replaced")))
            .fact(Name::new("wrong_tries"), Value::Number(3))
            .fact(Name::new("account"), Value::Id(ADA))
            .fact(Name::new("with_recovery_code"), Value::Flag(true))
            .change(SETTING, Some(Value::Flag(false)), Some(Value::Flag(true)))
            .change(Name::new("passkey"), Some(Value::Id(ADA)), None);
        assert_eq!(
            serde_json::to_value(&details).unwrap(),
            json!({
                "reason": "replaced",
                "wrong_tries": 3,
                "account": "01234567-89ab-cdef-0123-456789abcdef",
                "with_recovery_code": true,
                "before": {"single_sign_on_works": false, "passkey": "01234567-89ab-cdef-0123-456789abcdef"},
                "after": {"single_sign_on_works": true, "passkey": null},
            })
        );
        assert_eq!(serde_json::to_string(&Details::new()).unwrap(), "{}");
        // A fact without a change has no `before` and no `after`.
        assert_eq!(serde_json::to_value(Details::new().fact(REASON, Value::Number(1))).unwrap(), json!({"reason": 1}));
    }

    #[test]
    fn the_details_read_back_as_they_were_written() {
        let details = Details::new()
            .fact(REASON, Value::Word(Name::new("too_many_wrong_tries")))
            .fact(Name::new("count"), Value::Number(-7))
            .change(SETTING, None, Some(Value::Flag(true)));
        let written = serde_json::to_value(&details).unwrap();
        assert_eq!(Details::read(&written), Some(details.clone()));
        assert_eq!(details.facts().len(), 2);
        assert_eq!(details.changes().get(&SETTING).map(|change| change.after.clone()), Some(Some(Value::Flag(true))));
        assert_eq!(Details::read(&json!({})), Some(Details::new()));
    }

    #[test]
    fn details_of_a_form_this_program_does_not_write_are_not_read() {
        for json in [
            json!([]),
            json!(null),
            json!("text"),
            json!({"Reason": "replaced"}),
            json!({"reason": "Replaced"}),
            json!({"reason": "K7QM-4XPA"}),
            json!({"reason": "a sentence"}),
            json!({"reason": 1.5}),
            json!({"reason": null}),
            json!({"reason": [1]}),
            json!({"reason": {"a": 1}}),
            json!({"reason": u64::MAX}),
            json!({"before": {"a": 1}}),
            json!({"after": {"a": 1}}),
            json!({"before": {}, "after": {}}),
            json!({"before": {"a": 1}, "after": {"b": 1}}),
            json!({"before": {"a": 1}, "after": {"a": 1, "b": 2}}),
            json!({"before": [1], "after": [1]}),
            json!({"before": {"a": "Text"}, "after": {"a": 1}}),
        ] {
            assert_eq!(Details::read(&json), None, "{json}");
        }
    }

    #[test]
    fn each_origin_has_the_columns_the_database_takes_and_reads_back_from_them() {
        let person = Origin::Api { request_id: REQUEST, caller: Caller::Person { id: ADA, acting_as: None } };
        let admin = Origin::Api {
            request_id: REQUEST,
            caller: Caller::Person { id: ADA, acting_as: Some(PersonRole::OrgAdmin) },
        };
        let visitor = Origin::Api { request_id: REQUEST, caller: Caller::Visitor };
        let cases = [
            (person, ("person", Some(ADA), None, "api", Some(REQUEST))),
            (admin, ("person", Some(ADA), Some("org_admin"), "api", Some(REQUEST))),
            (visitor, ("visitor", None, None, "api", Some(REQUEST))),
            (Origin::Command, ("server", None, None, "command", None)),
        ];
        for (origin, (actor, person_id, acting_as, way_in, request_id)) in cases {
            let source = Source::of(origin);
            assert_eq!(source, Source { actor, person_id, acting_as, way_in: Some(way_in), request_id }, "{origin:?}");
            assert_eq!(source.origin(), Ok(origin));
        }
    }

    #[test]
    fn columns_that_this_program_does_not_write_hold_no_origin() {
        let command = Source::of(Origin::Command);
        let person = Source::of(Origin::Api {
            request_id: REQUEST,
            caller: Caller::Person { id: ADA, acting_as: Some(PersonRole::OrgAdmin) },
        });
        let before_migration_2 = Source { way_in: None, request_id: None, acting_as: None, ..person };
        assert_eq!(before_migration_2.origin(), Err("it was written before the way in of an event was recorded"));
        assert_eq!(
            Source { acting_as: Some("auditor"), ..person }.origin(),
            Err("its role is not one this program knows")
        );
        for source in [
            Source { request_id: Some(REQUEST), ..command },
            Source { actor: "visitor", ..command },
            Source { way_in: Some("command"), ..person },
            Source { person_id: None, ..person },
            Source { request_id: None, ..person },
            Source { actor: "visitor", ..person },
            Source { way_in: Some("app"), ..person },
        ] {
            assert_eq!(
                source.origin(),
                Err("its actor and its way in are not a pair this program writes"),
                "{source:?}"
            );
        }
    }

    #[test]
    fn an_event_holds_what_it_was_given() {
        let target = Target::new(TargetKind::Account, ADA);
        let details = Details::new().fact(REASON, Value::Flag(false));
        let event = Event::new(Action::InstallClaimed, Origin::Command).on(target).with_details(details.clone());
        assert_eq!(event.action(), Action::InstallClaimed);
        assert_eq!(event.origin(), Origin::Command);
        assert_eq!(event.target(), Some(target));
        assert!(!event.is_flagged());
        assert_eq!(event.details(), &details);
    }

    #[test]
    fn a_time_is_read_to_the_microsecond_on_either_side_of_1970() {
        assert_eq!(time_of(0), Some(UNIX_EPOCH));
        assert_eq!(
            time_of(1_764_400_000_123_456),
            UNIX_EPOCH.checked_add(Duration::from_micros(1_764_400_000_123_456))
        );
        assert_eq!(time_of(-1), UNIX_EPOCH.checked_sub(Duration::from_micros(1)));
    }

    #[test]
    fn the_copy_of_the_triggers_function_is_the_body_that_the_migration_makes() {
        let made = format!(
            "CREATE FUNCTION audit_event_refuse_change() RETURNS trigger\n    LANGUAGE plpgsql\n    SET search_path = pg_catalog\nAS $${REFUSE_CHANGE_BODY}$$;"
        );
        assert!(MIGRATION_2.contains(&made), "{REFUSE_CHANGE_BODY}");
    }
}
