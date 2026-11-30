# phase-0002 — Document the reconnect hold (F-09 docs)

- Status: done
- Owner: executor
- Depends on: phase-0001
- Goal: Update the "What clients see" table in `docs/USER-GUIDE-ADVANCED.md` and the `Tunnel dialer` Feature Map entry in `DOX.md` for the reconnect hold, exactly as the planner pre-verified them.
- Done when: `git diff --exit-code f5d64ea409c15521c8dfb172d194b2b6e33348cc -- docs DOX.md src tests` exits 0.
- Pattern to follow: none (the patch is the whole change)

## Context
- The patch `/tmp/f12-patches/ssh-f09-docs.patch` replaces the table row `New request while the tunnel is down` with two rows (reconnecting: waits up to the 10-second connect timeout; stopped: fails immediately) and extends the `**Tunnel dialer (remote DNS)**` bullet in `DOX.md`. Apply it; do not edit the docs by hand.
- `f5d64ea409c15521c8dfb172d194b2b6e33348cc` is the planner's scratch commit; it is in this repository's object database (the scratch worktree shares it), so `git diff <that sha>` works here.
- Project root: `/Users/j.baking/Workspace/rusty-conduit-series/rusty-conduit-ssh`. Your shell may start in the parent folder `rusty-conduit-series`, which has its own completed ledger that you must ignore. Start EVERY shell command with `cd /Users/j.baking/Workspace/rusty-conduit-series/rusty-conduit-ssh && `.
- Never amend a commit. Append new lines at the END of each `## Log`.

## Scope
- In: `docs/USER-GUIDE-ADVANCED.md`, `DOX.md`
- Out: `src/`, `tests/`, `.github/`, `README.md`, every other file under `docs/`

## Sub-tasks
1. [done] Run `git apply /tmp/f12-patches/ssh-f09-docs.patch` — done when: it exits 0 and `git status --porcelain` lists exactly ` M DOX.md` and ` M docs/USER-GUIDE-ADVANCED.md` (plus `.goal-ledger/` files).
2. [done] Run `git diff --exit-code f5d64ea409c15521c8dfb172d194b2b6e33348cc -- docs DOX.md src tests` — done when: it exits 0 with no output.
3. [done] Run `grep -c "New request while the tunnel is reconnecting" docs/USER-GUIDE-ADVANCED.md` — done when: it prints `1`.

## Verify
```sh
git diff --exit-code f5d64ea409c15521c8dfb172d194b2b6e33348cc -- docs DOX.md src tests
! grep -q "New request while the tunnel is down" docs/USER-GUIDE-ADVANCED.md
```

## Escalate when
- `git apply` fails or reports a conflict → stop, set Status: needs-human — reason: the exact `git apply` output. Do not edit the files by hand.
- The diff against the scratch commit is not empty → stop, set Status: needs-human — reason: the diff output.

## Log
- (append-only, one line per event)
- 2026-11-30: began phase-0002 (Status: ongoing); applying /tmp/f12-patches/ssh-f09-docs.patch to DOX.md and docs/USER-GUIDE-ADVANCED.md
- 2026-11-30: completed phase-0002 (Status: done); all 3 sub-tasks done; diff vs scratch commit f5d64ea4 is empty; `grep -c` prints 1; old "down" row absent; handing off to planner for review

## Evidence
- (append-only: command → observed result)
- `git apply /tmp/f12-patches/ssh-f09-docs.patch` → exit 0; `git status --porcelain` lists ` M DOX.md` and ` M docs/USER-GUIDE-ADVANCED.md`
- `git diff --exit-code f5d64ea409c15521c8dfb172d194b2b6e33348cc -- docs DOX.md src tests` → exit 0, no output
- `grep -c "New request while the tunnel is reconnecting" docs/USER-GUIDE-ADVANCED.md` → prints `1`
- `! grep -q "New request while the tunnel is down" docs/USER-GUIDE-ADVANCED.md` → exit 0 (old row absent)
