# phase-0001 — Hold dials while the tunnel reconnects (F-09 code and tests)

- Status: done
- Owner: executor
- Depends on: none
- Goal: `Socks5UpstreamDialer::connect` waits for `TunnelState::Ready` within the dial's connect timeout while the supervisor reconnects, and fails at once once the supervisor has stopped, with unit and integration tests, exactly as the planner pre-verified it.
- Done when: `git diff --exit-code f076f344b26eee21451c3f69394ea0a762476753 -- src tests` exits 0 and `cargo test --locked` passes.
- Pattern to follow: none (the patch is the whole change)

## Context
- Roadmap follow-up F-09: before this change, a request made during a short `ssh` reconnect failed at once. The supervisor (`src/ssh.rs`) drops its `watch::Sender<TunnelState>` only when supervision ends (`--no-reconnect` after a drop, or shutdown), so the dialer waits on the receiver while the sender is alive and fails fast when it is gone. The wait and the SOCKS handshake share one deadline.
- The planner implemented and tested this in a scratch worktree and saved it as `/tmp/f12-patches/ssh-f09-code.patch` (`src/net.rs` and `tests/ssh_tunnel_proxy.rs`). Apply it; do not edit Rust code by hand.
- The integration tests cap the connect timeout with a test-only `CappedTimeout` dialer so a down tunnel fails in 500 ms instead of the engine's fixed 10 s.
- `f076f344b26eee21451c3f69394ea0a762476753` is the planner's scratch commit; it is in this repository's object database (the scratch worktree shares it), so `git diff <that sha>` works here.
- Project root: `/Users/j.baking/Workspace/rusty-conduit-series/rusty-conduit-ssh`. Your shell may start in the parent folder `rusty-conduit-series`, which has its own completed ledger that you must ignore. Start EVERY shell command with `cd /Users/j.baking/Workspace/rusty-conduit-series/rusty-conduit-ssh && `.
- Never amend a commit. Append new lines at the END of each `## Log`.

## Scope
- In: `src/net.rs`, `tests/ssh_tunnel_proxy.rs`
- Out: `docs/`, `DOX.md` (phase-0002), `.github/` (phase-0003), `src/ssh.rs`, `src/lib.rs`, `tests/common/`, `Cargo.toml`, `Cargo.lock`, and every other file

## Sub-tasks
1. [done] Run `git apply /tmp/f12-patches/ssh-f09-code.patch` — done when: it exits 0 and `git status --porcelain` lists exactly ` M src/net.rs` and ` M tests/ssh_tunnel_proxy.rs` (plus `.goal-ledger/` files).
2. [done] Run `git diff --exit-code f076f344b26eee21451c3f69394ea0a762476753 -- src tests` — done when: it exits 0 with no output.
3. [done] Run `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings` — done when: both exit 0.
4. [done] Run `cargo test --locked --lib net::` — done when: it exits 0 and reports `12 passed`.
5. [done] Run `cargo test --locked --test ssh_tunnel_proxy` — done when: it exits 0 and reports `8 passed`, including `request_during_reconnect_is_held_until_the_tunnel_returns ... ok`.
6. [done] Run `cargo test --locked && python3 scripts/check-pure-rust-crypto.py` — done when: both exit 0 and the last line is `PURE_RUST_CRYPTO_OK`.

## Verify
```sh
git diff --exit-code f076f344b26eee21451c3f69394ea0a762476753 -- src tests
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
python3 scripts/check-pure-rust-crypto.py
```

## Escalate when
- `git apply` fails or reports a conflict → stop, set Status: needs-human — reason: the exact `git apply` output. Do not edit the files by hand.
- Any cargo command fails → stop, set Status: needs-human — reason: the command and the last 40 lines of its output. Do not change Rust code.
- A test passes on one run and fails on another → stop, set Status: needs-human — reason: the test name and both outputs.

## Log
- (append-only, one line per event)
- 2026-11-30: began phase-0001 (Status: ongoing); applying /tmp/f12-patches/ssh-f09-code.patch to src/net.rs and tests/ssh_tunnel_proxy.rs
- 2026-11-30: completed phase-0001 (Status: done); all 6 sub-tasks done; `cargo test --locked` passes, `PURE_RUST_CRYPTO_OK`; diff vs scratch commit f076f344 is empty

## Evidence
- (append-only: command → observed result)
- `git apply /tmp/f12-patches/ssh-f09-code.patch` → exit 0; `git status --porcelain` lists ` M src/net.rs` and ` M tests/ssh_tunnel_proxy.rs`
- `git diff --exit-code f076f344b26eee21451c3f69394ea0a762476753 -- src tests` → exit 0, no output
- `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings` → both exit 0
- `cargo test --locked --lib net::` → exit 0, `12 passed`
- `cargo test --locked --test ssh_tunnel_proxy` → exit 0, `8 passed`, including `request_during_reconnect_is_held_until_the_tunnel_returns ... ok`
- `cargo test --locked && python3 scripts/check-pure-rust-crypto.py` → both exit 0, last line `PURE_RUST_CRYPTO_OK`
