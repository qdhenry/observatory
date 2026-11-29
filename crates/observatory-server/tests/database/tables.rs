//! Each of the twelve tables: a row that the application role writes and reads back, and the
//! rules that refuse what must not be stored.
//!
//! Every statement here runs as the application role, through its pool, unless a comment says
//! otherwise. A rule is proved by a row that breaks it and is refused with the rule's name. Where
//! only the owner can write such a row, because the application cannot name the columns, the owner
//! writes it, to prove the rule that also guards against a mistake of a later migration.

use sqlx::types::Uuid;
use sqlx::{AssertSqlSafe, Executor, Row, query, query_scalar};

use crate::support::{
    ARGON2ID, CHECK, FOREIGN_KEY, TestDatabase, UNIQUE, assert_breaks, assert_no_right, organisation, person,
    person_with_account, setup_code, value, with_database,
};

/// The SHA-256 digest of a token, as the tables store it. The digests of different seeds differ.
fn digest(seed: u8) -> Vec<u8> {
    let mut bytes = vec![seed; 32];
    bytes.reverse();
    bytes
}

/// Runs `statement` as the owner, and gives back what PostgreSQL said.
async fn owner_runs(database: &TestDatabase, statement: String) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    let mut owner = database.as_owner().await;
    owner.execute(AssertSqlSafe(statement)).await
}

#[tokio::test]
async fn organisation_keeps_a_row_written_by_the_application() {
    with_database(async |database| {
        let app = &database.app;
        let id = organisation(app).await;
        let row = query("SELECT name, created_at <= now() AS made_already FROM organisation WHERE id = $1")
            .bind(id)
            .fetch_one(app)
            .await
            .unwrap();
        assert_eq!(row.get::<String, _>("name"), "Northwind Freight");
        assert!(row.get::<bool, _>("made_already"));
    })
    .await;
}

#[tokio::test]
async fn an_install_holds_one_organisation() {
    with_database(async |database| {
        let app = &database.app;
        organisation(app).await;
        assert_breaks(
            query("INSERT INTO organisation (name) VALUES ('Southwind')").execute(app).await,
            UNIQUE,
            "organisation_one_per_install",
        );
        assert_eq!(value::<i64>(app, "SELECT count(*) AS n FROM organisation", "n").await, 1);
    })
    .await;
}

#[tokio::test]
async fn a_plain_name_has_no_white_space_at_its_ends_and_no_control_or_direction_character() {
    with_database(async |database| {
        let app = &database.app;
        let organisation = organisation(app).await;
        let insert = |name: String| {
            let app = app.clone();
            async move {
                query("INSERT INTO person (organisation_id, name, email) VALUES ($1, $2, gen_random_uuid() || '@example.com')")
                    .bind(organisation)
                    .bind(name)
                    .execute(&app)
                    .await
            }
        };
        for name in [String::new(), "a".repeat(201)] {
            assert_breaks(insert(name).await, CHECK, "plain_name_length");
        }
        // White space of Unicode at either end: the space, the no-break space, the ogham space
        // mark, the thin space, the narrow no-break space and the ideographic space.
        for space in [' ', '\u{a0}', '\u{1680}', '\u{2009}', '\u{202f}', '\u{3000}'] {
            for name in [format!("{space}Ada"), format!("Ada{space}")] {
                assert_breaks(insert(name).await, CHECK, "plain_name_has_no_space_at_the_ends");
            }
        }
        // Anywhere: control characters, the line and paragraph separators, and the characters that
        // turn the direction of the text.
        let refused = ['\t', '\n', '\r', '\u{1b}', '\u{7f}', '\u{85}', '\u{9b}', '\u{2028}', '\u{2029}']
            .into_iter()
            .chain('\u{202a}'..='\u{202e}')
            .chain('\u{2066}'..='\u{2069}');
        for letter in refused {
            assert_breaks(insert(format!("A{letter}da")).await, CHECK, "plain_name_has_no_control_character");
        }
        // Names that need the zero-width non-joiner and joiner, a space or a no-break space inside,
        // and other scripts, are plain.
        for name in ["Ma\u{200c}ryam", "\u{915}\u{94d}\u{200d}\u{937}", "Ada Byron", "Ada\u{a0}Byron", "\u{5f20}\u{4f1f}"] {
            insert(name.to_owned()).await.unwrap();
        }
        insert("a".repeat(200)).await.unwrap();
        // The same rule holds for the name of the organisation, a second table of the same kind.
        let mut owner = database.as_owner().await;
        assert_breaks(
            owner.execute("UPDATE organisation SET name = name || E'\\u202e'").await,
            CHECK,
            "plain_name_has_no_control_character",
        );
    })
    .await;
}

#[tokio::test]
async fn person_keeps_a_row_written_by_the_application() {
    with_database(async |database| {
        let app = &database.app;
        let organisation = organisation(app).await;
        let id = person(app, organisation, "Ada@Example.com").await;
        let row = query("SELECT organisation_id, name, email FROM person WHERE id = $1")
            .bind(id)
            .fetch_one(app)
            .await
            .unwrap();
        assert_eq!(row.get::<Uuid, _>("organisation_id"), organisation);
        assert_eq!(row.get::<String, _>("name"), "Ada Byron");
        // The address keeps the case it was typed in.
        assert_eq!(row.get::<String, _>("email"), "Ada@Example.com");
    })
    .await;
}

