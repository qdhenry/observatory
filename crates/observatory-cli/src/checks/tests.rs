//! The tests of the checks, on the fake machine.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{
    Container, DockerFault, Ours, Ports, compose, container, docker, docker_fault, engine, folder, ports, project,
    published_tcp_ports, server_account, user, version_numbers,
};
use crate::cli::{Failure, Status};
use crate::fake::{ENGINE, FakeSystem, FakeTerminal};
use crate::system::{Ran, RunError, UserIds, Writable, needs_sudo};

const PROJECT: &str = "observatory-0123456789ab";

fn failed(sentence: &str) -> Failure {
    Failure { status: Status::Failed, sentence: sentence.to_owned() }
}

fn ours() -> Ours<'static> {
    Ours::new(PROJECT, Path::new("/etc/observatory"))
}

#[test]
fn root_passes_and_another_user_fails_unless_no_root_is_needed() {
    let mut terminal = FakeTerminal::silent();
    let root = FakeSystem::new();
    assert_eq!(user(&root, &mut terminal, true), Ok(UserIds::new(0, 0)));
    assert_eq!(terminal.lines(), ["✓ Running as root"]);

    let mut terminal = FakeTerminal::silent();
    let person = FakeSystem::new().running_as(UserIds::new(501, 20));
    assert_eq!(
        user(&person, &mut terminal, true),
        Err(failed(
            "The install must run as root, to use ports 80 and 443 and to keep its passwords from other users; run it again with sudo in front."
        ))
    );
    assert_eq!(user(&person, &mut terminal, false), Ok(UserIds::new(501, 20)));
    assert_eq!(terminal.lines(), Vec::<String>::new());
}

#[test]
fn an_account_with_the_servers_user_id_is_refused_and_names_what_to_do() {
    let mut terminal = FakeTerminal::silent();
    assert_eq!(server_account(&FakeSystem::new(), &mut terminal), Ok(()));
    assert_eq!(terminal.lines(), ["✓ No account on this server has the user id 65532, which the server runs as"]);
    let system = FakeSystem::new().with_account(65532, "nonroot");
    assert_eq!(
        server_account(&system, &mut FakeTerminal::silent()),
        Err(failed(
            "The account \"nonroot\" on this server has the user id 65532, which the server's container runs as, so that account could read the database passwords through the running container; give the account another user id, or remove it, then run the install again."
        ))
    );
    // An account with another id is no fault.
    assert_eq!(server_account(&FakeSystem::new().with_account(1000, "alice"), &mut FakeTerminal::silent()), Ok(()));
}

#[test]
fn docker_that_runs_passes_with_its_version() {
    let mut terminal = FakeTerminal::silent();
    assert_eq!(docker(&FakeSystem::new(), &mut terminal), Ok(()));
    assert_eq!(terminal.lines(), ["✓ Docker 29.7.2 is running"]);
    assert_eq!(terminal.warnings(), Vec::<String>::new());
}

#[test]
fn docker_missing_says_to_install_it() {
    let system = FakeSystem::new().docker_answers("info", Err(RunError::NotFound));
    assert_eq!(
        docker(&system, &mut FakeTerminal::silent()),
        Err(failed(
            "Docker is not installed on this server; install Docker Engine (https://docs.docker.com/engine/install/), then run the install again."
        ))
    );
}

#[test]
fn docker_stopped_says_to_start_it_in_the_words_of_new_and_old_versions() {
    let stopped = "Docker is installed but not running; start it (sudo systemctl start docker on most Linux servers), then run the install again.";
    for words in [
        "failed to connect to the docker API at unix:///var/run/docker.sock; check if the path is correct and if the daemon is running: dial unix /var/run/docker.sock: connect: no such file or directory",
        "Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?",
        "failed to connect to the docker API at unix:///var/run/docker.sock; check if the path is correct and if the daemon is running: dial unix /var/run/docker.sock: connect: connection refused",
    ] {
        let system = FakeSystem::new().docker_answers("info", Ok(Ran::failure(words)));
        assert_eq!(docker(&system, &mut FakeTerminal::silent()), Err(failed(stopped)), "{words}");
    }
}

#[test]
fn docker_that_refuses_this_user_says_to_use_sudo_or_the_group() {
    let words = "permission denied while trying to connect to the docker API at unix:///var/run/docker.sock";
    let system = FakeSystem::new().docker_answers("info", Ok(Ran::failure(words)));
    assert_eq!(
        docker(&system, &mut FakeTerminal::silent()),
        Err(failed(
            "This user may not use Docker; run the install with sudo in front, or add the user to the group docker."
        ))
    );
}

