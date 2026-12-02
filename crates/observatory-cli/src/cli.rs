//! The command line of the `observatory` program, its exit statuses, and its failures.
//!
//! ```text
//! observatory install [--dir <FOLDER>] [--hostname <NAME>] [--certificate automatic|own]
//!                     [--certificate-file <PATH> --key-file <PATH>] [--accept-public-logs]
//!                     [--server-image <IMAGE>] [--images <FILE>] [--rewrite-files]
//!                     [--accept-earlier-data]
//! observatory install --local [--port <PORT>] [--dir <FOLDER>] [--server-image <IMAGE>] [--images <FILE>]
//!                     [--rewrite-files] [--accept-earlier-data]
//! observatory setup-code [--dir <FOLDER>]
//! observatory reset-admin [--dir <FOLDER>]
//! observatory status [--dir <FOLDER>]
//! observatory --version
//! ```
//!
//! `--dir` is `/etc/observatory` unless it names another folder. `--port` is 80 unless it
//! names another, and only with `--local`. `--local` takes none of the hostname and certificate
//! options. `--certificate-file` and `--key-file` come together and mean `--certificate own`;
//! `--accept-public-logs` means `--certificate automatic`.
//!
//! `--images` names a file of images that `docker load` reads, as `deploy/build.sh` writes it.
//! Without it, Docker must have the server's image already. `--accept-earlier-data` agrees
//! beforehand to a new install beside the data of an earlier one, which the install asks about
//! otherwise.
//!
//! `status` and `setup-code` need the running install ([`crate::running`]). `reset-admin` needs
//! its database, and not its server, so that it also works for an install whose server does not
//! start because its host name changed.
//!
//! # Exit status
//!
//! | Status | Meaning |
//! |---|---|
//! | 0 | Done. Also after `--help` and `--version` |
//! | 1 | A check failed, or a fact that an option led to (a hostname without an address, a certificate that is refused, a name for which no automatic certificate exists), or the system failed: one sentence says what to do |
//! | 2 | The command line is wrong, an option's value has the wrong form, or a question cannot be asked because the input is not a terminal |
//!
//! Every failure is one sentence on standard error, after `error: `. For a wrong command line
//! the sentence is clap's, followed by the usage.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{self, Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::install::{self, Given, Mode, Request, Route};
use crate::layout::DEFAULT_FOLDER;
use crate::running;
use crate::system::{Host, System};
use crate::templates;
use crate::terminal::{Console, Terminal};
use crate::{PROGRAM, Quoted, VERSION, on_one_line};

/// The port of a trial with `--local` when `--port` names none: `http://localhost` has no port.
pub const LOCAL_PORT: u16 = 80;

/// How a command ended, when it did not succeed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Status {
    /// A check failed, or the system did. Exit status 1.
    Failed,
    /// The command line, an option's value, or a question that cannot be asked. Exit status 2.
    Usage,
}

impl Status {
    /// The exit status.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Failed => 1,
            Self::Usage => 2,
        }
    }
}

/// A command that did not succeed: how, and the one sentence that says what to do.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Failure {
    /// How it ended.
    pub status: Status,
    /// What happened and what to do, in one sentence.
    pub sentence: String,
}

impl Failure {
    /// A check or the system failed.
    #[must_use]
    pub fn failed(sentence: impl Into<String>) -> Self {
        Self { status: Status::Failed, sentence: sentence.into() }
    }

    /// The command line or an option's value is wrong.
    #[must_use]
    pub fn usage(sentence: impl Into<String>) -> Self {
        Self { status: Status::Usage, sentence: sentence.into() }
    }
}

/// Installs Observatory on this server, and looks after it.
#[derive(Debug, Parser)]
#[command(name = PROGRAM, version = VERSION)]
struct Cli {
    /// What the program does.
    #[command(subcommand)]
    command: Command,
}

