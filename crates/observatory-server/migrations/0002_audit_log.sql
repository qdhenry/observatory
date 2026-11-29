-- The audit log of step A5: no role changes or removes an event, and each event says acting as
-- what, the way it came in, and the request it came with. The plan is
-- wiki/plans/install-and-claim.md. The server writes and reads events through
-- `observatory_server::audit`, and nowhere else.
--
-- The rules at the top of 0001_install_and_claim.sql hold here too.
--
-- What the rules of this file stop, and what they cannot stop:
--
-- - The application role has no right to change or remove an event (0001), so PostgreSQL refuses
--   it before any trigger runs (SQLSTATE 42501). Given the right, it would meet the triggers.
-- - The triggers below refuse the owner's and a superuser's ordinary statements: UPDATE, DELETE,
--   MERGE, TRUNCATE, and an INSERT that becomes an update on a conflict (SQLSTATE 23514, the rule
--   `audit_event_kept_for_good`).
-- - The owner, observatory_owner, owns the table, so it can change the table's definition in any
--   way, and no trigger fires for that. For example, it can turn on row security with a policy
--   that hides events from the application and from the count of step C1; make a child table,
--   whose rows a read of this table without ONLY includes and whose rows no trigger guards; add a
--   rule that drops every new event; turn a trigger off, drop it or replace its function; drop or
--   rewrite a column (`ALTER COLUMN ... TYPE ... USING` rewrites every row); make the table
--   unlogged; restart the ids; drop the rule of the domain below; add an event with any id and
--   time; or drop the table. The list is not complete. `observatory_server::audit::table_faults`
--   finds the changes that hide, add or drop events without an error. The owner's password stays
--   with the one command that migrates.
-- - A superuser of PostgreSQL can do all of that and more, such as change the database's files.
-- - Nothing here shows a change afterwards. That is the sealed chain of the spec (feature G8),
--   which phase 2 does not build.
--
-- Locks and rewrites: this migration rewrites `role_grant` (its column `role` takes a domain with a
-- rule) and `audit_event` (it gains a column of that domain), each under an ACCESS EXCLUSIVE lock,
-- and checks every row of `audit_event` for the rules that are not NOT VALID. That is harmless now:
-- phase 2 has no install yet, and a migration runs before `serve` starts. Later, the rewrite of
-- `audit_event` would hold every audit write for as long as it takes to copy every event, which
-- grows for years. PostgreSQL rewrites a table for a new column of a domain that has a rule, even
-- one with no default, to check the rule. So a later column of `audit_event` is of a plain type
-- with a check of its own, added NOT VALID.


-- PostgreSQL lets every role use a new type or domain in the objects it makes. Nobody but the owner
-- makes objects here, and no statement of the application needs the right: a value goes into a
-- column of a domain without it. So the domains and types that this and a later migration make
-- give the right to nobody, as the functions of the first migration do. The end of this file takes
-- it from the types that are there.
ALTER DEFAULT PRIVILEGES REVOKE USAGE ON TYPES FROM PUBLIC;


-- Acting as what: a role that a person holds, and acts in. Phase 2 knows one, the org admin. Both
-- `role_grant.role` and `audit_event.acting_as` have this type, so a later phase adds a role in
-- this one place, and `observatory_server::audit::PersonRole` in the same change.
--
-- Add a role in three statements, which lock neither table and read no row:
--
--   ALTER DOMAIN person_role ADD CONSTRAINT person_role_known_next CHECK (VALUE IN ('org_admin', 'auditor')) NOT VALID;
--   ALTER DOMAIN person_role DROP CONSTRAINT person_role_known;
--   ALTER DOMAIN person_role RENAME CONSTRAINT person_role_known_next TO person_role_known;
--
-- The new rule allows every role that the old one did, so no row can break it, and NOT VALID
-- skips the check of the rows. A rule added without NOT VALID takes a SHARE lock on both tables and
-- reads every event, which holds every audit write until it ends. The rename keeps the rule's name,
-- which the server turns into its error codes.
--
-- A role that any event names can never be removed or renamed: the event keeps the name for good,
-- and this program must still read it.
CREATE DOMAIN person_role AS text
    CONSTRAINT person_role_known CHECK (VALUE IN ('org_admin'));

