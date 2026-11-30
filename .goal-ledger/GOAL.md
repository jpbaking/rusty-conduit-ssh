# GOAL — Docker dependency cache mount and the glibc floor (F-10)

## Goal
- Goal ID: 20261130-docker-cache-and-glibc-floor
- Outcome: `rusty-conduit-ssh`'s Dockerfile caches compiled dependencies in a BuildKit cache mount for local builds without slowing CI, the basic guide states the glibc 2.35 requirement for Linux binaries, and CI and release call the engine's shared workflows at `c9d353d964ba2fca0ff8b756add866b810e18574`.
- Done when: `Dockerfile`, `docs/`, `DOX.md`, and `.github/` are byte-identical to the planner's scratch commit `235e9e2687bd8cb292cd8ce9d239d42e46c29ff5`, `docker build .` succeeds and the image runs, and the Full verification command exits 0.
- Goal status: completed
- Goal status meaning: drafting | approved | executing | blocked-on-human | in-review | awaiting-acceptance | completed | abandoned
- Last completed phase: phase-0002

## Execution
- Execution mode: delegated
- Planner tier: Claude Fable 5 (plans, pre-verifies every phase in the scratch worktree `/tmp/rcs-f10`, reviews, accepts)
- Executor tier: opencode with `remote-lm/nvidia-nemotron-3.5-bolt-74b-a9b-24gb` (Nemotron, opencode's default model) in a herdr pane
- Full verification: cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked && python3 scripts/check-pure-rust-crypto.py && docker run --rm -v "$PWD:/repo" --workdir /repo rhysd/actionlint:1.7.7 .github/workflows/*.yml && git diff --exit-code 235e9e2687bd8cb292cd8ce9d239d42e46c29ff5 -- Dockerfile docs DOX.md .github src tests && docker build -q -t gate-d-rusty-conduit-ssh . && docker run --rm gate-d-rusty-conduit-ssh --version

## Git
- Repository: yes
- Strategy: isolated-branch
- Starting branch: main
- Work branch: goal/20261130-docker-cache-and-glibc-floor
- Baseline commit: 299cc8ab985ac4889b6a006012c18ac972618123
- Starting upstream at start: origin/main@299cc8ab985ac4889b6a006012c18ac972618123
- Work upstream at start: none

## Phases
- [done] phase-0001 — Cache compiled dependencies in a BuildKit cache mount; document the glibc floor
- [done] phase-0002 — Pin the shared workflows to the engine commit with the glibc floor

## Handoff
- Current position: completed
- Next role: planner
- Next action: none
- Last verified evidence: Gate D Full verification exit 0, 2026-11-30
- Blockers: none

## Review
- Reviewed by: planner (Claude Fable 5), 2026-11-30
- Verification result: Full verification exit 0: cargo fmt --check, clippy -D warnings, 184 tests passed, PURE_RUST_CRYPTO_OK, actionlint clean, Dockerfile/docs/DOX.md/.github identical to 235e9e2, docker build . succeeded and the image's binary ran
- Diff reviewed: 299cc8a..HEAD, read in full; non-ledger paths: .github/workflows/ci.yml .github/workflows/release.yml DOX.md Dockerfile docs/USER-GUIDE-BASIC.md - all inside a phase's Scope; every commit carries the Goal-ID; no merges or foreign commits
- Findings: none. The new pin and the glibc floor run on GitHub only after the engine commit c9d353d is pushed; the floor itself first runs at the next tagged release

## Log
- created ledger with 2 phases. Roadmap follow-up F-10, done preventively at the user's request (2026-11-30). The engine side (goal `20261130-glibc-floor`) is merged locally as `c9d353d964ba2fca0ff8b756add866b810e18574`, not pushed yet
- 2026-11-30: user approved doing F-10 preventively with Nemotron; same strategy as the previous goals: goal branch, local squash merge after a clean Gate D, no push
- delegated phase-0001 to opencode (Nemotron) in herdr, with prepared commit message files
- 2026-11-30: executor completed phase-0001; patch applied, diff against scratch commit 3c41727c is empty, cache mount id and glibc 2.35 floor verified
- delegated phase-0002 to opencode (Nemotron) in herdr, with prepared commit message files
- 2026-11-30: executor completed phase-0002; engine workflow pin bumped to c9d353d in ci.yml and release.yml; actionlint exits 0; diff against scratch commit 235e9e26 is empty
- closed phase-0002 (executor); validator clean after each phase
- planner ran Gate D: passed
- 2026-11-30: accepted under the user's up-front approval; squash-merged into main as one commit, goal branch deleted, nothing pushed
