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

/// The mock `ssh.cmd` appends a line to `beats` about once a second until it is killed, so
/// a heartbeat file that stops growing proves the child is gone.
#[cfg(windows)]
#[tokio::test]
async fn ssh_child_is_killed_with_the_parent_job() {
    use common::{closed_port, read_lines, temp_dir, WAIT};
    use std::time::Duration;
    use tokio::time::Instant;

    let dir = temp_dir("mock-ssh-cmd");
    let beats = dir.join("beats");
    let script = format!(
        "@echo off\r\n\
         if \"%~1\"==\"-G\" exit /b 0\r\n\
         :loop\r\n\
         echo beat>>\"{}\"\r\n\
         ping -n 2 127.0.0.1 >nul\r\n\
         goto loop\r\n",
        beats.display()
    );
    let ssh = dir.join("ssh.cmd");
    std::fs::write(&ssh, script).unwrap();

    let mut parent = start_parent(&ssh, closed_port().await);
    let deadline = Instant::now() + WAIT;
    while read_lines(&beats).len() < 2 {
        assert!(Instant::now() < deadline, "mock ssh never started");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    parent.kill().unwrap();
    parent.wait().unwrap();

    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let before = read_lines(&beats).len();
        tokio::time::sleep(Duration::from_secs(5)).await;
        if read_lines(&beats).len() == before {
            break;
        }
        assert!(Instant::now() < deadline, "ssh outlived its killed parent");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
