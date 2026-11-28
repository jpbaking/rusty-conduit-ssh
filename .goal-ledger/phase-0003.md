# phase-0003 — Use the engine's SOCKS5 client framing in the tunnel dialer

- Status: done
- Owner: executor
- Depends on: phase-0002
- Goal: Make `Socks5UpstreamDialer` speak SOCKS5 through `rusty_conduit_engine::upstream::socks5::{encode_connect_request, handshake}` and delete this crate's own framing, keeping the tunnel-state handling, timeout error, and every test.
- Done when: every command in `## Verify` exits 0 and all tests in `src/net.rs` pass unchanged.
- Pattern to follow: `src/net.rs:57-78` (`Socks5UpstreamDialer::connect`, which keeps its shape)

## Context
`src/net.rs:116-226` (`encode_connect_request`, `reply_error`, `socks5_connect`, `invalid_data`) duplicates the engine's public `upstream::socks5` code; the engine's `encode_connect_request` is byte-identical, and its `handshake(stream, None, request)` sends the same greeting, rejects a refused method with `PermissionDenied`, maps reply codes to the same error kinds, and consumes the bound address. Only error *text* for malformed replies changes (the engine prefixes `SOCKS5 upstream:`); the tests assert kinds and wire bytes. The tunnel-state checks, `not_connected`, `timed_out`, and `redacted_upstream` are ssh-specific and stay.

## Scope
- In: `src/net.rs`
- Out: every other file

## Sub-tasks
1. [done] Add `use rusty_conduit_engine::upstream::socks5;` to the imports of `src/net.rs`. In `Socks5UpstreamDialer::connect`, replace the two statements from `let request = encode_connect_request(&host, port)?;` through `.map_err(|_| timed_out(&host, port, timeout))??;` with exactly: (block 1 below) — done when: `cargo build --locked` succeeds.
   Block 1:
   ```rust
   let request = socks5::encode_connect_request(&host, port)?;
   let stream = tokio::time::timeout(timeout, async {
       let mut stream = TcpStream::connect(proxy).await?;
       stream.set_nodelay(true)?;
       socks5::handshake(&mut stream, None, &request).await?;
       Ok::<_, io::Error>(stream)
   })
   .await
   .map_err(|_| timed_out(&host, port, timeout))??;
   ```
2. [done] Delete the now-unused functions `encode_connect_request`, `reply_error`, `socks5_connect`, `invalid_data` (and `strip_brackets` plus the `SOCKS_VERSION` / `METHOD_NO_AUTH` / `CMD_CONNECT` / `ATYP_*` constants if nothing else uses them — clippy and the compiler name them). If a test in `mod tests` calls `encode_connect_request` directly, add `use rusty_conduit_engine::upstream::socks5::encode_connect_request;` inside `mod tests` instead of changing the test — done when: `cargo clippy --all-targets --locked -- -D warnings` passes and `grep -c 'fn socks5_connect\|fn reply_error\|fn encode_connect_request' src/net.rs` prints `0`.
3. [done] Run the module's tests — done when: `cargo test --locked --lib net::tests` passes with the same 9 tests as before (`dials_ipv4_literal_with_atyp_1` … `rejects_unencodable_hosts`).

## Verify
```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
test "$(grep -c 'fn socks5_connect\|fn reply_error\|fn encode_connect_request' src/net.rs)" = 0
git diff --exit-code -- src/lib.rs src/ssh.rs src/reverse.rs src/config.rs tests Cargo.toml Cargo.lock
```

## Escalate when
- A `net::tests` test fails (an error kind or wire byte differs) → stop, set Status: needs-human — reason: name the test and paste the assertion; do not edit the test.
- `socks5::handshake` or `socks5::encode_connect_request` has a different signature than Context says → stop, set Status: needs-human — reason: paste `grep -n 'pub fn encode_connect_request\|pub async fn handshake' -A6 ~/.cargo/git/checkouts/rusty-conduit-engine-*/05485a4/src/upstream/socks5.rs`.

## Log
- (append-only, one line per event)

- planner accepted phase-0003 (executed by the fallback, opencode Ornith): connect body matches Block 1; own framing deleted; the executor moved the test-only `ATYP_*` constants and two imports into `mod tests` (reasonable: tests unchanged); Verify re-run (9 net tests, 177 total, clippy clean)

## Evidence
- (append-only: command → observed result)
- Sub-1: edited src/net.rs (added `use rusty_conduit_engine::upstream::socks5;`, replaced connect body with Block 1) → `cargo build --locked` → Finished dev profile (exit 0)
- Sub-2: deleted encode_connect_request/reply_error/socks5_connect/invalid_data/strip_brackets + SOCKS_VERSION/METHOD_NO_AUTH/CMD_CONNECT constants; moved ATYP_* + test-only imports (Ipv6Addr, AsyncReadExt, AsyncWriteExt) into mod tests → `cargo clippy --all-targets --locked -- -D warnings` → Finished dev profile (exit 0); `grep -c 'fn socks5_connect\|fn reply_error\|fn encode_connect_request' src/net.rs` → 0
- Sub-3: `cargo test --locked --lib net::tests` → running 9 tests ... test result: ok. 9 passed; 0 failed
- Verify: `cargo fmt --check` → FMT_OK; `cargo clippy --all-targets --locked -- -D warnings` → Finished; `cargo test --locked` → 117 lib tests passed (all suites ok); grep → 0; `git diff --exit-code -- src/lib.rs src/ssh.rs src/reverse.rs src/config.rs tests Cargo.toml Cargo.lock` → DIFF_CLEAN (no changes to protected files)
