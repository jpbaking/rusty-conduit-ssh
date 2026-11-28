# phase-0002 — Use the engine's fdlimit, preflight, shutdown_signal, app_version!, and test fixtures

- Status: done
- Owner: executor
- Depends on: phase-0001
- Goal: Delete rusty-conduit-ssh's copies of code the engine now provides, keeping the crate's public names as re-exports so callers and tests are unchanged.
- Done when: every command in `## Verify` exits 0.
- Pattern to follow: `../rusty-conduit/src/lib.rs` (its two `pub use rusty_conduit_engine::cli_support::...` lines) and `../rusty-conduit/src/test_support.rs` (the two-line re-export) — rusty-conduit made exactly this change

## Context
The engine's `cli_support::{fdlimit, preflight, shutdown_signal}` are byte-identical to this crate's copies (only `use` paths differ). The engine's `test_support` is rusty-conduit's copy: same helper names, but `TestCa.cert_der` is `Vec<u8>` here it was `CertificateDer<'static>` (no code outside `src/test_support.rs` reads that field) and the ssh-only `direct_dialer()` is not in the engine, so it stays in `src/test_support.rs`. `app_version!` must expand in this crate, so `config::app_version()` keeps its signature and calls it. `rlimit` was used only by `src/fdlimit.rs`; keep `libc` (used by `src/main.rs` and `src/ssh.rs`).

## Scope
- In: `src/lib.rs`, `src/config.rs` (the `app_version` body only), `src/fdlimit.rs` (delete), `src/preflight.rs` (delete), `src/test_support.rs`, `Cargo.toml` (remove the `rlimit` line only), `Cargo.lock`, `DOX.md` (the Open-file limit, `validate` subcommand, and Test harnesses Feature Map lines only)
- Out: `tests/`, `src/main.rs`, `src/net.rs`, `src/ssh.rs`, `src/reverse.rs`, every other part of `src/config.rs`, `.github/`, `docs/`

