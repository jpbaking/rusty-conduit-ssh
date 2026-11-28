# phase-0004 — Use the engine's shared [mitm] and [logging] file sections

- Status: done
- Owner: planner
- Depends on: phase-0003
- Goal: Replace `FileMitmConfig`, `FileLoggingConfig`, and their merge in `src/config.rs` with the engine's `cli_support::file` types and `merge_mitm` / `merge_logging`, keeping every precedence rule, error message, and error order.
- Done when: every command in `## Verify` exits 0; existing config tests pass unchanged; new tests cover the deprecated `mitm.cert_cache_max` key (accepted, lower precedence, startup notice) and `Debug` redaction of the file passphrase.
- Pattern to follow: rusty-conduit's phase-0003 of this goal (`../rusty-conduit/src/config.rs` `FileConfig::merge`, `Config::file_notices`, `Config::notices`)

## Context
M-01 / M-18, same as rusty-conduit: the engine's sections differ only by (1) `Debug` redaction of `ca_passphrase`, (2) the deprecated `mitm.cert_cache_max` key accepted below `cert_cache_max_entries` with `DEPRECATED_CERT_CACHE_MAX_NOTICE`. The notice reaches users through `Config::notices()` via a `file_notices` field set at merge time. `FileValueError` maps onto `ConfigError::InvalidFileValue`; keep the order in which file errors are reported. The `[ssh]` and `[reverse]` tables, keepalive, and `allow` / `block` stay in this crate.

## Scope
- In: `src/config.rs`, `docs/USER-GUIDE-ADVANCED.md` (the `--mitm-cert-cache-max-entries` row only)
- Out: `src/lib.rs`, `src/net.rs`, `src/ssh.rs`, `src/reverse.rs`, `tests/`, `Cargo.toml`, `Cargo.lock`, `.github/`

## Sub-tasks
1. [done] Use the engine's `FileMitmConfig` / `FileLoggingConfig` in `FileConfig`; delete the local structs — done when: `cargo test --locked` passes.
2. [done] Rebuild the MITM and logging parts of the merge on `merge_mitm` / `merge_logging`, keeping the former error order — done when: every existing config test passes unchanged.
3. [done] `file_notices` plumbing and tests (deprecated key accepted with notice; `_entries` and the CLI win; passphrase redacted in `Debug`) — done when: the new tests pass.
4. [done] User guide row for `--mitm-cert-cache-max-entries` mentions the older key — done when: `grep -c 'mitm.cert_cache_max` is still read' docs/USER-GUIDE-ADVANCED.md` prints `1`.

## Verify
```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
python3 scripts/check-pure-rust-crypto.py
git diff --exit-code -- src/lib.rs src/net.rs src/ssh.rs src/reverse.rs tests Cargo.toml Cargo.lock .github
```

## Escalate when
- An existing config test's expected message or precedence would have to change → stop; that is a behavior change beyond M-18 and needs the user.

## Log
- (append-only, one line per event)
- planner begins phase-0004 (planner-owned); note: ssh reports file errors in the order `mitm.cert_ttl`, `logging.level`, `logging.format`, then the `[ssh]` durations and keepalive, so `merge_mitm` and `merge_logging` run back to back here (unlike rusty-conduit)
- sub-task 1: local `FileMitmConfig` / `FileLoggingConfig` deleted; `config::{FileMitmConfig, FileLoggingConfig}` re-export the engine's types
- sub-task 2: merge calls `merge_mitm` then `merge_logging` at the top (former order: `mitm.cert_ttl`, `logging.level`, `logging.format`, then `[ssh]` durations and keepalive); `FileValueError` → `ConfigError::InvalidFileValue`; the old host-list / insecure / TTL / cache logic replaced by the engine's identical rules
- sub-task 3: `Config::file_notices` (Debug, Default) appended by `Config::notices()`; tests `deprecated_cert_cache_max_key_is_accepted_with_a_notice`, `file_config_debug_hides_the_ca_passphrase`
- sub-task 4: user guide row for `--mitm-cert-cache-max-entries` mentions the older key
- phase-0004 verified and closed

## Evidence
- (append-only: command → observed result)
- every pre-existing test passed unchanged after sub-task 2 (177 passed)
- `cargo test --locked --lib -- deprecated_cert_cache_max file_config_debug` → 2 passed; `grep -c 'mitm.cert_cache_max\` is still read' docs/USER-GUIDE-ADVANCED.md` → 1
- fmt clean; clippy exit 0; `cargo test --locked` → 179 passed; PURE_RUST_CRYPTO_OK; out-of-scope diff → exit 0
