# phase-0005 — Load the MITM CA once per run (P-11)

- Status: done
- Owner: planner
- Depends on: phase-0004
- Goal: Build one `MitmState` at startup and share it between the pre-`ssh` check, the reverse proxy, and the forward engines, instead of loading the CA (and building the OS-root client config) up to three times.
- Done when: every command in `## Verify` exits 0; `MitmState::from_options` is called once on the startup path (`grep` shows the reverse proxy and `serve` take a prebuilt state); the `validate` subcommand still runs its offline MITM check; a bad CA still fails before `ssh` starts.
- Pattern to follow: `src/lib.rs` `run` (around lines 180-235), `preflight_before_ssh` (around line 446), `serve` (around line 265); `src/reverse.rs` `ReverseProxy::start` (around line 77)

## Context
P-11: `preflight_before_ssh` (via `preflight::check_mitm`), `ReverseProxy::start`, and `serve` each call `MitmState::from_options(&cfg.mitm_options())`, so a CA (and its passphrase-protected key) is read and parsed up to three times, and reverse and forward each keep their own leaf-certificate cache. Decision: `run` builds the state once (before `ssh` starts, so a bad CA still fails first), passes `Option<&MitmState>` / a clone to the reverse proxy and to `serve`, and both share one leaf-certificate cache (one cache of `mitm_cert_cache_max_entries` instead of two — the CA and every option are identical, so sharing only saves memory and re-signing). `preflight_checks` (the `validate` subcommand) keeps its own offline check.

## Scope
- In: `src/lib.rs`, `src/reverse.rs`, `DOX.md` (the MITM / reverse lines, to note the shared state), `docs/PERFORMANCE-AND-SIZING.md` (the MITM cache row only — added by the planner: it stated that each direction keeps its own cache)
- Out: `src/config.rs`, `src/net.rs`, `src/ssh.rs`, `tests/` (except new assertions if a test needs to observe a single load), `Cargo.toml`, `Cargo.lock`

## Sub-tasks
1. [done] Build the state once in `run` and thread it through `preflight_before_ssh`'s callers, `ReverseProxy::start`, and `serve` — done when: `grep -c 'MitmState::from_options' src/lib.rs src/reverse.rs` totals 1 on the startup path (tests excluded).
2. [done] Keep `validate` and the bad-CA-before-ssh behavior — done when: `cargo test --locked --test validate_cmd` and the integration tests covering a bad CA pass.
3. [done] DOX note and divergence-style note in the ledger (shared leaf-certificate cache) — done when: `DOX.md` mentions that reverse and forward share one MITM state.

## Verify
```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
python3 scripts/check-pure-rust-crypto.py
git diff --exit-code -- src/config.rs src/net.rs src/ssh.rs Cargo.toml Cargo.lock
```

## Escalate when
- Sharing one state changes an observable behavior that a test asserts (for example per-direction cache metrics or log lines) → stop and decide with the user.

## Log
- (append-only, one line per event)
- planner begins phase-0005 (planner-owned)
- sub-task 1: `run` builds `MitmState::from_options` once, at the spot of the former `preflight_before_ssh` call and with the same `MITM setup failed: …` message, then `ssh::check_ssh_setup` (same order as before); `ReverseProxy::start` takes `mitm: Option<&MitmState>` and `ForwardInputs` carries it to `serve` (used only when forwarding is enabled); the cache logger is set once; each server still spawns its own reaper on the shared cache (two periodic sweeps of one cache, harmless; each stops with its server)
- sub-task 2: `preflight_before_ssh` stays for `preflight_checks` (the `validate` subcommand); `tests/preflight_startup.rs::bad_mitm_ca_stops_startup_before_ssh_runs` and `tests/validate_cmd.rs` pass
- sub-task 3: DOX contract line (reverse path) now says the MITM state and leaf-certificate cache are shared; `docs/PERFORMANCE-AND-SIZING.md` MITM row corrected (it said each direction keeps its own cache) — scope amended for that row
- behavior note (for release notes): forward and reverse share one leaf-certificate cache of `--mitm-cert-cache-max-entries` (was one each); the CA is read once per run (was up to three times)
- phase-0005 verified and closed

## Evidence
- (append-only: command → observed result)
- `MitmState::from_options` outside test modules: 1 call (src/lib.rs:195; src/reverse.rs: 0); was 3 on the startup path (preflight, reverse, serve)
- `cargo test --locked --test preflight_startup` → 2 passed; `--test validate_cmd` → 8 passed
- fmt clean; clippy exit 0; `cargo test --locked` → 179 passed; PURE_RUST_CRYPTO_OK; `git diff --exit-code -- src/config.rs src/net.rs src/ssh.rs Cargo.toml Cargo.lock` → exit 0
