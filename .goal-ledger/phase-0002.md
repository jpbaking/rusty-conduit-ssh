# phase-0002 — Windows Job Object, compile-checked from macOS

- Status: done
- Owner: planner
- Depends on: phase-0001
- Goal: On Windows, `rusty-conduit-ssh` puts itself in a kill-on-close Job Object at startup, so every child it starts dies with it; the code and its test compile for Windows from macOS.
- Done when: `cargo clippy --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings` passes on macOS and the rest of `## Verify` passes.
- Pattern to follow: `src/lib.rs:492` (`main_entry`, the binary-only startup path) for where the call goes

## Context
- Decision: assign the *current process* to a new Job Object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` once, at the top of `main_entry`, before the runtime starts and before any child is spawned. Children join the job automatically, so there is no spawn-to-assign race and `src/ssh.rs` does not change. The only handle to the job is deliberately leaked; when the process dies by any means, Windows closes it and kills the whole job.
- Nested jobs work on Windows 8 and later. If assignment fails (for example, an outer job forbids it), log a WARN and continue: never refuse to start.
- Do it in `main_entry`, not in `run`, so in-process library tests never put the test runner in a job.
- `ring` cannot be cross-checked for MSVC without the Windows SDK headers, so this phase checks against `x86_64-pc-windows-gnu` with MinGW. `windows-sys` exposes the same Win32 API on both targets.
- `windows-sys 0.61.2` is already in `Cargo.lock` (transitively), so this adds no new package.

## Scope
- In: `Cargo.toml`, `Cargo.lock` (root package dependency list only), `src/parent_death.rs`, `src/lib.rs` (`main_entry`), `tests/parent_death.rs`, `DOX.md`, `docs/USER-GUIDE-ADVANCED.md`
- In (amended): `src/ssh.rs` test module imports only, to clear a Windows unused-import warning that predates this goal
- Out: the rest of `src/ssh.rs`, `.github/workflows/` (the Windows CI test job already runs `cargo test --locked`), macOS and Linux code paths

## Sub-tasks
1. [done] Install the cross toolchain: `brew install mingw-w64` and `rustup target add x86_64-pc-windows-gnu`; confirm the unchanged tree checks — done when: `cargo check --locked --all-targets --target x86_64-pc-windows-gnu` exits 0 before any edit.
2. [done] Add `windows-sys = { version = "0.61", features = ["Win32_Foundation", "Win32_System_JobObjects", "Win32_System_Threading"] }` under `[target.'cfg(windows)'.dependencies]`; refresh the lock with `cargo check --all-targets --target x86_64-pc-windows-gnu` (without `--locked`) — done when: `git diff Cargo.lock` adds only `windows-sys` to the `rusty-conduit-ssh` package entry.
3. [done] Add `#[cfg(windows)] pub fn kill_children_on_exit() -> std::io::Result<()>` to `src/parent_death.rs` (`CreateJobObjectW`, `SetInformationJobObject` with `JobObjectExtendedLimitInformation` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, `AssignProcessToJobObject(GetCurrentProcess())`, handle leaked; close it only on the error path); call it at the top of `main_entry` and log a WARN on error once the logger exists — done when: Windows clippy passes.
4. [done] Add a `#[cfg(windows)]` test to `tests/parent_death.rs`: write a mock `ssh.cmd` that exits 0 for `-G`, otherwise appends a line to a heartbeat file every second (`ping -n 2 127.0.0.1 >nul` loop); start the binary with it; wait for 2 heartbeats; `Child::kill()` the binary; assert the heartbeat file stops growing (no new line for 5 s, checked within 15 s) — done when: Windows clippy with `--all-targets` passes.
5. [done] Update `DOX.md` (Feature Map entry, `windows-sys` in Project Contracts if a dependency rule applies) and the user-guide note — done when: both mention the Windows Job Object.

## Verify
```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo clippy --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings
cargo test --locked
python3 scripts/check-pure-rust-crypto.py
```

## Escalate when
- `cargo check --target x86_64-pc-windows-gnu` fails on the unchanged tree even with MinGW installed → stop, set Status: needs-human — reason: the error; the Windows agent would then write this phase's code.
- The lock refresh changes any package other than adding `windows-sys` to the root entry → stop, set Status: needs-human — reason: the diff.
- `windows-sys 0.61` lacks one of the named items → stop, set Status: needs-human — reason: the missing item.

## Log
- began phase (planner)
- sub-task 1: brew mingw-w64 14.0.0_3 and rustup x86_64-pc-windows-gnu installed; unchanged tree checks for Windows (two pre-existing dead-code warnings)
- sub-task 2: added feature Win32_Security beyond the plan: CreateJobObjectW's SECURITY_ATTRIBUTES parameter is gated on it
- sub-task 3: Logger has no WARN level; a failed job assignment logs at `error` (degraded protection, proxy still starts)
- planner amended Scope: src/ssh.rs test-module import moved into the Unix-only `process` module, to clear a Windows unused-import error that predates this goal and blocked the Windows clippy gate
- sub-task 4: Windows test uses a heartbeat ssh.cmd; not runnable here, phase-0003 runs it
- planner made phase-0003 sub-task 5 concrete (exact PowerShell block) before delegation
- phase done

## Evidence
- `cargo check --locked --all-targets --target x86_64-pc-windows-gnu` on the unchanged tree → Finished (2 dead-code warnings)
- `git diff Cargo.lock` → one line: `"windows-sys 0.61.2"` added to the rusty-conduit-ssh dependencies
- deliberate type error in kill_children_on_exit → Windows clippy reports E0308; file restored (`cmp` ok), so the Windows code is really type-checked
- Full verification on macOS: fmt ok; clippy (host) ok; clippy x86_64-pc-windows-gnu ok; `cargo test --locked` all suites ok (119 lib + integration, parent_death 1 passed); PURE_RUST_CRYPTO_OK
