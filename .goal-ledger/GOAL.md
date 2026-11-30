# GOAL — Hold dials during reconnects (F-09) and call the shared workflows (F-12)

## Goal
- Goal ID: 20261130-reconnect-hold-and-shared-workflows
- Outcome: While the `ssh` tunnel reconnects, new dials wait for it within their connect timeout instead of failing at once (and still fail at once after the supervisor stops), documented in the user guide and DOX; and CI and release are thin callers of the engine's shared workflows at commit `171df61482fae07c44cd83da7b77e85bc69aaa8b`.
- Done when: `src/`, `tests/`, `docs/`, `.github/`, and `DOX.md` are byte-identical to the planner's scratch commit `0653e91a28d4aa4f26d3f995e146141002dd5b0b`, and the Full verification command exits 0.
- Goal status: completed
- Goal status meaning: drafting | approved | executing | blocked-on-human | in-review | awaiting-acceptance | completed | abandoned
- Last completed phase: phase-0003

## Execution
- Execution mode: delegated
- Planner tier: Claude Fable 5 (plans, pre-verifies every phase in the scratch worktree `/tmp/rcs-f09`, reviews, accepts)
- Executor tier: opencode with `remote-lm/nvidia-nemotron-3.5-bolt-74b-a9b-24gb` (Nemotron, opencode's default model) in a herdr pane
- Full verification: cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && python3 scripts/check-pure-rust-crypto.py && docker run --rm -v "$PWD:/repo" --workdir /repo rhysd/actionlint:1.7.7 .github/workflows/*.yml && git diff --exit-code 0653e91a28d4aa4f26d3f995e146141002dd5b0b -- src tests docs .github DOX.md

## Git
- Repository: yes
- Strategy: isolated-branch
- Starting branch: main
- Work branch: goal/20261130-reconnect-hold-and-shared-workflows
- Baseline commit: 36c09bd31d4ae5aa02de0acfab6faffd4dcf81ca
- Starting upstream at start: origin/main@36c09bd31d4ae5aa02de0acfab6faffd4dcf81ca
- Work upstream at start: none

## Phases
- [done] phase-0001 — Hold dials while the tunnel reconnects (F-09 code and tests)
- [done] phase-0002 — Document the reconnect hold (F-09 docs)
- [done] phase-0003 — Call the engine's shared CI and release workflows and document them

## Handoff
- Current position: completed
- Next role: planner
- Next action: none
- Last verified evidence: Gate D Full verification exit 0, 2026-11-30
- Blockers: none

## Review
- Reviewed by: planner (Claude Fable 5), 2026-11-30
- Verification result: Full verification exit 0: cargo fmt --check, clippy -D warnings, 184 tests passed (including the 4 new net:: unit tests and request_during_reconnect_is_held_until_the_tunnel_returns), PURE_RUST_CRYPTO_OK, actionlint clean, src/tests/docs/.github/DOX.md identical to 0653e91
- Diff reviewed: 36c09bd..HEAD, read in full; 6 non-ledger paths (src/net.rs, tests/ssh_tunnel_proxy.rs, docs/USER-GUIDE-ADVANCED.md, DOX.md, .github/workflows/ci.yml, .github/workflows/release.yml), all inside a phase's Scope; every commit carries the Goal-ID; no merges or foreign commits
- Findings: no code findings. Ledger finding, repaired by the planner: the executor kept its mirror status in the planner-only `Goal status` line instead of the phase lines (see Log). Before delegation the planner widened the margin of the_wait_counts_against_the_connect_timeout (Ready at 500 ms, 600 ms timeout, bound under 1 s; a fresh timeout would take at least 1.1 s) so it cannot flake on a loaded runner. The new callers only run on GitHub once the engine commit 171df61 is pushed

## Log
- created ledger with 3 phases. Roadmap follow-ups F-09 and F-12 (workspace `docs/OPTIMIZATION.md`). F-09 keeps the old immediate failure only when the tunnel cannot return. The user chose the engine as host and full-SHA pins (2026-11-30); the engine templates are merged locally as `171df61482fae07c44cd83da7b77e85bc69aaa8b` (goal `20261130-cli-workflow-templates`), not pushed yet, so these callers only run on GitHub after the user pushes the engine first
- 2026-11-30: user approved the plan, the goal branch, execution, and a local squash merge into main after a clean Gate D, with no push (Gates A–C)
- delegated phase-0001 to opencode (Nemotron) in herdr, with prepared commit message files
- 2026-11-30: began executing phase-0001 (Status: ongoing); applying the F-09 code patch to src/net.rs and tests/ssh_tunnel_proxy.rs
- 2026-11-30: phase-0001 done (Status: done); all sub-tasks done; `cargo test --locked` passes, `PURE_RUST_CRYPTO_OK`; diff vs scratch commit f076f344 is empty; handing off to planner for review
- planner reviewed phase-0001: src/ and tests/ identical to f076f34, Evidence complete
- delegated phase-0002 to the same opencode (Nemotron) session
- 2026-11-30: began executing phase-0002 (Status: ongoing); applying /tmp/f12-patches/ssh-f09-docs.patch to DOX.md and docs/USER-GUIDE-ADVANCED.md
- 2026-11-30: phase-0002 done (Status: done); all sub-tasks done; diff vs scratch commit f5d64ea4 is empty; handing off to planner for review
- planner reviewed phase-0002: docs and DOX.md identical to f5d64ea, Evidence complete
- delegated phase-0003 to the same opencode (Nemotron) session
- 2026-11-30: began executing phase-0003 (Status: ongoing); applying /tmp/f12-patches/ssh-f12.patch to .github/workflows/ci.yml, .github/workflows/release.yml, and DOX.md
- 2026-11-30: phase-0003 done (Status: done); all sub-tasks done; diff vs scratch commit 0653e91a is empty; actionlint passes; handing off to planner for review
- closed phase-0003 (executor); every phase file matched its scratch commit and recorded complete Evidence
- planner repair: in every phase the executor wrote its mirror status into the planner-only `Goal status` line (`[ongoing]`, then `[done]`) and left the phase mirror lines at `[todo]`; restored `Goal status` and set the three mirrors to `[done]` to match the phase files (all `Status: done`)
- planner ran Gate D: passed
- 2026-11-30: accepted under the user's up-front approval; squash-merged into main as one commit, goal branch deleted, nothing pushed
