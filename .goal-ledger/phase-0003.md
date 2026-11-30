# phase-0003 — Call the engine's shared CI and release workflows and document them

- Status: done
- Owner: executor
- Depends on: phase-0002
- Goal: Replace `.github/workflows/ci.yml` and `.github/workflows/release.yml` with thin callers of `cli-ci.yml` and `cli-release.yml` in `rusty-conduit-engine` at commit `171df61482fae07c44cd83da7b77e85bc69aaa8b`, and add the shared-workflow note to `DOX.md`, exactly as the planner pre-verified them.
- Done when: `git diff --exit-code 0653e91a28d4aa4f26d3f995e146141002dd5b0b -- .github DOX.md src tests docs` exits 0.
- Pattern to follow: none (the patch is the whole change)

## Context
- Roadmap follow-up F-12: the three CLIs had byte-identical CI and release workflows (differing only in the binary name), now hosted once in the engine. The release caller passes `binary: rusty-conduit-ssh` and grants `contents: write` and `packages: write`.
- The planner wrote and linted both files in a scratch worktree and saved them together with the `DOX.md` note as `/tmp/f12-patches/ssh-f12.patch`. Apply the whole patch (the two workflows and the `DOX.md` paragraph starting `CI and release are shared:`); do not write workflow YAML by hand.
- The engine commit is not pushed yet, so GitHub cannot run these callers until the user pushes the engine. That is expected and not your concern.
- `0653e91a28d4aa4f26d3f995e146141002dd5b0b` is the planner's scratch commit; it is in this repository's object database (the scratch worktree shares it), so `git diff <that sha>` works here.
- Project root: `/Users/j.baking/Workspace/rusty-conduit-series/rusty-conduit-ssh`. Your shell may start in the parent folder `rusty-conduit-series`, which has its own completed ledger that you must ignore. Start EVERY shell command with `cd /Users/j.baking/Workspace/rusty-conduit-series/rusty-conduit-ssh && `.
- Never amend a commit. Append new lines at the END of each `## Log`.

## Scope
- In: `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `DOX.md`
- Out: `src/`, `tests/`, `docs/`, `Dockerfile`, `Cargo.toml`, `Cargo.lock`, and every other file

## Sub-tasks
1. [done] Run `git apply /tmp/f12-patches/ssh-f12.patch` — done when: it exits 0 and `git status --porcelain` lists exactly ` M .github/workflows/ci.yml`, ` M .github/workflows/release.yml`, and ` M DOX.md` (plus `.goal-ledger/` files).
2. [done] Run `git diff --exit-code 0653e91a28d4aa4f26d3f995e146141002dd5b0b -- .github DOX.md src tests docs` — done when: it exits 0 with no output.
3. [done] Run `grep -c "rusty-conduit-engine/.github/workflows/cli-.*.yml@171df61482fae07c44cd83da7b77e85bc69aaa8b" .github/workflows/ci.yml .github/workflows/release.yml` — done when: it prints `.github/workflows/ci.yml:1` and `.github/workflows/release.yml:1`.
4. [done] Run the actionlint command from `## Verify` — done when: it exits 0 with no output.

## Verify
```sh
docker run --rm -v "$PWD:/repo" --workdir /repo rhysd/actionlint:1.7.7 .github/workflows/*.yml
git diff --exit-code 0653e91a28d4aa4f26d3f995e146141002dd5b0b -- .github DOX.md src tests docs
grep -c "CI and release are shared:" DOX.md | grep -qx 1
```

## Escalate when
- `git apply` fails or reports a conflict → stop, set Status: needs-human — reason: the exact `git apply` output. Do not edit the files by hand.
- actionlint reports anything → stop, set Status: needs-human — reason: the full actionlint output. Do not edit the YAML.
- The diff against the scratch commit is not empty → stop, set Status: needs-human — reason: the diff output.

## Log
- (append-only, one line per event)
- 2026-11-30: began phase-0003 (Status: ongoing); applying /tmp/f12-patches/ssh-f12.patch to .github/workflows/ci.yml, .github/workflows/release.yml, and DOX.md
- 2026-11-30: completed phase-0003 (Status: done); all 4 sub-tasks done; diff vs scratch commit 0653e91a is empty; actionlint passes; DOX.md shared-workflow note present; handing off to planner for review

## Evidence
- (append-only: command → observed result)
- `git apply /tmp/f12-patches/ssh-f12.patch` → exit 0; `git status --porcelain` lists ` M .github/workflows/ci.yml`, ` M .github/workflows/release.yml`, and ` M DOX.md`
- `git diff --exit-code 0653e91a28d4aa4f26d3f995e146141002dd5b0b -- .github DOX.md src tests docs` → exit 0, no output
- `grep -c "rusty-conduit-engine/.github/workflows/cli-.*.yml@171df61482fae07c44cd83da7b77e85bc69aaa8b" .github/workflows/ci.yml .github/workflows/release.yml` → prints `.github/workflows/ci.yml:1` and `.github/workflows/release.yml:1`
- `docker run --rm -v "$PWD:/repo" --workdir /repo rhysd/actionlint:1.7.7 .github/workflows/*.yml` → exit 0, no output
- `grep -c "CI and release are shared:" DOX.md | grep -qx 1` → exit 0
