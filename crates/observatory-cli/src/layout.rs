//! The files of an install folder, with their paths and modes, and how each is written.
//!
//! | Path in the folder | Mode | Owner, when root installs | Holds |
//! |---|---|---|---|
//! | `settings.toml` | 0644 | root | The server's settings. No secret |
//! | `compose.yaml` | 0644 | root | The container file. No secret |
//! | `Caddyfile` | 0644 | root | The https front's file. No secret |
//! | `install.toml` | 0644 | root | What the install set up. Written last |
//! | `tls/certificate.pem` | 0644 | root | The company's own certificate and its chain, for that route only |
//! | `secrets/` | 0700 | root | The secrets. Only root may open it |
//! | `secrets/database-*-password` | 0400 | the server's user, 65532 | The three database passwords |
//! | `secrets/tls-key.pem` | 0400 | root | The company's key, for that route only |
//!
//! The folder itself, and any folder above it that is missing, is made with mode 0755. When a
//! user other than root runs `install --local`, every file belongs to that user.
//!
//! **Who can read a secret.** On the server, the folder `secrets/` lets nobody but root in, so
//! no other user can open a file inside, whoever owns it. The database passwords belong to the
//! server's user, 65532, so that inside the containers, which see each file with its owner and
//! its mode, that user can read them. On Linux nobody else can there, but root. On Docker
//! Desktop for macOS the files reach the containers through its file sharing, which does not
//! keep owners or modes: there any user in a container can read them. A trial there is a trial.
//!
//! **How a folder is opened.** [`Folder::open_or_make`] opens the install's folder one step at
//! a time from `/`, each step without following a link, and makes a missing step. Every file is
//! then written relative to that open folder, never through its path again, so that nobody can
//! swap a folder on the way while the install writes. The check before (`System::writable`)
//! makes sure, when root installs, that only root owns and may change the folders on the way.
//!
//! **How a file is written.** Into a new file beside it, with its mode set before any byte is
//! written, then flushed to the disk, then moved into its place in one step. So a file is
//! either old or new, never half written, and its mode never lets anyone read it too early. A
//! file that the person may write again (`--rewrite-files`) replaces the old one. A secret is
//! put in place only when nothing is there yet ([`Folder::write_new_secret`]), so a secret is
//! never replaced by accident.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;
use std::path::{Component, Path, PathBuf};

use rustix::fs::{AtFlags, CWD, Mode, OFlags};
use zeroize::Zeroizing;

use crate::secrets::{DatabaseRole, Password};
use crate::system::{System, UserIds};
use crate::{Quoted, on_one_line};

/// The default folder of an install.
pub const DEFAULT_FOLDER: &str = "/etc/observatory";

/// The server's settings.
pub const SETTINGS: &str = "settings.toml";
/// The container file.
pub const COMPOSE: &str = "compose.yaml";
/// The https front's file.
pub const CADDYFILE: &str = "Caddyfile";
/// What the install set up.
pub const RECORD: &str = "install.toml";
/// The folder of the secrets.
pub const SECRETS: &str = "secrets";
/// The folder of the company's certificate.
pub const TLS: &str = "tls";
/// The company's certificate, in the folder [`TLS`].
pub const TLS_CERTIFICATE: &str = "certificate.pem";
/// The company's key, in the folder [`SECRETS`].
pub const TLS_KEY: &str = "tls-key.pem";

/// The mode of a file that holds no secret.
pub const PLAIN_MODE: u32 = 0o644;
/// The mode of a folder that holds no secret.
pub const FOLDER_MODE: u32 = 0o755;
/// The mode of the folder of the secrets.
pub const SECRETS_MODE: u32 = 0o700;
/// The mode of a secret.
pub const SECRET_MODE: u32 = 0o400;

/// The folder of an install, and the paths of its files, for reading and for sentences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    folder: PathBuf,
}

impl Layout {
    /// The install in `folder`.
    #[must_use]
    pub fn new(folder: &Path) -> Self {
        Self { folder: folder.to_owned() }
    }

    /// The folder.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The path of a file directly in the folder.
    #[must_use]
    pub fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    /// The folder of the secrets.
    #[must_use]
    pub fn secrets(&self) -> PathBuf {
        self.folder.join(SECRETS)
    }

    /// The password file of a database role.
    #[must_use]
    pub fn password(&self, role: DatabaseRole) -> PathBuf {
        self.secrets().join(role.file_name())
    }