#[test]
fn docker_that_hangs_or_says_something_else_gives_its_words_and_a_way_to_look() {
    let system = FakeSystem::new().docker_answers("info", Err(RunError::TimedOut(Duration::from_secs(30))));
    assert_eq!(
        docker(&system, &mut FakeTerminal::silent()),
        Err(failed(
            "Docker did not answer within 30 seconds; check that `docker info` works, then run the install again."
        ))
    );
    let system = FakeSystem::new().docker_answers("info", Ok(Ran::failure("\nsomething odd\nsecond line")));
    assert_eq!(
        docker(&system, &mut FakeTerminal::silent()),
        Err(failed(
            "Docker did not answer as expected (something odd); check that `docker info` works, then run the install again."
        ))
    );
    assert_eq!(docker_fault(""), DockerFault::Other("it gave no reason".to_owned()));
    // A daemon that answers with no version is no daemon the tool can use.
    let system = FakeSystem::new().docker_answers("info", Ok(Ran::success("\n")));
    assert!(docker(&system, &mut FakeTerminal::silent()).is_err());
}

#[test]
fn docker_before_28_3_3_is_refused_because_other_machines_could_reach_its_published_ports() {
    for version in ["27.5.1", "28.0.4", "28.3.2", "26.1.5+dfsg1"] {
        let info = ENGINE.replacen("29.7.2", version, 1);
        let system = FakeSystem::new().docker_answers("info", Ok(Ran::success(&info)));
        assert_eq!(
            docker(&system, &mut FakeTerminal::silent()),
            Err(failed(&format!(
                "Docker {version} lets other machines on this server's network reach ports that are published to this server only; update Docker Engine to 28.3.3 or newer (https://docs.docker.com/engine/install/), then run the install again."
            ))),
            "{version}"
        );
    }
    for version in ["28.3.3", "28.10.0", "29.0.0-rc.1", "30.0.1"] {
        let info = ENGINE.replacen("29.7.2", version, 1);
        let system = FakeSystem::new().docker_answers("info", Ok(Ran::success(&info)));
        assert_eq!(docker(&system, &mut FakeTerminal::silent()), Ok(()), "{version}");
    }
    assert_eq!(version_numbers("26.1.5+dfsg1"), Some([26, 1, 5]));
    assert_eq!(version_numbers("28"), Some([28, 0, 0]));
    assert_eq!(version_numbers("dev"), None);
}

#[test]
fn rootless_docker_remapped_ids_and_the_snap_package_are_refused_each_with_its_true_reason() {
    let rootless = ENGINE.replacen("name=cgroupns", "name=rootless", 1);
    let system = FakeSystem::new().docker_answers("info", Ok(Ran::success(&rootless)));
    assert_eq!(
        docker(&system, &mut FakeTerminal::silent()),
        Err(failed(
            "Docker on this server runs rootless, so the containers would see the install's password files under other user ids and could not read them; the install does not support rootless Docker yet, so run it with Docker Engine that runs as root."
        ))
    );
    let remapped = ENGINE.replacen("name=cgroupns", "name=userns", 1);
    let system = FakeSystem::new().docker_answers("info", Ok(Ran::success(&remapped)));
    assert_eq!(
        docker(&system, &mut FakeTerminal::silent()),
        Err(failed(
            "Docker on this server remaps user ids (userns-remap), so the containers would see the install's password files under other user ids and could not read them; the install does not support remapped ids yet, so run it with a Docker Engine that does not remap them."
        ))
    );
    let snap = ENGINE.replacen("/var/lib/docker", "/var/snap/docker/common/var-lib-docker", 1);
    let system = FakeSystem::new().docker_answers("info", Ok(Ran::success(&snap)));
    assert_eq!(
        docker(&system, &mut FakeTerminal::silent()),
        Err(failed(
            "Docker on this server is the snap package, which is confined and cannot mount the install's files from most folders; install Docker Engine from Docker's own packages (https://docs.docker.com/engine/install/), then run the install again."
        ))
    );
    // `rootless` inside another option's words is not the option.
    let other = ENGINE.replacen("name=cgroupns", "name=seccomp,profile=rootless-like", 1);
    let system = FakeSystem::new().docker_answers("info", Ok(Ran::success(&other)));
    assert_eq!(docker(&system, &mut FakeTerminal::silent()), Ok(()));
}

