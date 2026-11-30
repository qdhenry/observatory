//! `healthcheck` and `status`: two questions to the running server, asked at the address of its
//! own settings.
//!
//! The server's container has no shell and no other program, so its health check runs the
//! server's own program: `observatory-server healthcheck --config <file>`. The host tool asks
//! whether the install is claimed in the same way, inside the running container
//! (`docker compose exec server observatory-server status --config <file>`): the server
//! publishes no port, and checks the `Host` of every request of the API.
//!
//! Each command reads the settings file, connects to `listen` on the machine itself (the
//! machine's own address when `listen` names every address), and sends one `GET` with the
//! `Host` of `public_address`. It reads no password file, and writes no log line.
//!
//! | Command | Asks | Prints, when it can tell | Exit status |
//! |---|---|---|---|
//! | `healthcheck` | `GET /readyz` | `ready` | 0 when the server is ready, 1 when it is not or does not answer, 2 when the settings file cannot be used |
//! | `status` | `GET /api/v1/status` | `claimed` or `not claimed` | 0 when the server answered, 1 when it did not, 2 when the settings file cannot be used |
//!
//! A failure is one sentence on standard error, as for every command. The connection waits at
//! most [`CONNECT_LIMIT`], and the whole answer at most [`ANSWER_LIMIT`], which is more than the 5
//! seconds that `/readyz` waits for the database. The container file's health check allows 10.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::Args;

use super::{FAILURE, Quoted, USAGE, fail};
use crate::api::Status;
use crate::on_one_line;
use crate::settings::{ServerSettings, Settings};

/// How long a probe waits for the connection.
pub(super) const CONNECT_LIMIT: Duration = Duration::from_secs(2);

/// How long a probe waits for the whole answer, from the end of its request to the answer's last
/// byte. `/readyz` waits up to 5 seconds for the database before it answers.
pub(super) const ANSWER_LIMIT: Duration = Duration::from_secs(8);

/// The most bytes of an answer that a probe reads. The server's answers here are some 300 bytes.
const LARGEST_ANSWER: u64 = 64 * 1024;

/// The options of `healthcheck` and `status`.
#[derive(Debug, Args)]
pub(super) struct ProbeArgs {
    /// The settings file of the server that runs: its `listen` and its `public_address`.
    #[arg(long, value_name = "PATH")]
    config: PathBuf,
}

/// An answer of the server: its status and its body.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Answer {
    status: u16,
    body: Vec<u8>,
}

impl Answer {
    /// The code of the server's error body, or `none` when the body holds none.
    fn code(&self) -> String {
        serde_json::from_slice::<serde_json::Value>(&self.body)
            .ok()
            .and_then(|body| body.get("error")?.get("code")?.as_str().map(on_one_line))
            .unwrap_or_else(|| "no error code".to_owned())
    }
}

/// `healthcheck`: whether the server is ready.
pub(super) fn healthcheck(arguments: &ProbeArgs) -> ExitCode {
    let settings = match Settings::from_file(&arguments.config) {
        Ok(settings) => settings,
        Err(error) => return fail(USAGE, &error.to_string()),
    };
    match ask(&settings.server, "/readyz", &arguments.config) {
        Ok(answer) if answer.status == 200 => print_line("ready"),
        Ok(answer) => fail(
            FAILURE,
            &format!(
                "The server is not ready: /readyz answered {} ({}); its log line \"the server is not ready\" says why.",
                answer.status,
                answer.code()
            ),
        ),
        Err(sentence) => fail(FAILURE, &sentence),
    }
}

/// `status`: whether the install is claimed.
pub(super) fn status(arguments: &ProbeArgs) -> ExitCode {
    let settings = match Settings::from_file(&arguments.config) {
        Ok(settings) => settings,
        Err(error) => return fail(USAGE, &error.to_string()),
    };
    match ask(&settings.server, "/api/v1/status", &arguments.config) {
        Ok(answer) if answer.status == 200 => serde_json::from_slice::<Status>(&answer.body).map_or_else(
            |_| {
                fail(
                    FAILURE,
                    "The server's answer to /api/v1/status is not the status of an install; check that the program in the container is this server's.",
                )
            },
            |status| print_line(if status.claimed { "claimed" } else { "not claimed" }),
        ),
        Ok(answer) if answer.code() == "not_ready" => fail(
            FAILURE,
            "The server is not ready, so it cannot say whether the install is claimed; its log line \"the server is not ready\" says why.",
        ),
        Ok(answer) => fail(
            FAILURE,
            &format!(
                "The server answered /api/v1/status with {} ({}); check public_address in [server] of the settings file {}.",
                answer.status,
                answer.code(),
                Quoted(&arguments.config)
            ),
        ),
        Err(sentence) => fail(FAILURE, &sentence),
    }
}

