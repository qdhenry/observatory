//! The stored examples of the install's files, read by the real tools.
//!
//! - Each container file in `tests/golden/<case>/compose.yaml` passes `docker compose config`,
//!   with the profile `admin` off and on. The file comes on standard input, so nothing of it is
//!   mounted, and Compose needs none of the files it names.
//! - Each Caddyfile in `tests/golden/<case>/Caddyfile` is formatted as `caddy fmt` writes it, and
//!   passes `caddy validate`, in a throwaway container of the pinned image of the https front,
//!   with no network. For the company's own certificate, the container gets a certificate and a
//!   key that this test makes, as arguments, at the paths the Caddyfile names.
//! - The stored Caddyfile of the local trial runs in the real Caddy, with no network, and answers
//!   each name as the server needs: `localhost` reaches the server, the machine's addresses send
//!   the browser to `localhost`, and any other name is cut off.
//!
//! The tests need Docker running and its Compose plugin, as the gate does. The first run
//! downloads the image of the front. Each container is removed when it ends (`--rm`), and none
//! publishes a port.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use observatory_cli::templates::FRONT_IMAGE;
use rcgen::{CertificateParams, KeyPair, PKCS_ECDSA_P256_SHA256};

/// The routes whose stored examples are read.
const CASES: [&str; 3] = ["automatic", "own", "local"];

fn golden(case: &str, name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(case).join(name)
}

/// Runs `docker` with `arguments`, `input` on its standard input.
fn docker(arguments: &[&str], input: &str) -> Output {
    let mut child = Command::new("docker")
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("these tests need the docker program, as the gate does");
    child.stdin.take().expect("its input").write_all(input.as_bytes()).expect("the input is written");
    child.wait_with_output().expect("docker ends")
}

fn words(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

#[test]
fn every_stored_container_file_passes_docker_compose_config() {
    let folder = std::env::temp_dir();
    let folder = folder.to_str().expect("a path of text");
    for case in CASES {
        let text = std::fs::read_to_string(golden(case, "compose.yaml")).unwrap();
        for profile in [&[][..], &["--profile", "admin"]] {
            let arguments =
                [&["compose", "--project-directory", folder, "--file", "-"], profile, &["config", "--quiet"]].concat();
            let output = docker(&arguments, &text);
            assert!(
                output.status.success(),
                "{case} {profile:?}: docker compose config refused the file (this test needs Docker's Compose plugin): {}",
                words(&output)
            );
        }
    }
}

#[test]
fn every_stored_caddyfile_is_formatted_as_caddy_writes_it_and_passes_caddy_validate() {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
    let certificate =
        CertificateParams::new(vec!["observatory.example.com".to_owned()]).unwrap().self_signed(&key).unwrap();
    let (certificate, key) = (certificate.pem(), key.serialize_pem());
    // The Caddyfile comes on standard input, the certificate and the key as the arguments $1 and
    // $2, at the paths that the Caddyfile of the company's own certificate names. The formatted
    // text goes to standard output; what `caddy validate` says goes to standard error.
    let script = "cat > /etc/caddy/Caddyfile \
        && mkdir -p /run/secrets \
        && printf '%s' \"$1\" > /etc/caddy/certificate.pem \
        && printf '%s' \"$2\" > /run/secrets/tls_key \
        && caddy fmt /etc/caddy/Caddyfile > /tmp/formatted \
        && caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile 1>&2 \
        && cat /tmp/formatted";
    for case in CASES {
        let text = std::fs::read_to_string(golden(case, "Caddyfile")).unwrap();
        let output = docker(
            &[
                "run",
                "--rm",
                "-i",
                "--network",
                "none",
                "--entrypoint",
                "sh",
                FRONT_IMAGE,
                "-c",
                script,
                "sh",
                &certificate,
                &key,
            ],
            &text,
        );
        assert!(output.status.success(), "{case}: caddy refused the Caddyfile: {}", words(&output));
        assert!(String::from_utf8_lossy(&output.stderr).contains("Valid configuration"), "{case}: {}", words(&output));
        assert_eq!(String::from_utf8_lossy(&output.stdout), text, "{case}: caddy fmt writes the Caddyfile otherwise");
    }
}

/// The server answers only at the host of its `public_address`, `http://localhost` in a trial on
/// port 80, so the front must send nothing else to it. A stand-in for the server answers 200 at
/// `server:8080`; nothing in the Caddyfile itself answers 200.
#[test]
fn the_stored_local_front_lets_only_localhost_reach_the_server_and_sends_the_machines_addresses_there() {
    // The Caddyfile comes on standard input. Each line of standard output is a name, the status
    // of the answer, where it sends the browser, and curl's exit status: 52 when the front cuts
    // the connection off without an answer.
    let script = r#"cat > /tmp/Caddyfile
caddy respond --listen 127.0.0.1:8080 --body "the server" > /dev/null 2>&1 &
caddy run --config /tmp/Caddyfile --adapter caddyfile > /dev/null 2>&1 &
tries=0
until curl -s -o /dev/null --max-time 1 http://127.0.0.1:8080/ && curl -s -o /dev/null --max-time 1 http://127.0.0.1/; do
  tries=$((tries + 1)); [ "$tries" -lt 100 ] || exit 9; sleep 0.1
done
for host in localhost 127.0.0.1 '[::1]' rebound.example; do
  answer=$(curl -s -o /dev/null --max-time 5 -w '%{http_code}|%{redirect_url}' -H "Host: $host" 'http://127.0.0.1/claim?step=1')
  echo "$host|$answer|$?"
done"#;
    let text = std::fs::read_to_string(golden("local", "Caddyfile")).unwrap();
    let output = docker(
        &[
            "run",
            "--rm",
            "-i",
            "--network",
            "none",
            "--add-host",
            "server:127.0.0.1",
            "--entrypoint",
            "sh",
            FRONT_IMAGE,
            "-c",
            script,
        ],
        &text,
    );
    assert!(output.status.success(), "caddy did not start, or did not answer: {}", words(&output));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "localhost|200||0\n\
         127.0.0.1|302|http://localhost/claim?step=1|0\n\
         [::1]|302|http://localhost/claim?step=1|0\n\
         rebound.example|000||52\n",
        "{}",
        words(&output)
    );
}