#[test]
fn docker_desktop_passes_with_a_warning_that_any_user_in_a_container_can_read_the_passwords() {
    let desktop = ENGINE.replacen("Ubuntu 24.04.3 LTS", "Docker Desktop", 1);
    let system = FakeSystem::new().docker_answers("info", Ok(Ran::success(&desktop)));
    let mut terminal = FakeTerminal::silent();
    assert_eq!(docker(&system, &mut terminal), Ok(()));
    assert_eq!(
        terminal.warnings(),
        [
            "This is Docker Desktop, whose file sharing does not keep the owners of files, so inside a container any user can read the install's passwords; use Docker Engine on a Linux server for an install that holds real data."
        ]
    );
}

#[test]
fn the_output_of_docker_info_is_read_line_by_line() {
    let read = engine(ENGINE).unwrap();
    assert_eq!(read.version, "29.7.2");
    assert_eq!(read.root_dir, "/var/lib/docker");
    assert_eq!(read.security_options, ["name=apparmor", "name=seccomp,profile=builtin", "name=cgroupns"]);
    assert_eq!(engine(""), None);
}

#[test]
fn compose_of_version_2_20_2_or_newer_passes() {
    for version in ["5.5.1\n", "2.29.7\n", "v2.20.2-desktop.1\n"] {
        let mut terminal = FakeTerminal::silent();
        let system = FakeSystem::new().docker_answers("compose", Ok(Ran::success(version)));
        assert_eq!(compose(&system, &mut terminal), Ok(()), "{version}");
        let line = terminal.lines().first().cloned().unwrap_or_default();
        assert!(line.starts_with("✓ Docker Compose "), "{line}");
    }
}

#[test]
fn compose_missing_says_to_install_the_plugin_in_the_words_of_new_and_old_versions() {
    let missing = "Docker's Compose plugin is missing; install it (the package docker-compose-plugin), then run the install again.";
    for words in [
        "docker: unknown command: docker compose\n\nRun 'docker --help' for more information",
        "docker: 'compose' is not a docker command.\nSee 'docker --help'",
    ] {
        let system = FakeSystem::new().docker_answers("compose", Ok(Ran::failure(words)));
        assert_eq!(compose(&system, &mut FakeTerminal::silent()), Err(failed(missing)), "{words}");
    }
}

#[test]
fn compose_before_2_20_2_is_too_old_and_a_version_that_cannot_be_read_says_so() {
    for old in ["1.29.2", "2.20.1", "2.19.9"] {
        let system = FakeSystem::new().docker_answers("compose", Ok(Ran::success(&format!("{old}\n"))));
        assert_eq!(
            compose(&system, &mut FakeTerminal::silent()),
            Err(failed(&format!(
                "Docker Compose {old} is too old; install version 2.20.2 or newer (the package docker-compose-plugin), then run the install again."
            )))
        );
    }
    let system = FakeSystem::new().docker_answers("compose", Ok(Ran::success("dev\n")));
    assert!(compose(&system, &mut FakeTerminal::silent()).unwrap_err().sentence.contains("(dev)"));
}

#[test]
fn a_folder_that_cannot_be_written_names_the_way_out() {
    let path = Path::new("/etc/observatory");
    let cases = [
        (
            Writable::Forbidden,
            "This user may not write to \"/etc/observatory\"; run the install with sudo in front, or choose another folder with --dir.",
        ),
        (
            Writable::ReadOnly,
            "\"/etc/observatory\" is on a file system that cannot be written; choose another folder with --dir.",
        ),
        (
            Writable::NotAFolder,
            "\"/etc/observatory\" is a file, or lies below one, and not a folder; choose a folder with --dir.",
        ),
        (
            Writable::OpenToOthers(PathBuf::from("/srv")),
            "The folder \"/srv\" can be changed by other users, who could then swap the install's files; make it writable by its owner only (chmod go-w \"/srv\"), then run the install again.",
        ),
        (
            Writable::OwnedByAnother(PathBuf::from("/home/alice")),
            "The folder \"/home/alice\" belongs to another user, who could then swap the files that root writes below it; choose a folder that root owns, such as /etc/observatory, with --dir.",
        ),
    ];
    for (writable, sentence) in cases {
        let system = FakeSystem::new().folder_is(writable.clone());
        assert_eq!(folder(&system, &mut FakeTerminal::silent(), path), Err(failed(sentence)), "{writable:?}");
    }
    let mut terminal = FakeTerminal::silent();
    assert_eq!(folder(&FakeSystem::new(), &mut terminal, path), Ok(()));
    assert_eq!(terminal.lines(), ["✓ The folder \"/etc/observatory\" can be written"]);
}

