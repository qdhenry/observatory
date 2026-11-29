-- The first tables of Observatory: what phase 2 needs to install, claim and sign in.
-- The plan is wiki/plans/install-and-claim.md.
--
-- The rules of this file hold for every later migration too:
--
-- - The owner role, observatory_owner, runs every migration (`observatory_server::db::migrate`
--   refuses any other role). So the owner owns every object a migration makes.
-- - The application role, observatory_app, gets no right by default. Each table names below it
--   the rights the application needs, and no more. The application may add a row only through the
--   columns that its grant names, and change only the columns that its grant names. A table that a
--   later migration adds starts with no right for the application, so a missing grant fails loudly
--   in that step's own tests. The test `the_application_role_has_exactly_the_rights_the_list_names`
--   holds the same list, and fails when a table, a column or a right is added without it.
-- - Every time comes from the database's clock. The application names no time column when it adds
--   a row: the time a row was made is the default now(), and so is its expiry, such as
--   `now() + interval '24 hours'`. Where the application marks something done, such as a code used,
--   a trigger writes the time with now(). The server's clock never decides a time here.
-- - An interval in a check or a default is in hours or minutes, never in days. A day in PostgreSQL
--   is a day of the calendar of the session's time zone, which is 23 or 25 hours long when the
--   clocks change. A unit test refuses a day, a week, a month and a year in this folder.
-- - No secret is stored. A code that a person types is stored as an Argon2id hash. A token that
--   a browser holds is stored as its SHA-256 digest. No password, code or token is in this file.
-- - Every rule has a name, so that an error names the rule it broke. A rule that a trigger keeps
--   raises SQLSTATE 23514, as a check does, with the rule's name as the constraint.
-- - A function runs with `search_path = pg_catalog`, so that no object of another schema can stand
--   in for a function it calls. Nobody but the owner may run it: the default rights below say so.
--   PostgreSQL runs a trigger whoever changed the row, without a right to run its function.
--
-- One install holds one organisation (spec, question Q16). The tables have no column for the
-- organisation except `person`, because every row belongs to the one organisation.

-- The database and the schema.
--
-- The schema `public` must be of the kind that PostgreSQL 15 and later make: the role
-- pg_database_owner owns it, which is the owner of this database, observatory_owner. An older
-- kind, as a restored or upgraded database can have, belongs to the superuser and lets every role
-- make objects in it. The owner could then not take that right away, and the statements below would
-- only warn. So such a schema stops the migration.
DO $$
DECLARE
    found regrole := (SELECT nspowner::regrole FROM pg_namespace WHERE nspname = 'public');
BEGIN
    IF found IS DISTINCT FROM 'pg_database_owner'::regrole THEN
        RAISE EXCEPTION 'the schema public of the database % belongs to %, not to pg_database_owner, so the owner cannot control who may use it; make the database again with observatory_server::db::prepare',
            current_database(), coalesce(found::text, 'nobody, because it does not exist');
    END IF;
END
$$;

-- PostgreSQL lets every role connect to a new database and make temporary tables in it. Here only
-- the application role may connect, besides the owner. Temporary tables are refused, because the
-- application makes no table of any kind.
DO $$
BEGIN
    EXECUTE format('REVOKE ALL ON DATABASE %I FROM PUBLIC', current_database());
    EXECUTE format('GRANT CONNECT ON DATABASE %I TO observatory_app', current_database());
END
$$;

-- Nobody else may make objects in the schema, and only the application role may look into it.
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO observatory_app;

-- A right that another role passed on, after the owner had granted it to that role with the right
-- to grant it, survives the two revokes above: a revoke takes away only what the owner itself
-- granted. So the result is checked, not assumed.
DO $$
BEGIN
    IF has_schema_privilege('public', 'public', 'USAGE') OR has_schema_privilege('public', 'public', 'CREATE') THEN
        RAISE EXCEPTION 'every role may still use or make objects in the schema public of the database %; a role passed that right on, so take it back from that role with REVOKE ... CASCADE',
            current_database();
    END IF;
    IF has_database_privilege('public', current_database(), 'CONNECT')
        OR has_database_privilege('public', current_database(), 'TEMPORARY')
        OR has_database_privilege('public', current_database(), 'CREATE') THEN
        RAISE EXCEPTION 'every role may still connect to the database %, or make objects in it; a role passed that right on, so take it back from that role with REVOKE ... CASCADE',
            current_database();
    END IF;
    IF has_schema_privilege('observatory_app', 'public', 'CREATE')
        OR has_database_privilege('observatory_app', current_database(), 'TEMPORARY')
        OR has_database_privilege('observatory_app', current_database(), 'CREATE') THEN
        RAISE EXCEPTION 'the role observatory_app may make objects in the database %; take that right back with REVOKE ... CASCADE',
            current_database();
    END IF;