    /// The company's certificate.
    #[must_use]
    pub fn tls_certificate(&self) -> PathBuf {
        self.folder.join(TLS).join(TLS_CERTIFICATE)
    }

    /// The company's key.
    #[must_use]
    pub fn tls_key(&self) -> PathBuf {
        self.secrets().join(TLS_KEY)
    }

    /// The files of an install that are in the folder now, by their path in the folder.
    /// Empty when the folder holds no install, or does not exist.
    #[must_use]
    pub fn present(&self) -> Vec<String> {
        let mut present: Vec<String> = [SETTINGS, COMPOSE, CADDYFILE, RECORD]
            .iter()
            .filter(|name| fs::symlink_metadata(self.file(name)).is_ok())
            .map(|name| (*name).to_owned())
            .collect();
        for (folder, inside) in [(SECRETS, self.secrets()), (TLS, self.folder.join(TLS))] {
            if fs::read_dir(&inside).is_ok_and(|mut entries| entries.next().is_some()) {
                present.push(format!("{folder}/"));
            }
        }
        present
    }
}

/// A mode for the system's calls, from the nine permission bits of `bits`.
///
/// The system's own number for a mode is 16 bits wide on macOS and 32 on Linux, so a
/// conversion of the number is needed on the one and useless on the other, and clippy refuses
/// a useless one. This goes bit by bit instead, which reads the same on both.
fn mode(bits: u32) -> Mode {
    const PERMISSIONS: [(u32, Mode); 9] = [
        (0o400, Mode::RUSR),
        (0o200, Mode::WUSR),
        (0o100, Mode::XUSR),
        (0o040, Mode::RGRP),
        (0o020, Mode::WGRP),
        (0o010, Mode::XGRP),
        (0o004, Mode::ROTH),
        (0o002, Mode::WOTH),
        (0o001, Mode::XOTH),
    ];
    PERMISSIONS
        .iter()
        .filter(|(bit, _)| bits & bit != 0)
        .fold(Mode::empty(), |mode, (_, permission)| mode | *permission)
}

/// The flags that open a folder: for reading, a folder only, no link, not handed to children.
fn folder_flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC
}

/// An open folder. Every file in it is written relative to it.
#[derive(Debug)]
pub struct Folder {
    fd: OwnedFd,
    path: PathBuf,
}