#[test]
fn containers_of_the_project_made_from_another_folder_are_refused() {
    let system = FakeSystem::new().docker_answers("ps --all", Ok(Ran::success("/srv/other-install\n")));
    assert_eq!(
        project(&system, &mut FakeTerminal::silent(), &ours(), true),
        Err(failed(
            "Docker already has containers of this install's project observatory-0123456789ab that were made from the folder \"/srv/other-install\"; run the install there with --dir \"/srv/other-install\", or remove those containers (sudo docker compose --file \"/srv/other-install\"/compose.yaml down), then run the install again."
        ))
    );
    let mine = FakeSystem::new().docker_answers("ps --all", Ok(Ran::success("/etc/observatory\n/etc/observatory\n")));
    let mut terminal = FakeTerminal::silent();
    assert_eq!(project(&mine, &mut terminal, &ours(), true), Ok(()));
    assert_eq!(
        terminal.lines(),
        ["✓ Docker holds nothing of another install under this install's project observatory-0123456789ab"]
    );
}

#[test]
fn a_named_command_needs_sudo_when_root_runs_the_tool_or_owns_the_folder_it_reads() {
    let folder = Path::new("/etc/observatory");
    let root = FakeSystem::new();
    let person = FakeSystem::new().running_as(UserIds::new(501, 20));
    let beside_roots_install = FakeSystem::new().running_as(UserIds::new(501, 20)).root_owns_folder("/etc/observatory");
    // (the machine, the folder the command reads, whether it needs sudo)
    let cases = [
        (&root, None, true),
        (&root, Some(folder), true),
        (&person, None, false),
        (&person, Some(folder), false),
        // A command of Docker alone reads no folder, so root's folder does not count.
        (&beside_roots_install, None, false),
        (&beside_roots_install, Some(folder), true),
        (&beside_roots_install, Some(Path::new("/home/person/trial")), false),
    ];
    for (number, (system, folder, needed)) in cases.into_iter().enumerate() {
        assert_eq!(needs_sudo(system, folder), needed, "case {number}");
    }
}

#[test]
fn root_on_a_machine_without_sudo_is_never_told_to_type_sudo() {
    let folder = Path::new("/etc/observatory");
    // Root needs no sudo, and a command that starts with it would fail there.
    let root = FakeSystem::new().without_sudo();
    assert!(!needs_sudo(&root, None));
    assert!(!needs_sudo(&root, Some(folder)));
    // Another user still needs root's rights for a folder that root owns, whatever the machine has.
    let person =
        FakeSystem::new().without_sudo().running_as(UserIds::new(501, 20)).root_owns_folder("/etc/observatory");
    assert!(needs_sudo(&person, Some(folder)));
    assert!(!needs_sudo(&person, None));

    // The check of the project: the command that removes another folder's containers.
    let other = FakeSystem::new().without_sudo().docker_answers("ps --all", Ok(Ran::success("/srv/other-install\n")));
    let sentence = project(&other, &mut FakeTerminal::silent(), &ours(), true).unwrap_err().sentence;
    assert!(sentence.contains("(docker compose --file \"/srv/other-install\"/compose.yaml down)"), "{sentence}");
    assert!(!sentence.contains("sudo"), "{sentence}");

    // Docker stopped, and a port that another program holds: the hints name a command for root.
    let stopped = FakeSystem::new().without_sudo().docker_answers(
        "info",
        Ok(Ran::failure(
            "Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?",
        )),
    );
    assert_eq!(
        docker(&stopped, &mut FakeTerminal::silent()),
        Err(failed(
            "Docker is installed but not running; start it (systemctl start docker on most Linux servers), then run the install again."
        ))
    );
    let taken = FakeSystem::new().without_sudo().port_taken("[::]:443");
    assert_eq!(
        ports(&taken, &mut FakeTerminal::silent(), Ports::Install, &ours()),
        Err(failed(
            "Port 443 is in use by another program on this server; stop that program (ss -ltnp 'sport = :443' shows which), then run the install again."
        ))
    );
}

