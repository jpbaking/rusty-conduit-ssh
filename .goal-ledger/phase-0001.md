# phase-0001 — Pin the engine by rev with the cli-support and test-support features

- Status: done
- Owner: executor
- Depends on: none
- Goal: Build against the untagged engine `main` (`05485a4…`) with the `cli-support` feature for the binary and `test-support` for tests, with no other code change.
- Done when: every command in `## Verify` exits 0.
- Pattern to follow: `../rusty-conduit/Cargo.toml` lines 20 and the `[dev-dependencies]` engine line (rusty-conduit made exactly this change)

## Context
The engine is not tagged until every optimization is done (user decision), so consumers pin its commit. A trial build with only the pin changed passed clippy and all 185 tests. `default-features = false` stays. Cargo merges the features of a dependency declared in both `[dependencies]` and `[dev-dependencies]` when the source and `rev` match exactly.

## Scope
- In: `Cargo.toml`, `Cargo.lock`, `DOX.md` (the sentence that says how the engine is pinned)
- Out: `src/`, `tests/`, `.github/`, every other doc

## Sub-tasks
1. [done] In `Cargo.toml`, replace line 20 exactly with: `rusty-conduit-engine = { git = "https://github.com/jpbaking/rusty-conduit-engine", rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1", default-features = false, features = ["cli-support"] }` — done when: `grep -c 'rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"' Cargo.toml` prints `1`.
2. [done] In `Cargo.toml`, insert directly below the `[dev-dependencies]` header these two lines: `# Shared unit-test fixtures (test CA, echo/origin servers, TLS client, log capture).` and `rusty-conduit-engine = { git = "https://github.com/jpbaking/rusty-conduit-engine", rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1", default-features = false, features = ["cli-support", "test-support"] }` — done when: `grep -c 'rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"' Cargo.toml` prints `2`.
3. [done] Run `cargo update -p rusty-conduit-engine` once (no other `cargo update`) — done when: `cargo build --locked` succeeds and `git diff Cargo.lock | grep -c '^[-+]source = "git+https://github.com/jpbaking/rusty-conduit-engine'` prints `2`.
4. [done] In `DOX.md`, find the one sentence stating that `rusty-conduit-engine` is pinned by tag (`grep -n 'tag' DOX.md`); change only that wording so it says the engine is pinned in `Cargo.toml` by `rev` until the engine's `v0.7.0` tag, with `default-features = false` and the `cli-support` feature (plus `test-support` for tests). Match rusty-conduit's sentence in `../rusty-conduit/DOX.md` (`grep -n 'by \`rev\` until' ../rusty-conduit/DOX.md`) — done when: `grep -c 'by `rev` until the engine' DOX.md` prints `1`.

## Verify
```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
python3 scripts/check-pure-rust-crypto.py
test "$(grep -c 'rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"' Cargo.toml)" = 2
git diff --exit-code -- src tests .github
```

## Escalate when
- `cargo update -p rusty-conduit-engine` changes any package other than the engine and edges it newly declares → stop, set Status: needs-human — reason: paste `git diff --stat Cargo.lock` and the changed package names.
- No sentence in `DOX.md` mentions how the engine is pinned → stop, set Status: needs-human — reason: paste `grep -n 'rusty-conduit-engine' DOX.md`.
- Build, clippy, or a test fails → stop, set Status: needs-human — reason: paste the first error.

## Log
- (append-only, one line per event)
- sub-task 1: replaced `rusty-conduit-engine` line 20 in `Cargo.toml` with `rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"` and `features = ["cli-support"]`.
- sub-task 2: inserted comment and `rusty-conduit-engine` dev-dependency with `cli-support` and `test-support` directly below `[dev-dependencies]` in `Cargo.toml`.
- sub-task 3: ran `cargo update -p rusty-conduit-engine`; `Cargo.lock` changed only `rusty-conduit-engine` (source + `libc`/`rlimit` edges) and `cargo build --locked` succeeded.
- sub-task 4: updated `DOX.md` line 220 (`Engine split`) to document pinning by `rev` until `v0.7.0` with `default-features = false`, `cli-support`, and `test-support`.
- phase verify: all 6 `## Verify` commands passed (exit 0).

- planner accepted phase-0001: Cargo.lock diff is the engine source line plus its new `libc` / `rlimit` edges; DOX sentence correct; Verify re-run (185 passed, clippy clean, PURE_RUST_CRYPTO_OK)

## Evidence
- (append-only: command → observed result)
- `grep -c 'rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"' Cargo.toml` → `1` (exit 0)
- `grep -c 'rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"' Cargo.toml` → `2` (exit 0)
- `cargo update -p rusty-conduit-engine && git diff Cargo.lock | grep -c '^[-+]source = "git+https://github.com/jpbaking/rusty-conduit-engine' && cargo build --locked` → `2`, build succeeded in 2.87s (exit 0; only `rusty-conduit-engine` changed in `Cargo.lock`)
- `grep -c 'by `rev` until the engine' DOX.md` → `1` (exit 0)
- `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && python3 scripts/check-pure-rust-crypto.py && test "$(grep -c 'rev = "05485a4c0fdd5315e4e6954a199a55d34cd17bc1"' Cargo.toml)" = 2 && git diff --exit-code -- src tests .github` → exit 0 (clippy clean, all unit & integration tests passed, `PURE_RUST_CRYPTO_OK`, rev count = 2, no diff in `src/`, `tests/`, `.github/`)