-- The grants of roles take the type. Its rule replaces the check of the first migration, which
-- allowed the same one role, so every row that is there already passes it.
ALTER TABLE role_grant ALTER COLUMN role TYPE person_role;
ALTER TABLE role_grant DROP CONSTRAINT role_grant_known_role;


-- Whether the details of an event have the form that `observatory_server::audit::Details` writes:
-- each key outside `before` and `after` is a name, and holds a value; each key inside them is a
-- name, and holds a value or null. A name is a small ASCII letter, then small letters, digits and
-- `_`, at most 63 characters, and neither `before` nor `after`. A value is `true` or `false`, a
-- whole number that fits in 64 bits, a UUID in its form with hyphens and small letters, or a word
-- in the form of a name. Nothing else: no free text, no fraction, no list and no object.
--
-- Details that are not an object, or whose `before` or `after` is not an object, have the form
-- here: the rules `audit_event_details_is_an_object` and
-- `audit_event_before_and_after_have_their_shape` refuse them, each with its own name.
--
-- A check runs a function with the rights of the role that writes the row, so the application may
-- run this one, and nobody else but the owner.
CREATE FUNCTION audit_event_details_have_their_form(details jsonb) RETURNS boolean
    LANGUAGE sql
    IMMUTABLE
    PARALLEL SAFE
    SET search_path = pg_catalog
AS $$
    SELECT NOT EXISTS (
        SELECT
        FROM (
            SELECT fact.key, fact.value, false AS may_be_null
            FROM jsonb_each(CASE WHEN jsonb_typeof(details) = 'object' THEN details ELSE '{}' END) AS fact
            WHERE fact.key NOT IN ('before', 'after')
            UNION ALL
            SELECT field.key, field.value, true
            FROM jsonb_each(CASE WHEN jsonb_typeof(details) = 'object' THEN details ELSE '{}' END) AS side
            CROSS JOIN LATERAL jsonb_each(CASE WHEN jsonb_typeof(side.value) = 'object' THEN side.value ELSE '{}' END) AS field
            WHERE side.key IN ('before', 'after')
        ) AS item
        WHERE NOT (
            item.key ~ '^[a-z][a-z0-9_]{0,62}$'
            AND item.key NOT IN ('before', 'after')
            AND CASE jsonb_typeof(item.value)
                WHEN 'boolean' THEN true
                WHEN 'null' THEN item.may_be_null
                WHEN 'number' THEN
                    item.value::text ~ '^-?[0-9]{1,19}$'
                    AND item.value::numeric BETWEEN -9223372036854775808 AND 9223372036854775807
                WHEN 'string' THEN
                    item.value #>> '{}' ~ '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                    OR (item.value #>> '{}' ~ '^[a-z][a-z0-9_]{0,62}$' AND item.value #>> '{}' NOT IN ('before', 'after'))
                ELSE false
            END
        )
    )
$$;
REVOKE EXECUTE ON FUNCTION audit_event_details_have_their_form(jsonb) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION audit_event_details_have_their_form(jsonb) TO observatory_app;