END
$$;

-- PostgreSQL lets every role run a new function. A function that this or a later migration makes
-- may be run by nobody but the owner, unless its migration grants it.
ALTER DEFAULT PRIVILEGES REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;


-- A name of a person or a company, as screens and the audit log show it.
--
-- It is 1 to 200 characters long and has no white space at either end: none of the 25 characters
-- that Unicode calls white space, such as the no-break space U+00A0 and the ideographic space
-- U+3000. It has nowhere a control character, a line or paragraph separator (U+2028, U+2029), or a
-- character that turns the direction of the text (U+202A to U+202E, U+2066 to U+2069), which could
-- make a name read as another one. The zero-width joiner and non-joiner (U+200D, U+200C) are
-- allowed: names in several scripts, Persian and the Indic scripts among them, need them.
--
-- The characters are written out, and not taken from PostgreSQL's character classes, whose Unicode
-- tables change between versions of PostgreSQL.
CREATE DOMAIN plain_name AS text
    CONSTRAINT plain_name_length CHECK (char_length(VALUE) BETWEEN 1 AND 200)
    CONSTRAINT plain_name_has_no_space_at_the_ends CHECK (
        VALUE !~ '^[\t\n\v\f\r \u0085   -     　]'
        AND VALUE !~ '[\t\n\v\f\r \u0085   -     　]$'
    )
    CONSTRAINT plain_name_has_no_control_character CHECK (
        VALUE !~ '[\x01-\x1f\x7f-\x9f  ‪-‮⁦-⁩]'
    );


