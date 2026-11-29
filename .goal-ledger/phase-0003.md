# phase-0003 — Run and fix on Windows

- Status: todo
- Owner: executor
- Depends on: phase-0002
- Goal: Prove on a real Windows host that the full test suite passes and that killing `rusty-conduit-ssh` kills its `ssh` child.
- Done when: every command in `## Verify` exits 0 on Windows, and `## Evidence` holds their output tails.
- Pattern to follow: none

## Context
- Phases 1 and 2 were written and compile-checked on macOS. This is the first time the Windows code runs. Your job is to run it and record results, not to redesign it.
- The Windows code is `kill_children_on_exit` in `src/parent_death.rs` (called at the top of `main_entry` in `src/lib.rs`). The Windows test is the `#[cfg(windows)]` part of `tests/parent_death.rs`.
- Use PowerShell or Git Bash, never WSL (WSL is Linux and does not run the Windows code). Run every command from the repository root.
- Do not push. When you stop, the user carries your commits back to the macOS planner.

## Scope
- In: `src/parent_death.rs` and `tests/parent_death.rs`, only for a fix-up that repairs a failing `## Verify` command
- Out: everything else, including `src/ssh.rs`, `src/lib.rs`, `Cargo.toml`, `Cargo.lock`, `.github/`, docs, and every other phase file

## Sub-tasks
1. [todo] Check the toolchain: `rustc --version` and `cargo --version` print versions, and `git log -1 --format=%s` shows the phase-0003 delegation commit — done when: all three print and the subject contains `phase-0003`.
2. [todo] Run `cargo clippy --all-targets --locked -- -D warnings` — done when: it exits 0.
3. [todo] Run `cargo test --locked` — done when: it exits 0.
4. [todo] Run `cargo test --locked --test parent_death` five times in a row — done when: all five exit 0.
5. [todo] Manual check: start the binary as in the test, find its `ssh` child in Task Manager (or `Get-CimInstance Win32_Process -Filter "ParentProcessId=<pid>"`), end the parent with `Stop-Process -Force`, and confirm the child is gone within 10 s — done when: the observation is recorded in `## Evidence`.

## Verify
```sh
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked --test parent_death
```

## Escalate when
- A failure is outside `src/parent_death.rs` and `tests/parent_death.rs` → stop, set Status: needs-human — reason: the failing command and its last 40 lines of output.
- The parent-death test fails and the cause is not a plain bug in the test itself (for example, the child survives) → stop, set Status: needs-human — reason: the output and what you observed in Task Manager.
- Rust refuses to run the `.cmd` mock (batch-file argument escaping error) → stop, set Status: needs-human — reason: the exact error.

## Log
- (append-only, one line per event)

## Evidence
- (append-only: command → observed result)