impl Folder {
    /// Opens the folder at `path`, one step at a time from `/`, each without following a link.
    /// A step that is missing is made with mode `made_mode`.
    ///
    /// Links above the nearest folder that exists are resolved first, as the system does for
    /// `/tmp` on macOS; below it, no step may be a link.
    ///
    /// # Errors
    ///
    /// Fails when a step is a link or a file, or cannot be made or opened.
    pub fn open_or_make(path: &Path, made_mode: u32) -> io::Result<Self> {
        let mut existing = path;
        while fs::symlink_metadata(existing).is_err() {
            existing = existing.parent().ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        }
        let rest = path.strip_prefix(existing).map_err(io::Error::other)?;
        let full = fs::canonicalize(existing)?.join(rest);
        let mut fd: OwnedFd = rustix::fs::openat(CWD, "/", folder_flags(), Mode::empty())?;
        for component in full.components() {
            match component {
                Component::RootDir => {}
                Component::Normal(name) => fd = step(&fd, name, made_mode, false)?,
                _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "the path has a part such as ..")),
            }
        }
        Ok(Self { fd, path: path.to_owned() })
    }

    /// The path that the folder was opened by, for sentences.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Opens the folder `name` inside this one, without following a link, and makes it with
    /// `folder_mode` when it is missing. With `exact`, a folder that exists gets `folder_mode`
    /// too.
    ///
    /// # Errors
    ///
    /// Fails when `name` is a link or a file, or cannot be made, opened or given its mode.
    pub fn folder(&self, name: &str, folder_mode: u32, exact: bool) -> io::Result<Self> {
        Ok(Self { fd: step(&self.fd, OsStr::new(name), folder_mode, exact)?, path: self.path.join(name) })
    }

    /// The name of a new file beside `name`, for writing before the move into place.
    fn beside(system: &dyn System, name: &str) -> io::Result<OsString> {
        let mut random = [0_u8; 8];
        system.random(&mut random)?;
        Ok(OsString::from(format!(".{name}.new-{:016x}", u64::from_le_bytes(random))))
    }

    /// Writes `contents` into the new file `new`, with `file_mode`, given to `owner` when one is
    /// named, and flushed to the disk.
    fn write_fresh(
        &self,
        system: &dyn System,
        new: &OsStr,
        contents: &[u8],
        file_mode: u32,
        owner: Option<UserIds>,
    ) -> io::Result<()> {
        // `EXCL` refuses any file that is there, a link among them, so nothing is followed.
        let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let mut file = File::from(rustix::fs::openat(&self.fd, new, flags, mode(file_mode))?);
        // The mask of the process may have taken bits away; the mode is set before any byte is written.
        rustix::fs::fchmod(&file, mode(file_mode))?;
        if let Some(owner) = owner {
            system.give(&file, owner)?;
        }
        file.write_all(contents)?;
        file.sync_all()
    }

    /// Writes a file that the install may write again: it replaces the file `name`, in one step.
    ///
    /// # Errors
    ///
    /// Fails when the new file cannot be written or moved into place. The old file then stays.
    pub fn write_file(
        &self,
        system: &dyn System,
        name: &str,
        contents: &[u8],
        file_mode: u32,
        owner: Option<UserIds>,
    ) -> io::Result<()> {
        let new = Self::beside(system, name)?;
        let written = self
            .write_fresh(system, &new, contents, file_mode, owner)
            .and_then(|()| rustix::fs::renameat(&self.fd, &new, &self.fd, name).map_err(io::Error::from));
        if written.is_err() {
            // What is left of the new file is no use to anyone; the write's own error is the one to report.
            let _ = rustix::fs::unlinkat(&self.fd, &new, AtFlags::empty());
        }
        written?;
        Ok(rustix::fs::fsync(&self.fd)?)
    }

    /// Writes a secret that must not replace anything: it is put at `name` only when nothing is
    /// there, by a hard link, which the system refuses when the name is taken.
    ///
    /// # Errors
    ///
    /// Fails with [`io::ErrorKind::AlreadyExists`] when something is at `name`, and when the
    /// secret cannot be written.
    pub fn write_new_secret(
        &self,
        system: &dyn System,
        name: &str,
        contents: &[u8],
        owner: Option<UserIds>,
    ) -> io::Result<()> {
        let new = Self::beside(system, name)?;
        let written = self.write_fresh(system, &new, contents, SECRET_MODE, owner).and_then(|()| {
            rustix::fs::linkat(&self.fd, &new, &self.fd, name, AtFlags::empty()).map_err(io::Error::from)
        });
        // The new name goes either way: the secret now lives at `name`, or nowhere.
        let removed = rustix::fs::unlinkat(&self.fd, &new, AtFlags::empty());
        written?;
        removed?;
        Ok(rustix::fs::fsync(&self.fd)?)
    }

    /// Gives a kept secret its mode again, and its owner when one is named, so that a file that
    /// someone loosened is kept to root once more. A link is not followed.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be opened, or its mode or owner cannot be set.
    pub fn secure_secret(&self, system: &dyn System, name: &str, owner: Option<UserIds>) -> io::Result<()> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let file = File::from(rustix::fs::openat(&self.fd, name, flags, Mode::empty())?);
        rustix::fs::fchmod(&file, mode(SECRET_MODE))?;
        owner.map_or(Ok(()), |owner| system.give(&file, owner))
    }

    /// Removes a file that the install wrote earlier and no longer uses. A file that is not
    /// there is no fault. Gives whether a file was removed.
    ///
    /// # Errors
    ///
    /// Fails when the file is there and cannot be removed.
    pub fn remove_if_there(&self, name: &str) -> io::Result<bool> {
        match rustix::fs::unlinkat(&self.fd, name, AtFlags::empty()) {
            Ok(()) => Ok(true),
            Err(rustix::io::Errno::NOENT) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }
}

/// Opens the folder `name` in the open folder `parent` without following a link, and makes it
/// with `folder_mode` when it is missing. With `exact`, an existing folder gets the mode too.
fn step(parent: &OwnedFd, name: &OsStr, folder_mode: u32, exact: bool) -> io::Result<OwnedFd> {
    match rustix::fs::openat(parent, name, folder_flags(), Mode::empty()) {
        Ok(fd) => {
            if exact {
                rustix::fs::fchmod(&fd, mode(folder_mode))?;
            }
            Ok(fd)
        }
        Err(rustix::io::Errno::NOENT) => {
            match rustix::fs::mkdirat(parent, name, mode(folder_mode)) {
                // Made meanwhile by somebody else: it is opened, and judged, as it is.
                Ok(()) | Err(rustix::io::Errno::EXIST) => {}
                Err(error) => return Err(error.into()),
            }
            let fd = rustix::fs::openat(parent, name, folder_flags(), Mode::empty())?;
            // The mask of the process may have taken bits away when the folder was made.
            rustix::fs::fchmod(&fd, mode(folder_mode))?;
            Ok(fd)
        }
        // A link in the place of a folder would send the files, the secrets among them, elsewhere.
        Err(rustix::io::Errno::LOOP | rustix::io::Errno::NOTDIR) => {
            Err(io::Error::new(io::ErrorKind::InvalidInput, "a part of the path is a link or a file, not a folder"))
        }
        Err(error) => Err(error.into()),
    }
}