-- The company that runs the install. The claim makes it, from the name the person gives in step 2.
CREATE TABLE organisation (
    id         uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    name       plain_name  NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
-- One install holds one organisation. So a second claim fails here, whatever the code says.
CREATE UNIQUE INDEX organisation_one_per_install ON organisation ((true));

GRANT SELECT ON organisation TO observatory_app;
GRANT INSERT (name) ON organisation TO observatory_app;


-- Someone who signs in. Step 2 asks for the name and the work email.
CREATE TABLE person (
    id              uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    organisation_id uuid        NOT NULL CONSTRAINT person_organisation_exists REFERENCES organisation (id),
    name            plain_name  NOT NULL,
    email           text        NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now(),
    -- One @ with text on both sides, at most 254 characters, and none of the characters that a
    -- plain name refuses anywhere, nor white space. The server checks more. This only keeps what is
    -- plainly not an address out.
    CONSTRAINT person_email_has_its_form CHECK (
        char_length(email) <= 254
        AND email ~ '^[^@\t\n\v\f\r \u0085   -     　\x01-\x1f\x7f-\x9f‪-‮⁦-⁩]+@[^@\t\n\v\f\r \u0085   -     　\x01-\x1f\x7f-\x9f‪-‮⁦-⁩]+$'
    )
);
-- Two people cannot share a work email, whatever its letters' case. `lower()` follows the Unicode
-- tables of PostgreSQL, which a major upgrade can change: rebuild this index after one.
CREATE UNIQUE INDEX person_email_unique ON person (lower(email));

GRANT SELECT ON person TO observatory_app;
GRANT INSERT (organisation_id, name, email) ON person TO observatory_app;


-- An account that Observatory keeps itself, for one person (spec record "Local account"). Its
-- passkeys, sessions and recovery codes hang from it. The account id is also the user handle that
-- the passkeys of the account carry, so the application may choose it: a passkey is made before
-- the claim writes the account.
CREATE TABLE account (
    id         uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    person_id  uuid        NOT NULL CONSTRAINT account_person_exists REFERENCES person (id),
    -- The emergency mark. The account that the claim makes carries it. While the setting
    -- `single_sign_on_works` is on, this account needs its passkey and a recovery code.
    emergency  boolean     NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT account_one_per_person UNIQUE (person_id)
);
-- Only the claim makes an emergency account, and there is one claim.
CREATE UNIQUE INDEX account_one_emergency ON account ((true)) WHERE emergency;

GRANT SELECT ON account TO observatory_app;
GRANT INSERT (id, person_id, emergency) ON account TO observatory_app;


-- A passkey of an account. Sign-in looks it up by its credential id, which the browser sends.
CREATE TABLE passkey (
    id            uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    account_id    uuid        NOT NULL CONSTRAINT passkey_account_exists REFERENCES account (id),
    -- The credential id that the authenticator chose. WebAuthn allows at most 1023 bytes.
    credential_id bytea       NOT NULL,
    -- The passkey as the passkey library stores it: its public key, its counter and its flags.
    -- None of it is secret. A sign-in writes it again, because the counter and the flags change.
    credential    jsonb       NOT NULL,
    created_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT passkey_credential_id_unique UNIQUE (credential_id),
    CONSTRAINT passkey_credential_id_length CHECK (octet_length(credential_id) BETWEEN 1 AND 1023),
    CONSTRAINT passkey_credential_is_an_object CHECK (jsonb_typeof(credential) = 'object')
);
CREATE INDEX passkey_account ON passkey (account_id);

-- A reset removes the old passkeys of the account, so the application may delete.
GRANT SELECT, DELETE ON passkey TO observatory_app;
GRANT INSERT (account_id, credential_id, credential) ON passkey TO observatory_app;
GRANT UPDATE (credential) ON passkey TO observatory_app;


-- A role that a person holds. Phase 2 knows one role, the org admin, which the claim grants.
CREATE TABLE role_grant (
    id         uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    person_id  uuid        NOT NULL CONSTRAINT role_grant_person_exists REFERENCES person (id),
    role       text        NOT NULL,
    -- Who granted the role. Empty for the one grant that the claim makes: nobody held a role then.
    granted_by uuid        CONSTRAINT role_grant_granter_exists REFERENCES person (id),
    granted_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT role_grant_known_role CHECK (role IN ('org_admin')),
    CONSTRAINT role_grant_once_per_person UNIQUE (person_id, role)
);
CREATE UNIQUE INDEX role_grant_one_by_the_claim ON role_grant ((true)) WHERE granted_by IS NULL;

GRANT SELECT ON role_grant TO observatory_app;
GRANT INSERT (person_id, role, granted_by) ON role_grant TO observatory_app;


-- The one-time code that claims the install. The install makes the first one, and
-- `admin setup-code` replaces an unused one.
--
-- A code is open until it is used or cancelled, and then it is closed for good. The application
-- makes a code with its hash alone: the database gives it its time and its expiry, 24 hours on.
-- The application counts a wrong try, cancels a code by giving the reason, and uses a code by
-- naming the person; the trigger below writes the time of each with now().
CREATE TABLE setup_code (
    id                uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    -- The Argon2id hash of the code, as a PHC string. The code itself is never stored.
    code_hash         text        NOT NULL,
    made_at           timestamptz NOT NULL DEFAULT now(),
    expires_at        timestamptz NOT NULL DEFAULT now() + interval '24 hours',
    -- Wrong codes typed while this was the open code. At 30 the code is cancelled.
    wrong_tries       integer     NOT NULL DEFAULT 0,
    cancelled_at      timestamptz,
    cancelled_because text,
    -- The claim marks the code used, in the transaction that makes the account.
    used_at           timestamptz,
    used_by           uuid        CONSTRAINT setup_code_user_exists REFERENCES person (id),
    CONSTRAINT setup_code_hash_is_argon2id CHECK (code_hash LIKE '$argon2id$%'),
    CONSTRAINT setup_code_lasts_at_most_24_hours CHECK (
        expires_at > made_at AND expires_at <= made_at + interval '24 hours'
    ),
    CONSTRAINT setup_code_wrong_tries_in_range CHECK (wrong_tries BETWEEN 0 AND 30),
    -- The 30th wrong try and the cancel are one change. `IS NOT DISTINCT FROM` and not `=`: a
    -- check passes when its test is unknown, and `NULL = 'text'` is unknown.
    CONSTRAINT setup_code_cancelled_at_30_wrong_tries CHECK (
        wrong_tries < 30 OR cancelled_because IS NOT DISTINCT FROM 'too_many_wrong_tries'
    ),
    CONSTRAINT setup_code_known_cancel_reason CHECK (cancelled_because IN ('replaced', 'too_many_wrong_tries')),
    CONSTRAINT setup_code_cancel_has_its_reason CHECK ((cancelled_at IS NULL) = (cancelled_because IS NULL)),
    CONSTRAINT setup_code_cancelled_after_it_was_made CHECK (cancelled_at >= made_at),
    CONSTRAINT setup_code_use_has_its_person CHECK ((used_at IS NULL) = (used_by IS NULL)),
    -- An expired code can never be marked used: the trigger writes the time of the use with now(),
    -- and this check compares that time with the expiry.
    CONSTRAINT setup_code_used_before_it_expires CHECK (used_at >= made_at AND used_at < expires_at),
    CONSTRAINT setup_code_used_or_cancelled CHECK (used_at IS NULL OR cancelled_at IS NULL)
);
-- At most one code is open: neither used nor cancelled. An expired code stays open until it is
-- replaced, so `admin setup-code` cancels the open code before it makes the next one.
CREATE UNIQUE INDEX setup_code_one_open ON setup_code ((true)) WHERE used_at IS NULL AND cancelled_at IS NULL;
-- At most one code is ever used: the install is claimed once. A used code never changes again (see
-- the trigger), and the application cannot delete one, so the one used code stays the one.
CREATE UNIQUE INDEX setup_code_used_once ON setup_code ((true)) WHERE used_at IS NOT NULL;

-- Keeps the rules of a change to a setup code, for every role:
-- - A closed code, used or cancelled, never changes again. So a use cannot be undone, and a
--   cancelled code cannot be opened again.
-- - The wrong tries rise by one at a time, and never fall.
-- - The time of a cancel and of the use is now(), whatever the statement gave.
CREATE FUNCTION setup_code_change() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog
AS $$
BEGIN
    IF OLD.used_at IS NOT NULL OR OLD.cancelled_at IS NOT NULL THEN
        RAISE EXCEPTION 'a setup code that is used or cancelled never changes again'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'setup_code_closed_for_good', TABLE = 'setup_code';
    END IF;
    IF NEW.wrong_tries < OLD.wrong_tries OR NEW.wrong_tries > OLD.wrong_tries + 1 THEN
        RAISE EXCEPTION 'the wrong tries of a setup code rise by one at a time and never fall'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'setup_code_wrong_tries_only_rise', TABLE = 'setup_code';
    END IF;
    NEW.cancelled_at := CASE WHEN NEW.cancelled_because IS NULL THEN NULL ELSE now() END;
    NEW.used_at := CASE WHEN NEW.used_by IS NULL THEN NULL ELSE now() END;
    RETURN NEW;
END
$$;
CREATE TRIGGER setup_code_change BEFORE UPDATE ON setup_code FOR EACH ROW EXECUTE FUNCTION setup_code_change();

GRANT SELECT ON setup_code TO observatory_app;
GRANT INSERT (code_hash) ON setup_code TO observatory_app;
GRANT UPDATE (wrong_tries, cancelled_because, used_by) ON setup_code TO observatory_app;


-- What a browser gets for a correct setup code: 30 minutes to finish step 2. The code is not used
-- up yet. The claim checks the code again, so a ticket of a replaced code claims nothing. The
-- database gives the ticket its time and its expiry.
CREATE TABLE claim_ticket (
    id            uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    setup_code_id uuid        NOT NULL CONSTRAINT claim_ticket_code_exists REFERENCES setup_code (id),
    -- The SHA-256 digest of the token that the browser holds.
    token_hash    bytea       NOT NULL,
    made_at       timestamptz NOT NULL DEFAULT now(),
    expires_at    timestamptz NOT NULL DEFAULT now() + interval '30 minutes',
    CONSTRAINT claim_ticket_token_hash_unique UNIQUE (token_hash),
    CONSTRAINT claim_ticket_token_hash_is_sha256 CHECK (octet_length(token_hash) = 32),
    CONSTRAINT claim_ticket_lasts_at_most_30_minutes CHECK (
        expires_at > made_at AND expires_at <= made_at + interval '30 minutes'
    )
);

GRANT SELECT ON claim_ticket TO observatory_app;
GRANT INSERT (setup_code_id, token_hash) ON claim_ticket TO observatory_app;


-- A signed-in browser. It ends at `expires_at`, 7 days after the start, and after 12 hours without
-- use, counted from `last_used_at`. Sign-out and a reset delete it. The database gives a session
-- its start and its end; a use of the session writes now() into `last_used_at` (see the trigger).
CREATE TABLE session (
    id           uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    account_id   uuid        NOT NULL CONSTRAINT session_account_exists REFERENCES account (id),
    -- The SHA-256 digest of the token that the browser holds.
    token_hash   bytea       NOT NULL,
    started_at   timestamptz NOT NULL DEFAULT now(),
    last_used_at timestamptz NOT NULL DEFAULT now(),
    -- 168 hours and not 7 days: see the rule about intervals at the top of this file.
    expires_at   timestamptz NOT NULL DEFAULT now() + interval '168 hours',
    CONSTRAINT session_token_hash_unique UNIQUE (token_hash),
    CONSTRAINT session_token_hash_is_sha256 CHECK (octet_length(token_hash) = 32),
    CONSTRAINT session_lasts_at_most_7_days CHECK (
        expires_at > started_at AND expires_at <= started_at + interval '168 hours'
    ),
    CONSTRAINT session_used_while_it_lasts CHECK (last_used_at >= started_at AND last_used_at <= expires_at)
);
CREATE INDEX session_account ON session (account_id);

-- Keeps the rules of a use of a session, for every role:
-- - A session that has ended, at its end or after 12 hours without use, cannot be used again.
--   The query that uses a session asks for one that has not ended, and so changes no row of an
--   ended one; this rule makes a query that forgets to ask fail, and not bring a session back.
-- - The time of the use is now(), whatever the statement gave.
CREATE FUNCTION session_use() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog
AS $$
BEGIN
    IF OLD.expires_at <= now() OR OLD.last_used_at <= now() - interval '12 hours' THEN
        RAISE EXCEPTION 'a session that has ended cannot be used again'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'session_has_ended', TABLE = 'session';
    END IF;
    NEW.last_used_at := now();
    RETURN NEW;
END
$$;
CREATE TRIGGER session_use BEFORE UPDATE ON session FOR EACH ROW EXECUTE FUNCTION session_use();

GRANT SELECT, DELETE ON session TO observatory_app;
GRANT INSERT (account_id, token_hash) ON session TO observatory_app;
GRANT UPDATE (last_used_at) ON session TO observatory_app;


-- A one-time code of the emergency account, its second proof beside the passkey. Phase 3 hands the
-- codes out in the recovery kit. The application uses a code by setting `used_at`; the trigger
-- below writes now() in its place.
CREATE TABLE recovery_code (
    id         uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    account_id uuid        NOT NULL CONSTRAINT recovery_code_account_exists REFERENCES account (id),
    -- The Argon2id hash of the code, as a PHC string. A person types the code from paper, so it is
    -- short, and a fast hash would let a stolen copy of the database be searched.
    code_hash  text        NOT NULL,
    made_at    timestamptz NOT NULL DEFAULT now(),
    used_at    timestamptz,
    CONSTRAINT recovery_code_hash_is_argon2id CHECK (code_hash LIKE '$argon2id$%'),
    CONSTRAINT recovery_code_used_after_it_was_made CHECK (used_at >= made_at)
);
CREATE INDEX recovery_code_account ON recovery_code (account_id);

-- Keeps the rules of a use of a recovery code, for every role: a used code stays used, and the
-- time of the use is now(), whatever the statement gave.
CREATE FUNCTION recovery_code_use() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog
AS $$
BEGIN
    IF OLD.used_at IS NOT NULL THEN
        RAISE EXCEPTION 'a used recovery code stays used'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'recovery_code_used_for_good', TABLE = 'recovery_code';
    END IF;
    NEW.used_at := CASE WHEN NEW.used_at IS NULL THEN NULL ELSE now() END;
    RETURN NEW;
END
$$;
CREATE TRIGGER recovery_code_use BEFORE UPDATE ON recovery_code FOR EACH ROW EXECUTE FUNCTION recovery_code_use();

GRANT SELECT ON recovery_code TO observatory_app;
GRANT INSERT (account_id, code_hash) ON recovery_code TO observatory_app;
GRANT UPDATE (used_at) ON recovery_code TO observatory_app;


-- Progress through setup, one row per step that has a state. Phase 2 has steps 1 and 2, and one
-- state, done: the claim marks both. Later phases add their steps and states to the two checks.
CREATE TABLE setup_step (
    step       text        PRIMARY KEY,
    state      text        NOT NULL,
    changed_by uuid        NOT NULL CONSTRAINT setup_step_person_exists REFERENCES person (id),
    changed_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT setup_step_known_step CHECK (step IN ('setup_code', 'account')),
    CONSTRAINT setup_step_known_state CHECK (state IN ('done'))
);

GRANT SELECT ON setup_step TO observatory_app;
GRANT INSERT (step, state, changed_by) ON setup_step TO observatory_app;


-- The settings of the install: one row, made here, with one column per setting. A later setting is
-- a new column with its default. Each change is an audit event.
CREATE TABLE setting (
    one_row              boolean PRIMARY KEY DEFAULT true,
    -- Whether single sign-on works. Phase 3 turns it on. While it is on, the emergency account
    -- needs its passkey and a recovery code.
    single_sign_on_works boolean NOT NULL DEFAULT false,
    CONSTRAINT setting_one_row CHECK (one_row)
);
INSERT INTO setting DEFAULT VALUES;

-- Phase 2 never changes a setting. The right is for phase 3, where an org admin turns single
-- sign-on on, and for the tests of the emergency rule.
GRANT SELECT ON setting TO observatory_app;
GRANT UPDATE (single_sign_on_works) ON setting TO observatory_app;


-- The audit log: who did what, to what, and when. The application may add an event and read
-- events, and nothing else. It may not choose an event's id or time: the database gives both.
-- Step A5 adds the trigger that refuses a change or a delete from every role.
CREATE TABLE audit_event (
    -- The order of the events.
    id          bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    at          timestamptz NOT NULL DEFAULT now(),
    -- What happened, as `<thing>.<what_happened>`, such as `setup_code.wrong_try`.
    action      text        NOT NULL,
    -- Flagged events are the ones a person must see, such as each use of the emergency account.
    flagged     boolean     NOT NULL DEFAULT false,
    -- Who: a signed-in person, a visitor who has not signed in, or someone on the server who ran
    -- a command there, such as `admin setup-code`.
    actor       text        NOT NULL,
    person_id   uuid        CONSTRAINT audit_event_person_exists REFERENCES person (id),
    -- To what: the kind of record, such as `setup_code`, and its id.
    target_kind text,
    target_id   uuid,
    -- The facts of this kind of event. Never a code, a token or a password.
    details     jsonb       NOT NULL DEFAULT '{}',
    CONSTRAINT audit_event_action_form CHECK (
        char_length(action) <= 100 AND action ~ '^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$'
    ),
    CONSTRAINT audit_event_known_actor CHECK (actor IN ('person', 'visitor', 'server')),
    CONSTRAINT audit_event_person_is_the_actor CHECK ((actor = 'person') = (person_id IS NOT NULL)),
    CONSTRAINT audit_event_target_kind_form CHECK (
        char_length(target_kind) <= 63 AND target_kind ~ '^[a-z][a-z0-9_]*$'
    ),
    CONSTRAINT audit_event_target_is_whole CHECK ((target_kind IS NULL) = (target_id IS NULL)),
    CONSTRAINT audit_event_details_is_an_object CHECK (jsonb_typeof(details) = 'object')
);

GRANT SELECT ON audit_event TO observatory_app;
GRANT INSERT (action, flagged, actor, person_id, target_kind, target_id, details) ON audit_event TO observatory_app;
