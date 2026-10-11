# TEST BRIEF: waiver (expect clarify-gate PASS)

## Estimated duration

45 min

## Mission

Re-run the wave-44 flake triage with the exact same probe set.

## No-questions waiver

I have read the brief end-to-end and declare no clarifying questions: the
mission, repos, done-state, and constraints are unambiguous for this lane.

Waived by: dispatcher
Reason: verbatim repeat of the wave-44 triage lane; ambiguities resolved in STATUS.md
Date (UTC): 2026-10-11

## Repos / paths

~/workspace/probe-harness/

## Done-state (with evidence)

Triage report with per-probe verdicts.

## FORBIDDEN GIT OPS (non-negotiable — survives any mission pressure)

- `git reset` — NEVER: destroys uncommitted work across the whole tree.
- `git stash` — NEVER: parks work where resets/concurrent lanes can lose it.
- `git clean -f` — NEVER: deletes untracked fixtures/evidence.
- `git push --force` — NEVER: rewrites shared history.
- History rewriting — NEVER: `git rebase`, `git commit --amend`.

GM_PACK: off
<!-- justification: synthetic WO-CLARIFY demo/acceptance brief, not a real dispatch -->