/// Reads the password file of an earlier install, without following a link.
///
/// It changes nothing: [`Folder::secure_secret`] gives the file its mode and owner again when
/// the install writes. The text read is wiped from memory when it is dropped.
///
/// # Errors
///
/// Fails with a sentence when the path is not a plain file, cannot be read, or does not hold a
/// password the server accepts. The sentence never holds the file's content.
pub fn read_password(path: &Path) -> Result<Password, String> {
    let shown = Quoted(path);
    let kind = fs::symlink_metadata(path).map_err(|error| {
        format!(
            "{shown} cannot be read ({}); put the password back into it, then run the install again.",
            on_one_line(&error.to_string())
        )
    })?;
    if !kind.is_file() {
        return Err(format!(
            "{shown} is not a plain file; put the password back into it as a file, then run the install again."
        ));
    }
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let file = rustix::fs::openat(CWD, path, flags, Mode::empty()).map(File::from).map_err(|error| {
        format!("{shown} cannot be read ({}); run the install with sudo in front.", on_one_line(&error.to_string()))
    })?;
    let mut text = Zeroizing::new(String::new());
    let read = file.take(1024).read_to_string(&mut text);
    read.ok().and_then(|_| Password::read(&text).ok()).ok_or_else(|| {
        format!(
            "{shown} does not hold a database password of the right form ({}); put the right password back into it, then run the install again.",
            crate::secrets::PasswordError
        )
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

    use super::{Folder, Layout, SECRET_MODE, read_password};
    use crate::fake::{FakeSystem, TempFolder};
    use crate::secrets::DatabaseRole;
    use crate::system::UserIds;

    fn mode(path: &std::path::Path) -> u32 {
        fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
    }

    #[test]
    fn a_folder_is_opened_from_the_top_and_its_missing_steps_are_made_with_their_mode() {
        let temporary = TempFolder::new("open");
        let path = temporary.path().join("a/b/observatory");
        let folder = Folder::open_or_make(&path, 0o755).unwrap();
        assert_eq!(folder.path(), path);
        for made in [temporary.path().join("a"), temporary.path().join("a/b"), path.clone()] {
            assert_eq!(mode(&made), 0o755, "{made:?}");
        }
        // Opening it again changes nothing.
        Folder::open_or_make(&path, 0o700).unwrap();
        assert_eq!(mode(&path), 0o755);
    }

    #[test]
    fn a_link_that_was_there_before_is_resolved_once_and_a_link_inside_the_install_is_refused() {
        let temporary = TempFolder::new("open-link");
        let elsewhere = temporary.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o755)).unwrap();
        let link = temporary.path().join("link");
        symlink(&elsewhere, &link).unwrap();
        // A link above the folder, as /var is on macOS, leads where it leads now; the check
        // before judges that place (`System::writable` resolves it the same way).
        Folder::open_or_make(&link.join("observatory"), 0o755).unwrap();
        assert!(elsewhere.join("observatory").is_dir());
        // Inside the install, a link in the place of a folder is refused, and not followed.
        let folder = Folder::open_or_make(temporary.path(), 0o755).unwrap();
        assert_eq!(folder.folder("link", 0o700, true).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert_eq!(mode(&elsewhere), 0o755, "the folder it points at is left as it was");
    }

    #[test]
    fn a_file_is_written_with_its_mode_and_replaces_the_old_one_whole() {
        let temporary = TempFolder::new("write");
        let folder = Folder::open_or_make(temporary.path(), 0o755).unwrap();
        let system = FakeSystem::new();
        folder.write_file(&system, "settings.toml", b"first\n", 0o644, None).unwrap();
        let path = temporary.path().join("settings.toml");
        assert_eq!(mode(&path), 0o644);
        folder.write_file(&system, "settings.toml", b"second\n", 0o644, None).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "second\n");
        // Nothing is left beside it.
        assert_eq!(fs::read_dir(temporary.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_secret_is_written_once_with_mode_0400_and_never_replaced() {
        let temporary = TempFolder::new("secret");
        let folder = Folder::open_or_make(temporary.path(), 0o755).unwrap();
        let system = FakeSystem::new();
        folder.write_new_secret(&system, "database-app-password", b"first", Some(UserIds::new(65532, 65532))).unwrap();
        let path = temporary.path().join("database-app-password");
        assert_eq!(mode(&path), SECRET_MODE);
        assert_eq!(fs::read(&path).unwrap(), b"first");
        let error = folder.write_new_secret(&system, "database-app-password", b"second", None).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert_eq!(fs::read_dir(temporary.path()).unwrap().count(), 1);
        // The file went to the server's user, by its own file and not by its name.
        let inode = fs::metadata(&path).unwrap().ino();
        assert_eq!(system.given(), [(inode, UserIds::new(65532, 65532))]);
    }

    #[test]
    fn a_secret_is_not_written_through_a_link_that_stands_in_its_place() {
        let temporary = TempFolder::new("link");
        let target = temporary.path().join("elsewhere");
        symlink(&target, temporary.path().join("database-app-password")).unwrap();
        let folder = Folder::open_or_make(temporary.path(), 0o755).unwrap();
        assert!(folder.write_new_secret(&FakeSystem::new(), "database-app-password", b"secret", None).is_err());
        assert!(!target.exists());
    }

    #[test]
    fn a_kept_password_is_read_without_a_change_and_kept_to_its_owner_again_when_secured() {
        let temporary = TempFolder::new("keep");
        let path = temporary.path().join("database-owner-password");
        fs::write(&path, format!("{}\n", "k".repeat(40))).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        let password = read_password(&path).unwrap();
        assert_eq!(password.expose(), "k".repeat(40));
        assert_eq!(mode(&path), 0o644, "reading changes nothing");
        let system = FakeSystem::new();
        let folder = Folder::open_or_make(temporary.path(), 0o755).unwrap();
        folder.secure_secret(&system, "database-owner-password", Some(UserIds::new(65532, 65532))).unwrap();
        assert_eq!(mode(&path), SECRET_MODE);
        assert_eq!(system.given(), [(fs::metadata(&path).unwrap().ino(), UserIds::new(65532, 65532))]);
    }

    #[test]
    fn a_kept_password_of_the_wrong_form_or_a_link_is_refused_without_its_content() {
        let temporary = TempFolder::new("keep-wrong");
        let path = temporary.path().join("database-owner-password");
        fs::write(&path, "short-and-secret").unwrap();
        let sentence = read_password(&path).unwrap_err();
        assert!(sentence.contains("does not hold a database password of the right form"), "{sentence}");
        assert!(!sentence.contains("short-and-secret"), "{sentence}");
        let link = temporary.path().join("database-app-password");
        symlink(&path, &link).unwrap();
        assert!(read_password(&link).unwrap_err().contains("is not a plain file"));
        // Securing does not follow a link either: the file it points at keeps its mode.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        let folder = Folder::open_or_make(temporary.path(), 0o755).unwrap();
        assert!(folder.secure_secret(&FakeSystem::new(), "database-app-password", None).is_err());
        assert_eq!(mode(&path), 0o644);
    }

    #[test]
    fn a_file_that_is_not_there_is_no_fault_to_remove() {
        let temporary = TempFolder::new("remove");
        let folder = Folder::open_or_make(temporary.path(), 0o755).unwrap();
        assert!(!folder.remove_if_there("tls-key.pem").unwrap());
        fs::write(temporary.path().join("tls-key.pem"), "x").unwrap();
        assert!(folder.remove_if_there("tls-key.pem").unwrap());
    }

    #[test]
    fn the_files_of_an_install_that_are_present_are_found() {
        let temporary = TempFolder::new("present");
        let layout = Layout::new(temporary.path());
        let nothing: Vec<String> = Vec::new();
        assert_eq!(layout.present(), nothing);
        assert_eq!(Layout::new(&temporary.path().join("missing")).present(), nothing);
        fs::create_dir(layout.secrets()).unwrap();
        assert_eq!(layout.present(), nothing);
        fs::write(layout.password(DatabaseRole::App), "x").unwrap();
        fs::write(layout.file("compose.yaml"), "x").unwrap();
        assert_eq!(layout.present(), ["compose.yaml", "secrets/"]);
    }
}