## Sub-tasks
1. [done] `git rm src/fdlimit.rs src/preflight.rs`; in `src/lib.rs` delete the lines `pub mod fdlimit;` and `pub mod preflight;` and add `pub use rusty_conduit_engine::cli_support::{fdlimit, preflight};` below the `pub mod` block — done when: `cargo build --locked` succeeds and `test ! -e src/fdlimit.rs && test ! -e src/preflight.rs` exits 0.
2. [done] In `src/lib.rs`, delete `pub async fn shutdown_signal` with its three doc-comment lines (currently lines 407-409, starting `/// Resolve when the process receives ...`) through the function's closing `}`, and add `pub use rusty_conduit_engine::cli_support::shutdown_signal;` next to the line from sub-task 1. Remove any `use` that becomes unused (clippy names it) — done when: `grep -c 'fn shutdown_signal' src/lib.rs` prints `0` and `cargo clippy --all-targets --locked -- -D warnings` passes.
3. [done] In `src/config.rs`, replace the body of `pub fn app_version() -> &'static str` with `rusty_conduit_engine::app_version!()`, keeping the doc comment and signature — done when: `cargo test --locked app_version_is_release_tag_or_dev` passes.
4. [done] Replace `src/test_support.rs` with exactly: the line `//! Unit-test fixtures: the engine's \`test-support\` helpers plus the ssh-only direct dialer.`, a blank line, `use std::sync::Arc;`, a blank line, `use crate::net::{DirectDialer, UpstreamDialer};`, a blank line, `pub(crate) use rusty_conduit_engine::test_support::*;`, a blank line, then the `direct_dialer` function copied unchanged from the current file (its doc comment `/// Dialer for isolated tests: connects directly, without a tunnel.` and body `Arc::new(DirectDialer::new())`) — done when: `cargo test --locked --lib` passes.
5. [done] In `Cargo.toml`, delete the line `rlimit = "0.12"` (keep `libc = "0.2"`), then run `cargo build` once without `--locked` — done when: `cargo build --locked` succeeds and `grep -c '^rlimit' Cargo.toml` prints `0`.
6. [done] In `DOX.md` Feature Map: in **Open-file limit** replace ``Start: `src/fdlimit.rs`.`` with ``Start: `src/lib.rs` (`fd_budget`, via the engine's `cli_support::fdlimit`).`` and remove any `Cargo.toml` (`rlimit`) mention on that line; in **`validate` subcommand** replace every `` `src/preflight.rs` `` with ``the engine's `cli_support::preflight` ``; in **Test harnesses** replace `` `src/test_support.rs` `` with `` `src/test_support.rs` (the engine's `test-support` fixtures plus `direct_dialer`) `` — done when: `grep -c 'src/fdlimit.rs\|src/preflight.rs' DOX.md` prints `0`.

## Verify
```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
python3 scripts/check-pure-rust-crypto.py
test ! -e src/fdlimit.rs && test ! -e src/preflight.rs
test "$(grep -c 'fn shutdown_signal' src/lib.rs)" = 0
grep -q 'pub(crate) use rusty_conduit_engine::test_support::\*;' src/test_support.rs
git diff --exit-code -- tests src/main.rs src/net.rs src/ssh.rs src/reverse.rs .github docs
```

## Escalate when
- A unit test fails after switching `test_support` (a fixture differs from ssh's old copy, for example the `cert_der` type) → stop, set Status: needs-human — reason: name the test and paste the failure.
- Something outside the deleted code calls a name the engine does not export → stop, set Status: needs-human — reason: name it and its call site.
- Removing `rlimit` breaks the build → stop, set Status: needs-human — reason: paste the error.

## Log
- (append-only, one line per event)
- sub-task 1: removed `src/fdlimit.rs` and `src/preflight.rs`, replaced `pub mod fdlimit;`/`pub mod preflight;` in `src/lib.rs` with `pub use rusty_conduit_engine::cli_support::{fdlimit, preflight};`
- sub-task 2: deleted `shutdown_signal` from `src/lib.rs` and re-exported `rusty_conduit_engine::cli_support::shutdown_signal`
- sub-task 3: replaced `app_version()` body in `src/config.rs` with `rusty_conduit_engine::app_version!()`
- sub-task 4: replaced `src/test_support.rs` with the engine `test_support::*` re-export plus `direct_dialer()`
- sub-task 5: removed `rlimit = "0.12"` from `Cargo.toml` and refreshed `Cargo.lock`
- sub-task 6: updated `DOX.md` Feature Map entries for Open-file limit, `validate` subcommand, and Test harnesses
- verify: all `## Verify` commands passed

- planner accepted phase-0002: diff matches the sub-tasks; Verify re-run (177 passed — the 8 fewer are the 4 + 4 unit tests of the deleted fdlimit.rs / preflight.rs, now in the engine; clippy clean; PURE_RUST_CRYPTO_OK)

## Evidence
- (append-only: command → observed result)
- `git rm src/fdlimit.rs src/preflight.rs && cargo build --locked && test ! -e src/fdlimit.rs && test ! -e src/preflight.rs` → exit 0, compiled cleanly in 0.76s
- `grep -c 'fn shutdown_signal' src/lib.rs || true; cargo clippy --all-targets --locked -- -D warnings` → `0`, clippy passed in 0.43s
- `cargo test --locked app_version_is_release_tag_or_dev` → exit 0, 1 passed; 0 failed
- `cargo test --locked --lib` → exit 0, 117 passed; 0 failed
- `cargo build && cargo build --locked && (grep -c '^rlimit' Cargo.toml || true)` → exit 0, built cleanly and printed `0`
- `grep -c 'src/fdlimit.rs\|src/preflight.rs' DOX.md || true` → `0`
- `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && python3 scripts/check-pure-rust-crypto.py && test ! -e src/fdlimit.rs && test ! -e src/preflight.rs && test "$(grep -c 'fn shutdown_signal' src/lib.rs)" = 0 && grep -q 'pub(crate) use rusty_conduit_engine::test_support::\*;' src/test_support.rs && git diff --exit-code -- tests src/main.rs src/net.rs src/ssh.rs src/reverse.rs .github docs` → exit 0 (177 tests passed, `PURE_RUST_CRYPTO_OK`)