#[tokio::test]
async fn a_person_belongs_to_the_organisation_and_has_an_address_of_their_own() {
    with_database(async |database| {
        let organisation = organisation(&database.app).await;
        let insert = |organisation: Uuid, email: String| {
            let app = database.app.clone();
            async move {
                query("INSERT INTO person (organisation_id, name, email) VALUES ($1, 'Ada', $2)")
                    .bind(organisation)
                    .bind(email)
                    .execute(&app)
                    .await
            }
        };
        assert_breaks(
            insert(Uuid::nil(), "ada@example.com".to_owned()).await,
            FOREIGN_KEY,
            "person_organisation_exists",
        );
        let too_long = format!("{}@example.com", "a".repeat(243));
        for email in [
            "",
            "ada",
            "@example.com",
            "ada@",
            "ada@@example.com",
            "a@b@c",
            "ada byron@example.com",
            "ada@exa mple.com",
            "ada@example.com\n",
            "ada\u{a0}@example.com",
            "ada@example.com\u{3000}",
            "ad\u{202e}a@example.com",
            &too_long,
        ] {
            assert_breaks(insert(organisation, email.to_owned()).await, CHECK, "person_email_has_its_form");
        }
        insert(organisation, format!("{}@example.com", "a".repeat(242))).await.unwrap();
        insert(organisation, "ada@example.com".to_owned()).await.unwrap();
        // The same address in other letters' case is the same address.
        assert_breaks(insert(organisation, "ADA@example.COM".to_owned()).await, UNIQUE, "person_email_unique");
    })
    .await;
}

#[tokio::test]
async fn account_keeps_a_row_written_by_the_application_with_an_id_it_may_choose() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, account) = person_with_account(app).await;
        let row =
            query("SELECT person_id, emergency FROM account WHERE id = $1").bind(account).fetch_one(app).await.unwrap();
        assert_eq!(row.get::<Uuid, _>("person_id"), ada);
        assert!(row.get::<bool, _>("emergency"));
        // A passkey is made before the account, with the account's id as its user handle.
        let organisation: Uuid = query_scalar("SELECT id FROM organisation").fetch_one(app).await.unwrap();
        let grace = person(app, organisation, "grace@example.com").await;
        let chosen = Uuid::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);
        let made: Uuid = query_scalar("INSERT INTO account (id, person_id) VALUES ($1, $2) RETURNING id")
            .bind(chosen)
            .bind(grace)
            .fetch_one(app)
            .await
            .unwrap();
        assert_eq!(made, chosen);
    })
    .await;
}

#[tokio::test]
async fn a_person_has_one_account_and_the_install_one_emergency_account() {
    with_database(async |database| {
        let app = &database.app;
        let insert = |person: Uuid, emergency: bool| {
            let app = app.clone();
            async move {
                query("INSERT INTO account (person_id, emergency) VALUES ($1, $2)")
                    .bind(person)
                    .bind(emergency)
                    .execute(&app)
                    .await
            }
        };
        assert_breaks(insert(Uuid::nil(), false).await, FOREIGN_KEY, "account_person_exists");
        let (ada, _) = person_with_account(app).await;
        assert_breaks(insert(ada, false).await, UNIQUE, "account_one_per_person");
        let organisation: Uuid = query_scalar("SELECT id FROM organisation").fetch_one(app).await.unwrap();
        let grace = person(app, organisation, "grace@example.com").await;
        assert_breaks(insert(grace, true).await, UNIQUE, "account_one_emergency");
        insert(grace, false).await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn passkey_keeps_a_row_written_by_the_application_which_may_change_and_remove_it() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let id: Uuid = query_scalar(
            "INSERT INTO passkey (account_id, credential_id, credential) VALUES ($1, $2, '{\"counter\": 0}') RETURNING id",
        )
        .bind(account)
        .bind(vec![7_u8; 16])
        .fetch_one(app)
        .await
        .unwrap();
        // A sign-in writes the passkey again, with its new counter.
        query("UPDATE passkey SET credential = '{\"counter\": 1}' WHERE id = $1").bind(id).execute(app).await.unwrap();
        let row = query("SELECT account_id, credential_id, credential ->> 'counter' AS counter FROM passkey WHERE id = $1")
            .bind(id)
            .fetch_one(app)
            .await
            .unwrap();
        assert_eq!(row.get::<Uuid, _>("account_id"), account);
        assert_eq!(row.get::<Vec<u8>, _>("credential_id"), vec![7_u8; 16]);
        assert_eq!(row.get::<String, _>("counter"), "1");
        // A reset removes the old passkeys.
        query("DELETE FROM passkey WHERE account_id = $1").bind(account).execute(app).await.unwrap();
        assert_eq!(value::<i64>(app, "SELECT count(*) AS n FROM passkey", "n").await, 0);
    })
    .await;
}

#[tokio::test]
async fn a_passkey_has_a_credential_id_of_its_own_of_at_most_1023_bytes_and_an_object() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let insert = |account: Uuid, credential_id: Vec<u8>, credential: &'static str| {
            let app = app.clone();
            async move {
                query("INSERT INTO passkey (account_id, credential_id, credential) VALUES ($1, $2, $3::jsonb)")
                    .bind(account)
                    .bind(credential_id)
                    .bind(credential)
                    .execute(&app)
                    .await
            }
        };
        assert_breaks(insert(Uuid::nil(), vec![1], "{}").await, FOREIGN_KEY, "passkey_account_exists");
        for length in [0, 1024] {
            assert_breaks(insert(account, vec![1; length], "{}").await, CHECK, "passkey_credential_id_length");
        }
        for credential in ["[]", "\"text\"", "null", "3"] {
            assert_breaks(insert(account, vec![1], credential).await, CHECK, "passkey_credential_is_an_object");
        }
        insert(account, vec![1; 1023], "{}").await.unwrap();
        assert_breaks(insert(account, vec![1; 1023], "{}").await, UNIQUE, "passkey_credential_id_unique");
    })
    .await;
}

#[tokio::test]
async fn role_grant_keeps_a_row_written_by_the_application() {
    with_database(async |database| {
        let app = &database.app;
        let (person, _) = person_with_account(app).await;
        // The claim grants the first org admin role, and nobody granted it.
        let id: Uuid = query_scalar("INSERT INTO role_grant (person_id, role) VALUES ($1, 'org_admin') RETURNING id")
            .bind(person)
            .fetch_one(app)
            .await
            .unwrap();
        let row = query(
            "SELECT person_id, role, granted_by, granted_at <= now() AS granted_already FROM role_grant WHERE id = $1",
        )
        .bind(id)
        .fetch_one(app)
        .await
        .unwrap();
        assert_eq!(row.get::<Uuid, _>("person_id"), person);
        assert_eq!(row.get::<String, _>("role"), "org_admin");
        assert_eq!(row.get::<Option<Uuid>, _>("granted_by"), None);
        assert!(row.get::<bool, _>("granted_already"));
    })
    .await;
}

