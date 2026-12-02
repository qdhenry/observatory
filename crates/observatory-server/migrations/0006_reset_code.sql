-- The reset code of step D4: the one-time code that `admin reset-admin` makes, with which the first
-- org admin registers a new passkey. The plan is wiki/plans/install-and-claim.md. The server
-- writes and reads it through `observatory_server::reset`, and nowhere else.
--
-- The rules at the top of 0001_install_and_claim.sql hold here too, and the rule of
-- 0003_triggers_always_on.sql: the trigger below fires ALWAYS, by the last statement of this file.
--
-- The table `setup_code` could not hold this code: at most one setup code is ever used
-- (`setup_code_used_once`), and the claim used that one. A reset may happen many times.
--
-- Each statement takes a short lock and reads no row: the table is new.


-- A one-time code that resets an account: whoever types it registers a new passkey for the
-- account, which removes the account's earlier passkeys and ends its sessions.
--
-- A code is open until it is used or cancelled, and then it is closed for good. The application
-- makes a code with its account and its hash alone: the database gives it its time and its expiry,
-- 24 hours on. The application counts a wrong try, cancels a code by giving the reason, and uses a
-- code by setting `used_at`; the trigger below writes the time of each with now().
CREATE TABLE reset_code (
    id                uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    -- The account that the code resets. Phase 2 resets one account: the first org admin's.
    account_id        uuid        NOT NULL CONSTRAINT reset_code_account_exists REFERENCES account (id),
    -- The Argon2id hash of the code, as a PHC string. The code itself is never stored.
    code_hash         text        NOT NULL,
    made_at           timestamptz NOT NULL DEFAULT now(),
    expires_at        timestamptz NOT NULL DEFAULT now() + interval '24 hours',
    -- Wrong codes typed while this was the open code. At 30 the code is cancelled.
    wrong_tries       integer     NOT NULL DEFAULT 0,
    cancelled_at      timestamptz,
    cancelled_because text,
    -- The reset marks the code used, in the transaction that stores the new passkey.
    used_at           timestamptz,
    CONSTRAINT reset_code_hash_is_argon2id CHECK (code_hash LIKE '$argon2id$%'),
    CONSTRAINT reset_code_lasts_at_most_24_hours CHECK (
        expires_at > made_at AND expires_at <= made_at + interval '24 hours'
    ),
    CONSTRAINT reset_code_wrong_tries_in_range CHECK (wrong_tries BETWEEN 0 AND 30),
    -- The 30th wrong try and the cancel are one change. `IS NOT DISTINCT FROM` and not `=`: a
    -- check passes when its test is unknown, and `NULL = 'text'` is unknown.
    CONSTRAINT reset_code_cancelled_at_30_wrong_tries CHECK (
        wrong_tries < 30 OR cancelled_because IS NOT DISTINCT FROM 'too_many_wrong_tries'
    ),
    CONSTRAINT reset_code_known_cancel_reason CHECK (cancelled_because IN ('replaced', 'too_many_wrong_tries')),
    CONSTRAINT reset_code_cancel_has_its_reason CHECK ((cancelled_at IS NULL) = (cancelled_because IS NULL)),
    CONSTRAINT reset_code_cancelled_after_it_was_made CHECK (cancelled_at >= made_at),
    -- An expired code can never be marked used: the trigger writes the time of the use with now(),
    -- and this check compares that time with the expiry.
    CONSTRAINT reset_code_used_before_it_expires CHECK (used_at >= made_at AND used_at < expires_at),
    CONSTRAINT reset_code_used_or_cancelled CHECK (used_at IS NULL OR cancelled_at IS NULL)
);
-- At most one code is open: neither used nor cancelled. An expired code stays open until it is
-- replaced, so `admin reset-admin` cancels the open code before it makes the next one. The rule is
-- for the whole install, not for each account: phase 2 resets one account. A later phase that
-- resets other accounts decides whether each may have a code of its own.
CREATE UNIQUE INDEX reset_code_one_open ON reset_code ((true)) WHERE used_at IS NULL AND cancelled_at IS NULL;
CREATE INDEX reset_code_account ON reset_code (account_id);

-- Keeps the rules of a change to a reset code, for every role:
-- - A closed code, used or cancelled, never changes again. So a use cannot be undone, and a
--   cancelled code cannot be opened again.
-- - A code keeps its account, its hash, its time and its expiry.
-- - The wrong tries rise by one at a time, and never fall.
-- - The time of a cancel and of the use is now(), whatever the statement gave.
CREATE FUNCTION reset_code_change() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog
AS $$
BEGIN
    IF OLD.used_at IS NOT NULL OR OLD.cancelled_at IS NOT NULL THEN
        RAISE EXCEPTION 'a reset code that is used or cancelled never changes again'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'reset_code_closed_for_good', TABLE = 'reset_code';
    END IF;
    IF NEW.id IS DISTINCT FROM OLD.id OR NEW.account_id IS DISTINCT FROM OLD.account_id
        OR NEW.code_hash IS DISTINCT FROM OLD.code_hash OR NEW.made_at IS DISTINCT FROM OLD.made_at
        OR NEW.expires_at IS DISTINCT FROM OLD.expires_at THEN
        RAISE EXCEPTION 'a reset code keeps its account, its hash, its time and its expiry'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'reset_code_keeps_what_it_was_made_with', TABLE = 'reset_code';
    END IF;
    IF NEW.wrong_tries < OLD.wrong_tries OR NEW.wrong_tries > OLD.wrong_tries + 1 THEN
        RAISE EXCEPTION 'the wrong tries of a reset code rise by one at a time and never fall'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'reset_code_wrong_tries_only_rise', TABLE = 'reset_code';
    END IF;
    NEW.cancelled_at := CASE WHEN NEW.cancelled_because IS NULL THEN NULL ELSE now() END;
    NEW.used_at := CASE WHEN NEW.used_at IS NULL THEN NULL ELSE now() END;
    RETURN NEW;
END
$$;
-- The default rights of the first migration take this right already. It is taken here too, so the
-- rule does not rest on a default that someone could have changed.
REVOKE EXECUTE ON FUNCTION reset_code_change() FROM PUBLIC;

CREATE TRIGGER reset_code_change BEFORE UPDATE ON reset_code FOR EACH ROW EXECUTE FUNCTION reset_code_change();

-- The application reads a code, makes one, counts a wrong try, cancels and uses one. It never
-- removes one: a used or cancelled code stays as the record of the reset.
GRANT SELECT ON reset_code TO observatory_app;
GRANT INSERT (account_id, code_hash) ON reset_code TO observatory_app;
GRANT UPDATE (wrong_tries, cancelled_because, used_at) ON reset_code TO observatory_app;

-- PostgreSQL's default rights do not reach the row type of a new table (0002_audit_log.sql), so
-- the right to use it is taken from every role here.
REVOKE USAGE ON TYPE reset_code FROM PUBLIC;

-- ALWAYS: the trigger fires also in a session whose `session_replication_role` is `replica`.
ALTER TABLE reset_code ENABLE ALWAYS TRIGGER reset_code_change;