/// The commands of the program.
#[derive(Debug, Subcommand)]
enum Command {
    /// Check this server, ask two things (the hostname, and how to get the https certificate), write the install's files, start Observatory, and print its address and its setup code.
    Install(InstallArgs),
    /// Print a new setup code, which claims the install in the browser. The code it replaces no longer works.
    SetupCode(FolderArg),
    /// Print a one-time reset code, with which the first org admin makes a new passkey in the browser. Using it removes that admin's earlier passkeys and sessions. The code it replaces no longer works.
    ResetAdmin(FolderArg),
    /// Say what runs, and whether the install is claimed.
    Status(FolderArg),
}

/// The folder of an install.
#[derive(Debug, Args)]
struct FolderArg {
    /// The folder of the install's files.
    #[arg(long, value_name = "FOLDER", default_value = DEFAULT_FOLDER)]
    dir: PathBuf,
}

/// How to get the https certificate, as `--certificate` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CertificateArg {
    /// A free public certificate, which the https front gets by itself. The hostname appears in public certificate logs.
    Automatic,
    /// The company's own certificate and key files.
    Own,
}

/// The options of `install`.
#[derive(Debug, Args)]
#[expect(clippy::struct_excessive_bools, reason = "each bool is one flag of the command line, as clap reads it")]
struct InstallArgs {
    /// The folder of the install's files.
    #[command(flatten)]
    folder: FolderArg,

    /// Try Observatory on this machine only, at localhost, without a certificate.
    #[arg(long, conflicts_with_all = ["hostname", "certificate", "certificate_file", "key_file", "accept_public_logs"])]
    local: bool,

    /// With --local: the port of this machine to serve on. Default: 80.
    #[arg(long, value_name = "PORT", requires = "local")]
    port: Option<u16>,

    /// The hostname people open Observatory at, such as observatory.example.com.
    #[arg(long, value_name = "NAME")]
    hostname: Option<String>,

    /// How to get the https certificate.
    #[arg(long, value_name = "HOW", value_enum)]
    certificate: Option<CertificateArg>,

    /// The certificate file, in PEM: the certificate first, then the certificates that issued it. Means --certificate own.
    #[arg(long, value_name = "PATH", requires = "key_file", conflicts_with = "accept_public_logs")]
    certificate_file: Option<PathBuf>,

    /// The certificate's key file, in PEM, without a passphrase. Means --certificate own.
    #[arg(long, value_name = "PATH", requires = "certificate_file")]
    key_file: Option<PathBuf>,

    /// Agree that the hostname appears in public certificate logs, as the automatic certificate needs. Means --certificate automatic.
    #[arg(long)]
    accept_public_logs: bool,

    /// The server's image. Default: observatory-server with this tool's version as its tag.
    #[arg(long, value_name = "IMAGE")]
    server_image: Option<String>,

    /// A file of images to load into Docker first, as deploy/build.sh writes it: the server's, and the pinned Caddy and PostgreSQL images.
    #[arg(long, value_name = "FILE")]
    images: Option<PathBuf>,

    /// Write the files of an earlier install in the folder again, from new answers. Its database passwords are kept.
    #[arg(long)]
    rewrite_files: bool,

    /// Go on with a new install although Docker holds the data of an earlier install of Observatory that this folder did not make.
    #[arg(long)]
    accept_earlier_data: bool,
}