#[tokio::test]
async fn a_role_is_known_held_once_and_granted_by_the_claim_once() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, _) = person_with_account(app).await;
        let organisation: Uuid = query_scalar("SELECT id FROM organisation").fetch_one(app).await.unwrap();
        let grace = person(app, organisation, "grace@example.com").await;
        let insert = |person: Uuid, role: &'static str, granted_by: Option<Uuid>| {
            let app = app.clone();
            async move {
                query("INSERT INTO role_grant (person_id, role, granted_by) VALUES ($1, $2, $3)")
                    .bind(person)
                    .bind(role)
                    .bind(granted_by)
                    .execute(&app)
                    .await
            }
        };
        // Since migration 2 the role has the type `person_role`, which an audit event's role shares,
        // and that type's rule replaces the check `role_grant_known_role` of the first migration.
        for role in ["unit_admin", "auditor", "Org_admin", ""] {
            assert_breaks(insert(ada, role, None).await, CHECK, "person_role_known");
        }
        assert_breaks(insert(Uuid::nil(), "org_admin", None).await, FOREIGN_KEY, "role_grant_person_exists");
        assert_breaks(insert(grace, "org_admin", Some(Uuid::nil())).await, FOREIGN_KEY, "role_grant_granter_exists");
        insert(ada, "org_admin", None).await.unwrap();
        assert_breaks(insert(ada, "org_admin", Some(grace)).await, UNIQUE, "role_grant_once_per_person");
        assert_breaks(insert(grace, "org_admin", None).await, UNIQUE, "role_grant_one_by_the_claim");
        insert(grace, "org_admin", Some(ada)).await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn setup_code_keeps_a_row_that_the_application_writes_counts_cancels_and_uses() {
    with_database(async |database| {
        let app = &database.app;
        let first = setup_code(app).await;
        // The database gave the code its time and its 24 hours, and no wrong try.
        let row = query(
            "SELECT code_hash, wrong_tries, made_at <= now() AS made_already, expires_at - made_at = interval '24 hours' AS lasts_a_day
             FROM setup_code WHERE id = $1",
        )
        .bind(first)
        .fetch_one(app)
        .await
        .unwrap();
        assert_eq!(row.get::<String, _>("code_hash"), ARGON2ID);
        assert_eq!(row.get::<i32, _>("wrong_tries"), 0);
        assert!(row.get::<bool, _>("made_already"));
        assert!(row.get::<bool, _>("lasts_a_day"));

        let tries: i32 = query_scalar("UPDATE setup_code SET wrong_tries = wrong_tries + 1 WHERE id = $1 RETURNING wrong_tries")
            .bind(first)
            .fetch_one(app)
            .await
            .unwrap();
        assert_eq!(tries, 1);
        // `admin setup-code` cancels the open code, giving the reason, then makes the next one.
        // The database writes the time of the cancel.
        let cancelled_now: bool = query_scalar(
            "UPDATE setup_code SET cancelled_because = 'replaced' WHERE id = $1 RETURNING cancelled_at = now()",
        )
        .bind(first)
        .fetch_one(app)
        .await
        .unwrap();
        assert!(cancelled_now);
        let second = setup_code(app).await;
        // The claim uses the code, naming the person. The database writes the time of the use.
        let (person, _) = person_with_account(app).await;
        let used_now: bool =
            query_scalar("UPDATE setup_code SET used_by = $2 WHERE id = $1 RETURNING used_at = now()")
                .bind(second)
                .bind(person)
                .fetch_one(app)
                .await
                .unwrap();
        assert!(used_now);
        let used_by: Option<Uuid> =
            query_scalar("SELECT used_by FROM setup_code WHERE id = $1").bind(second).fetch_one(app).await.unwrap();
        assert_eq!(used_by, Some(person));
    })
    .await;
}

#[tokio::test]
async fn a_setup_code_is_an_argon2id_hash_and_only_one_is_open() {
    with_database(async |database| {
        let app = &database.app;
        let insert = |hash: &'static str| {
            let app = app.clone();
            async move { query("INSERT INTO setup_code (code_hash) VALUES ($1)").bind(hash).execute(&app).await }
        };
        // The code itself, or a hash of another kind, is refused.
        for hash in
            ["K7QM-4XPA", "K7QM4XPA", "$argon2i$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA", "$2b$12$abcdefghijklmnopqrstuv"]
        {
            assert_breaks(insert(hash).await, CHECK, "setup_code_hash_is_argon2id");
        }
        insert(ARGON2ID).await.unwrap();
        assert_breaks(insert(ARGON2ID).await, UNIQUE, "setup_code_one_open");
    })
    .await;
}

#[tokio::test]
async fn the_application_chooses_no_time_and_no_mark_of_a_setup_code_itself() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        for statement in [
            // A code made 25 hours ago, or 23 hours from now.
            "INSERT INTO setup_code (code_hash, made_at) VALUES ('$argon2id$x', now() - interval '25 hours')",
            "INSERT INTO setup_code (code_hash, made_at) VALUES ('$argon2id$x', now() + interval '23 hours')",
            "INSERT INTO setup_code (code_hash, expires_at) VALUES ('$argon2id$x', now() + interval '1 hour')",
            "INSERT INTO setup_code (code_hash, wrong_tries) VALUES ('$argon2id$x', 0)",
            "INSERT INTO setup_code (code_hash, cancelled_because) VALUES ('$argon2id$x', 'replaced')",
            "INSERT INTO setup_code (id, code_hash) VALUES (gen_random_uuid(), '$argon2id$x')",
            // A time of the use or the cancel, chosen inside the code's window.
            "UPDATE setup_code SET used_at = made_at + interval '1 minute'",
            "UPDATE setup_code SET cancelled_at = now()",
            "UPDATE setup_code SET expires_at = now() + interval '1 hour'",
            "UPDATE setup_code SET made_at = now()",
            "UPDATE setup_code SET code_hash = '$argon2id$x'",
        ] {
            assert_no_right(app.execute(statement).await, statement);
        }
        // The refused statements changed nothing: the code is still open.
        let still_open: bool =
            query_scalar("SELECT cancelled_at IS NULL AND used_at IS NULL FROM setup_code WHERE id = $1")
                .bind(code)
                .fetch_one(app)
                .await
                .unwrap();
        assert!(still_open);
    })
    .await;
}