#[test]
fn the_command_that_removes_the_other_containers_has_sudo_when_root_runs_or_owns_that_folder() {
    let sentence = |system: FakeSystem| {
        let system = system.docker_answers("ps --all", Ok(Ran::success("/srv/other-install\n")));
        project(&system, &mut FakeTerminal::silent(), &ours(), true).unwrap_err().sentence
    };
    let person = || FakeSystem::new().running_as(UserIds::new(501, 20));
    let with = "(sudo docker compose --file \"/srv/other-install\"/compose.yaml down)";
    let without = "(docker compose --file \"/srv/other-install\"/compose.yaml down)";
    // Root runs the tool: sudo, whoever owns the other folder.
    assert!(sentence(FakeSystem::new()).contains(with));
    // A user who may use Docker, and a folder of their own: no sudo.
    assert!(sentence(person()).contains(without));
    // The same user, and a folder that root owns: its container file is closed to them.
    assert!(sentence(person().root_owns_folder("/srv/other-install")).contains(with));
    // Root owns another folder than the one the command names: no sudo.
    assert!(sentence(person().root_owns_folder("/etc/observatory")).contains(without));
}

#[test]
fn volumes_of_the_project_that_this_folder_did_not_make_are_refused() {
    let system = FakeSystem::new().docker_answers("volume", Ok(Ran::success("observatory-0123456789ab_database\n")));
    let refused = project(&system, &mut FakeTerminal::silent(), &ours(), false).unwrap_err();
    assert!(refused.sentence.starts_with("Docker already holds the volumes of this install's project observatory-0123456789ab (observatory-0123456789ab_database), which this folder did not make"), "{}", refused.sentence);
    // The folder that made them may keep them.
    assert_eq!(project(&system, &mut FakeTerminal::silent(), &ours(), true), Ok(()));
}

#[test]
fn a_docker_that_does_not_list_its_containers_ends_the_check() {
    let system = FakeSystem::new().docker_answers("ps --all", Ok(Ran::failure("boom")));
    assert_eq!(
        project(&system, &mut FakeTerminal::silent(), &ours(), true),
        Err(failed(
            "Docker did not list its containers (boom); check that `docker info` works, then run the install again."
        ))
    );
}

#[test]
fn free_ports_pass_and_say_whether_the_machine_has_ipv6_on_its_own_address() {
    let mut terminal = FakeTerminal::silent();
    assert_eq!(ports(&FakeSystem::new(), &mut terminal, Ports::Install, &ours()), Ok(true));
    assert_eq!(ports(&FakeSystem::new(), &mut terminal, Ports::Local(8081), &ours()), Ok(true));
    let no_ipv6 = FakeSystem::new().address_missing("[::1]:8081");
    assert_eq!(ports(&no_ipv6, &mut terminal, Ports::Local(8081), &ours()), Ok(false));
    assert_eq!(
        terminal.lines(),
        [
            "✓ Ports 80 and 443 are free",
            "✓ Port 8081 of this machine is free on 127.0.0.1 and ::1",
            "✓ Port 8081 of this machine is free on 127.0.0.1 (this machine has no ::1)",
        ]
    );
}

#[test]
fn a_port_taken_by_a_program_names_the_port_and_how_to_find_the_program() {
    let system = FakeSystem::new().port_taken("[::]:443");
    assert_eq!(
        ports(&system, &mut FakeTerminal::silent(), Ports::Install, &ours()),
        Err(failed(
            "Port 443 is in use by another program on this server; stop that program (sudo ss -ltnp 'sport = :443' shows which), then run the install again."
        ))
    );
    let local = "Port 8081 of this machine is in use by another program; stop that program, or choose another port with --port.";
    for address in ["127.0.0.1:8081", "[::1]:8081"] {
        let system = FakeSystem::new().port_taken(address);
        assert_eq!(
            ports(&system, &mut FakeTerminal::silent(), Ports::Local(8081), &ours()),
            Err(failed(local)),
            "{address}"
        );
    }
}

#[test]
fn a_port_that_docker_publishes_without_a_socket_is_found_in_its_own_list() {
    // No socket answers on the port: the userland proxy is off. Docker's list still has it.
    let system =
        FakeSystem::new().docker_answers("ps", Ok(Ran::success("web\tshop\t/srv/shop\t0.0.0.0:443->8443/tcp\n")));
    assert_eq!(
        ports(&system, &mut FakeTerminal::silent(), Ports::Install, &ours()),
        Err(failed(
            "Port 443 is in use by the Docker container \"web\"; stop it (docker stop web), then run the install again."
        ))
    );
}