impl InstallArgs {
    /// The request that these options make, or the sentence for options that contradict each
    /// other or have a value that cannot be used.
    fn request(self) -> Result<Request, Failure> {
        let folder = absolute(&self.folder.dir)?;
        let server_image = match self.server_image {
            Some(image) => {
                templates::image(&image).map_err(|sentence| Failure::usage(format!("--server-image: {sentence}")))?
            }
            None => templates::default_server_image(),
        };
        let mode = if self.local {
            let port = self.port.unwrap_or(LOCAL_PORT);
            if port == 0 {
                return Err(Failure::usage("--port: choose a port from 1 to 65535."));
            }
            Mode::Local { port }
        } else {
            let files = self.certificate_file.is_some();
            let route = match (self.certificate, files, self.accept_public_logs) {
                (Some(CertificateArg::Automatic), true, _) => {
                    return Err(Failure::usage(
                        "--certificate-file and --key-file are for --certificate own; leave them out for the automatic certificate.",
                    ));
                }
                (Some(CertificateArg::Own), _, true) => {
                    return Err(Failure::usage(
                        "--accept-public-logs is for --certificate automatic; leave it out for the company's own certificate.",
                    ));
                }
                (Some(CertificateArg::Automatic), false, _) | (None, false, true) => Some(Route::Automatic),
                (Some(CertificateArg::Own), _, false) | (None, true, _) => Some(Route::Own),
                (None, false, false) => None,
            };
            Mode::Server(Given {
                hostname: self.hostname,
                route,
                certificate_file: self.certificate_file.as_deref().map(absolute).transpose()?,
                key_file: self.key_file.as_deref().map(absolute).transpose()?,
                accept_public_logs: self.accept_public_logs,
            })
        };
        let images = self.images.as_deref().map(absolute).transpose()?;
        Ok(Request {
            folder,
            mode,
            server_image,
            rewrite_files: self.rewrite_files,
            images,
            accept_earlier_data: self.accept_earlier_data,
        })
    }
}

/// The path made absolute against the current folder, so that every sentence and file names
/// the same place.
fn absolute(path: &Path) -> Result<PathBuf, Failure> {
    path::absolute(path).map_err(|error| {
        Failure::usage(format!(
            "The path {} cannot be used ({}); give another.",
            Quoted(path),
            on_one_line(&error.to_string())
        ))
    })
}

/// Runs the program on the real machine, with the arguments of the process. `main` calls it.
#[must_use]
pub fn main() -> ExitCode {
    run(std::env::args_os(), &Host, &mut Console)
}

/// Runs the program with these arguments, the program's own name first, and returns its exit
/// status. The module documentation lists the commands and the statuses.
pub fn run<I, T>(arguments: I, system: &dyn System, terminal: &mut dyn Terminal) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match Cli::try_parse_from(arguments) {
        Ok(cli) => cli,
        Err(refusal) => return print_refusal(&refusal),
    };
    let outcome = match cli.command {
        Command::Install(arguments) => {
            arguments.request().and_then(|request| install::install(system, terminal, &request))
        }
        Command::SetupCode(FolderArg { dir }) => {
            absolute(&dir).and_then(|dir| running::setup_code(system, terminal, &dir))
        }
        Command::ResetAdmin(FolderArg { dir }) => {
            absolute(&dir).and_then(|dir| running::reset_admin(system, terminal, &dir))
        }
        Command::Status(FolderArg { dir }) => absolute(&dir).and_then(|dir| running::status(system, terminal, &dir)),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => fail(&failure),
    }
}

/// Prints what clap answers in place of a parsed command line, and returns the exit status.
fn print_refusal(refusal: &clap::Error) -> ExitCode {
    let printed = refusal.print();
    if refusal.use_stderr() {
        ExitCode::from(Status::Usage.code())
    } else if printed.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(Status::Failed.code())
    }
}