#[tokio::test]
async fn wrong_tries_rise_one_at_a_time_and_cancel_the_code_at_30() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        let update = |set: &'static str| {
            let app = app.clone();
            async move { query(AssertSqlSafe(format!("UPDATE setup_code SET {set} WHERE id = $1"))).bind(code).execute(&app).await }
        };
        for set in ["wrong_tries = -1", "wrong_tries = 2", "wrong_tries = wrong_tries + 2"] {
            assert_breaks(update(set).await, CHECK, "setup_code_wrong_tries_only_rise");
        }
        update("wrong_tries = wrong_tries + 1").await.unwrap();
        assert_breaks(update("wrong_tries = 0").await, CHECK, "setup_code_wrong_tries_only_rise");
        for _ in 2..30 {
            update("wrong_tries = wrong_tries + 1").await.unwrap();
        }
        // The 30th wrong try alone, or with a cancel for another reason, is refused.
        assert_breaks(update("wrong_tries = 30").await, CHECK, "setup_code_cancelled_at_30_wrong_tries");
        assert_breaks(
            update("wrong_tries = 30, cancelled_because = 'replaced'").await,
            CHECK,
            "setup_code_cancelled_at_30_wrong_tries",
        );
        assert_breaks(update("cancelled_because = 'bored'").await, CHECK, "setup_code_known_cancel_reason");
        update("wrong_tries = 30, cancelled_because = 'too_many_wrong_tries'").await.unwrap();
        // The owner, who may write every column, still cannot store a count outside 0 to 30.
        for tries in ["-1", "31"] {
            assert_breaks(
                owner_runs(
                    database,
                    format!(
                        "INSERT INTO setup_code (code_hash, wrong_tries, cancelled_at, cancelled_because) VALUES ('{ARGON2ID}', {tries}, now(), 'too_many_wrong_tries')"
                    ),
                )
                .await,
                CHECK,
                "setup_code_wrong_tries_in_range",
            );
        }
    })
    .await;
}

#[tokio::test]
async fn a_used_or_cancelled_setup_code_never_changes_again() {
    with_database(async |database| {
        let app = &database.app;
        let (ada, _) = person_with_account(app).await;
        let organisation: Uuid = query_scalar("SELECT id FROM organisation").fetch_one(app).await.unwrap();
        let grace = person(app, organisation, "grace@example.com").await;
        let change = |code: Uuid, set: &'static str| {
            let app = app.clone();
            async move {
                // `$2` is Grace in every change, also where the change does not name her.
                let statement =
                    format!("UPDATE setup_code SET {set} WHERE id = $1 AND $2::uuid IS NOT DISTINCT FROM $2");
                query(AssertSqlSafe(statement)).bind(code).bind(grace).execute(&app).await
            }
        };

        let cancelled = setup_code(app).await;
        query("UPDATE setup_code SET cancelled_because = 'replaced' WHERE id = $1")
            .bind(cancelled)
            .execute(app)
            .await
            .unwrap();
        // Open again with its count back at 0, or counted on, or used: each is refused.
        for set in [
            "cancelled_because = NULL",
            "cancelled_because = NULL, wrong_tries = 0",
            "wrong_tries = wrong_tries + 1",
            "used_by = $2",
        ] {
            assert_breaks(change(cancelled, set).await, CHECK, "setup_code_closed_for_good");
        }

        let used = setup_code(app).await;
        query("UPDATE setup_code SET used_by = $2 WHERE id = $1").bind(used).bind(ada).execute(app).await.unwrap();
        // Unused again, used by someone else, or cancelled: each is refused.
        for set in ["used_by = NULL", "used_by = $2", "cancelled_because = 'replaced'", "wrong_tries = wrong_tries + 1"]
        {
            assert_breaks(change(used, set).await, CHECK, "setup_code_closed_for_good");
        }
        let still: (Option<Uuid>, bool) =
            sqlx::query_as("SELECT used_by, used_at IS NOT NULL FROM setup_code WHERE id = $1")
                .bind(used)
                .fetch_one(app)
                .await
                .unwrap();
        assert_eq!(still, (Some(ada), true));
    })
    .await;
}

