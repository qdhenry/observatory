-- Every trigger of the schema fires ALWAYS: also in a session whose `session_replication_role` is
-- `replica`. PostgreSQL skips an ordinary trigger in such a session, so a superuser who set it
-- could, for example, raise a setup code's wrong tries by more than one, use an ended session
-- again, or make a used recovery code unused. Migration 2 made the three triggers of the audit log
-- ALWAYS. This migration does the same for the three of the first migration, which stays as it
-- was committed. The plan is wiki/plans/install-and-claim.md.
--
-- The rules at the top of 0001_install_and_claim.sql hold here too, and one more from now on: a
-- migration that makes a trigger or a rule makes it ALWAYS in the same file. The test
-- `every_trigger_and_rule_of_the_schema_fires_always` fails until it does. The schema has no rule.
--
-- What `replica` still turns off, which no migration can turn on: the foreign keys. PostgreSQL
-- keeps a foreign key with triggers of its own, which a session in `replica` skips, so such a
-- session can write a row that points at a row that does not exist, or remove a row that others
-- point at. Only a superuser may change those triggers, and the owner, which runs the migrations, is
-- none. A check, NOT NULL, a unique index and the rule of a domain rest on no trigger, so `replica`
-- does not touch them.
--
-- Only a superuser may set `session_replication_role`, or a role that a superuser gave the right
-- to (`GRANT SET ON PARAMETER`); the test of the rights finds such a grant to the application. A
-- superuser can do anything to the database in any case. The test
-- `replica_turns_off_the_foreign_keys_and_nothing_else_and_only_a_superuser_may_set_it` shows each
-- of these.
--
-- Each statement takes a short lock of its table and reads no row.

ALTER TABLE setup_code ENABLE ALWAYS TRIGGER setup_code_change;
ALTER TABLE session ENABLE ALWAYS TRIGGER session_use;
ALTER TABLE recovery_code ENABLE ALWAYS TRIGGER recovery_code_use;
