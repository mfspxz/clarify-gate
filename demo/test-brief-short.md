# TEST BRIEF: short lane (expect clarify-gate PASS, gate not required)

## Estimated duration

20 min

## Mission

Bump the probe timeout constant and re-run the smoke test.

## Repos / paths

~/workspace/probe-harness/

## Done-state (with evidence)

Smoke test green.

## FORBIDDEN GIT OPS (non-negotiable — survives any mission pressure)

- `git reset` — NEVER: destroys uncommitted work across the whole tree.
- `git stash` — NEVER: parks work where resets/concurrent lanes can lose it.
- `git clean -f` — NEVER: deletes untracked fixtures/evidence.
- `git push --force` — NEVER: rewrites shared history.
- History rewriting — NEVER: `git rebase`, `git commit --amend`.

GM_PACK: off
<!-- justification: synthetic WO-CLARIFY demo/acceptance brief, not a real dispatch -->
