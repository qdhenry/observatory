-- The application role may read which migrations have run: the column `version` of sqlx's record
-- of the migrations, and no other column. The server compares those versions with its own, so
-- that `/readyz` and `admin setup-code` say when the database is older or newer than the program
-- (`observatory_server::db::schema`). The plan is wiki/plans/install-and-claim.md.
--
-- The rules at the top of 0001_install_and_claim.sql hold here too.
--
-- sqlx makes the table `_sqlx_migrations` before the first migration runs, as the owner, who runs
-- every migration, so the owner may grant this. The other columns (the description, the time, the
-- checksum and how long each took) stay the owner's: the server needs none of them. A database
-- that this migration has not reached gives the application "no right" (42501) for the read, which
-- the server takes to mean that the database is older than the program.
--
-- No table, type, trigger or rule is made here.

GRANT SELECT (version) ON _sqlx_migrations TO observatory_app;