/// Writes the one sentence of a failure to standard error and returns the exit status.
fn fail(failure: &Failure) -> ExitCode {
    // When standard error cannot be written there is nobody to tell; the status still says how it went.
    drop(writeln!(io::stderr().lock(), "error: {}", failure.sentence));
    ExitCode::from(failure.status.code())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use clap::error::ErrorKind;
    use clap::{CommandFactory, Parser};

    use super::{Cli, Command, Failure, Status};
    use crate::install::{Given, Mode, Request, Route};

    /// The request of `observatory install <arguments>`, or how it is refused.
    fn install(arguments: &[&str]) -> Result<Request, Result<ErrorKind, Failure>> {
        let cli = Cli::try_parse_from([&["observatory", "install"], arguments].concat())
            .map_err(|refusal| Ok(refusal.kind()))?;
        let Command::Install(arguments) = cli.command else { unreachable!("the test parses install") };
        arguments.request().map_err(Err)
    }

    fn server(request: &Request) -> &Given {
        let Mode::Server(given) = &request.mode else { unreachable!("not a server install: {request:?}") };
        given
    }

    #[test]
    fn install_takes_the_default_folder_and_the_default_image() {
        let request = install(&[]).unwrap();
        assert_eq!(request.folder, PathBuf::from("/etc/observatory"));
        assert_eq!(request.server_image, format!("observatory-server:{}", crate::VERSION));
        assert!(!request.rewrite_files);
        assert_eq!(server(&request), &Given::default());
    }

    #[test]
    fn local_takes_port_80_unless_port_names_another_and_refuses_port_0() {
        assert_eq!(install(&["--local"]).unwrap().mode, Mode::Local { port: 80 });
        assert_eq!(install(&["--local", "--port", "8081"]).unwrap().mode, Mode::Local { port: 8081 });
        assert_eq!(
            install(&["--local", "--port", "0"]).unwrap_err(),
            Err(Failure { status: Status::Usage, sentence: "--port: choose a port from 1 to 65535.".to_owned() })
        );
        assert_eq!(install(&["--port", "8081"]).unwrap_err(), Ok(ErrorKind::MissingRequiredArgument));
    }

    #[test]
    fn local_takes_no_hostname_or_certificate_option() {
        for option in [
            &["--hostname", "observatory.example.com"][..],
            &["--certificate", "automatic"],
            &["--certificate-file", "c.pem", "--key-file", "k.pem"],
            &["--accept-public-logs"],
        ] {
            assert_eq!(
                install(&[&["--local"], option].concat()).unwrap_err(),
                Ok(ErrorKind::ArgumentConflict),
                "{option:?}"
            );
        }
    }

    #[test]
    fn the_files_and_the_agreement_imply_their_route_and_contradictions_are_refused() {
        let own = install(&["--certificate-file", "c.pem", "--key-file", "k.pem"]).unwrap();
        assert_eq!(server(&own).route, Some(Route::Own));
        assert!(server(&own).certificate_file.as_ref().unwrap().is_absolute());
        assert_eq!(server(&install(&["--accept-public-logs"]).unwrap()).route, Some(Route::Automatic));
        assert_eq!(server(&install(&["--certificate", "own"]).unwrap()).route, Some(Route::Own));
        assert_eq!(server(&install(&["--certificate", "automatic"]).unwrap()).route, Some(Route::Automatic));
        assert_eq!(install(&["--certificate-file", "c.pem"]).unwrap_err(), Ok(ErrorKind::MissingRequiredArgument));
        assert_eq!(install(&["--key-file", "k.pem"]).unwrap_err(), Ok(ErrorKind::MissingRequiredArgument));
        assert_eq!(
            install(&["--certificate-file", "c.pem", "--key-file", "k.pem", "--accept-public-logs"]).unwrap_err(),
            Ok(ErrorKind::ArgumentConflict)
        );
        assert_eq!(install(&["--certificate", "maybe"]).unwrap_err(), Ok(ErrorKind::InvalidValue));
        let refused = install(&["--certificate", "automatic", "--certificate-file", "c.pem", "--key-file", "k.pem"]);
        assert!(matches!(refused, Err(Err(Failure { status: Status::Usage, .. }))), "{refused:?}");
        let refused = install(&["--certificate", "own", "--accept-public-logs"]);
        assert!(matches!(refused, Err(Err(Failure { status: Status::Usage, .. }))), "{refused:?}");
    }

    #[test]
    fn a_server_image_of_the_wrong_form_is_refused() {
        assert_eq!(
            install(&["--server-image", "registry.example.com/observatory-server:1"]).unwrap().server_image,
            "registry.example.com/observatory-server:1"
        );
        let refused = install(&["--server-image", "two words"]).unwrap_err().unwrap_err();
        assert_eq!(refused.status, Status::Usage);
        assert!(
            refused.sentence.starts_with("--server-image: \"two words\" is not the name of an image"),
            "{}",
            refused.sentence
        );
    }

    #[test]
    fn a_relative_folder_is_made_absolute() {
        let request = install(&["--dir", "trial"]).unwrap();
        assert_eq!(request.folder, std::env::current_dir().unwrap().join("trial"));
    }

    #[test]
    fn every_command_has_its_help_and_the_version_is_an_answer() {
        let answer = |arguments: &[&str]| {
            let refusal = Cli::try_parse_from([&["observatory"], arguments].concat()).expect_err("answered");
            (refusal.kind(), refusal.use_stderr(), refusal.to_string())
        };
        let (kind, on_stderr, text) = answer(&["--version"]);
        assert_eq!(
            (kind, on_stderr, text),
            (ErrorKind::DisplayVersion, false, format!("observatory {}\n", crate::VERSION))
        );
        let (_, _, help) = answer(&["--help"]);
        for command in ["install", "setup-code", "reset-admin", "status"] {
            assert!(help.contains(command), "{help}");
        }
        assert_eq!(answer(&[]).0, ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand);
    }

    /// Every option that the command line really has, read from clap and not from a list here:
    /// each command, the options of each as its help shows them, and the sentence of each.
    fn options_of_the_command_line() -> Vec<(String, Vec<(String, String)>)> {
        Cli::command()
            .get_subcommands()
            .map(|command| {
                let options = command
                    .get_arguments()
                    .map(|option| {
                        let long = option.get_long().expect("every option has a long name");
                        let value = option.get_action().takes_values().then(|| option.get_value_names()).flatten();
                        let shown = value.map_or_else(
                            || format!("--{long}"),
                            |names| {
                                format!(
                                    "--{long} <{}>",
                                    names.iter().map(ToString::to_string).collect::<Vec<_>>().join("> <")
                                )
                            },
                        );
                        (shown, option.get_help().map(ToString::to_string).unwrap_or_default())
                    })
                    .collect();
                (command.get_name().to_owned(), options)
            })
            .collect()
    }

    #[test]
    fn the_help_of_each_command_shows_every_option_it_has_with_a_sentence() {
        let help =
            |command: &str| Cli::try_parse_from(["observatory", command, "--help"]).expect_err("answered").to_string();
        let commands = options_of_the_command_line();
        for (command, options) in &commands {
            let help = help(command);
            for (shown, sentence) in options {
                assert!(help.contains(shown.as_str()), "{command}: {shown} is not in the help:\n{help}");
                assert!(!sentence.trim().is_empty(), "{command}: {shown} has no sentence of help: {sentence:?}");
                assert!(
                    help.contains(sentence.as_str()),
                    "{command}: the sentence of {shown} is not in the help:\n{help}"
                );
            }
        }
        // The same options, written out: a new option changes this list, and the usage in the
        // module's documentation with it.
        let shown = |command: &str| -> Vec<&str> {
            let (_, options) = commands.iter().find(|(name, _)| name == command).expect("a command");
            options.iter().map(|(shown, _)| shown.as_str()).collect()
        };
        assert_eq!(
            shown("install"),
            [
                "--dir <FOLDER>",
                "--local",
                "--port <PORT>",
                "--hostname <NAME>",
                "--certificate <HOW>",
                "--certificate-file <PATH>",
                "--key-file <PATH>",
                "--accept-public-logs",
                "--server-image <IMAGE>",
                "--images <FILE>",
                "--rewrite-files",
                "--accept-earlier-data",
            ]
        );
        for command in ["setup-code", "reset-admin", "status"] {
            assert_eq!(shown(command), ["--dir <FOLDER>"], "{command}");
        }
        assert_eq!(commands.len(), 4, "a new command needs its line here");
        // The usage in the module's documentation names each of them too.
        let usage = include_str!("cli.rs").split("//! ```").nth(1).expect("the usage in the module's documentation");
        for (command, options) in &commands {
            assert!(usage.contains(&format!("//! observatory {command} ")), "the usage lacks {command}");
            for (shown, _) in options {
                let name = shown.split(' ').next().unwrap_or_default();
                assert!(usage.contains(name), "the usage in the module's documentation lacks {name}");
            }
        }
    }
}
