# TEST BRIEF: gate present (expect clarify-gate PASS)

## Estimated duration

~90 min

## Mission

Migrate the probe harness to the new envelope format.

## Clarifying gate

Q1: Which envelope version is the target — v1 only, or v1+v2 dual-write?
A1: v1 only. Dual-write is a separate lane.

Q2: Does "migrate" include re-signing historical receipts?
A2: No. Historical receipts stay as-is; only new writes use v1.

Q3: What is the done-state evidence?
A3: `cargo test` green on the migrated harness + one signed end-to-end receipt.

Asked by: dispatcher | Answered by: operator | Date (UTC): 2026-10-11

## Repos / paths

~/workspace/probe-harness/

## Done-state (with evidence)

cargo test green; one signed e2e receipt at the path above.

## FORBIDDEN GIT OPS (non-negotiable — survives any mission pressure)

- `git reset` — NEVER: destroys uncommitted work across the whole tree.
- `git stash` — NEVER: parks work where resets/concurrent lanes can lose it.
- `git clean -f` — NEVER: deletes untracked fixtures/evidence.
- `git push --force` — NEVER: rewrites shared history.
- History rewriting — NEVER: `git rebase`, `git commit --amend`.

GM_PACK: off
<!-- justification: synthetic WO-CLARIFY demo/acceptance brief, not a real dispatch -->