#[tokio::test]
async fn an_expired_setup_code_cannot_be_used_and_the_marks_come_in_pairs() {
    with_database(async |database| {
        let app = &database.app;
        let (person, _) = person_with_account(app).await;
        // The owner writes a code that expired an hour ago: the application can only write new codes.
        let mut owner = database.as_owner().await;
        let expired: Uuid = query_scalar(
            "INSERT INTO setup_code (code_hash, made_at, expires_at)
             VALUES ($1, now() - interval '25 hours', now() - interval '1 hour') RETURNING id",
        )
        .bind(ARGON2ID)
        .fetch_one(&mut owner)
        .await
        .unwrap();
        assert_breaks(
            query("UPDATE setup_code SET used_by = $2 WHERE id = $1").bind(expired).bind(person).execute(app).await,
            CHECK,
            "setup_code_used_before_it_expires",
        );
        query("UPDATE setup_code SET cancelled_because = 'replaced' WHERE id = $1").bind(expired).execute(app).await.unwrap();
        let open = setup_code(app).await;
        assert_breaks(
            query("UPDATE setup_code SET used_by = $2 WHERE id = $1").bind(open).bind(Uuid::nil()).execute(app).await,
            FOREIGN_KEY,
            "setup_code_user_exists",
        );

        // A row that only the owner could write: each mark needs its time, and the reverse.
        let rows = [
            ("cancelled_at", "now()".to_owned(), "setup_code_cancel_has_its_reason"),
            ("cancelled_because", "'replaced'".to_owned(), "setup_code_cancel_has_its_reason"),
            ("used_at", "now()".to_owned(), "setup_code_use_has_its_person"),
            ("used_by", format!("'{person}'"), "setup_code_use_has_its_person"),
            (
                "cancelled_at, cancelled_because",
                "now() - interval '48 hours', 'replaced'".to_owned(),
                "setup_code_cancelled_after_it_was_made",
            ),
            (
                "used_at, used_by, cancelled_at, cancelled_because",
                format!("now(), '{person}', now(), 'replaced'"),
                "setup_code_used_or_cancelled",
            ),
        ];
        for (columns, values, rule) in rows {
            assert_breaks(
                owner_runs(database, format!("INSERT INTO setup_code (code_hash, {columns}) VALUES ('{ARGON2ID}', {values})"))
                    .await,
                CHECK,
                rule,
            );
        }
        for lasts in ["24 hours 1 second", "48 hours", "0 seconds", "-1 hour"] {
            assert_breaks(
                owner_runs(
                    database,
                    format!("INSERT INTO setup_code (code_hash, expires_at) VALUES ('{ARGON2ID}', now() + interval '{lasts}')"),
                )
                .await,
                CHECK,
                "setup_code_lasts_at_most_24_hours",
            );
        }
    })
    .await;
}

#[tokio::test]
async fn the_install_is_claimed_once() {
    with_database(async |database| {
        let app = &database.app;
        let (person, _) = person_with_account(app).await;
        let first = setup_code(app).await;
        query("UPDATE setup_code SET used_by = $2 WHERE id = $1").bind(first).bind(person).execute(app).await.unwrap();
        // A code made after the claim can be open, and can never be used.
        let after_the_claim = setup_code(app).await;
        assert_breaks(
            query("UPDATE setup_code SET used_by = $2 WHERE id = $1")
                .bind(after_the_claim)
                .bind(person)
                .execute(app)
                .await,
            UNIQUE,
            "setup_code_used_once",
        );
    })
    .await;
}

#[tokio::test]
async fn claim_ticket_keeps_a_row_written_by_the_application() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        let id: Uuid =
            query_scalar("INSERT INTO claim_ticket (setup_code_id, token_hash) VALUES ($1, $2) RETURNING id")
                .bind(code)
                .bind(digest(1))
                .fetch_one(app)
                .await
                .unwrap();
        let row = query(
            "SELECT setup_code_id, token_hash, expires_at - made_at = interval '30 minutes' AS lasts_half_an_hour
             FROM claim_ticket WHERE id = $1",
        )
        .bind(id)
        .fetch_one(app)
        .await
        .unwrap();
        assert_eq!(row.get::<Uuid, _>("setup_code_id"), code);
        assert_eq!(row.get::<Vec<u8>, _>("token_hash"), digest(1));
        assert!(row.get::<bool, _>("lasts_half_an_hour"));
    })
    .await;
}

#[tokio::test]
async fn a_claim_ticket_is_a_digest_of_its_own_for_a_code_and_lasts_at_most_30_minutes() {
    with_database(async |database| {
        let app = &database.app;
        let code = setup_code(app).await;
        let insert = |code: Uuid, token_hash: Vec<u8>| {
            let app = app.clone();
            async move {
                query("INSERT INTO claim_ticket (setup_code_id, token_hash) VALUES ($1, $2)")
                    .bind(code)
                    .bind(token_hash)
                    .execute(&app)
                    .await
            }
        };
        assert_breaks(insert(Uuid::nil(), digest(1)).await, FOREIGN_KEY, "claim_ticket_code_exists");
        for token_hash in [vec![], vec![1; 31], vec![1; 33], vec![1; 64]] {
            assert_breaks(insert(code, token_hash).await, CHECK, "claim_ticket_token_hash_is_sha256");
        }
        insert(code, digest(1)).await.unwrap();
        assert_breaks(insert(code, digest(1)).await, UNIQUE, "claim_ticket_token_hash_unique");
        for statement in [
            "INSERT INTO claim_ticket (setup_code_id, token_hash, expires_at) SELECT id, '\\x00', now() FROM setup_code",
            "INSERT INTO claim_ticket (setup_code_id, token_hash, made_at) SELECT id, '\\x00', now() FROM setup_code",
        ] {
            assert_no_right(app.execute(statement).await, statement);
        }
        for lasts in ["30 minutes 1 second", "1 hour", "0 seconds"] {
            assert_breaks(
                owner_runs(
                    database,
                    format!(
                        "INSERT INTO claim_ticket (setup_code_id, token_hash, expires_at) VALUES ('{code}', '\\x{}', now() + interval '{lasts}')",
                        "ab".repeat(32)
                    ),
                )
                .await,
                CHECK,
                "claim_ticket_lasts_at_most_30_minutes",
            );
        }
    })
    .await;
}

#[tokio::test]
async fn session_keeps_a_row_written_by_the_application_which_may_use_and_end_it() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let id: Uuid = query_scalar("INSERT INTO session (account_id, token_hash) VALUES ($1, $2) RETURNING id")
            .bind(account)
            .bind(digest(2))
            .fetch_one(app)
            .await
            .unwrap();
        // A request with the session moves its last use on, to the database's time, whatever the
        // statement gave.
        let used_now: bool = query_scalar(
            "UPDATE session SET last_used_at = now() + interval '1 hour' WHERE id = $1 RETURNING last_used_at = now()",
        )
        .bind(id)
        .fetch_one(app)
        .await
        .unwrap();
        assert!(used_now);
        let row = query(
            "SELECT account_id, token_hash, expires_at - started_at = interval '168 hours' AS lasts_a_week
             FROM session WHERE id = $1",
        )
        .bind(id)
        .fetch_one(app)
        .await
        .unwrap();
        assert_eq!(row.get::<Uuid, _>("account_id"), account);
        assert_eq!(row.get::<Vec<u8>, _>("token_hash"), digest(2));
        assert!(row.get::<bool, _>("lasts_a_week"));
        // Sign-out ends it.
        query("DELETE FROM session WHERE id = $1").bind(id).execute(app).await.unwrap();
        assert_eq!(value::<i64>(app, "SELECT count(*) AS n FROM session", "n").await, 0);
    })
    .await;
}