#[test]
fn a_port_taken_by_another_container_names_the_container() {
    let system = FakeSystem::new()
        .port_taken("0.0.0.0:80")
        .docker_answers("ps", Ok(Ran::success("web-proxy\t\t\t0.0.0.0:80->8080/tcp, [::]:80->8080/tcp\n")));
    assert_eq!(
        ports(&system, &mut FakeTerminal::silent(), Ports::Install, &ours()),
        Err(failed(
            "Port 80 is in use by the Docker container \"web-proxy\"; stop it (docker stop web-proxy), then run the install again."
        ))
    );
}

#[test]
fn only_the_front_of_this_project_made_from_this_folder_counts_as_free() {
    let front = |project: &str, folder: &str| {
        Ok(Ran::success(&format!(
            "{project}-front-1\t{project}\t{folder}\t0.0.0.0:80->80/tcp, [::]:80->80/tcp, 0.0.0.0:443->443/tcp\n"
        )))
    };
    let system = FakeSystem::new().port_taken("0.0.0.0:80").docker_answers("ps", front(PROJECT, "/etc/observatory"));
    let mut terminal = FakeTerminal::silent();
    assert_eq!(ports(&system, &mut terminal, Ports::Install, &ours()), Ok(true));
    assert_eq!(terminal.lines(), ["✓ Ports 80 and 443 are free (this install's own https front holds them now)"]);
    // A trial's front holds one port, over http.
    let trial = Ok(Ran::success(&format!(
        "{PROJECT}-front-1\t{PROJECT}\t/etc/observatory\t127.0.0.1:8081->80/tcp, [::1]:8081->80/tcp\n"
    )));
    let system = FakeSystem::new().port_taken("127.0.0.1:8081").docker_answers("ps", trial);
    let mut terminal = FakeTerminal::silent();
    assert_eq!(ports(&system, &mut terminal, Ports::Local(8081), &ours()), Ok(true));
    assert_eq!(
        terminal.lines(),
        ["✓ Port 8081 of this machine is free on 127.0.0.1 and ::1 (this install's own front holds it now)"]
    );
    // Another install, even one under the old shared name, or one made from another folder.
    for (project, folder) in
        [("observatory", "/etc/observatory"), (PROJECT, "/srv/copy"), ("observatory-ffffffffffff", "/etc/observatory")]
    {
        let system = FakeSystem::new().docker_answers("ps", front(project, folder));
        let refused = ports(&system, &mut FakeTerminal::silent(), Ports::Install, &ours()).unwrap_err();
        assert!(
            refused.sentence.starts_with("Port 80 is in use by the Docker container"),
            "{project} {folder}: {}",
            refused.sentence
        );
    }
}

#[test]
fn the_ports_are_asked_on_every_address_of_both_kinds_and_dockers_list_is_always_read() {
    let system = FakeSystem::new();
    ports(&system, &mut FakeTerminal::silent(), Ports::Install, &ours()).unwrap();
    let expected: Vec<SocketAddr> =
        ["0.0.0.0:80", "[::]:80", "0.0.0.0:443", "[::]:443"].iter().map(|address| address.parse().unwrap()).collect();
    assert_eq!(system.ports_asked(), expected);
    assert_eq!(system.docker_asked(), ["ps"]);
    let system = FakeSystem::new();
    ports(&system, &mut FakeTerminal::silent(), Ports::Local(8081), &ours()).unwrap();
    let expected: Vec<SocketAddr> =
        ["127.0.0.1:8081", "[::1]:8081"].iter().map(|address| address.parse().unwrap()).collect();
    assert_eq!(system.ports_asked(), expected);
}

#[test]
fn the_column_of_ports_gives_the_tcp_ports_of_the_machine() {
    assert_eq!(
        published_tcp_ports(
            "0.0.0.0:80->80/tcp, [::]:80->80/tcp, :::443->443/tcp, 0.0.0.0:8000-8001->8000-8001/tcp, 5432/tcp, 0.0.0.0:53->53/udp"
        ),
        [(80, 80), (80, 80), (443, 443), (8000, 8001)]
    );
    assert_eq!(published_tcp_ports(""), []);
    assert_eq!(
        container("db\t\t\t"),
        Some(Container { name: "db".to_owned(), project: None, working_dir: None, tcp_ports: Vec::new() })
    );
    assert_eq!(container("\t\t\t"), None);
}