/// Writes one line on standard output, and ends with status 0, or with 1 when it cannot be written.
fn print_line(line: &str) -> ExitCode {
    match writeln!(io::stdout().lock(), "{line}") {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(FAILURE),
    }
}

/// Where a probe on the machine itself reaches a server that listens on `listen`: the same
/// address, or the machine's own address of that family when `listen` names every address.
/// `None` for port 0, which the system chose when the server started.
fn own_address(listen: SocketAddr) -> Option<SocketAddr> {
    if listen.port() == 0 {
        return None;
    }
    Some(match listen {
        SocketAddr::V4(address) if address.ip().is_unspecified() => {
            SocketAddr::from((Ipv4Addr::LOCALHOST, listen.port()))
        }
        SocketAddr::V6(address) if address.ip().is_unspecified() => {
            SocketAddr::from((Ipv6Addr::LOCALHOST, listen.port()))
        }
        other => other,
    })
}

/// Sends `GET path` to the server of `server`, and reads its answer within [`ANSWER_LIMIT`].
/// `settings` is the settings file, for the sentences.
fn ask(server: &ServerSettings, path: &str, settings: &Path) -> Result<Answer, String> {
    ask_within(server, path, settings, ANSWER_LIMIT)
}

/// [`ask`], with `limit` for the whole answer: from the request sent to the last byte read. A
/// server that sends a byte now and then cannot hold the probe longer.
fn ask_within(server: &ServerSettings, path: &str, settings: &Path, limit: Duration) -> Result<Answer, String> {
    let Some(target) = own_address(server.listen) else {
        return Err(format!(
            "The settings file {} lets the system choose the port (listen ends in :0), so a probe cannot know it; set the port in listen.",
            Quoted(settings)
        ));
    };
    let unreachable = |error: &io::Error| {
        format!(
            "The server does not answer at {target} ({}); check that it runs, and that listen in the settings file {} is its address.",
            on_one_line(&error.to_string()),
            Quoted(settings)
        )
    };
    let mut stream = TcpStream::connect_timeout(&target, CONNECT_LIMIT).map_err(|error| unreachable(&error))?;
    stream.set_write_timeout(Some(CONNECT_LIMIT)).map_err(|error| unreachable(&error))?;
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {}\r\nAccept: application/json\r\nConnection: close\r\n\r\n",
        server.public_address.authority()
    );
    stream.write_all(request.as_bytes()).map_err(|error| unreachable(&error))?;
    let too_slow = || {
        format!(
            "The server at {target} did not finish its answer within {} seconds; check that it runs, and that listen in the settings file {} is its address.",
            limit.as_secs_f32(),
            Quoted(settings)
        )
    };
    let deadline = Instant::now().checked_add(limit).ok_or_else(too_slow)?;
    let mut bytes = Vec::new();
    let mut chunk = vec![0_u8; 4096];
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(too_slow());
        }
        stream.set_read_timeout(Some(left)).map_err(|error| unreachable(&error))?;
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                bytes.extend_from_slice(chunk.get(..read).unwrap_or_default());
                if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > LARGEST_ANSWER {
                    break;
                }
            }
            Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                return Err(too_slow());
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(unreachable(&error)),
        }
    }
    parse(&bytes).ok_or_else(|| {
        format!(
            "The program at {target} gave an answer that is not the server's; check that listen in the settings file {} is the server's address.",
            Quoted(settings)
        )
    })
}