#[tokio::test]
async fn a_session_is_a_digest_of_its_own_for_an_account_with_times_from_the_database() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let insert = |account: Uuid, token_hash: Vec<u8>| {
            let app = app.clone();
            async move {
                query("INSERT INTO session (account_id, token_hash) VALUES ($1, $2)")
                    .bind(account)
                    .bind(token_hash)
                    .execute(&app)
                    .await
            }
        };
        assert_breaks(insert(Uuid::nil(), digest(1)).await, FOREIGN_KEY, "session_account_exists");
        for token_hash in [vec![], vec![1; 31], vec![1; 33]] {
            assert_breaks(insert(account, token_hash).await, CHECK, "session_token_hash_is_sha256");
        }
        insert(account, digest(1)).await.unwrap();
        assert_breaks(insert(account, digest(1)).await, UNIQUE, "session_token_hash_unique");
        // A session that starts 6 days and 23 hours from now, and so lasts about 14 days.
        for column in ["started_at", "last_used_at", "expires_at"] {
            let statement =
                format!("INSERT INTO session (account_id, token_hash, {column}) VALUES ('{account}', '\\x00', now() + interval '167 hours')");
            assert_no_right(app.execute(AssertSqlSafe(statement.clone())).await, &statement);
        }
        let hash = format!("\\x{}", "cd".repeat(32));
        for (expires, last_used, rule) in [
            ("168 hours 1 second", "0 seconds", "session_lasts_at_most_7_days"),
            ("0 seconds", "0 seconds", "session_lasts_at_most_7_days"),
            ("1 hour", "-1 second", "session_used_while_it_lasts"),
            ("1 hour", "1 hour 1 second", "session_used_while_it_lasts"),
        ] {
            assert_breaks(
                owner_runs(
                    database,
                    format!(
                        "INSERT INTO session (account_id, token_hash, expires_at, last_used_at)
                         VALUES ('{account}', '{hash}', now() + interval '{expires}', now() + interval '{last_used}')"
                    ),
                )
                .await,
                CHECK,
                rule,
            );
        }
    })
    .await;
}

#[tokio::test]
async fn a_session_that_has_ended_cannot_be_used_again() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        // The owner writes three sessions: one past its end, one 13 hours without use, and one
        // 11 hours without use.
        let mut owner = database.as_owner().await;
        for (seed, started, last_used, expires) in [
            (1_u8, "-170 hours", "-3 hours", "-2 hours"),
            (2, "-13 hours", "-13 hours", "155 hours"),
            (3, "-11 hours", "-11 hours", "157 hours"),
        ] {
            query(AssertSqlSafe(format!(
                "INSERT INTO session (account_id, token_hash, started_at, last_used_at, expires_at)
                 VALUES ($1, $2, now() + interval '{started}', now() + interval '{last_used}', now() + interval '{expires}')"
            )))
            .bind(account)
            .bind(digest(seed))
            .execute(&mut owner)
            .await
            .unwrap();
        }
        let touch = |seed: u8| {
            let app = app.clone();
            async move { query("UPDATE session SET last_used_at = now() WHERE token_hash = $1").bind(digest(seed)).execute(&app).await }
        };
        assert_breaks(touch(1).await, CHECK, "session_has_ended");
        assert_breaks(touch(2).await, CHECK, "session_has_ended");
        touch(3).await.unwrap();
        // The query of a sign-in asks for a session that has not ended, and so finds none of the
        // two, without an error.
        let found = query(
            "UPDATE session SET last_used_at = now()
             WHERE token_hash = ANY($1) AND expires_at > now() AND last_used_at > now() - interval '12 hours'",
        )
        .bind(vec![digest(1), digest(2)])
        .execute(app)
        .await
        .unwrap();
        assert_eq!(found.rows_affected(), 0);
    })
    .await;
}

#[tokio::test]
async fn a_session_of_7_days_is_168_hours_in_every_time_zone() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let mut owner = database.as_owner().await;
        owner.execute("SET TimeZone = 'America/New_York'").await.unwrap();
        // The clocks of New York go forward on 14 March 2027, so 7 days of its calendar are 167 hours.
        let seven_days: String = query_scalar(
            "SELECT (timestamptz '2027-03-10 12:00Z' + interval '7 days' - timestamptz '2027-03-10 12:00Z')::text",
        )
        .fetch_one(&mut owner)
        .await
        .unwrap();
        assert_eq!(seven_days, "6 days 23:00:00");
        // A session of 168 hours across that change is within the rule, in New York too.
        query(
            "INSERT INTO session (account_id, token_hash, started_at, last_used_at, expires_at)
             VALUES ($1, $2, '2027-03-10 12:00Z', '2027-03-10 12:00Z', timestamptz '2027-03-10 12:00Z' + interval '168 hours')",
        )
        .bind(account)
        .bind(digest(9))
        .execute(&mut owner)
        .await
        .unwrap();
        let lasts: String = query_scalar("SELECT (expires_at - started_at)::text FROM session WHERE token_hash = $1")
            .bind(digest(9))
            .fetch_one(app)
            .await
            .unwrap();
        assert_eq!(lasts, "7 days");
    })
    .await;
}

