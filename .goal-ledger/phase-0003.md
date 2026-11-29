# phase-0003 — Run and fix on Windows

- Status: done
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
1. [done] Check the toolchain: `rustc --version` and `cargo --version` print versions, and `git log -1 --format=%s` shows the phase-0003 delegation commit — done when: all three print and the subject contains `phase-0003`.
2. [done] Run `cargo clippy --all-targets --locked -- -D warnings` — done when: it exits 0.
3. [done] Run `cargo test --locked` — done when: it exits 0.
4. [done] Run `cargo test --locked --test parent_death` five times in a row — done when: all five exit 0.
5. [done] Manual check in PowerShell, after sub-task 3 built `target\debug\rusty-conduit-ssh.exe`: run the block below and paste its whole output into `## Evidence` — done when: the first listing shows a `cmd.exe` child and the final listing prints nothing.
   ```powershell
   $d = New-Item -ItemType Directory -Force "$env:TEMP\rcs-manual"
   @'
   @echo off
   if "%~1"=="-G" exit /b 0
   :loop
   ping -n 2 127.0.0.1 >nul
   goto loop
   '@ | Set-Content -Encoding ascii "$d\ssh.cmd"
   $p = Start-Process -PassThru -WindowStyle Hidden target\debug\rusty-conduit-ssh.exe -ArgumentList "--ssh-bin","$d\ssh.cmd","--http-port","18080","--socks-port","0","user@tunnel.test"
   Start-Sleep 3
   Get-CimInstance Win32_Process -Filter "ParentProcessId=$($p.Id)" | Select-Object ProcessId,Name
   Stop-Process -Id $p.Id -Force
   Start-Sleep 5
   Get-CimInstance Win32_Process -Filter "Name='cmd.exe'" | Where-Object CommandLine -like "*rcs-manual*" | Select-Object ProcessId,CommandLine
   ```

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
- began phase (executor, Windows host, PowerShell + Git Bash, no WSL)
- goal-ledger-execute skill was not installed on the Windows host; the user approved recording results by hand from this phase file
- sub-task 1: Rust was missing at first; the user installed it (rustup, MSVC host toolchain)
- sub-tasks 2–5: every check passed on the first run; no fix-up needed, so `src/parent_death.rs` and `tests/parent_death.rs` are unchanged
- phase done

## Evidence
- `rustc --version` → `rustc 1.100.1 (20ddd0171 2026-11-25)`; `cargo --version` → `cargo 1.100.1 (3acc79c0c 2026-11-05)`; `git log -1 --format=%s` → `goal-ledger(delegate): phase-0003 — Run and fix on Windows`
- `cargo clippy --all-targets --locked -- -D warnings` → exit 0; tail: `Checking rusty-conduit-ssh v2.4.0 (...)` / `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 1m 29s`
- `cargo test --locked` → exit 0; 146 passed, 0 failed (lib 109; cli_contract 3; http_proxy 7; mitm_proxy 7; mux_port 4; parent_death 1 in 6.23s; socks_proxy 7; validate_cmd 8; the Unix-only suites ran 0 tests)
- `cargo test --locked --test parent_death` ×5 → all exit 0, each `test result: ok. 1 passed; 0 failed` (6.23–6.25s)
- Manual PowerShell block (run as written) → whole output:
  ```
  ProcessId Name
  --------- ----
      16072 conhost.exe
      14060 cmd.exe
  ```
  The first listing shows the `cmd.exe` mock `ssh` as a child of `rusty-conduit-ssh.exe`; after `Stop-Process -Force` and 5 s, the final listing printed nothing (no `rcs-manual` `cmd.exe` left)
- Also passed on Windows: `cargo fmt --check` → exit 0; `python3 scripts/check-pure-rust-crypto.py` → `PURE_RUST_CRYPTO_OK`
