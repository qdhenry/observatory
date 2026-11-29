//! Files that a test writes, and how the program's sentences show a path. Shared by the
//! test files that hand a settings file to the server and compare whole sentences.
//!
//! Every test file that says `mod paths;` compiles its own copy of this module, so the
//! module holds only what all of them use.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

/// A path in the folder that Cargo gives integration tests, for a file of this name.
///
/// The file's name starts with the id of the test process. Two test runs at the same time,
/// in the same checkout, then do not write each other's files.
pub(crate) fn test_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{name}", process::id()))
}

/// A file that a test wrote. It is removed when the value is dropped.
pub(crate) struct TestFile(PathBuf);

impl TestFile {
    /// Writes `content` to a new file at [`test_path`].
    pub(crate) fn new(name: &str, content: impl AsRef<[u8]>) -> Self {
        let file = Self(test_path(name));
        fs::write(&file.0, content).expect("the test folder can be written");
        file
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestFile {
    fn drop(&mut self) {
        // A file that is gone already needs no removal.
        drop(fs::remove_file(&self.0));
    }
}

/// The path as the sentences show it: in quotes, with every control character escaped.
/// That is the `Debug` form of the path.
pub(crate) fn quoted(path: &Path) -> String {
    struct Quoted<'a>(&'a Path);

    impl fmt::Display for Quoted<'_> {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            fmt::Debug::fmt(self.0, formatter)
        }
    }

    Quoted(path).to_string()
}
