//! The database tests: the twelve tables of the first migration and the reset code's of the
//! sixth, the audit log of the second,
//! the triggers that the third makes fire always, the rights of the two roles, the steps that
//! prepare the database and run the migrations, the setup code and its ticket (`claim`), the first
//! account made with a passkey (`account`), where setup stands with the sessions that it reads
//! (`resume`), signing in and out with that passkey (`sign_in`), and the reset of the first org
//! admin with a code made on the server (`reset`, a part of `sign_in`, whose browser and passkey it uses).
//!
//! They need a PostgreSQL server. Run them with `./scripts/with-test-database.sh cargo test`,
//! which starts a throwaway PostgreSQL 19 and sets the one variable they read
//! (`OBSERVATORY_TEST_DATABASE_URL`). Without it, each of these tests fails with a sentence
//! that says so. The other test programs of the crate need no database.
//!
//! The tests are one program, so that they run in parallel and share `support` whole. Each test
//! gets a database of its own, which is dropped when the test ends (see `cleanup`).

mod account;
mod audit;
mod claim;
mod cleanup;
#[path = "../paths/mod.rs"]
mod paths;
mod program;
mod resume;
mod rights;
mod setup;
mod sign_in;
mod support;
mod tables;
mod triggers;
