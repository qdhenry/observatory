//! The test databases are dropped when their tests end: after a pass, after a failure and after a
//! panic, and only they.
//!
//! Three of these tests run a test of their own, on a thread of their own with a runtime of its
//! own, as `#[tokio::test]` runs one, so that they can watch it end.

use std::panic;
use std::sync::{Arc, Mutex};
use std::thread;

use observatory_server::db::DatabaseName;
use sqlx::query_scalar;

use crate::support::{existing_databases, is_a_test_database, with_database, with_database_alone};

/// What the tests that fail on purpose panic with.
const ON_PURPOSE: &str = "the test fails on purpose";

/// A runtime such as `#[tokio::test]` makes for a test.
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread().enable_all().build().expect("the system gives a runtime")
}

/// Runs a test of its own on a thread of its own, and gives back the name of its database and how
/// it ended. The test panics when `panics` says so, and asks for the database `also` to be dropped
/// too when it is given.
fn run_a_test(panics: bool, also: Option<&'static str>) -> (String, thread::Result<()>) {
    let name = Arc::new(Mutex::new(String::new()));
    let seen = Arc::clone(&name);
    let ended = thread::spawn(move || {
        runtime().block_on(with_database(async move |database| {
            database.name().as_str().clone_into(&mut seen.lock().expect("nothing panicked holding the name"));
            if let Some(also) = also {
                database.drop_when_the_test_ends(DatabaseName::new(also).expect("the name follows the rules"));
            }
            if panics {
                // Unwinds as a panic does, without the message of a panic in the output.
                panic::resume_unwind(Box::new(ON_PURPOSE));
            }
        }));
    })
    .join();
    let name = name.lock().expect("nothing panicked holding the name").clone();
    (name, ended)
}

#[test]
fn only_the_name_of_a_test_database_may_be_dropped() {
    let digits = "0123456789abcdef0123456789abcdef";
    assert!(is_a_test_database(&format!("observatory_test_{digits}")));
    for name in [
        "observatory",
        "postgres",
        "template1",
        "observatory_test_",
        &format!("observatory_test_{}", &digits[1..]),
        &format!("observatory_test_{digits}0"),
        &format!("observatory_test_{}", digits.to_uppercase()),
        &format!("observatory_test_{}g", &digits[1..]),
        &format!("observatory_test_role_{digits}"),
        &format!("xobservatory_test_{digits}"),
        &format!("observatory_test_{digits}\""),
    ] {
        assert!(!is_a_test_database(name), "{name}");
    }
}

#[test]
fn a_test_database_is_dropped_when_its_test_passes_and_when_it_panics() {
    let (passed, ended) = run_a_test(false, None);
    assert!(ended.is_ok());
    let (panicked, ended) = run_a_test(true, None);
    let failure = ended.expect_err("the test panicked");
    assert_eq!(failure.downcast_ref::<&str>(), Some(&ON_PURPOSE));
    assert!(is_a_test_database(&passed) && is_a_test_database(&panicked), "{passed} {panicked}");
    assert_eq!(runtime().block_on(existing_databases(&[&passed, &panicked])), Vec::<String>::new());
}

#[test]
fn a_drop_that_fails_does_not_hide_the_failure_of_its_test() {
    // The test asks for `postgres` to be dropped too. The guard refuses it, so the drop fails, and
    // the panic of the test is still the one that ends it. The process does not end with it.
    let (panicked, ended) = run_a_test(true, Some("postgres"));
    let failure = ended.expect_err("the test panicked");
    assert_eq!(failure.downcast_ref::<&str>(), Some(&ON_PURPOSE));

    // A test that passes and whose databases are not all dropped fails, and says why.
    let (passed, ended) = run_a_test(false, Some("postgres"));
    let failure = ended.expect_err("a passing test fails when a drop fails");
    let said = failure.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(said.contains("postgres is not the name of a test's database, so it is not dropped"), "{said}");

    // The test's own databases were dropped all the same, and `postgres` was not.
    assert_eq!(runtime().block_on(existing_databases(&[&panicked, &passed, "postgres"])), ["postgres"]);
}

#[tokio::test]
async fn no_database_of_a_finished_test_is_left() {
    // Alone, this test holds the lock of the tests alone: no test of any test process on the server
    // holds a database. Each test drops its databases before it lets the lock go, so every
    // database of a test is this test's own.
    with_database_alone(async |database| {
        let mut superuser = database.as_superuser().await;
        let left: Vec<String> = query_scalar(
            "SELECT datname::text FROM pg_database
             WHERE datname LIKE 'observatory\\_test\\_%' AND datname <> current_database() ORDER BY 1",
        )
        .fetch_all(&mut superuser)
        .await
        .unwrap();
        assert!(left.is_empty(), "the databases of finished tests are left: {left:?}");
    })
    .await;
}