#[tokio::test]
async fn recovery_code_keeps_a_row_written_by_the_application_which_may_use_it_once() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let id: Uuid = query_scalar("INSERT INTO recovery_code (account_id, code_hash) VALUES ($1, $2) RETURNING id")
            .bind(account)
            .bind(ARGON2ID)
            .fetch_one(app)
            .await
            .unwrap();
        // The time of the use is the database's, whatever the statement gave.
        let used_now: bool = query_scalar(
            "UPDATE recovery_code SET used_at = now() - interval '1 hour' WHERE id = $1 RETURNING used_at = now()",
        )
        .bind(id)
        .fetch_one(app)
        .await
        .unwrap();
        assert!(used_now);
        let row = query("SELECT account_id, code_hash, used_at IS NOT NULL AS used FROM recovery_code WHERE id = $1")
            .bind(id)
            .fetch_one(app)
            .await
            .unwrap();
        assert_eq!(row.get::<Uuid, _>("account_id"), account);
        assert_eq!(row.get::<String, _>("code_hash"), ARGON2ID);
        assert!(row.get::<bool, _>("used"));
    })
    .await;
}

#[tokio::test]
async fn a_recovery_code_is_a_hash_of_an_account_and_a_used_one_stays_used() {
    with_database(async |database| {
        let app = &database.app;
        let (_, account) = person_with_account(app).await;
        let insert = |account: Uuid, hash: &'static str| {
            let app = app.clone();
            async move {
                query("INSERT INTO recovery_code (account_id, code_hash) VALUES ($1, $2)")
                    .bind(account)
                    .bind(hash)
                    .execute(&app)
                    .await
            }
        };
        assert_breaks(insert(Uuid::nil(), ARGON2ID).await, FOREIGN_KEY, "recovery_code_account_exists");
        assert_breaks(insert(account, "7GQ2-X9KD-M3PL").await, CHECK, "recovery_code_hash_is_argon2id");
        insert(account, ARGON2ID).await.unwrap();
        for statement in [
            "INSERT INTO recovery_code (account_id, code_hash, used_at) SELECT id, '$argon2id$x', now() FROM account",
            "INSERT INTO recovery_code (account_id, code_hash, made_at) SELECT id, '$argon2id$x', now() FROM account",
        ] {
            assert_no_right(app.execute(statement).await, statement);
        }
        query("UPDATE recovery_code SET used_at = now()").execute(app).await.unwrap();
        for set in ["used_at = NULL", "used_at = now()"] {
            assert_breaks(
                app.execute(AssertSqlSafe(format!("UPDATE recovery_code SET {set}"))).await,
                CHECK,
                "recovery_code_used_for_good",
            );
        }
        assert_breaks(
            owner_runs(
                database,
                format!(
                    "INSERT INTO recovery_code (account_id, code_hash, used_at) VALUES ('{account}', '{ARGON2ID}', now() - interval '1 second')"
                ),
            )
            .await,
            CHECK,
            "recovery_code_used_after_it_was_made",
        );
    })
    .await;
}

#[tokio::test]
async fn setup_step_keeps_the_rows_written_by_the_application() {
    with_database(async |database| {
        let app = &database.app;
        let (person, _) = person_with_account(app).await;
        // The claim marks steps 1 and 2 done.
        query("INSERT INTO setup_step (step, state, changed_by) VALUES ('setup_code', 'done', $1), ('account', 'done', $1)")
            .bind(person)
            .execute(app)
            .await
            .unwrap();
        let rows = query("SELECT step, state, changed_by, changed_at <= now() AS changed_already FROM setup_step ORDER BY step")
            .fetch_all(app)
            .await
            .unwrap();
        let steps: Vec<(String, String, Uuid, bool)> = rows
            .iter()
            .map(|row| (row.get("step"), row.get("state"), row.get("changed_by"), row.get("changed_already")))
            .collect();
        assert_eq!(
            steps,
            [
                ("account".to_owned(), "done".to_owned(), person, true),
                ("setup_code".to_owned(), "done".to_owned(), person, true)
            ]
        );
    })
    .await;
}

#[tokio::test]
async fn a_setup_step_is_a_known_step_in_a_known_state_once() {
    with_database(async |database| {
        let app = &database.app;
        let (person, _) = person_with_account(app).await;
        let insert = |step: &'static str, state: &'static str, by: Uuid| {
            let app = app.clone();
            async move {
                query("INSERT INTO setup_step (step, state, changed_by) VALUES ($1, $2, $3)")
                    .bind(step)
                    .bind(state)
                    .bind(by)
                    .execute(&app)
                    .await
            }
        };
        for step in ["vault", "ai_model", "Setup_code", ""] {
            assert_breaks(insert(step, "done", person).await, CHECK, "setup_step_known_step");
        }
        for state in ["waiting", "skipped", "Done", ""] {
            assert_breaks(insert("account", state, person).await, CHECK, "setup_step_known_state");
        }
        assert_breaks(insert("account", "done", Uuid::nil()).await, FOREIGN_KEY, "setup_step_person_exists");
        insert("account", "done", person).await.unwrap();
        assert_breaks(insert("account", "done", person).await, UNIQUE, "setup_step_pkey");
    })
    .await;
}

#[tokio::test]
async fn setting_has_its_one_row_which_the_application_reads_and_changes() {
    with_database(async |database| {
        let app = &database.app;
        // The migration made the row, with single sign-on off.
        assert!(!value::<bool>(app, "SELECT single_sign_on_works FROM setting", "single_sign_on_works").await);
        query("UPDATE setting SET single_sign_on_works = true").execute(app).await.unwrap();
        assert!(value::<bool>(app, "SELECT single_sign_on_works FROM setting", "single_sign_on_works").await);
        assert_eq!(value::<i64>(app, "SELECT count(*) AS n FROM setting", "n").await, 1);
    })
    .await;
}

#[tokio::test]
async fn setting_never_has_a_second_row() {
    with_database(async |database| {
        // The application may not add a row at all, and the owner may not add a second one.
        assert_no_right(database.app.execute("INSERT INTO setting DEFAULT VALUES").await, "INSERT INTO setting");
        assert_no_right(database.app.execute("DELETE FROM setting").await, "DELETE FROM setting");
        let mut owner = database.as_owner().await;
        assert_breaks(owner.execute("INSERT INTO setting DEFAULT VALUES").await, UNIQUE, "setting_pkey");
        assert_breaks(owner.execute("INSERT INTO setting (one_row) VALUES (false)").await, CHECK, "setting_one_row");
    })
    .await;
}

