//! Reading a small file that a person or the install names: the settings file and a password file.
//!
//! The file is opened first, and the opened file is checked, not its path. A check of the path
//! before the open would leave a moment in which the path can be swapped for something else. It
//! is opened without waiting (`O_NONBLOCK`), so that a named pipe in its place cannot hold the
//! program: opening a named pipe for reading otherwise waits until something writes to it. A
//! folder, a named pipe and a socket are refused. A device is read like a file, up to the limit:
//! `/dev/null` is an empty file, and a device that has nothing to give at once, such as a
//! terminal, cannot be read.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::Path;

/// Why a file could not be read. Whoever reads it turns this into a sentence that names the file.
#[derive(Debug)]
pub(crate) enum FileFault {
    /// No file has the path.
    Missing,
    /// The path is a folder.
    Folder,
    /// The path leads to a named pipe or a socket.
    NotAFile,
    /// This user may not read the file.
    Forbidden,
    /// The file has more bytes than the reader takes.
    TooLarge,
    /// The system could not read the file, for a reason that has no fault of its own here.
    Unreadable(io::Error),
}

/// The bytes of the file at `path`, when it has at most `most` of them.
pub(crate) fn read_small(path: &Path, most: u64) -> Result<Vec<u8>, FileFault> {
    let file = open_a_file(path)?;
    let mut bytes = Vec::new();
    // One byte over the limit tells a file over it from one at it, and ends an endless device.
    let read = file.take(most.saturating_add(1)).read_to_end(&mut bytes).map_err(fault_of)?;
    if u64::try_from(read).is_ok_and(|read| read > most) {
        return Err(FileFault::TooLarge);
    }
    Ok(bytes)
}

/// The file at `path`, opened for reading without waiting, when what was opened is a file or a
/// device, and not a folder, a named pipe or a socket.
fn open_a_file(path: &Path) -> Result<File, FileFault> {
    let opened = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path);
    let file = match opened {
        Ok(file) => file,
        // A socket cannot be opened at all, with words that differ between Linux and macOS.
        Err(_) if fs::metadata(path).is_ok_and(|found| found.file_type().is_socket()) => {
            return Err(FileFault::NotAFile);
        }
        Err(error) => return Err(fault_of(error)),
    };
    let kind = file.metadata().map_err(fault_of)?.file_type();
    if kind.is_dir() {
        return Err(FileFault::Folder);
    }
    if kind.is_fifo() || kind.is_socket() {
        return Err(FileFault::NotAFile);
    }
    Ok(file)
}

/// The fault of an error of the system.
fn fault_of(error: io::Error) -> FileFault {
    match error.kind() {
        io::ErrorKind::NotFound => FileFault::Missing,
        io::ErrorKind::IsADirectory => FileFault::Folder,
        io::ErrorKind::PermissionDenied => FileFault::Forbidden,
        _ => FileFault::Unreadable(error),
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::PathBuf;
    use std::process::{self, Command};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::{FileFault, open_a_file, read_small};

    /// A path in the system's folder for temporary files, of this test process.
    fn temporary(name: &str) -> PathBuf {
        env::temp_dir().join(format!("observatory-files-{}-{name}", process::id()))
    }

    /// The open must not wait for a writer, as an open of a named pipe does by default. A path
    /// that a check found to be a file and that was then swapped for a named pipe would hold the
    /// program at the open; the open itself does not wait, and the opened file is refused.
    #[test]
    fn a_named_pipe_is_opened_without_waiting_and_refused() {
        let pipe = temporary("pipe");
        drop(fs::remove_file(&pipe));
        // A system without the `mkfifo` program cannot make the pipe, and then there is nothing to test.
        if !Command::new("mkfifo").arg(&pipe).status().is_ok_and(|made| made.success()) {
            return;
        }
        let (done, opened) = mpsc::channel();
        let path = pipe.clone();
        thread::spawn(move || {
            // When this fails, the test has given up waiting and has failed already.
            let _sent_or_given_up = done.send(open_a_file(&path).err());
        });
        let fault = opened.recv_timeout(Duration::from_secs(10));
        // A thread still waiting for a writer would never end; opening the pipe for writing frees it.
        // Without waiting: with no reader there, the open fails at once, and nothing is left to free.
        drop(fs::OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(&pipe));
        fs::remove_file(&pipe).unwrap();
        assert!(
            matches!(fault, Ok(Some(FileFault::NotAFile))),
            "the open of the pipe waited, or was not refused: {fault:?}"
        );
    }

    #[test]
    fn a_file_is_read_up_to_its_limit_and_a_folder_and_a_missing_file_are_refused() {
        let file = temporary("small");
        fs::write(&file, "four").unwrap();
        assert_eq!(read_small(&file, 4).unwrap(), b"four");
        assert!(matches!(read_small(&file, 3), Err(FileFault::TooLarge)));
        fs::remove_file(&file).unwrap();
        assert!(matches!(read_small(&file, 4), Err(FileFault::Missing)));
        assert!(matches!(read_small(&env::temp_dir(), 4), Err(FileFault::Folder)));
        assert_eq!(read_small("/dev/null".as_ref(), 4).unwrap(), b"");
    }
}