-- What an event gains: the role the person acted in, and where it came from (the way in and the
-- request's id). What changed is kept inside `details`, under `before` and `after`.
--
-- Events written before this migration keep what they had. Their three new columns are empty,
-- which says that these facts were not recorded then, not that there were none. Six rules hold for
-- every event written since, and not for those older ones, because an older event could break
-- them: an event states its way in; its `before` and `after` have their shape and differ; its
-- details have their form and their size; and an action that is always flagged is flagged. So
-- they are NOT VALID: PostgreSQL checks a NOT VALID rule on every new row, and never on the rows
-- that were there. The rows of the audit log never change, so no old row is checked later. The
-- other rules pass on an old row, because a rule passes when its test is unknown, and a test of an
-- empty column is unknown.
ALTER TABLE audit_event
    -- The role the person acted in, such as `org_admin` when they changed a setting. Empty when
    -- the person acted in no role, as at a sign-in, and always for a visitor and for the server.
    ADD COLUMN acting_as  person_role,
    -- The way the event came in. `api`: a request to the API. `command`: a command on the server,
    -- such as `admin reset-admin`. A later phase adds its ways in to the rule below.
    ADD COLUMN way_in     text,
    -- The server's own id of the request, as in its `x-request-id` header and its log lines.
    ADD COLUMN request_id uuid,
    ADD CONSTRAINT audit_event_known_way_in CHECK (way_in IN ('api', 'command')),
    -- A request to the API has its id. A command has no request.
    ADD CONSTRAINT audit_event_request_id_with_the_api CHECK ((way_in = 'api') = (request_id IS NOT NULL)),
    -- The server never makes the nil UUID as the id of a request.
    ADD CONSTRAINT audit_event_request_id_is_not_nil CHECK (request_id <> '00000000-0000-0000-0000-000000000000'),
    -- Whoever runs a command on the server acts as the server: the command line knows no signed-in
    -- person and no visitor. And the server acts only by a command: a visitor or a person sends
    -- each request to the API. A later phase in which the server acts by itself, such as on a
    -- schedule, changes two rules in one migration: `audit_event_known_way_in` gains its way in,
    -- and this one lets the server act by it.
    ADD CONSTRAINT audit_event_server_acts_by_command CHECK ((way_in = 'command') = (actor = 'server')),
    -- A visitor and the server act in no role.
    ADD CONSTRAINT audit_event_only_a_person_acts_in_a_role CHECK (acting_as IS NULL OR actor = 'person');

ALTER TABLE audit_event
    ADD CONSTRAINT audit_event_way_in_is_given CHECK (way_in IS NOT NULL) NOT VALID,
    -- What changed: `before` and `after` come together, each an object of at least one field, and
    -- both name the same fields. A field that was empty before, or is empty after, holds null.
    -- PostgreSQL keeps the keys of a jsonb object in one order, so two objects with the same keys
    -- give the same list of keys. `IS NOT DISTINCT FROM` and not `=`, because a check passes when
    -- its test is unknown: the type of a missing `before` is unknown, and must count as wrong.
    ADD CONSTRAINT audit_event_before_and_after_have_their_shape CHECK (
        (NOT details ? 'before' AND NOT details ? 'after')
        OR (
            jsonb_typeof(details -> 'before') IS NOT DISTINCT FROM 'object'
            AND jsonb_typeof(details -> 'after') IS NOT DISTINCT FROM 'object'
            AND details -> 'before' IS DISTINCT FROM '{}'
            AND jsonb_path_query_array(details -> 'before', '$.keyvalue().key', '{}', true)
                = jsonb_path_query_array(details -> 'after', '$.keyvalue().key', '{}', true)
        )
    ) NOT VALID,
    -- A change changes something.
    ADD CONSTRAINT audit_event_before_differs_from_after CHECK (
        NOT details ? 'before' OR details -> 'before' IS DISTINCT FROM details -> 'after'
    ) NOT VALID,
    ADD CONSTRAINT audit_event_details_have_their_form CHECK (audit_event_details_have_their_form(details)) NOT VALID,
    -- Details are a few facts. Counted as the text that PostgreSQL gives back.
    ADD CONSTRAINT audit_event_details_at_most_8192_bytes CHECK (octet_length(details::text) <= 8192) NOT VALID,
    -- The actions that `observatory_server::audit::Action::is_always_flagged` names. A test holds
    -- the two lists to each other.
    ADD CONSTRAINT audit_event_always_flagged_action_is_flagged CHECK (
        flagged OR action NOT IN ('account.emergency_sign_in', 'account.reset')
    ) NOT VALID;


-- Refuses every change to an audit event, for every role: an event is kept as it was written.
--
-- PostgreSQL runs a row trigger for each row that an UPDATE, a DELETE or a MERGE changes, and for
-- each row that an INSERT ... ON CONFLICT DO UPDATE would change. A statement that changes no row
-- changes nothing, and passes. TRUNCATE removes rows without looking at them, so it has a trigger
-- for the statement; it fires also when TRUNCATE ... CASCADE reaches this table from another.
--
-- `observatory_server::audit::table_faults` compares the body of this function with its own copy,
-- so a change of the body here changes that copy in the same change.
CREATE FUNCTION audit_event_refuse_change() RETURNS trigger
    LANGUAGE plpgsql
    SET search_path = pg_catalog
AS $$
BEGIN
    RAISE EXCEPTION 'an audit event is kept as it was written, so % is refused', TG_OP
        USING ERRCODE = 'check_violation', CONSTRAINT = 'audit_event_kept_for_good', TABLE = 'audit_event';
END
$$;
-- The default rights of the first migration take this right already. It is taken here too, so the
-- rule does not rest on a default that someone could have changed.
REVOKE EXECUTE ON FUNCTION audit_event_refuse_change() FROM PUBLIC;

CREATE TRIGGER audit_event_refuse_update BEFORE UPDATE ON audit_event
    FOR EACH ROW EXECUTE FUNCTION audit_event_refuse_change();
CREATE TRIGGER audit_event_refuse_delete BEFORE DELETE ON audit_event
    FOR EACH ROW EXECUTE FUNCTION audit_event_refuse_change();
CREATE TRIGGER audit_event_refuse_truncate BEFORE TRUNCATE ON audit_event
    FOR EACH STATEMENT EXECUTE FUNCTION audit_event_refuse_change();
-- ALWAYS: the triggers fire also in a session whose `session_replication_role` is `replica`, the
-- setting with which a superuser turns ordinary triggers off for a session.
ALTER TABLE audit_event
    ENABLE ALWAYS TRIGGER audit_event_refuse_update,
    ENABLE ALWAYS TRIGGER audit_event_refuse_delete,
    ENABLE ALWAYS TRIGGER audit_event_refuse_truncate;


-- For a count of one kind of event in a recent period, such as the wrong setup codes of the last
-- 15 minutes for the whole install (step C1, `observatory_server::audit::count_within`).
CREATE INDEX audit_event_action_at ON audit_event (action, at);


-- The application writes the new columns of each event, and still names no id and no time.
GRANT INSERT (acting_as, way_in, request_id) ON audit_event TO observatory_app;


-- No role but the owner may use a type of the schema: not the two domains, and not the row type
-- that PostgreSQL makes with each table. The default rights above reach a domain or a type that a
-- later migration makes, but not the row type of a later table: that migration takes the right
-- from it too, and the test of the rights fails until it does. An array type has the rights of the
-- type of its elements, and PostgreSQL sets none of its own.
DO $$
DECLARE
    found regtype;
BEGIN
    FOR found IN
        SELECT t.oid::regtype FROM pg_type t
        WHERE t.typnamespace = 'public'::regnamespace AND NOT EXISTS (SELECT FROM pg_type e WHERE e.typarray = t.oid)
    LOOP
        EXECUTE format('REVOKE USAGE ON TYPE %s FROM PUBLIC', found);
    END LOOP;
    -- As in the first migration: a right that another role passed on survives the revoke.
    IF EXISTS (SELECT FROM pg_type t WHERE t.typnamespace = 'public'::regnamespace AND has_type_privilege('public', t.oid, 'USAGE')) THEN
        RAISE EXCEPTION 'every role may still use a type of the schema public of the database %; a role passed that right on, so take it back from that role with REVOKE ... CASCADE',
            current_database();
    END IF;
END
$$;
