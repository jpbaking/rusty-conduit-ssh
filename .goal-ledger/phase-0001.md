# phase-0001 — Adopt engine v0.8.0

- Status: done
- Owner: executor
- Depends on: none
- Goal: build on rusty-conduit-engine `v0.8.0` by applying the already-verified port, pinning the tag, refreshing `Cargo.lock`, and updating the docs that name the engine tag.
- Done when: every sub-task check passes and `## Verify` exits 0.
- Pattern to follow: `/tmp/rce-v080-consumer-patches/rusty-conduit-ssh.patch` (the exact port; apply it, do not rewrite it).

## Context
The engine planner ported this repository in a scratch worktree against the `v0.8.0` engine and saved the diff as `/tmp/rce-v080-consumer-patches/rusty-conduit-ssh.patch`; with it this repository's gate passed (engine goal 20261129-engine-v0-8-0, phase-0006). `v0.8.0` is tagged and pushed on GitHub, so `cargo update` can fetch it. Do not change any code beyond the patch: if something does not compile or a test fails, escalate.

## Scope
- In: the files the patch touches, `Cargo.toml` (the engine `tag` values only), `Cargo.lock`, `DOX.md`
- Out: every other file; never edit tests to make them pass; never run `cargo fmt` in rusty-conduit-gui

## Sub-tasks
1. [done] Apply the port: `git apply /tmp/rce-v080-consumer-patches/rusty-conduit-ssh.patch`. — done when: the command exits 0 and `git status --short` lists the patch's files as modified.
2. [done] In `Cargo.toml`, change every `tag = "v0.7.0"` on a `rusty-conduit-engine` line to `tag = "v0.8.0"` (2 lines). — done when: `grep -c 'tag = "v0.8.0"' Cargo.toml` prints 2 and `grep -c 'v0.7.0' Cargo.toml` prints 0.
3. [done] Refresh the lock: `cargo update -p rusty-conduit-engine`. — done when: `grep -A2 'name = "rusty-conduit-engine"' Cargo.lock | grep -q 'version = "0.8.0"'` exits 0 and `git diff Cargo.lock` changes only the `rusty-conduit-engine` package entry (escalate if any other package changes).
4. [done] In `DOX.md`, replace the exact text «(tag `v0.7.0`)» with «(tag `v0.8.0`)» (the old text occurs exactly once; copy the new text between the «» marks exactly). — done when: `grep -cF 'v0.8.0' DOX.md` prints at least 1 and the old text no longer occurs.
5. [done] In `DOX.md`, replace the exact text «second engine server on an ephemeral loopback port, published on the SSH target, egressing directly with its own filter, MITM state, and connection cap. Start: `src/reverse.rs`. Files: `src/ssh.rs` (`ReverseForward`)» with «the engine's `rusty_conduit_engine::reverse::ReverseProxy` (a second engine server on an ephemeral loopback port, published on the SSH target, egressing directly with its own filter, MITM state, and connection cap); `src/reverse.rs` maps `Config` onto `ReverseProxyOptions` and builds the engines for it. Start: `src/reverse.rs`. Files: `src/ssh.rs` (`ReverseForward`, re-exported from the engine)» (the old text occurs exactly once; copy the new text between the «» marks exactly). — done when: `grep -cF 'ReverseProxyOptions' DOX.md` prints at least 1 and the old text no longer occurs.
6. [done] Run every command in `## Verify`. — done when: all exit 0.

## Verify
```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
python3 scripts/check-pure-rust-crypto.py
! git grep -n 'tag = "v0.7.0"' -- ':!.goal-ledger'
test "$(grep -c 'tag = "v0.8.0"' Cargo.toml)" -eq 2
```

## Escalate when
- `git apply` fails, or the build or a test fails after applying the patch → stop, set Status: needs-human — reason: the command and its full error output.
- `cargo update -p rusty-conduit-engine` changes packages other than the engine → stop, set Status: needs-human — reason: the `git diff Cargo.lock` summary.
- A doc text to replace is not found exactly once → stop, set Status: needs-human — reason: the file and text.

## Log
- sub-task 1 done: applied /tmp/rce-v080-consumer-patches/rusty-conduit-ssh.patch (git apply exit 0); git status --short lists src/config.rs, src/lib.rs, src/reverse.rs, src/ssh.rs as modified
- sub-task 2 done: Cargo.toml both rusty-conduit-engine tags v0.7.0 -> v0.8.0 (lines 20, 40); grep -c 'tag = "v0.8.0"' = 2, grep -c 'v0.7.0' = 0
- sub-task 3 done: cargo update -p rusty-conduit-engine removed v0.7.0 (#e7a3ad18) / added v0.8.0 (#702643df); git diff Cargo.lock changes only the engine package entry
- sub-task 4 done: DOX.md line 220 (tag `v0.7.0`) -> (tag `v0.8.0`); grep -cF 'v0.8.0' = 1, old v0.7.0 = 0
- sub-task 5 done: DOX.md line 255 reverse-proxy doc replaced with ReverseProxy/ReverseProxyOptions text; grep -cF 'ReverseProxyOptions' = 1, old text = 0
- sub-task 6 done: all ## Verify commands exit 0 (fmt --check, clippy --all-targets --locked -- -D warnings, cargo test --locked = 179 passed 0 failed, crypto PURE_RUST_CRYPTO_OK, ! git grep v0.7.0 excluding .goal-ledger = no matches, Cargo.toml v0.8.0 count = 2)
- planner review 2026-11-29: accepted; diff aaa5f09..8f27334 = the saved patch exactly (git apply -R --check) + pins + engine-only lock + the two DOX edits; Verify re-run by planner: clippy clean, 179 tests passed, crypto OK, pins OK

## Evidence
- `git apply /tmp/rce-v080-consumer-patches/rusty-conduit-ssh.patch` → exit 0; `git status --short` → M src/config.rs, M src/lib.rs, M src/reverse.rs, M src/ssh.rs
- `grep -c 'tag = "v0.8.0"' Cargo.toml` → 2 ; `grep -c 'v0.7.0' Cargo.toml` → 0 (exit 1 = no matches)
- `cargo update -p rusty-conduit-engine` → Removing v0.7.0 / Adding v0.8.0, exit 0; `git diff Cargo.lock` → only `[[package]] name = "rusty-conduit-engine"` entry changed (version + source tag)
- `grep -cF 'v0.8.0' DOX.md` → 1 ; `grep -cF 'v0.7.0' DOX.md` → 0
- `grep -cF 'ReverseProxyOptions' DOX.md` → 1 ; old reverse-proxy text → 0
- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets --locked -- -D warnings` → exit 0 (no warnings)
- `cargo test --locked` → exit 0; 119 lib + 3 cli_contract + 4 filter_proxy + 7 http_proxy + 7 mitm_proxy + 4 mux_port + 2 preflight_startup + 11 reverse_proxy + 7 socks_proxy + 7 ssh_tunnel_proxy + 8 validate_cmd = 179 passed, 0 failed
- `python3 scripts/check-pure-rust-crypto.py` → PURE_RUST_CRYPTO_OK, exit 0
- `git grep -n 'tag = "v0.7.0"' -- ':!.goal-ledger'` → no matches (exit 1 → negated success)
- `test "$(grep -c 'tag = "v0.8.0"' Cargo.toml)" -eq 2` → V080_EQ2_OK
