-- A use of a session never moves the time of its last use back. The plan is
-- wiki/plans/install-and-claim.md, step E1.
--
-- The trigger `session_use` of migration 1 wrote now() into `last_used_at` at each use. now() is
-- the time at which the use's transaction began, not the time of the use. So a transaction that
-- began before a second use, and changed the row after that use was saved, wrote the earlier time:
-- the session's last use went back by up to the length of that transaction, and the session could
-- end that much too early. It could never end too late. From this migration on, a use writes the
-- later of the time the row had and now(). Under READ COMMITTED, PostgreSQL's default level, an
-- update reads the newest saved version of the row, so the later use's time is the one it keeps.
--
-- The function is replaced in place: the trigger keeps it, and it keeps its rule, word for word,
-- that a session that has ended cannot be used again (`observatory_server::session` holds its own
-- condition to that line, in every migration that writes the function). It still runs with
-- `search_path = pg_catalog`. Replacing a function keeps its rights, and nobody but the owner may
-- run it; the REVOKE below says so again, and grants nothing, so the list of rights stays as it
-- was. The trigger fires ALWAYS since migration 3; the last statement says so again, in this file,
-- as the rule of migration 3 asks of a migration that writes a trigger.
--
-- The rules at the top of 0001_install_and_claim.sql hold here too. Each statement takes a short
-- lock of its table or function and reads no row.

CREATE OR REPLACE FUNCTION session_use() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog
AS $$
BEGIN
    IF OLD.expires_at <= now() OR OLD.last_used_at <= now() - interval '12 hours' THEN
        RAISE EXCEPTION 'a session that has ended cannot be used again'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'session_has_ended', TABLE = 'session';
    END IF;
    NEW.last_used_at := greatest(OLD.last_used_at, now());
    RETURN NEW;
END
$$;
REVOKE EXECUTE ON FUNCTION session_use() FROM PUBLIC;

ALTER TABLE session ENABLE ALWAYS TRIGGER session_use;
