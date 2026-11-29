# phase-0001 — macOS watchdog and kill-the-parent test

- Status: todo
- Owner: planner
- Depends on: none
- Goal: On macOS, a forked watchdog kills `ssh` when `rusty-conduit-ssh` dies; a Unix integration test proves it on macOS and Linux.
- Done when: `cargo test --locked --test parent_death` passes on macOS and in the Linux container, and the rest of `## Verify` passes.
- Pattern to follow: `src/ssh.rs:604-634` (the Linux `guard_parent_death` / `set_parent_death_signal` pre-exec hook)

## Context
- macOS has no parent-death signal, so a user-space watchdog is needed. Decision: no new binary and no re-exec. Inside the existing `pre_exec` hook, the child forks once more. The grandchild becomes the watchdog, and the child goes on to exec `ssh`. So `ssh` stays the direct child of `rusty-conduit-ssh`, and `terminate`, `kill_on_drop`, and exit statuses are unchanged.
- The watchdog runs between fork and exec of a multithreaded process, so it may only make async-signal-safe calls and must never allocate or return. Its first act must be closing every fd >= 3: std's exec-error pipe is among them, and the parent's `spawn()` blocks until every copy of that pipe's write end is closed. Then: `setsid()`, `/dev/null` on fds 0–2, a `kqueue` with `EVFILT_PROC`/`NOTE_EXIT` on the original parent PID and on `getppid()` (the soon-to-be `ssh`). If the parent exits, or its registration fails with `ESRCH`, send `SIGTERM` to `ssh`, wait up to 3 s (`TERMINATE_GRACE`) for its exit, then `SIGKILL`, then `_exit(0)`. If `ssh` exits first, `_exit(0)`.
- Known limit: the watchdog is a forked copy and keeps the name `rusty-conduit-ssh`, so `pkill -9 rusty-conduit-ssh` kills both and orphans `ssh`. Document this; it is out of scope.
- Linux behavior stays exactly as it is (`PR_SET_PDEATHSIG`); its code only moves to the new module.

## Scope
- In: `src/parent_death.rs` (new), `src/ssh.rs` (remove the moved Linux code, call the new module), `src/lib.rs` (module declaration), `tests/parent_death.rs` (new), `DOX.md` (Feature Map), `docs/USER-GUIDE-ADVANCED.md` (one note where `ssh` reconnect and stop behavior is described)
- Out: `tests/common/mod.rs` beyond reusing it, the engine repository, `Cargo.toml` (libc is already a Unix dependency), Windows code (phase-0002)

## Sub-tasks
1. [todo] Create `src/parent_death.rs` with `pub(crate) fn guard(command: &mut tokio::process::Command)`; move the Linux hook from `src/ssh.rs` there unchanged; make `run_attempt` call `parent_death::guard` — done when: `grep -n "PR_SET_PDEATHSIG" src/ssh.rs` prints nothing and `cargo test --locked --lib` passes.
2. [todo] Add the macOS watchdog described in Context under `#[cfg(target_os = "macos")]`, with a check that `getppid()` equals the expected parent before forking (as the Linux hook does) — done when: `cargo clippy --all-targets --locked -- -D warnings` passes on macOS.
3. [todo] Add `tests/parent_death.rs` (`#![cfg(unix)]`): start `env!("CARGO_BIN_EXE_rusty-conduit-ssh")` with a `common::MockSsh` as `--ssh-bin`, a free `--http-port`, `--socks-port 0`, and a target; wait for the mock's first PID; `SIGKILL` the binary; assert the mock PID is dead within 10 s — done when: `cargo test --locked --test parent_death` passes 5 runs in a row on macOS.
4. [todo] Show the test fails without the watchdog: temporarily make the macOS `guard` a no-op, run the test, restore — done when: the no-op run fails, the restored run passes, and `git diff --stat src/parent_death.rs` matches the restored state.
5. [todo] Run the new test on Linux in Docker (command in `## Verify`) — done when: it exits 0.
6. [todo] Update the `SSH tunnel supervisor` entry in `DOX.md` (Linux `PR_SET_PDEATHSIG`, macOS forked watchdog, Start file `src/parent_death.rs`) and add the note and `pkill` limitation to `docs/USER-GUIDE-ADVANCED.md` — done when: both files mention `parent_death.rs` or the watchdog, and the DOX closeout is done.

## Verify
```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
python3 scripts/check-pure-rust-crypto.py
for i in 1 2 3 4 5; do cargo test --locked --test parent_death || exit 1; done
docker run --rm -v "$(cd .. && pwd)":/ws -w /ws/rusty-conduit-ssh -e CARGO_TARGET_DIR=/tmp/target rust:1-bookworm sh -c 'cargo test --locked --test parent_death'
```

## Escalate when
- The test cannot be made reliable (any failure in 5 runs) → stop, set Status: needs-human — reason: the flaky output and the timing involved.
- `spawn()` latency grows noticeably because the fd-closing loop is long at the raised `RLIMIT_NOFILE` → stop, set Status: needs-human — reason: the measured spawn time and limit.
- The Linux container run fails on code this phase did not change → stop, set Status: needs-human — reason: the failing output.

## Log
- (append-only, one line per event)

## Evidence
- (append-only: command → observed result)
