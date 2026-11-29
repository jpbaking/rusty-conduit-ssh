//! Kills the real `rusty-conduit-ssh` binary hard and checks that its `ssh` child does not
//! outlive it (`src/parent_death.rs`).

mod common;

use std::process::{Child, Command, Stdio};

/// Starts the binary with `ssh` as its tunnel program and output discarded.
fn start_parent(ssh: &std::path::Path, http_port: u16) -> Child {
    Command::new(env!("CARGO_BIN_EXE_rusty-conduit-ssh"))
        .arg("--ssh-bin")
        .arg(ssh)
        .args(["--http-port", &http_port.to_string(), "--socks-port", "0"])
        .arg("user@tunnel.test")
        .env_remove("RUSTY_CONDUIT_SSH_TARGET")
        .env_remove("RUSTY_CONDUIT_SSH_CONFIG")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

#[cfg(unix)]
#[tokio::test]
async fn ssh_child_is_stopped_when_the_parent_is_killed() {
    use common::{closed_port, is_alive, MockSsh, WAIT};
    use std::time::Duration;
    use tokio::time::Instant;

    let mock = MockSsh::new();
    let mut parent = start_parent(&mock.bin(), closed_port().await);
    let ssh = mock.wait_for_pids(1).await[0].clone();

    parent.kill().unwrap();
    parent.wait().unwrap();

    let deadline = Instant::now() + WAIT;
    while is_alive(&ssh) {
        assert!(Instant::now() < deadline, "ssh outlived its killed parent");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(mock.lines("terms").len(), 1, "ssh was not sent SIGTERM");
}
