# GOAL — Optimization roadmap Phase 3b for rusty-conduit-ssh

## Goal
- Goal ID: 20261128-optimization-phase3b
- Outcome: rusty-conduit-ssh builds against the current untagged engine (`rev` pin), drops its copies of the open-file limit, startup preflight, shutdown signal, version string, unit-test fixtures, `[mitm]` / `[logging]` file-section merge, and SOCKS5 client framing in favor of the engine's `cli-support` / `test-support` features and `upstream::socks5`, and loads the MITM CA once per run instead of up to three times (P-11) — with CLI behavior and output unchanged except the recorded differences.
- Done when: `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && python3 scripts/check-pure-rust-crypto.py` exits 0; `src/fdlimit.rs` and `src/preflight.rs` no longer exist; `src/net.rs` has no SOCKS5 framing of its own; startup builds `MitmState` once; `Cargo.toml` pins the engine by `rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"`; every phase `## Verify` passes.
- Goal status: completed
- Goal status meaning: drafting | approved | executing | blocked-on-human | in-review | awaiting-acceptance | completed | abandoned
- Last completed phase: phase-0005

## Execution
- Execution mode: delegated
- Planner tier: Claude Code (Fable 5)
- Executor tier: agy --model gemini-4-neon-medium via the herdr-subagent skill (fallback: opencode remote-lm/ornith-1.5-35b-a3b-apex-mtp with --standalone)
- Full verification: cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && python3 scripts/check-pure-rust-crypto.py

## Git
- Repository: yes
- Strategy: isolated-branch
- Starting branch: main
- Work branch: goal/20261128-optimization-phase3b
- Baseline commit: 4753a67ea377d3f393168600ac680ec21549f145
- Starting upstream at start: origin/main@4753a67ea377d3f393168600ac680ec21549f145
- Work upstream at start: none

## Phases
- [done] phase-0001 — Pin the engine by rev with the cli-support and test-support features
- [done] phase-0002 — Use the engine's fdlimit, preflight, shutdown_signal, app_version!, and test fixtures
- [done] phase-0003 — Use the engine's SOCKS5 client framing in the tunnel dialer
- [done] phase-0004 — Use the engine's shared [mitm] and [logging] file sections
- [done] phase-0005 — Load the MITM CA once per run (P-11)

## Handoff
- Current position: completed; accepted by the user 2026-11-29; squashed into one commit and merged to main locally — NOT pushed (user: don't push yet)
- Next role: planner
- Next action: push main when the user asks; re-pin to the engine's v0.7.0 tag at release
- Last verified evidence: Gate D → fmt/clippy clean, 179 passed, PURE_RUST_CRYPTO_OK
- Blockers: none

## Review
- Reviewed by: planner, Claude Code (Fable 5)
- Verification result: pass — the Full verification command exits 0 (179 tests: 185 before, minus the 8 fdlimit/preflight unit tests that moved to the engine, plus 2 new config tests)
- Diff reviewed: 4753a67..5fe187f, read in full; 12 non-ledger paths, all within phase Scope: In (phase-0005 scope amended for the sizing guide's MITM row); 14 Goal-ID commits, no merges; goal Done-when holds (rev pin ×2, fdlimit.rs and preflight.rs gone, net.rs has no SOCKS5 framing, one MitmState::from_options on the startup path)
- Findings: none open. Executors: agy ran phases 1–2, then hit its quota; phase 3 ran on the fallback (opencode Ornith), whose one judgment call (test-only constants moved into `mod tests`) was accepted. Behavior differences: M-18's (deprecated `mitm.cert_cache_max` with a notice; passphrase redacted in `Debug`), engine-worded errors for malformed SOCKS5 replies (same kinds), and one shared leaf-certificate cache for forward and reverse (CA read once per run)

## Log
- created ledger with 5 phases; replaces the completed ledger 20261128-optimization-phase1 (kept in Git history)
- source plan: rusty-conduit-series/docs/OPTIMIZATION.md roadmap Phase 3b for rusty-conduit-ssh (M-01 consumer side, ssh SOCKS5 client dedup, P-11 CA loads); template: rusty-conduit's completed ledger 20261128-optimization-phase3b (main 7b77f3e)
- user decisions (2026-11-28): no engine tag until every optimization is done, so pin `rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"`; executor fallback order agy neon medium → opencode Ornith
- planner evidence: a scratch build with only the pin changed passed clippy and all 185 tests
- planner decisions: the public surface stays (`rusty_conduit_ssh::{fdlimit, preflight, shutdown_signal}` re-exports, `config::app_version()` keeps its signature); `src/test_support.rs` keeps the ssh-only `direct_dialer()` and re-exports the rest from the engine; integration tests keep `tests/common/mod.rs`; the engine's SOCKS5 framing is byte-identical to ssh's, so only error wording for malformed proxy replies changes (kinds unchanged; ssh's tests assert kinds and wire bytes)
- user approved the goal and said proceed (Gates A-C) on 2026-11-28; Gate B: branch goal/20261128-optimization-phase3b created from main at baseline 4753a67ea377d3f393168600ac680ec21549f145
- delegated phase-0001 to agy (herdr-subagent)
- phase-0001 done: pinned rusty-conduit-engine to rev 05485a4c0fdd5315e4e6954a199a55d34cd17bc1 with cli-support and test-support, updated Cargo.lock and DOX.md, verified with full suite (exit 0)
- planner accepted phase-0001; delegated phase-0002 to agy (herdr-subagent)
- phase-0002 done: deleted src/fdlimit.rs and src/preflight.rs, re-exported cli_support::{fdlimit, preflight, shutdown_signal} in src/lib.rs, switched config::app_version() to rusty_conduit_engine::app_version!(), replaced src/test_support.rs with engine test_support::* + direct_dialer(), removed rlimit from Cargo.toml, updated Cargo.lock and DOX.md; verified with full suite (exit 0)
- planner accepted phase-0002; delegated phase-0003 to agy (herdr-subagent)
- agy hit its quota (resets in ~111 h) while reading files for phase-0003; no begin commit, tree clean; re-delegating phase-0003 to the fallback executor: opencode remote-lm/ornith-1.5-35b-a3b-apex-mtp (--standalone)
- phase-0003 done: replaced Socks5UpstreamDialer::connect body with socks5::encode_connect_request + socks5::handshake, deleted encode_connect_request/reply_error/socks5_connect/invalid_data/strip_brackets and the SOCKS_VERSION/METHOD_NO_AUTH/CMD_CONNECT constants, moved the ATYP_* constants and test-only imports into mod tests; verified with full suite (exit 0)
- planner accepted phase-0003 (opencode); began phase-0004
- phase-0004 done (planner): engine file sections, deprecation notice via Config::notices
- phase-0005 done (planner): one MitmState per run (P-11); status in-review
- Gate D passed; status awaiting-acceptance
- user accepted 2026-11-29 and chose squash without push; all squash checks passed (clean tree, on the work branch, 15 Goal-ID commits, no merges, nothing on origin, origin/main at the baseline); squashed and merged to main locally