/// The status and the body of an HTTP/1.1 answer that ends with the connection, or `None` when
/// the bytes are not one. The server sends its JSON with a `content-length`, so an answer in
/// chunks is not read.
fn parse(bytes: &[u8]) -> Option<Answer> {
    let end = bytes.windows(4).position(|window| window == b"\r\n\r\n")?;
    let head = std::str::from_utf8(bytes.get(..end)?).ok()?;
    let mut lines = head.split("\r\n");
    let mut status_line = lines.next()?.splitn(3, ' ');
    if !status_line.next()?.starts_with("HTTP/1.") {
        return None;
    }
    let status = status_line.next()?;
    if status.len() != 3 {
        return None;
    }
    let status = status.parse::<u16>().ok()?;
    let mut length = None;
    for line in lines {
        let (name, value) = line.split_once(':')?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return None;
        }
        if name.eq_ignore_ascii_case("content-length") {
            length = Some(value.parse::<usize>().ok()?);
        }
    }
    let body = bytes.get(end.saturating_add(4)..)?;
    let body = match length {
        Some(length) => body.get(..length)?,
        None => body,
    };
    Some(Answer { status, body: body.to_vec() })
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener};
    use std::path::Path;
    use std::thread;

    use std::time::{Duration, Instant};

    use super::{Answer, ask, ask_within, own_address, parse};
    use crate::settings::{PublicAddress, Settings};

    #[test]
    fn a_probe_asks_the_machines_own_address_when_the_server_listens_on_every_address() {
        let address = |text: &str| text.parse::<SocketAddr>().unwrap();
        assert_eq!(own_address(address("0.0.0.0:8080")), Some(address("127.0.0.1:8080")));
        assert_eq!(own_address(address("[::]:8080")), Some(address("[::1]:8080")));
        assert_eq!(own_address(address("10.0.0.5:9000")), Some(address("10.0.0.5:9000")));
        assert_eq!(own_address(address("0.0.0.0:0")), None);
    }

    #[test]
    fn an_answer_is_read_by_its_length_and_anything_else_is_refused() {
        let answer = parse(b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 18\r\n\r\n{\"status\":\"ready\"}trailing");
        assert_eq!(answer, Some(Answer { status: 200, body: b"{\"status\":\"ready\"}".to_vec() }));
        let without_length = parse(b"HTTP/1.1 503 Service Unavailable\r\n\r\n{}").unwrap();
        assert_eq!((without_length.status, without_length.body.as_slice()), (503, &b"{}"[..]));
        for bytes in [
            &b""[..],
            b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n",
            b"SSH-2.0-OpenSSH_9.6\r\n\r\n",
            b"HTTP/1.1 20 OK\r\n\r\n",
            b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n",
            b"HTTP/1.1 200 OK\r\ncontent-length: 99\r\n\r\n{}",
            b"HTTP/1.1 200 OK\r\nno colon\r\n\r\n",
        ] {
            assert_eq!(parse(bytes), None, "{:?}", String::from_utf8_lossy(bytes));
        }
    }

    #[test]
    fn the_code_of_an_error_body_is_read_and_a_body_without_one_says_so() {
        let error = Answer { status: 503, body: br#"{"error":{"code":"not_ready","request_id":"x"}}"#.to_vec() };
        assert_eq!(error.code(), "not_ready");
        assert_eq!(Answer { status: 502, body: b"<html>".to_vec() }.code(), "no error code");
    }

    /// A server of one answer on a port of this machine: it keeps the request it was sent.
    fn one_answer(answer: &'static [u8]) -> (SocketAddr, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let served = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0_u8; 1024];
            let read = stream.read(&mut request).unwrap();
            stream.write_all(answer).unwrap();
            String::from_utf8_lossy(request.get(..read).unwrap()).into_owned()
        });
        (address, served)
    }

    #[test]
    fn a_probe_sends_one_get_with_the_host_of_the_public_address() {
        let (address, served) = one_answer(b"HTTP/1.1 200 OK\r\ncontent-length: 17\r\n\r\n{\"claimed\":false}");
        let mut settings = Settings::local(address.port());
        settings.server.public_address = PublicAddress::parse("https://observatory.example.com").unwrap();
        let answer = ask(&settings.server, "/api/v1/status", Path::new("/etc/observatory/settings.toml")).unwrap();
        assert_eq!(answer, Answer { status: 200, body: b"{\"claimed\":false}".to_vec() });
        assert_eq!(
            served.join().unwrap(),
            "GET /api/v1/status HTTP/1.1\r\nHost: observatory.example.com\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
        );
    }

    #[test]
    fn a_server_that_sends_a_byte_now_and_then_cannot_hold_the_probe_past_its_limit() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let trickle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            // One byte every 100 milliseconds, until the probe hangs up.
            for byte in b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nx-slow: ".iter().cycle() {
                if stream.write_all(&[*byte]).is_err() {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        });
        let started = Instant::now();
        let sentence = ask_within(
            &Settings::local(address.port()).server,
            "/readyz",
            Path::new("/s.toml"),
            Duration::from_millis(700),
        )
        .unwrap_err();
        assert!(started.elapsed() < Duration::from_secs(3), "{:?}", started.elapsed());
        assert!(sentence.contains("did not finish its answer within 0.7 seconds"), "{sentence}");
        trickle.join().unwrap();
    }

    #[test]
    fn a_server_that_does_not_answer_is_one_sentence_that_names_the_address_and_the_setting() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let sentence =
            ask(&Settings::local(port).server, "/readyz", Path::new("/etc/observatory/settings.toml")).unwrap_err();
        assert!(sentence.starts_with(&format!("The server does not answer at 127.0.0.1:{port} (")), "{sentence}");
        assert!(sentence.ends_with("check that it runs, and that listen in the settings file \"/etc/observatory/settings.toml\" is its address."), "{sentence}");
        let chosen = ask(&Settings::local(0).server, "/readyz", Path::new("/s.toml")).unwrap_err();
        assert!(chosen.contains("listen ends in :0"), "{chosen}");
    }
}