#[tokio::test]
async fn audit_event_keeps_the_events_written_by_the_application_in_order() {
    with_database(async |database| {
        let app = &database.app;
        let (person, account) = person_with_account(app).await;
        let code = setup_code(app).await;
        // Both came through the API, so each has a request id (migration 2).
        let first: i64 = query_scalar(
            "INSERT INTO audit_event (action, actor, way_in, request_id, target_kind, target_id)
             VALUES ('setup_code.wrong_try', 'visitor', 'api', gen_random_uuid(), 'setup_code', $1)
             RETURNING id",
        )
        .bind(code)
        .fetch_one(app)
        .await
        .unwrap();
        let second: i64 = query_scalar(
            "INSERT INTO audit_event (action, flagged, actor, person_id, way_in, request_id, target_kind, target_id, details)
             VALUES ('account.emergency_sign_in', true, 'person', $1, 'api', gen_random_uuid(), 'account', $2, '{\"with_recovery_code\": true}')
             RETURNING id",
        )
        .bind(person)
        .bind(account)
        .fetch_one(app)
        .await
        .unwrap();
        assert!(second > first);

        let row = query(
            "SELECT action, flagged, actor, person_id, target_kind, target_id, details::text AS details, at <= now() AS happened_already
             FROM audit_event WHERE id = $1",
        )
        .bind(second)
        .fetch_one(app)
        .await
        .unwrap();
        assert_eq!(row.get::<String, _>("action"), "account.emergency_sign_in");
        assert!(row.get::<bool, _>("flagged"));
        assert_eq!(row.get::<String, _>("actor"), "person");
        assert_eq!(row.get::<Option<Uuid>, _>("person_id"), Some(person));
        assert_eq!(row.get::<Option<String>, _>("target_kind").as_deref(), Some("account"));
        assert_eq!(row.get::<Option<Uuid>, _>("target_id"), Some(account));
        assert_eq!(row.get::<String, _>("details"), r#"{"with_recovery_code": true}"#);
        assert!(row.get::<bool, _>("happened_already"));

        let row = query("SELECT flagged, person_id, details::text AS details FROM audit_event WHERE id = $1")
            .bind(first)
            .fetch_one(app)
            .await
            .unwrap();
        assert!(!row.get::<bool, _>("flagged"));
        assert_eq!(row.get::<Option<Uuid>, _>("person_id"), None);
        assert_eq!(row.get::<String, _>("details"), "{}");
    })
    .await;
}

#[tokio::test]
async fn an_audit_event_says_what_happened_who_did_it_and_to_what_in_a_fixed_form() {
    with_database(async |database| {
        let app = &database.app;
        let (person, _) = person_with_account(app).await;
        // Each statement gives the way in that goes with its actor (migration 2): a command for the
        // server, and the API with a request id for everyone else. So each breaks one rule alone.
        let insert = |action: &str,
                      actor: &'static str,
                      person: Option<Uuid>,
                      target_kind: Option<&'static str>,
                      target_id: Option<Uuid>,
                      details: &'static str| {
            let app = app.clone();
            let action = action.to_owned();
            async move {
                query(
                    "INSERT INTO audit_event (action, actor, person_id, target_kind, target_id, details, way_in, request_id)
                     SELECT $1, $2, $3, $4, $5, $6::jsonb, way_in, CASE WHEN way_in = 'api' THEN gen_random_uuid() END
                     FROM (SELECT CASE WHEN $2 = 'server' THEN 'command' ELSE 'api' END AS way_in) AS given",
                )
                .bind(action)
                .bind(actor)
                .bind(person)
                .bind(target_kind)
                .bind(target_id)
                .bind(details)
                .execute(&app)
                .await
            }
        };
        let too_long = format!("setup_code.{}", "a".repeat(90));
        for action in [
            "claimed",
            "Install.claimed",
            "install.Claimed",
            "install.",
            ".claimed",
            "install.claimed.again",
            "install-x.claimed",
            "install claimed",
            "9install.claimed",
            &too_long,
        ] {
            assert_breaks(insert(action, "server", None, None, None, "{}").await, CHECK, "audit_event_action_form");
        }
        for actor in ["system", "agent", "Person", ""] {
            assert_breaks(
                insert("install.claimed", actor, None, None, None, "{}").await,
                CHECK,
                "audit_event_known_actor",
            );
        }
        assert_breaks(
            insert("install.claimed", "person", None, None, None, "{}").await,
            CHECK,
            "audit_event_person_is_the_actor",
        );
        assert_breaks(
            insert("install.claimed", "visitor", Some(person), None, None, "{}").await,
            CHECK,
            "audit_event_person_is_the_actor",
        );
        assert_breaks(
            insert("install.claimed", "person", Some(Uuid::nil()), None, None, "{}").await,
            FOREIGN_KEY,
            "audit_event_person_exists",
        );
        assert_breaks(
            insert("install.claimed", "server", None, Some("account"), None, "{}").await,
            CHECK,
            "audit_event_target_is_whole",
        );
        assert_breaks(
            insert("install.claimed", "server", None, None, Some(person), "{}").await,
            CHECK,
            "audit_event_target_is_whole",
        );
        for kind in ["Account", "set up code", "9account", "account.id"] {
            assert_breaks(
                insert("install.claimed", "server", None, Some(kind), Some(person), "{}").await,
                CHECK,
                "audit_event_target_kind_form",
            );
        }
        for details in ["[]", "null", "\"text\"", "1"] {
            assert_breaks(
                insert("install.claimed", "server", None, None, None, details).await,
                CHECK,
                "audit_event_details_is_an_object",
            );
        }
        insert("install.claimed", "person", Some(person), Some("organisation"), Some(person), "{}").await.unwrap();
    })
    .await;
}
