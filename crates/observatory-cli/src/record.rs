//! The record of an install, `install.toml`, and the install's own Compose project.
//!
//! **The project.** Each install has a Compose project of its own, `observatory-` and twelve
//! small hex digits from the random source, made by the first install into a folder and kept in
//! its `install.toml`. Its containers, networks and volumes are named after it. So a second
//! install on the same machine, or a new install after the folder was deleted, never takes over
//! the containers or the database of another: it has another project. `--rewrite-files` reads
//! the project from the folder's record and keeps it.
//!
//! **The record.** The install writes `install.toml` last, from `templates/install.toml`. Its
//! presence means that every other file of the install was written, and that the start may have
//! run, so that a database may exist that was made with the folder's passwords. [`read`] reads it
//! again; the host tool's later commands, `status`, `setup-code` and `reset-admin`, read the
//! project and the address from it too.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use serde::Deserialize;

use crate::system::System;
use crate::{Quoted, on_one_line};

/// The start of every project name of an install.
pub const PREFIX: &str = "observatory-";

/// How many random bytes make a project name: each gives two hex digits.
const BYTES: usize = 6;

/// How many hex digits follow the start.
const DIGITS: usize = 2 * BYTES;

/// The largest record the tool reads, in bytes. A record is a few hundred.
const MOST_BYTES: u64 = 64 * 1024;

/// The Compose project of an install: `observatory-` and twelve small hex digits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project(String);

impl Project {
    /// A new project name, from the random source.
    ///
    /// # Errors
    ///
    /// Fails when the random source cannot be read.
    pub fn make(system: &dyn System) -> io::Result<Self> {
        let mut random = [0_u8; BYTES];
        system.random(&mut random)?;
        let digits: String = random.iter().map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().concat();
        Ok(Self(format!("{PREFIX}{digits}")))
    }

    /// The project name `text`, when it is `observatory-` and twelve small hex digits.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix(PREFIX)?;
        let hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        (digits.len() == DIGITS && digits.bytes().all(hex)).then(|| Self(text.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The form of `install.toml` that this version writes and reads.
const FILE_VERSION: u32 = 1;

/// Only the form of `install.toml`, read before anything else.
#[derive(Debug, Deserialize)]
struct Version {
    /// The form of the file.
    file_version: Option<u32>,
}

/// The form of `install.toml`, as serde reads it.
#[derive(Debug, Deserialize)]
struct RecordFile {
    /// The form of the file; 1 today.
    file_version: u32,
    /// The project.
    project: String,
    /// The address people open.
    address: String,
}

/// What an earlier install set up, as its `install.toml` says.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Record {
    /// The install's Compose project.
    pub project: Project,
    /// The address people open, such as `https://observatory.example.com`.
    pub address: String,
}

/// Reads the record at `path`. `None` when there is none.
///
/// # Errors
///
/// Fails with a sentence when the file is there but cannot be read, is not of the form that
/// the install writes, or names a project of another form.
pub fn read(path: &Path) -> Result<Option<Record>, String> {
    let shown = Quoted(path);
    let damaged = |reason: &str| {
        format!(
            "{shown} cannot be read as the record of an install ({}); put back the file that the install wrote, then run the install again.",
            on_one_line(reason)
        )
    };
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(damaged(&error.to_string())),
    };
    let mut text = String::new();
    file.take(MOST_BYTES).read_to_string(&mut text).map_err(|error| damaged(&error.to_string()))?;
    // The version first, alone: a newer tool may have changed the other keys.
    if let Ok(Version { file_version: Some(version) }) = toml::from_str::<Version>(&text)
        && version > FILE_VERSION
    {
        return Err(format!(
            "{shown} was written by a newer version of observatory (its file_version is {version}, and this version reads {FILE_VERSION}); look after this install with that version, or a newer one."
        ));
    }
    let record: RecordFile = toml::from_str(&text).map_err(|error| damaged(error.message()))?;
    if record.file_version != FILE_VERSION {
        return Err(damaged(&format!(
            "its file_version is {}, and this version of the tool reads {FILE_VERSION}",
            record.file_version
        )));
    }
    let project = Project::parse(&record.project).ok_or_else(|| damaged("its project has another form"))?;
    Ok(Some(Record { project, address: record.address }))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{Project, read};
    use crate::fake::{FakeSystem, TempFolder};

    #[test]
    fn a_record_of_a_newer_version_names_the_newer_tool_as_the_fix() {
        let folder = crate::fake::TempFolder::new("record-newer");
        let path = folder.path().join("install.toml");
        std::fs::write(&path, "file_version = 2\nproject = 7\nsomething_new = true\n").unwrap();
        let sentence = super::read(&path).unwrap_err();
        assert!(sentence.ends_with("was written by a newer version of observatory (its file_version is 2, and this version reads 1); look after this install with that version, or a newer one."), "{sentence}");
    }

    #[test]
    fn a_new_project_has_the_form_of_one_and_two_differ() {
        let system = FakeSystem::new();
        let first = Project::make(&system).unwrap();
        assert!(Project::parse(first.as_str()).is_some(), "{first:?}");
        assert_eq!(first.as_str().len(), "observatory-".len() + 12);
        assert_ne!(first, Project::make(&system).unwrap());
    }

    #[test]
    fn a_project_of_another_form_is_refused() {
        for text in
            ["observatory", "observatory-", "observatory-0123456789AB", "observatory-0123456789a", "other-0123456789ab"]
        {
            assert!(Project::parse(text).is_none(), "{text:?}");
        }
    }

    #[test]
    fn a_record_is_read_and_a_missing_one_is_none_and_a_damaged_one_says_so() {
        let folder = TempFolder::new("record");
        let path = folder.path().join("install.toml");
        assert_eq!(read(&path), Ok(None));
        fs::write(
            &path,
            "file_version = 1\nwritten_by = \"observatory 0.1.0\"\nproject = \"observatory-0123456789ab\"\naddress = \"http://localhost\"\ncertificate = \"none\"\nserver_image = \"x\"\n",
        )
        .unwrap();
        let record = read(&path).unwrap().unwrap();
        assert_eq!(record.project.as_str(), "observatory-0123456789ab");
        assert_eq!(record.address, "http://localhost");
        for text in [
            "file_version = 1\n",
            "file_version = 0\nproject = \"observatory-0123456789ab\"\naddress = \"x\"\n",
            "project = [\n",
        ] {
            fs::write(&path, text).unwrap();
            let sentence = read(&path).unwrap_err();
            assert!(sentence.contains("cannot be read as the record of an install"), "{sentence}");
            assert!(
                sentence.ends_with("put back the file that the install wrote, then run the install again."),
                "{sentence}"
            );
        }
    }
}
