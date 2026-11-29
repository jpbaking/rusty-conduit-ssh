# GOAL — Parent-death watchdogs for ssh children on macOS and Windows (F-01)

## Goal
- Goal ID: 20261130-parent-death-watchdogs
- Outcome: On macOS and Windows, the `ssh` child of `rusty-conduit-ssh` exits when its parent is killed (`SIGKILL`, crash, OOM, or Task Manager "End task"), as it already does on Linux, so a restart never fails on `-R` ports held by an orphaned `ssh`.
- Done when: `tests/parent_death.rs` passes on macOS, Linux, and Windows (it kills the real `rusty-conduit-ssh` binary hard and asserts the mock `ssh` child is gone within 10 s), `cargo clippy --target x86_64-pc-windows-gnu` is clean, and the Full verification command passes on macOS.
- Goal status: awaiting-acceptance
- Goal status meaning: drafting | approved | executing | blocked-on-human | in-review | awaiting-acceptance | completed | abandoned
- Last completed phase: phase-0003

## Execution
- Execution mode: delegated
- Planner tier: Claude Fable 5 on the macOS development machine (plans, writes phases 1–2, reviews, accepts)
- Executor tier: an agent on a Windows host, chosen by the user (runs phase-0003 only)
- Full verification: cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo clippy --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings && cargo test --locked && python3 scripts/check-pure-rust-crypto.py

## Git
- Repository: yes
- Strategy: isolated-branch
- Starting branch: main
- Work branch: goal/20261130-parent-death-watchdogs
- Baseline commit: 283c068e3a6d8cf63033bf37bf6d207441729068
- Starting upstream at start: origin/main@283c068e3a6d8cf63033bf37bf6d207441729068
- Work upstream at start: none

## Phases
- [done] phase-0001 — macOS watchdog and kill-the-parent test
- [done] phase-0002 — Windows Job Object, compile-checked from macOS
- [done] phase-0003 — Run and fix on Windows

## Handoff
- Current position: Gate D passed; awaiting user acceptance
- Next role: planner
- Next action: user accepts; then complete the ledger. The branch is pushed (PR #1), so integrate with a squash merge rather than rewriting the branch
- Last verified evidence: Gate D Full verification on macOS passed and PR #1 CI is green on all three platforms; earlier, on Windows, clippy, `cargo test --locked`, `parent_death` ×5 and the manual `Stop-Process -Force` kill check all passed, with no code changes (2026-11-30)
- Blockers: none

## Review
- Reviewed by: planner (Claude Fable 5), 2026-11-30
- Verification result: Full verification passed on macOS (fmt; clippy host and x86_64-pc-windows-gnu; `cargo test --locked` 180 passed, 0 failed; PURE_RUST_CRYPTO_OK). Draft PR #1 CI green on Linux, macOS and Windows; the Windows job ran `ssh_child_is_killed_with_the_parent_job` → ok. Windows host (phase-0003): clippy, 146 tests, parent_death ×5 and the manual Stop-Process check passed.
- Diff reviewed: 283c068..HEAD, read in full; every path is inside a phase's Scope (src/ssh.rs via the logged phase-0002 amendment); 7 commits, all with the Goal-ID trailer, no foreign or merge commits
- Findings: no code findings. Process notes only: the Windows host lacked the goal-ledger-execute skill, so the executor followed the phase file by hand with the user's approval, and phase-0003 has no separate begin-marker commit (single close commit cdd7c74). Neither affects the result.

## Log
- created ledger with 3 phases; the GUI's share of F-01 and all of F-02 belong to a separate ledger in rusty-conduit-gui
- 2026-11-30: user approved the plan, the goal branch, and the mingw-w64 install (Gates A–C)
- began phase-0001 (planner)
- closed phase-0001 (macOS watchdog; test passes on macOS and Linux, fails without the guard)
- began phase-0002 (planner)
- closed phase-0002 (Windows Job Object; compile-checked for x86_64-pc-windows-gnu)
- delegated phase-0003 to a Windows-host executor
- began phase-0003 (executor, Windows host)
- closed phase-0003 (every Verify command passed on Windows; no fix-up needed)
- planner fetched phase-0003 (cdd7c74), reviewed its Evidence against PR #1 Windows CI, ran Gate D: passed; awaiting acceptance
