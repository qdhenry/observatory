//! The Observatory back end.
//!
//! This crate is a starting point only. It has no Observatory features yet.
//! Features are added after the functional spec in `docs/spec/` is validated
//! and its implementation plan is written.

#![forbid(unsafe_code)]

/// The name of this service, taken from the crate name.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// The version of this service, taken from the workspace version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The line the server prints when it starts: its name and version.
#[must_use]
pub fn banner() -> String {
    format!("{NAME} {VERSION}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_names_the_service_and_its_version() {
        assert_eq!(banner(), format!("observatory-server {VERSION}"));
        assert_ne!(VERSION, "");
    }
}
